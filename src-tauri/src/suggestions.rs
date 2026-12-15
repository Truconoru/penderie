//! « Surprends-moi » et les suggestions de tenues.
//!
//! Tout se fait sans météo (l'application ne va jamais sur internet) :
//! - la **saison** choisie (par défaut celle du mois en cours) écarte les
//!   vêtements qui ne se portent pas à cette période ;
//! - les **suggestions** mettent en avant les pièces délaissées : jamais
//!   portées, ou portées il y a le plus longtemps ;
//! - **« Surprends-moi »** tire une combinaison au hasard (voir random.rs).
//!
//! Ces fonctions ne lisent pas la base : elles reçoivent la liste des
//! vêtements. Les tests peuvent ainsi leur donner une garde-robe inventée.

use std::cmp::Ordering;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::garments::Garment;
use crate::outfits::{ACCESSORY_SLOT, MAIN_SLOTS};
use crate::random::Random;
use crate::reference_data;

/// Nombre de suggestions affichées.
pub const SUGGESTION_COUNT: usize = 3;
/// Nombre de tirages au plus pour éviter de retomber sur la tenue affichée.
const SURPRISE_ATTEMPTS: usize = 20;

/// Ce que l'interface envoie pour « Surprends-moi ».
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurpriseRequest {
    /// La saison choisie (ex. « winter »).
    pub season: String,
    /// Les vêtements de la tenue affichée.
    pub current: Vec<i64>,
    /// Les emplacements verrouillés, à ne pas changer (ex. ["top", "accessory"]).
    pub locked: Vec<String>,
}

/// Une suggestion : une tenue construite autour d'une pièce délaissée.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    /// Les vêtements de la tenue proposée.
    pub pieces: Vec<i64>,
    /// La pièce mise en avant (celle qui attend depuis le plus longtemps).
    pub highlight: i64,
}

/// Vérifie qu'une saison existe (« winter », « summer »…).
pub fn check_season(connection: &Connection, season: &str) -> Result<(), AppError> {
    let known = reference_data::seasons(connection)?
        .iter()
        .any(|known| known.code == season);
    if known {
        Ok(())
    } else {
        Err(AppError::Invalid("Cette saison est inconnue.".into()))
    }
}

/// Vrai si le vêtement se porte pendant cette saison.
/// Un vêtement sans saison indiquée est accepté dans toutes : on ne peut pas
/// l'écarter sans savoir.
pub fn fits_season(garment: &Garment, season: &str) -> bool {
    garment.seasons.is_empty() || garment.seasons.iter().any(|code| code == season)
}

/// Tire une tenue au hasard, cohérente avec la saison, et renvoie ses vêtements.
///
/// - Chaque emplacement non verrouillé reçoit un vêtement pris au hasard parmi
///   ceux de la bonne catégorie qui se portent en cette saison. S'il n'y en a
///   aucun, l'emplacement reste vide (pas de manteau en été, par exemple).
/// - Les emplacements verrouillés gardent leur vêtement (ou restent vides).
/// - Les accessoires non verrouillés : une chance sur deux d'en avoir un.
/// - Pour ne pas retomber sur la tenue affichée, on retire jusqu'à 20 fois.
///   Si elle revient quand même, c'est qu'il n'existe pas d'autre combinaison.
pub fn surprise(wardrobe: &[Garment], request: &SurpriseRequest, random: &mut Random) -> Vec<i64> {
    let current: Vec<&Garment> = wardrobe
        .iter()
        .filter(|garment| request.current.contains(&garment.id))
        .collect();
    let current_ids: Vec<i64> = current.iter().map(|garment| garment.id).collect();
    let is_locked = |slot: &str| request.locked.iter().any(|locked| locked == slot);

    let mut draw: Vec<i64> = Vec::new();
    for _ in 0..SURPRISE_ATTEMPTS {
        draw.clear();
        for slot in MAIN_SLOTS.into_iter().chain([ACCESSORY_SLOT]) {
            if is_locked(slot) {
                // On garde ce qui est en place (tous les accessoires, s'il s'agit d'eux).
                draw.extend(
                    current
                        .iter()
                        .filter(|garment| garment.category == slot)
                        .map(|garment| garment.id),
                );
                continue;
            }
            let candidates: Vec<&Garment> = wardrobe
                .iter()
                .filter(|garment| garment.category == slot && fits_season(garment, &request.season))
                .collect();
            if candidates.is_empty() || (slot == ACCESSORY_SLOT && !random.coin_flip()) {
                continue;
            }
            draw.push(candidates[random.below(candidates.len())].id);
        }
        if !same_pieces(&draw, &current_ids) {
            break;
        }
    }
    draw
}

