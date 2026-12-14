//! Le détourage : retirer le fond d'une photo pour ne garder que le vêtement.
//!
//! On utilise un petit « modèle d'IA », u2netp (voir src-tauri/models/LISEZMOI.md),
//! exécuté sur l'ordinateur par la bibliothèque tract. Le modèle regarde une
//! version réduite de la photo (320 × 320 pixels) et donne, pour chaque pixel,
//! une note entre 0 (fond) et 1 (objet principal). Ces notes forment un
//! « masque » : une image en niveaux de gris, blanche là où est le vêtement,
//! noire là où est le fond.

use std::collections::VecDeque;
use std::io::Cursor;
use std::sync::{Arc, OnceLock};

use image::{imageops::FilterType, GrayImage, Luma, RgbImage};
use tract_onnx::prelude::*;

use crate::error::AppError;

/// Le fichier du modèle, intégré à l'exécutable au moment de la compilation
/// (`include_bytes!`) : rien à télécharger, rien à installer à côté.
static MODEL_FILE: &[u8] = include_bytes!("../../models/u2netp.onnx");

/// Le modèle attend une image carrée de 320 × 320 pixels…
const INPUT_SIZE: usize = 320;
/// …dont les couleurs sont « centrées » avec ces valeurs (celles utilisées
/// pendant son entraînement).
const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const STD_DEV: [f32; 3] = [0.229, 0.224, 0.225];

/// Nettoyage du masque : sous `LOW`, c'est du fond ; au-dessus de `HIGH`,
/// c'est le vêtement ; entre les deux, une transition douce (le bord).
const LOW: f32 = 0.25;
const HIGH: f32 = 0.75;
/// Une tache isolée plus petite que 1/10 de la plus grande est effacée.
const SPECK_RATIO: usize = 10;

type Model = Arc<TypedRunnableModel>;

/// Le modèle, préparé une seule fois (à la première photo), puis gardé en mémoire.
static MODEL: OnceLock<Result<Model, String>> = OnceLock::new();

/// Calcule le masque d'une photo : 255 = vêtement, 0 = fond.
/// Le masque a la même taille que la photo.
pub fn mask(photo: &RgbImage) -> Result<GrayImage, AppError> {
    let model = MODEL.get_or_init(load_model).as_ref().map_err(|reason| {
        AppError::Invalid(format!(
            "Le détourage automatique ne fonctionne pas sur cet ordinateur ({reason})."
        ))
    })?;

    let input = prepare_input(photo);
    let outputs = model.run(tvec!(input.into())).map_err(model_error)?;
    let output = outputs[0]
        .to_plain_array_view::<f32>()
        .map_err(model_error)?;
    // La première sortie du modèle est la carte des notes : 1 × 1 × 320 × 320.
    let mut scores: Vec<f32> = output.iter().copied().collect();
    if scores.len() != INPUT_SIZE * INPUT_SIZE {
        return Err(model_error("taille de sortie inattendue"));
    }
    clean_up(&mut scores, INPUT_SIZE, INPUT_SIZE);

    // Le masque 320 × 320 est ensuite agrandi à la taille de la photo.
    let small = GrayImage::from_fn(INPUT_SIZE as u32, INPUT_SIZE as u32, |x, y| {
        let score = scores[y as usize * INPUT_SIZE + x as usize];
        Luma([(score * 255.0).round() as u8])
    });
    Ok(image::imageops::resize(
        &small,
        photo.width(),
        photo.height(),
        FilterType::Triangle,
    ))
}

/// Prépare le modèle : lecture du fichier, puis optimisation pour ce processeur.
fn load_model() -> Result<Model, String> {
    // Le calcul est réparti sur plusieurs cœurs du processeur (8 au plus).
    let threads = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1)
        .min(8);
    if threads > 1 {
        tract_linalg::multithread::set_default_executor(
            tract_linalg::multithread::Executor::multithread(threads),
        );
    }
    tract_onnx::onnx()
        .model_for_read(&mut Cursor::new(MODEL_FILE))
        .and_then(|model| {
            model.with_input_fact(0, f32::fact([1, 3, INPUT_SIZE, INPUT_SIZE]).into())
        })
        .and_then(|model| model.into_optimized())
        .and_then(|model| model.into_runnable())
        .map_err(|error| error.to_string())
}

fn model_error(error: impl std::fmt::Display) -> AppError {
    AppError::Invalid(format!("Le détourage a échoué ({error})."))
}

