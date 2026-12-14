//! La couleur dominante d'un vêtement, et les couleurs de la palette qui s'en
//! rapprochent le plus.
//!
//! La méthode est simple (sans IA) :
//! 1. on prend les pixels du vêtement (là où le masque est presque opaque) ;
//! 2. on les traduit dans l'espace de couleurs « Lab », où l'écart entre deux
//!    couleurs correspond à peu près à la différence perçue par l'œil ;
//! 3. on les range en 5 groupes de couleurs voisines (méthode des « k-moyennes ») ;
//! 4. chaque groupe vote pour la couleur de la palette la plus proche, avec
//!    autant de voix que de pixels : la couleur qui a le plus de voix gagne.
//!
//! On propose aussi les deux couleurs de la palette les plus proches de la
//! couleur mesurée : si la première ne convient pas, l'une des deux autres
//! conviendra souvent.

use image::{GrayImage, RgbImage};
use serde::Serialize;

use crate::colors::{NamedColor, PALETTE};

/// Nombre de groupes de couleurs (une couleur principale, ses ombres et ses
/// reflets, un motif ou une étiquette…).
const GROUPS: usize = 5;
/// Nombre maximal de pixels étudiés : au-delà, on en prend un sur deux, un sur trois…
const MAX_SAMPLES: usize = 20_000;
/// Un pixel est « sûrement du vêtement » si son masque dépasse cette valeur.
const SURE: u8 = 230;

/// Les couleurs proposées pour un vêtement.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorSuggestions {
    /// La couleur mesurée sur la photo, ex. « #3B4A6B ».
    pub measured_hex: String,
    /// La couleur de la palette retenue, puis deux alternatives proches.
    pub choices: Vec<NamedColor>,
}

/// Une couleur dans l'espace Lab : `l` = clarté (0 noir à 100 blanc),
/// `a` = du vert (négatif) au rouge (positif), `b` = du bleu au jaune.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lab {
    l: f32,
    a: f32,
    b: f32,
}

/// Propose des couleurs pour le vêtement : `mask` indique quels pixels de
/// `photo` lui appartiennent.
pub fn suggest(photo: &RgbImage, mask: &GrayImage) -> ColorSuggestions {
    let samples = garment_pixels(photo, mask);
    let groups = k_means(&samples, GROUPS);
    let palette: Vec<Lab> = PALETTE
        .iter()
        .map(|color| Lab::from_hex(color.hex))
        .collect();

    // Chaque groupe vote pour la couleur de la palette la plus proche.
    let mut votes = vec![0usize; PALETTE.len()];
    let mut nearest_of_group = Vec::with_capacity(groups.len());
    for &(center, count) in &groups {
        let nearest = nearest_palette_colors(&palette, center)[0];
        votes[nearest] += count;
        nearest_of_group.push(nearest);
    }
    let winner = (0..votes.len())
        .max_by_key(|&index| votes[index])
        .unwrap_or(0);

    // La couleur « mesurée » : la moyenne des groupes qui ont voté pour la gagnante.
    let measured = weighted_mean(
        groups
            .iter()
            .zip(&nearest_of_group)
            .filter(|(_, &nearest)| nearest == winner)
            .map(|(&group, _)| group),
    )
    .unwrap_or(palette[winner]);

    let mut choices = vec![PALETTE[winner]];
    for index in nearest_palette_colors(&palette, measured) {
        if choices.len() == 3 {
            break;
        }
        if index != winner {
            choices.push(PALETTE[index]);
        }
    }
    ColorSuggestions {
        measured_hex: measured.to_hex(),
        choices,
    }
}

/// Les pixels du vêtement, convertis en Lab (au plus `MAX_SAMPLES`).
fn garment_pixels(photo: &RgbImage, mask: &GrayImage) -> Vec<Lab> {
    // On prend d'abord les pixels « sûrs » ; s'il y en a trop peu (masque
    // très fin), ceux à moitié sûrs ; à défaut, toute la photo.
    let mut chosen: Vec<usize> = Vec::new();
    for threshold in [SURE, 128, 0] {
        chosen = mask
            .as_raw()
            .iter()
            .enumerate()
            .filter(|(_, &value)| value >= threshold)
            .map(|(index, _)| index)
            .collect();
        if chosen.len() >= 100 {
            break;
        }
    }
    let step = chosen.len().div_ceil(MAX_SAMPLES).max(1);
    let pixels = photo.as_raw();
    chosen
        .iter()
        .step_by(step)
        .map(|&index| {
            Lab::from_rgb([
                pixels[index * 3],
                pixels[index * 3 + 1],
                pixels[index * 3 + 2],
            ])
        })
        .collect()
}

