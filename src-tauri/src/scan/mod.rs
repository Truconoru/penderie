//! La numérisation d'un vêtement : de la photo à la fiche.
//!
//! Le parcours (l'interface est dans src/screens/ScanScreen.svelte) :
//! 1. l'interface envoie le contenu d'une photo (fichier, glisser-déposer ou webcam) ;
//! 2. `analyze` la lit (photo.rs), retire le fond (cutout.rs) et cherche sa
//!    couleur (color.rs). Le résultat est gardé en mémoire : un « brouillon » ;
//! 3. l'interface affiche le détourage, qu'on peut retoucher (`with_mask`) ;
//! 4. `save` recadre le vêtement, écrit le PNG dans data/photos/ et crée la fiche.
//!
//! Rien n'est écrit sur le disque avant l'étape 4 : abandonner une
//! numérisation ne laisse aucune trace.

mod color;
mod cutout;
mod photo;

use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use image::imageops::{self, FilterType};
use image::{ExtendedColorType, GrayImage, ImageEncoder, RgbImage};
use rusqlite::Connection;
use serde::Serialize;

pub use color::ColorSuggestions;

use crate::error::AppError;
use crate::garments::{self, Garment, GarmentInput};
use crate::text;

/// Plus grand côté de la photo détourée enregistrée, en pixels.
const SAVED_SIZE: u32 = 1024;
/// Pour le recadrage, un pixel compte comme « vêtement » au-dessus de cette valeur.
const CROP_THRESHOLD: u8 = 16;
/// Nombre de brouillons gardés en mémoire (les plus anciens sont oubliés).
const MAX_DRAFTS: usize = 3;

const EMPTY_MASK: &str = "Le détourage est vide : utilise « Retoucher le contour » \
                          pour indiquer le vêtement, ou reprends la photo.";
const EXPIRED: &str = "Cette photo n'est plus en mémoire : reprends la numérisation.";

/// Un brouillon : la photo réduite et son masque (255 = vêtement, 0 = fond).
/// `Arc` permet de partager les images sans les copier.
#[derive(Clone)]
pub struct Draft {
    photo: Arc<RgbImage>,
    mask: Arc<GrayImage>,
}

/// Le résultat de l'analyse d'une photo.
pub struct Analysis {
    draft: Draft,
    /// Vrai si la photo avait déjà un fond transparent (gardé tel quel).
    kept_transparency: bool,
    colors: ColorSuggestions,
}

/// Ce que l'interface reçoit après l'analyse d'une photo.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    /// Le numéro du brouillon, à rappeler pour la suite.
    pub draft_id: u32,
    pub width: u32,
    pub height: u32,
    /// Vrai si la photo avait déjà un fond transparent (pas de détourage).
    pub kept_transparency: bool,
    /// Part de l'image gardée, de 0 à 1 : proche de 0, aucun vêtement trouvé ;
    /// proche de 1, le fond n'a sans doute pas été retiré.
    pub coverage: f32,
    pub colors: ColorSuggestions,
}

/// Étape 2 : lit la photo, retire le fond et cherche la couleur.
/// (Long : à appeler en arrière-plan.)
pub fn analyze(bytes: &[u8]) -> Result<Analysis, AppError> {
    let photo = photo::read(bytes)?;
    let (mask, kept_transparency) = match photo.alpha {
        // Une image déjà détourée garde sa transparence.
        Some(alpha) => (alpha, true),
        None => (cutout::mask(&photo.rgb)?, false),
    };
    let colors = color::suggest(&photo.rgb, &mask);
    Ok(Analysis {
        draft: Draft {
            photo: Arc::new(photo.rgb),
            mask: Arc::new(mask),
        },
        kept_transparency,
        colors,
    })
}

/// Remplace le masque d'un brouillon (après « Retoucher le contour ») et
/// recalcule les couleurs proposées. `mask` : un octet par pixel, ligne par ligne.
pub fn with_mask(draft: Draft, mask: Vec<u8>) -> Result<(Draft, ColorSuggestions), AppError> {
    let (width, height) = draft.photo.dimensions();
    let mask = GrayImage::from_raw(width, height, mask)
        .ok_or_else(|| AppError::Invalid("Le contour retouché n'a pas la bonne taille.".into()))?;
    let colors = color::suggest(&draft.photo, &mask);
    let draft = Draft {
        photo: draft.photo,
        mask: Arc::new(mask),
    };
    Ok((draft, colors))
}