/// Transforme la photo en « tenseur » : un tableau de nombres de forme
/// 1 × 3 × 320 × 320 (1 image, 3 couleurs, 320 lignes, 320 colonnes).
fn prepare_input(photo: &RgbImage) -> Tensor {
    let size = INPUT_SIZE as u32;
    let small = image::imageops::resize(photo, size, size, FilterType::Triangle);
    // Comme l'outil d'origine (rembg), on divise par la valeur la plus forte
    // de l'image (souvent 255), puis on centre chaque couleur.
    let max = f32::from(small.as_raw().iter().copied().max().unwrap_or(255).max(1));
    tract_ndarray::Array4::from_shape_fn((1, 3, INPUT_SIZE, INPUT_SIZE), |(_, channel, y, x)| {
        let value = f32::from(small.get_pixel(x as u32, y as u32)[channel]) / max;
        (value - MEAN[channel]) / STD_DEV[channel]
    })
    .into()
}

/// Nettoie les notes du modèle (un tableau `width` × `height`, ligne par ligne).
fn clean_up(scores: &mut [f32], width: usize, height: usize) {
    // 1. Ramène les notes entre 0 et 1 : la plus basse devient 0, la plus haute 1.
    let (low, high) = scores
        .iter()
        .fold((f32::MAX, f32::MIN), |(low, high), &score| {
            (low.min(score), high.max(score))
        });
    let range = (high - low).max(1e-6);
    // 2. Rend le contour plus net : les notes hésitantes (ombres, reflets)
    //    sont poussées vers 0 ou vers 1.
    for score in scores.iter_mut() {
        *score = smoothstep(LOW, HIGH, (*score - low) / range);
    }
    // 3. Efface les petites taches isolées, loin du vêtement.
    remove_specks(scores, width, height);
}