/// Range les couleurs en `k` groupes de couleurs voisines.
/// Renvoie le centre (la couleur moyenne) et la taille de chaque groupe.
fn k_means(samples: &[Lab], k: usize) -> Vec<(Lab, usize)> {
    if samples.is_empty() {
        return Vec::new();
    }
    // Départ : des couleurs réparties du plus sombre au plus clair. Ce choix
    // ne dépend pas du hasard : la même photo donne toujours le même résultat.
    let mut by_lightness: Vec<Lab> = samples.to_vec();
    by_lightness.sort_by(|first, second| first.l.total_cmp(&second.l));
    let k = k.min(samples.len());
    let mut centers: Vec<Lab> = (0..k)
        .map(|group| by_lightness[(2 * group + 1) * samples.len() / (2 * k)])
        .collect();

    let mut assignment = vec![usize::MAX; samples.len()];
    for _ in 0..20 {
        // a) chaque couleur rejoint le centre le plus proche ;
        let mut changed = false;
        for (sample, group) in samples.iter().zip(assignment.iter_mut()) {
            let nearest = (0..k)
                .min_by(|&first, &second| {
                    sample
                        .distance2(centers[first])
                        .total_cmp(&sample.distance2(centers[second]))
                })
                .unwrap_or(0);
            if *group != nearest {
                *group = nearest;
                changed = true;
            }
        }
        if !changed {
            break;
        }
        // b) chaque centre se place au milieu de son groupe.
        for (group, center) in centers.iter_mut().enumerate() {
            let members = samples
                .iter()
                .zip(&assignment)
                .filter(|(_, &assigned)| assigned == group)
                .map(|(&sample, _)| (sample, 1));
            if let Some(mean) = weighted_mean(members) {
                *center = mean;
            }
        }
    }

    (0..k)
        .map(|group| {
            let count = assignment
                .iter()
                .filter(|&&assigned| assigned == group)
                .count();
            (centers[group], count)
        })
        .filter(|&(_, count)| count > 0)
        .collect()
}

/// La moyenne de couleurs pondérées par leur nombre de pixels (`None` si vide).
fn weighted_mean(groups: impl Iterator<Item = (Lab, usize)>) -> Option<Lab> {
    let (mut l, mut a, mut b, mut total) = (0.0, 0.0, 0.0, 0usize);
    for (color, count) in groups {
        let weight = count as f32;
        l += color.l * weight;
        a += color.a * weight;
        b += color.b * weight;
        total += count;
    }
    (total > 0).then(|| {
        let total = total as f32;
        Lab {
            l: l / total,
            a: a / total,
            b: b / total,
        }
    })
}

/// Les indices des couleurs de la palette, de la plus proche à la plus éloignée.
fn nearest_palette_colors(palette: &[Lab], color: Lab) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..palette.len()).collect();
    indices.sort_by(|&first, &second| {
        delta_e94(palette[first], color).total_cmp(&delta_e94(palette[second], color))
    });
    indices
}

/// L'écart entre deux couleurs selon la formule « CIE94 », dans sa version
/// pour les textiles : la clarté compte deux fois moins que la teinte, car
/// elle varie beaucoup avec l'éclairage de la photo (ombres, reflets).
fn delta_e94(reference: Lab, sample: Lab) -> f32 {
    let chroma_reference = reference.a.hypot(reference.b);
    let chroma_sample = sample.a.hypot(sample.b);
    let delta_l = reference.l - sample.l;
    let delta_c = chroma_reference - chroma_sample;
    let delta_a = reference.a - sample.a;
    let delta_b = reference.b - sample.b;
    // La différence de teinte, au carré (jamais négative malgré les arrondis).
    let delta_h2 = (delta_a * delta_a + delta_b * delta_b - delta_c * delta_c).max(0.0);
    let weight_c = 1.0 + 0.048 * chroma_reference;
    let weight_h = 1.0 + 0.014 * chroma_reference;
    ((delta_l / 2.0).powi(2) + (delta_c / weight_c).powi(2) + delta_h2 / (weight_h * weight_h))
        .sqrt()
}