impl Draft {
    /// Les pixels à afficher : la photo (rouge, vert, bleu) et le masque
    /// (transparence), soit 4 octets par pixel, ligne par ligne.
    pub fn rgba_pixels(&self) -> Vec<u8> {
        let mut pixels = Vec::with_capacity(self.mask.len() * 4);
        for (rgb, alpha) in self.photo.pixels().zip(self.mask.pixels()) {
            pixels.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha[0]]);
        }
        pixels
    }

    /// Prépare l'image enregistrée : le vêtement recadré (avec une petite
    /// marge), réduit à 1024 pixels au plus, sur fond transparent, au format PNG.
    /// (Long : à appeler en arrière-plan.)
    pub fn cutout_png(&self) -> Result<Vec<u8>, AppError> {
        let (x, y, width, height) =
            crop_area(&self.mask).ok_or_else(|| AppError::Invalid(EMPTY_MASK.into()))?;
        let mut photo = imageops::crop_imm(&*self.photo, x, y, width, height).to_image();
        let mut mask = imageops::crop_imm(&*self.mask, x, y, width, height).to_image();
        // Avant de réduire : le contour ne doit pas garder la teinte du fond.
        cutout::clean_edge_colors(&mut photo, &mask);
        if width.max(height) > SAVED_SIZE {
            let (new_width, new_height) = fit_within(width, height, SAVED_SIZE);
            photo = imageops::resize(&photo, new_width, new_height, FilterType::Lanczos3);
            mask = imageops::resize(&mask, new_width, new_height, FilterType::Lanczos3);
        }

        let mut rgba = Vec::with_capacity(mask.len() * 4);
        for (rgb, alpha) in photo.pixels().zip(mask.pixels()) {
            if alpha[0] == 0 {
                // Pixel invisible : sa couleur ne sert à rien. La mettre à zéro
                // rend le fichier nettement plus léger.
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha[0]]);
            }
        }
        let mut png = Vec::new();
        PngEncoder::new_with_quality(&mut png, CompressionType::Default, PngFilter::Adaptive)
            .write_image(&rgba, mask.width(), mask.height(), ExtendedColorType::Rgba8)
            .map_err(|error| AppError::Invalid(format!("Image non enregistrée ({error}).")))?;
        Ok(png)
    }
}

/// La zone à garder : le rectangle qui contient le vêtement, agrandi d'une
/// marge de 3 %. `None` si le masque est vide.
fn crop_area(mask: &GrayImage) -> Option<(u32, u32, u32, u32)> {
    let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, value) in mask.enumerate_pixels() {
        if value[0] > CROP_THRESHOLD {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    if left > right {
        return None;
    }
    let margin = (right - left).max(bottom - top) * 3 / 100 + 4;
    let left = left.saturating_sub(margin);
    let top = top.saturating_sub(margin);
    let right = (right + margin).min(mask.width() - 1);
    let bottom = (bottom + margin).min(mask.height() - 1);
    Some((left, top, right - left + 1, bottom - top + 1))
}

/// Les dimensions qui tiennent dans un carré de `size` pixels, proportions gardées.
fn fit_within(width: u32, height: u32, size: u32) -> (u32, u32) {
    let scale = size as f32 / width.max(height) as f32;
    let scaled = |value: u32| ((value as f32 * scale).round() as u32).clamp(1, size);
    (scaled(width), scaled(height))
}

/// Étape 4 : écrit la photo détourée dans le dossier des photos, puis crée la
/// fiche. Si la fiche est refusée (nom vide…), la photo est retirée.
pub fn save(
    connection: &Connection,
    photos_dir: &Path,
    input: &GarmentInput,
    png: &[u8],
) -> Result<Garment, AppError> {
    // Le nom du fichier reprend le nom du vêtement et l'heure :
    // « pull-col-roule-20261214-153012.png ». Le dossier reste lisible.
    let stamp: String = connection.query_row(
        "SELECT strftime('%Y%m%d-%H%M%S', 'now', 'localtime')",
        [],
        |row| row.get(0),
    )?;
    let base_name = format!("{}-{stamp}", text::slug(&input.name, 40));
    let file_name = write_new_file(photos_dir, &base_name, png)?;
    match garments::create(connection, input, Some(&file_name)) {
        Ok(id) => garments::get(connection, photos_dir, id),
        Err(error) => {
            garments::delete_photo_quietly(photos_dir, &file_name);
            Err(error)
        }
    }
}

/// Écrit `bytes` dans un NOUVEAU fichier (jamais par-dessus un fichier existant :
/// « -2 », « -3 »… est ajouté au nom si besoin). Renvoie le nom du fichier.
fn write_new_file(folder: &Path, base_name: &str, bytes: &[u8]) -> Result<String, AppError> {
    std::fs::create_dir_all(folder)?;
    for attempt in 1..=50 {
        let file_name = match attempt {
            1 => format!("{base_name}.png"),
            _ => format!("{base_name}-{attempt}.png"),
        };
        let path = folder.join(&file_name);
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.into()),
        };
        // Disque plein en cours d'écriture : on retire le fichier incomplet.
        if let Err(error) = file.write_all(bytes).and_then(|()| file.sync_all()) {
            drop(file);
            let _ = std::fs::remove_file(&path);
            return Err(error.into());
        }
        return Ok(file_name);
    }
    Err(AppError::Invalid(
        "Impossible de trouver un nom de fichier libre pour la photo.".into(),
    ))
}