/// Propose jusqu'à `count` tenues pour la saison, chacune construite autour
/// d'une pièce délaissée, de la plus délaissée à la moins délaissée.
///
/// Les autres emplacements reçoivent, eux aussi, les pièces les moins portées
/// récemment, en évitant celles déjà proposées (pour varier). Une suggestion
/// contient toujours un haut et un bas ; les accessoires n'y figurent que
/// lorsqu'ils sont la pièce mise en avant.
pub fn suggest(wardrobe: &[Garment], season: &str, count: usize) -> Vec<Suggestion> {
    // Les vêtements de saison, du plus délaissé au plus récemment porté.
    let mut fitting: Vec<&Garment> = wardrobe
        .iter()
        .filter(|garment| fits_season(garment, season))
        .collect();
    fitting.sort_by(|a, b| neglect_order(a, b));

    let mut suggestions: Vec<Suggestion> = Vec::new();
    let mut proposed: Vec<i64> = Vec::new(); // pièces déjà utilisées par une suggestion
    for anchor in &fitting {
        if suggestions.len() >= count {
            break;
        }
        // Une pièce déjà proposée ne sert pas de point de départ : on varie.
        if proposed.contains(&anchor.id) {
            continue;
        }
        let mut outfit: Vec<&Garment> = vec![anchor];
        for slot in MAIN_SLOTS {
            if slot == anchor.category {
                continue;
            }
            // `fitting` est déjà trié : la première pièce pas encore proposée,
            // sinon la plus délaissée tout de même.
            let mut candidates = fitting.iter().filter(|garment| garment.category == slot);
            let fresh = candidates
                .clone()
                .find(|garment| !proposed.contains(&garment.id));
            if let Some(choice) = fresh.or_else(|| candidates.next()) {
                outfit.push(choice);
            }
        }

        let has = |slot: &str| outfit.iter().any(|garment| garment.category == slot);
        if !has("top") || !has("bottom") {
            continue; // pas une tenue complète
        }
        let pieces: Vec<i64> = outfit.iter().map(|garment| garment.id).collect();
        if suggestions
            .iter()
            .any(|earlier| same_pieces(&earlier.pieces, &pieces))
        {
            continue;
        }
        proposed.extend(&pieces);
        suggestions.push(Suggestion {
            pieces,
            highlight: anchor.id,
        });
    }
    suggestions
}

/// L'ordre « du plus délaissé au moins délaissé » : d'abord les vêtements jamais
/// portés, puis du plus anciennement porté au plus récent ; à égalité, le moins
/// souvent porté ; puis le plus ancien dans la garde-robe (numéro le plus petit).
fn neglect_order(a: &Garment, b: &Garment) -> Ordering {
    // `None` (jamais porté) vient avant toute date ; les dates « AAAA-MM-JJ »
    // se comparent comme des textes.
    a.last_worn_on
        .cmp(&b.last_worn_on)
        .then(a.wear_count.cmp(&b.wear_count))
        .then(a.id.cmp(&b.id))
}