impl Lab {
    /// Conversion depuis les couleurs d'un écran (sRGB, éclairage « jour » D65).
    fn from_rgb(rgb: [u8; 3]) -> Lab {
        let [r, g, b] = rgb.map(|value| to_linear(f32::from(value) / 255.0));
        let x = (0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47;
        let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b;
        let z = (0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b) / 1.088_83;
        let (fx, fy, fz) = (lab_f(x), lab_f(y), lab_f(z));
        Lab {
            l: 116.0 * fy - 16.0,
            a: 500.0 * (fx - fy),
            b: 200.0 * (fy - fz),
        }
    }

    fn from_hex(hex: &str) -> Lab {
        let channel = |start: usize| u8::from_str_radix(&hex[start..start + 2], 16).unwrap_or(0);
        Lab::from_rgb([channel(1), channel(3), channel(5)])
    }

    /// Conversion inverse, vers un code « #RRVVBB ».
    fn to_hex(self) -> String {
        let fy = (self.l + 16.0) / 116.0;
        let fx = fy + self.a / 500.0;
        let fz = fy - self.b / 200.0;
        let (x, y, z) = (
            lab_f_inverse(fx) * 0.950_47,
            lab_f_inverse(fy),
            lab_f_inverse(fz) * 1.088_83,
        );
        let r = 3.240_454_2 * x - 1.537_138_5 * y - 0.498_531_4 * z;
        let g = -0.969_266 * x + 1.876_010_8 * y + 0.041_556 * z;
        let b = 0.055_643_4 * x - 0.204_025_9 * y + 1.057_225_2 * z;
        let byte = |value: f32| (from_linear(value).clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02X}{:02X}{:02X}", byte(r), byte(g), byte(b))
    }

    /// Le carré de la distance « en ligne droite » (pour les k-moyennes).
    fn distance2(self, other: Lab) -> f32 {
        (self.l - other.l).powi(2) + (self.a - other.a).powi(2) + (self.b - other.b).powi(2)
    }
}

// Les formules officielles de conversion (norme sRGB et CIE Lab).

fn to_linear(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(value: f32) -> f32 {
    if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.max(0.0).powf(1.0 / 2.4) - 0.055
    }
}

fn lab_f(t: f32) -> f32 {
    const EPSILON: f32 = 216.0 / 24_389.0;
    const KAPPA: f32 = 24_389.0 / 27.0;
    if t > EPSILON {
        t.cbrt()
    } else {
        (KAPPA * t + 16.0) / 116.0
    }
}

fn lab_f_inverse(f: f32) -> f32 {
    const KAPPA: f32 = 24_389.0 / 27.0;
    let cube = f * f * f;
    if cube > 216.0 / 24_389.0 {
        cube
    } else {
        (116.0 * f - 16.0) / KAPPA
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Luma, Rgb};

    fn names(suggestions: &ColorSuggestions) -> Vec<&str> {
        suggestions.choices.iter().map(|color| color.name).collect()
    }

    #[test]
    fn convertit_en_lab_et_retour() {
        let white = Lab::from_rgb([255, 255, 255]);
        assert!((white.l - 100.0).abs() < 0.1 && white.a.abs() < 0.1 && white.b.abs() < 0.1);
        let black = Lab::from_rgb([0, 0, 0]);
        assert!(black.l.abs() < 0.1);
        for hex in ["#1F2A44", "#B83A3A", "#D9A53A", "#F5F5F0"] {
            assert_eq!(Lab::from_hex(hex).to_hex(), hex);
        }
    }

    #[test]
    fn retrouve_chaque_couleur_de_la_palette() {
        // Un vêtement uni de chaque couleur de la palette doit être reconnu.
        for color in PALETTE {
            let channel =
                |start: usize| u8::from_str_radix(&color.hex[start..start + 2], 16).unwrap();
            let photo = RgbImage::from_pixel(40, 40, Rgb([channel(1), channel(3), channel(5)]));
            let mask = GrayImage::from_pixel(40, 40, Luma([255]));
            assert_eq!(suggest(&photo, &mask).choices[0].name, color.name);
        }
    }

    #[test]
    fn ignore_le_fond_et_les_petits_details() {
        // Un pull rouge (70 % des pixels gardés), un logo blanc (5 %),
        // et un fond vert vif retiré par le masque.
        let photo = RgbImage::from_fn(100, 100, |x, y| match (x, y) {
            (_, 0..=24) => Rgb([40, 200, 60]),          // fond (masque à 0)
            (40..=59, 40..=44) => Rgb([250, 250, 250]), // logo
            _ => Rgb([184, 58, 58]),                    // pull
        });
        let mask = GrayImage::from_fn(100, 100, |_, y| Luma([if y < 25 { 0 } else { 255 }]));
        let suggestions = suggest(&photo, &mask);
        assert_eq!(suggestions.choices[0].name, "Rouge");
        assert_eq!(suggestions.choices.len(), 3);
        assert!(!names(&suggestions)[1..].contains(&"Rouge"));
    }

    #[test]
    fn les_ombres_ne_changent_pas_la_couleur() {
        // Un jean : bleu, avec des zones plus sombres (ombres) et plus claires (reflets).
        let photo = RgbImage::from_fn(100, 100, |x, _| match x {
            0..=24 => Rgb([52, 75, 101]),
            25..=74 => Rgb([74, 106, 140]),
            _ => Rgb([96, 128, 160]),
        });
        let mask = GrayImage::from_pixel(100, 100, Luma([255]));
        let suggestions = suggest(&photo, &mask);
        assert_eq!(suggestions.choices[0].name, "Bleu jean");
        assert!(suggestions.measured_hex.starts_with('#'));
    }

    #[test]
    fn fonctionne_meme_sans_masque_utile() {
        let photo = RgbImage::from_pixel(30, 30, Rgb([30, 30, 30]));
        let mask = GrayImage::new(30, 30); // tout est « fond »
        let suggestions = suggest(&photo, &mask);
        assert_eq!(suggestions.choices[0].name, "Noir");
        assert_eq!(suggestions.choices.len(), 3);
    }
}