/// Les brouillons en cours, gardés en mémoire (jamais sur le disque).
#[derive(Default)]
pub struct Drafts {
    list: Mutex<DraftList>,
}

#[derive(Default)]
struct DraftList {
    last_id: u32,
    items: VecDeque<(u32, Draft)>,
}

impl Drafts {
    /// Range un nouveau brouillon et prépare la réponse pour l'interface.
    pub fn add(&self, analysis: Analysis) -> ScanResult {
        let (width, height) = analysis.draft.photo.dimensions();
        let kept = analysis
            .draft
            .mask
            .pixels()
            .filter(|value| value[0] >= 128)
            .count();
        let coverage = kept as f32 / analysis.draft.mask.len().max(1) as f32;

        let mut list = self.lock();
        list.last_id = list.last_id.wrapping_add(1);
        let draft_id = list.last_id;
        list.items.push_back((draft_id, analysis.draft));
        while list.items.len() > MAX_DRAFTS {
            list.items.pop_front(); // le plus ancien est oublié
        }
        ScanResult {
            draft_id,
            width,
            height,
            kept_transparency: analysis.kept_transparency,
            coverage,
            colors: analysis.colors,
        }
    }

    /// Une copie du brouillon (rapide : les images sont partagées, pas copiées).
    pub fn get(&self, draft_id: u32) -> Result<Draft, AppError> {
        self.lock()
            .items
            .iter()
            .find(|(id, _)| *id == draft_id)
            .map(|(_, draft)| draft.clone())
            .ok_or_else(|| AppError::Invalid(EXPIRED.into()))
    }

    pub fn replace(&self, draft_id: u32, draft: Draft) -> Result<(), AppError> {
        let mut list = self.lock();
        let slot = list
            .items
            .iter_mut()
            .find(|(id, _)| *id == draft_id)
            .ok_or_else(|| AppError::Invalid(EXPIRED.into()))?;
        slot.1 = draft;
        Ok(())
    }