/// 0 sous `low`, 1 au-dessus de `high`, et une courbe en S entre les deux.
fn smoothstep(low: f32, high: f32, value: f32) -> f32 {
    let t = ((value - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Repère les « îlots » (groupes de pixels non nuls qui se touchent) et
/// efface ceux qui sont 10 fois plus petits que le plus grand. On garde donc
/// les deux chaussures d'une paire, mais pas une tache sur le parquet.
fn remove_specks(scores: &mut [f32], width: usize, height: usize) {
    const VISIBLE: f32 = 0.04;
    // `labels[i]` : numéro de l'îlot du pixel i (0 = aucun).
    let mut labels = vec![0u32; scores.len()];
    // `sizes[n]` : nombre de pixels de l'îlot n (l'îlot 0 n'existe pas).
    let mut sizes: Vec<usize> = vec![0];
    let mut to_visit: Vec<usize> = Vec::new();

    for start in 0..scores.len() {
        if scores[start] <= VISIBLE || labels[start] != 0 {
            continue;
        }
        // Nouvel îlot : on « remplit » de proche en proche tous ses pixels.
        let label = sizes.len() as u32;
        let mut size = 0;
        labels[start] = label;
        to_visit.push(start);
        while let Some(index) = to_visit.pop() {
            size += 1;
            let (x, y) = (index % width, index / width);
            for neighbor_y in y.saturating_sub(1)..=(y + 1).min(height - 1) {
                for neighbor_x in x.saturating_sub(1)..=(x + 1).min(width - 1) {
                    let neighbor = neighbor_y * width + neighbor_x;
                    if scores[neighbor] > VISIBLE && labels[neighbor] == 0 {
                        labels[neighbor] = label;
                        to_visit.push(neighbor);
                    }
                }
            }
        }
        sizes.push(size);
    }

    let largest = sizes.iter().copied().max().unwrap_or(0);
    for (score, &label) in scores.iter_mut().zip(&labels) {
        if label != 0 && sizes[label as usize] * SPECK_RATIO < largest {
            *score = 0.0;
        }
    }
}

/// Retire la teinte du fond sur le contour du vêtement.
///
/// Les pixels du bord sont à moitié transparents, et leur couleur mélange
/// celle du vêtement et celle du fond : sur un drap rouge, le contour d'une
/// veste sombre devient rougeâtre. Chacun de ces pixels prend donc la couleur
/// du pixel du vêtement le plus proche. Les pixels transparents la reçoivent
/// aussi : quand l'image est ensuite réduite, ce sont leurs couleurs qui se
/// mélangent au bord, et plus celle du fond.
///
/// La transparence (le masque) ne change pas. À n'appliquer qu'à l'image
/// enregistrée : la photo d'origine reste intacte pour les retouches.
pub fn clean_edge_colors(photo: &mut RgbImage, mask: &GrayImage) {
    /// Au-dessus de cette valeur, le pixel est « franchement » du vêtement.
    const SOLID: u8 = 250;
    let width = photo.width() as usize;
    let height = photo.height() as usize;
    let pixels: &mut [u8] = photo;

    // On part de tous les pixels du vêtement et on avance de proche en
    // proche, comme une tache d'encre qui s'étale : chaque pixel atteint
    // recopie la couleur du voisin qui l'a atteint en premier.
    let mut reached: Vec<bool> = mask.as_raw().iter().map(|&value| value >= SOLID).collect();
    let mut to_visit: VecDeque<usize> =
        (0..reached.len()).filter(|&index| reached[index]).collect();
    while let Some(index) = to_visit.pop_front() {
        let (x, y) = (index % width, index / width);
        let neighbors = [
            (x > 0).then(|| index - 1),
            (x + 1 < width).then(|| index + 1),
            (y > 0).then(|| index - width),
            (y + 1 < height).then(|| index + width),
        ];
        for neighbor in neighbors.into_iter().flatten() {
            if !reached[neighbor] {
                reached[neighbor] = true;
                pixels.copy_within(index * 3..index * 3 + 3, neighbor * 3);
                to_visit.push_back(neighbor);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn la_courbe_en_s_tranche_net() {
        assert_eq!(smoothstep(LOW, HIGH, 0.1), 0.0);
        assert_eq!(smoothstep(LOW, HIGH, 0.9), 1.0);
        assert!((smoothstep(LOW, HIGH, 0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn efface_les_petites_taches_mais_garde_les_paires() {
        // Grille 20 × 10 : deux « chaussures » de 4 × 4 et une tache de 1 pixel.
        let (width, height) = (20, 10);
        let mut scores = vec![0.0; width * height];
        for y in 2..6 {
            for x in 2..6 {
                scores[y * width + x] = 1.0;
                scores[y * width + x + 10] = 1.0;
            }
        }
        scores[8 * width + 17] = 0.8; // la tache
        remove_specks(&mut scores, width, height);
        assert_eq!(scores[3 * width + 3], 1.0);
        assert_eq!(scores[3 * width + 13], 1.0);
        assert_eq!(scores[8 * width + 17], 0.0);
    }

    #[test]
    fn retire_la_teinte_du_fond_sur_le_contour() {
        // Une veste bleu nuit (colonnes 0 à 4) sur un drap rouge (colonnes 6
        // à 9). La colonne 5 est le bord : à moitié transparente, et rougeâtre.
        let navy = Rgb([30, 35, 60]);
        let red = Rgb([220, 40, 30]);
        let mut photo = RgbImage::from_fn(10, 4, |x, _| match x {
            0..=4 => navy,
            5 => Rgb([125, 38, 45]),
            _ => red,
        });
        let mask = GrayImage::from_fn(10, 4, |x, _| match x {
            0..=4 => Luma([255]),
            5 => Luma([128]),
            _ => Luma([0]),
        });
        clean_edge_colors(&mut photo, &mask);
        assert_eq!(*photo.get_pixel(2, 1), navy, "le vêtement ne change pas");
        assert_eq!(*photo.get_pixel(5, 1), navy, "le bord perd sa teinte rouge");
        assert_eq!(*photo.get_pixel(8, 2), navy, "le fond invisible aussi");
    }

    #[test]
    fn detoure_un_objet_sombre_sur_fond_clair() {
        // Une photo synthétique : un disque bleu marine au centre d'un fond
        // beige uni. Le vrai modèle doit garder le disque et retirer le fond.
        let photo = RgbImage::from_fn(400, 300, |x, y| {
            let (dx, dy) = (x as f32 - 200.0, y as f32 - 150.0);
            if dx * dx + dy * dy < 90.0 * 90.0 {
                Rgb([30, 40, 70])
            } else {
                Rgb([225, 210, 185])
            }
        });
        let mask = mask(&photo).unwrap();
        assert_eq!(mask.dimensions(), (400, 300));
        assert!(
            mask.get_pixel(200, 150)[0] > 200,
            "le centre doit être gardé"
        );
        assert!(mask.get_pixel(10, 10)[0] < 50, "le coin doit être retiré");
        assert!(mask.get_pixel(390, 290)[0] < 50, "le coin doit être retiré");
    }
}