/// Vrai si les deux listes contiennent les mêmes vêtements, dans n'importe quel ordre.
fn same_pieces(a: &[i64], b: &[i64]) -> bool {
    let mut a = a.to_vec();
    let mut b = b.to_vec();
    a.sort_unstable();
    b.sort_unstable();
    a == b
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    /// Un vêtement inventé pour les tests (seuls comptent la catégorie, les
    /// saisons et l'historique).
    fn item(id: i64, category: &str, seasons: &[&str], last_worn_on: Option<&str>) -> Garment {
        Garment {
            id,
            name: format!("Vêtement {id}"),
            category: category.into(),
            brand: None,
            color_name: "Noir".into(),
            color_hex: "#1E1E1E".into(),
            seasons: seasons.iter().map(|season| season.to_string()).collect(),
            tags: vec![],
            photo_path: None,
            wear_count: i64::from(last_worn_on.is_some()),
            last_worn_on: last_worn_on.map(str::to_string),
            is_sample: false,
            created_at: "2026-12-01 10:00:00".into(),
        }
    }

    /// Une petite garde-robe : de quoi s'habiller en hiver et en été.
    fn wardrobe() -> Vec<Garment> {
        vec![
            item(1, "outerwear", &["autumn", "winter"], Some("2026-12-10")), // manteau
            item(2, "outerwear", &["spring", "autumn"], Some("2026-10-02")), // trench
            item(3, "top", &["autumn", "winter"], Some("2026-12-12")),       // pull
            item(4, "top", &["spring", "summer"], Some("2026-08-20")),       // t-shirt
            item(5, "top", &[], Some("2026-11-02")), // chemise (sans saison)
            item(6, "bottom", &[], Some("2026-12-13")), // jean
            item(7, "bottom", &["autumn", "winter"], None), // velours, jamais porté
            item(8, "shoes", &["autumn", "winter"], Some("2026-12-11")), // bottines
            item(9, "shoes", &["spring", "summer"], Some("2026-09-01")), // baskets
            item(10, "accessory", &["winter"], None), // écharpe, jamais portée
            item(11, "accessory", &[], Some("2026-12-01")), // sac
        ]
    }

    fn category_of(garments: &[Garment], id: i64) -> &str {
        &garments
            .iter()
            .find(|garment| garment.id == id)
            .unwrap()
            .category
    }

    fn request(season: &str, current: &[i64], locked: &[&str]) -> SurpriseRequest {
        SurpriseRequest {
            season: season.into(),
            current: current.to_vec(),
            locked: locked.iter().map(|slot| slot.to_string()).collect(),
        }
    }

    #[test]
    fn un_vetement_sans_saison_va_avec_toutes() {
        let garments = wardrobe();
        assert!(fits_season(&garments[0], "winter"));
        assert!(!fits_season(&garments[0], "summer"));
        assert!(fits_season(&garments[4], "summer")); // chemise sans saison
    }

    #[test]
    fn surprends_moi_respecte_la_saison() {
        let garments = wardrobe();
        for seed in 0..200 {
            let draw = surprise(
                &garments,
                &request("summer", &[], &[]),
                &mut Random::with_seed(seed),
            );
            // Toujours un haut, un bas et des chaussures d'été…
            for slot in ["top", "bottom", "shoes"] {
                let in_slot: Vec<&i64> = draw
                    .iter()
                    .filter(|id| category_of(&garments, **id) == slot)
                    .collect();
                assert_eq!(in_slot.len(), 1, "graine {seed}, {slot} : {draw:?}");
            }
            // …et tout ce qui est tiré se porte en été.
            for id in &draw {
                let garment = garments.iter().find(|garment| garment.id == *id).unwrap();
                assert!(fits_season(garment, "summer"), "graine {seed} : {id}");
            }
            // Aucune veste d'été dans cette garde-robe : l'emplacement reste vide.
            assert!(!draw
                .iter()
                .any(|id| category_of(&garments, *id) == "outerwear"));
        }
    }

    #[test]
    fn surprends_moi_garde_ce_qui_est_verrouille() {
        let garments = wardrobe();
        for seed in 0..100 {
            // Haut verrouillé (le t-shirt, hors saison) et veste verrouillée vide.
            let draw = surprise(
                &garments,
                &request("winter", &[4, 6], &["top", "outerwear"]),
                &mut Random::with_seed(seed),
            );
            assert!(draw.contains(&4), "le haut verrouillé reste en place");
            assert!(
                !draw
                    .iter()
                    .any(|id| category_of(&garments, *id) == "outerwear"),
                "la veste verrouillée reste vide"
            );
        }
    }

    #[test]
    fn surprends_moi_change_la_tenue_quand_c_est_possible() {
        let garments = wardrobe();
        // En hiver : 2 hauts, 2 bas, 1 veste, 1 paire de chaussures, 2 accessoires.
        let shown = [1, 3, 6, 8];
        for seed in 0..100 {
            let draw = surprise(
                &garments,
                &request("winter", &shown, &[]),
                &mut Random::with_seed(seed),
            );
            assert!(!same_pieces(&draw, &shown), "graine {seed}");
        }
        // Une seule combinaison possible : on la retrouve forcément.
        let tiny = vec![item(1, "top", &[], None), item(2, "bottom", &[], None)];
        let draw = surprise(
            &tiny,
            &request("winter", &[1, 2], &[]),
            &mut Random::with_seed(1),
        );
        assert!(same_pieces(&draw, &[1, 2]));
    }

    #[test]
    fn les_suggestions_partent_des_pieces_delaissees() {
        let garments = wardrobe();
        let suggestions = suggest(&garments, "winter", 3);
        assert_eq!(suggestions.len(), 3);
        // D'abord les pièces jamais portées (velours n° 7, écharpe n° 10), puis
        // le sac (n° 11) : la chemise (n° 5), portée il y a plus longtemps
        // encore, figure déjà dans la première suggestion.
        let highlights: Vec<i64> = suggestions.iter().map(|s| s.highlight).collect();
        assert_eq!(highlights, vec![7, 10, 11]);
        // Première suggestion : le velours, avec les pièces les plus délaissées
        // des autres emplacements (chemise sans saison, manteau, bottines).
        assert!(same_pieces(&suggestions[0].pieces, &[7, 5, 1, 8]));
        for suggestion in &suggestions {
            let categories: Vec<&str> = suggestion
                .pieces
                .iter()
                .map(|id| category_of(&garments, *id))
                .collect();
            assert!(categories.contains(&"top") && categories.contains(&"bottom"));
            // Rien d'estival en hiver.
            assert!(!suggestion.pieces.contains(&4) && !suggestion.pieces.contains(&9));
        }
        // La deuxième varie : autre haut (le pull) et autre bas (le jean).
        assert!(same_pieces(&suggestions[1].pieces, &[10, 1, 3, 6, 8]));
    }

    #[test]
    fn pas_de_suggestion_sans_haut_ni_bas() {
        let only_tops = vec![item(1, "top", &[], None), item(2, "shoes", &[], None)];
        assert!(suggest(&only_tops, "winter", 3).is_empty());
        assert!(suggest(&[], "summer", 3).is_empty());
    }

    #[test]
    fn verifie_le_nom_de_la_saison() {
        let connection = db::open_in_memory().unwrap();
        assert!(check_season(&connection, "winter").is_ok());
        assert!(matches!(
            check_season(&connection, "mousson"),
            Err(AppError::Invalid(_))
        ));
    }
}