    pub fn remove(&self, draft_id: u32) {
        self.lock().items.retain(|(id, _)| *id != draft_id);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, DraftList> {
        self.list
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use image::{Luma, Rgb};

    /// Un brouillon de 200 × 100 : un rectangle rouge (le « vêtement ») de
    /// x = 50 à 149 et y = 20 à 79, sur un fond vert retiré par le masque.
    fn sample_draft() -> Draft {
        let inside = |x: u32, y: u32| (50..150).contains(&x) && (20..80).contains(&y);
        let photo = RgbImage::from_fn(200, 100, |x, y| {
            if inside(x, y) {
                Rgb([184, 58, 58])
            } else {
                Rgb([40, 200, 60])
            }
        });
        let mask = GrayImage::from_fn(200, 100, |x, y| Luma([if inside(x, y) { 255 } else { 0 }]));
        Draft {
            photo: Arc::new(photo),
            mask: Arc::new(mask),
        }
    }

    fn input(name: &str) -> GarmentInput {
        GarmentInput {
            name: name.into(),
            category: "top".into(),
            brand: None,
            color_name: "Rouge".into(),
            color_hex: "#B83A3A".into(),
            seasons: vec!["summer".into()],
            tags: vec![],
        }
    }

    #[test]
    fn recadre_autour_du_vetement() {
        let png = sample_draft().cutout_png().unwrap();
        let image = image::load_from_memory(&png).unwrap().to_rgba8();
        // 100 × 60, plus une marge de 6 pixels de chaque côté (3 % de 99, arrondi, + 4).
        assert_eq!(image.dimensions(), (112, 72));
        assert_eq!(image.get_pixel(57, 37).0, [184, 58, 58, 255]);
        assert_eq!(image.get_pixel(1, 1).0, [0, 0, 0, 0]); // fond transparent
    }

    #[test]
    fn refuse_un_detourage_vide() {
        let draft = sample_draft();
        let (empty, _) = with_mask(draft, vec![0; 200 * 100]).unwrap();
        assert!(empty.cutout_png().unwrap_err().to_string().contains("vide"));
    }

    #[test]
    fn reduit_les_grandes_images() {
        assert_eq!(fit_within(1280, 960, 1024), (1024, 768));
        assert_eq!(fit_within(500, 1280, 1024), (400, 1024));
    }

    #[test]
    fn verifie_la_taille_du_masque_retouche() {
        assert!(with_mask(sample_draft(), vec![255; 10]).is_err());
        let (draft, colors) = with_mask(sample_draft(), vec![255; 200 * 100]).unwrap();
        assert_eq!(draft.mask.get_pixel(0, 0)[0], 255);
        // Tout est gardé : le fond vert devient majoritaire.
        assert_ne!(colors.choices[0].name, "Rouge");
    }

    #[test]
    fn envoie_photo_et_masque_ensemble() {
        let pixels = sample_draft().rgba_pixels();
        assert_eq!(pixels.len(), 200 * 100 * 4);
        let at = |x: usize, y: usize| &pixels[(y * 200 + x) * 4..(y * 200 + x) * 4 + 4];
        assert_eq!(at(100, 50), [184, 58, 58, 255]);
        assert_eq!(at(0, 0), [40, 200, 60, 0]);
    }

    #[test]
    fn enregistre_la_photo_et_la_fiche() {
        let connection = db::open_in_memory().unwrap();
        let folder =
            std::env::temp_dir().join(format!("penderie-test-scan-{}", std::process::id()));
        let png = sample_draft().cutout_png().unwrap();

        let first = save(&connection, &folder, &input("Pull col roulé"), &png).unwrap();
        let second = save(&connection, &folder, &input("Pull col roulé"), &png).unwrap();
        let first_path = first.photo_path.clone().unwrap();
        let second_path = second.photo_path.clone().unwrap();
        // Même nom et même seconde : le deuxième fichier reçoit « -2 ».
        assert_ne!(first_path, second_path);
        let file_name = Path::new(&first_path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        assert!(file_name.starts_with("pull-col-roule-"), "{file_name}");
        assert_eq!(std::fs::read(&first_path).unwrap(), png);
        assert_eq!(first.name, "Pull col roulé");

        // Une fiche refusée ne laisse pas de photo derrière elle.
        let before = std::fs::read_dir(&folder).unwrap().count();
        assert!(save(&connection, &folder, &input("   "), &png).is_err());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), before);

        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn garde_au_plus_trois_brouillons() {
        let drafts = Drafts::default();
        let analysis = || Analysis {
            draft: sample_draft(),
            kept_transparency: false,
            colors: color::suggest(&RgbImage::new(4, 4), &GrayImage::new(4, 4)),
        };
        let ids: Vec<u32> = (0..4).map(|_| drafts.add(analysis()).draft_id).collect();
        assert!(drafts.get(ids[0]).is_err(), "le plus ancien est oublié");
        assert!(drafts.get(ids[3]).is_ok());
        drafts.remove(ids[3]);
        assert!(drafts.get(ids[3]).is_err());
        let result = drafts.add(analysis());
        assert!((result.coverage - 0.3).abs() < 0.01); // 100 × 60 sur 200 × 100
    }

    #[test]
    fn analyse_une_photo_de_bout_en_bout() {
        // Un « pull » bleu marine sur un fond clair, envoyé comme un fichier JPEG.
        let photo = RgbImage::from_fn(600, 450, |x, y| {
            let (dx, dy) = (x as f32 - 300.0, y as f32 - 225.0);
            if dx.abs() < 150.0 && dy.abs() < 160.0 && dx.abs() < 60.0 + (dy + 160.0) * 0.3 {
                Rgb([31, 42, 68])
            } else {
                Rgb([232, 226, 214])
            }
        });
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90)
            .write_image(photo.as_raw(), 600, 450, ExtendedColorType::Rgb8)
            .unwrap();
        let analysis = analyze(&jpeg).unwrap();
        assert!(!analysis.kept_transparency);
        assert_eq!(analysis.colors.choices[0].name, "Bleu marine");
        let drafts = Drafts::default();
        let result = drafts.add(analysis);
        assert_eq!((result.width, result.height), (600, 450));
        assert!(
            result.coverage > 0.1 && result.coverage < 0.6,
            "{}",
            result.coverage
        );
    }
}
