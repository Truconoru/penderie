//! Les statistiques de la garde-robe (écran Statistiques).
//!
//! Rien n'est rangé à part : tout est recalculé à chaque demande, à partir
//! des vêtements (table `garments`) et des jours où ils ont été portés
//! (table `garment_wears`). Les chiffres sont donc toujours justes.
//!
//! La base ne fait que lire les vêtements avec leurs compteurs ; les
//! classements et les regroupements sont faits ici, en Rust, où ils sont
//! plus faciles à lire et à tester.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::colors;
use crate::error::AppError;
use crate::garments;

/// Combien de pièces dans « les plus portées » et dans « les moins portées ».
const PODIUM_SIZE: usize = 5;

/// Les durées proposées pour « pas portées depuis… », en mois.
pub const DORMANT_MONTHS: &[u32] = &[1, 3, 6, 12];

/// Tout ce qu'affiche l'écran Statistiques.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    /// Nombre de vêtements dans la garde-robe.
    pub garment_count: i64,
    /// Vêtements jamais portés.
    pub never_worn_count: i64,
    /// Vêtements portés au moins une fois depuis le 1er du mois.
    pub worn_this_month_count: i64,
    /// Les plus portées, de la plus portée à la moins portée.
    pub most_worn: Vec<GarmentStat>,
    /// Les moins portées (jamais portées d'abord), sans celles du podium.
    pub least_worn: Vec<GarmentStat>,
    /// Le nombre de pièces de chaque catégorie, dans l'ordre des filtres.
    pub by_category: Vec<CategoryShare>,
    /// Le nombre de pièces de chaque couleur, de la plus fréquente à la plus rare.
    pub by_color: Vec<ColorShare>,
    /// La durée choisie pour « pas portées depuis… », en mois.
    pub dormant_months: u32,
    /// Le jour limite (« AAAA-MM-JJ ») : ces pièces n'ont pas été portées depuis.
    pub dormant_since: String,
    /// Les pièces pas portées depuis ce jour, de la plus oubliée à la moins oubliée.
    pub dormant: Vec<GarmentStat>,
    /// Les pièces ajoutées depuis ce jour et jamais portées : trop récentes
    /// pour être « oubliées », elles ne sont pas dans `dormant`.
    pub recent_unworn_count: i64,
}

/// Un vêtement, avec ce qu'il faut pour l'afficher dans une liste.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GarmentStat {
    pub id: i64,
    pub name: String,
    /// Code de la catégorie, ex. « top ».
    pub category: String,
    pub color_name: String,
    pub color_hex: String,
    pub photo_path: Option<String>,
    /// Nombre de jours où le vêtement a été porté.
    pub wear_count: i64,
    /// Dernier jour porté (« AAAA-MM-JJ »), ou rien s'il n'a jamais été porté.
    pub last_worn_on: Option<String>,
    /// Le jour où il a été ajouté à la garde-robe.
    pub added_on: String,
}

/// Une catégorie et son nombre de pièces.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryShare {
    pub code: String,
    /// Le nom au pluriel, ex. « Hauts ».
    pub label: String,
    pub garment_count: i64,
    /// Le total des « porté » des pièces de cette catégorie.
    pub wear_count: i64,
}

/// Une couleur et son nombre de pièces.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorShare {
    pub name: String,
    pub hex: String,
    pub garment_count: i64,
}

/// Calcule les statistiques. `today` : la date du jour (« AAAA-MM-JJ ») ;
/// `months` : la durée de « pas portées depuis… » (1, 3, 6 ou 12 mois).
pub fn compute(
    connection: &Connection,
    photos_dir: &Path,
    today: &str,
    months: u32,
) -> Result<Stats, AppError> {
    if !DORMANT_MONTHS.contains(&months) {
        return Err(AppError::Invalid(format!("Durée refusée : {months} mois.")));
    }
    let garments = all_garments(connection, photos_dir)?;

    // Le jour limite et le début du mois, calculés par SQLite (qui sait
    // qu'on passe du 15 décembre au 15 septembre en reculant de 3 mois).
    // « floor » : un mois avant le 31 mars, c'est le 28 février (sans lui,
    // SQLite compterait un « 31 février », c'est-à-dire le 3 mars).
    let (dormant_since, month_start): (String, String) = connection.query_row(
        "SELECT date(?1, ?2, 'floor'), date(?1, 'start of month')",
        params![today, format!("-{months} months")],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let worn_this_month_count: i64 = connection.query_row(
        "SELECT COUNT(DISTINCT garment_id) FROM garment_wears
         WHERE worn_on >= ?1 AND worn_on <= ?2",
        params![month_start, today],
        |row| row.get(0),
    )?;

    let most_worn = most_worn(&garments);
    let least_worn = least_worn(&garments, &most_worn);
    let (dormant, recent_unworn_count) = dormant(&garments, &dormant_since);

    Ok(Stats {
        garment_count: garments.len() as i64,
        never_worn_count: garments.iter().filter(|g| g.wear_count == 0).count() as i64,
        worn_this_month_count,
        most_worn,
        least_worn,
        by_category: by_category(connection, &garments)?,
        by_color: by_color(&garments),
        dormant_months: months,
        dormant_since,
        dormant,
        recent_unworn_count,
    })
}

// ---------------------------------------------------------------------------
// Fonctions internes
// ---------------------------------------------------------------------------

/// Tous les vêtements avec leur nombre de jours portés et leur dernier jour porté.
fn all_garments(connection: &Connection, photos_dir: &Path) -> Result<Vec<GarmentStat>, AppError> {
    let mut statement = connection.prepare(
        "SELECT g.id, g.name, g.category, g.color_name, g.color_hex, g.photo_file,
                date(g.created_at) AS added_on,
                COUNT(w.id)        AS wear_count,
                MAX(w.worn_on)     AS last_worn_on
         FROM garments AS g
         LEFT JOIN garment_wears AS w ON w.garment_id = g.id
         GROUP BY g.id
         ORDER BY g.id",
    )?;
    let rows = statement.query_map([], |row| {
        let photo_file: Option<String> = row.get("photo_file")?;
        Ok(GarmentStat {
            id: row.get("id")?,
            name: row.get("name")?,
            category: row.get("category")?,
            color_name: row.get("color_name")?,
            color_hex: row.get("color_hex")?,
            photo_path: photo_file.map(|file| garments::photo_path(photos_dir, &file)),
            wear_count: row.get("wear_count")?,
            last_worn_on: row.get("last_worn_on")?,
            added_on: row.get("added_on")?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Les plus portées : seulement celles portées au moins une fois. À égalité,
/// la plus récemment portée passe devant.
fn most_worn(garments: &[GarmentStat]) -> Vec<GarmentStat> {
    let mut worn: Vec<&GarmentStat> = garments.iter().filter(|g| g.wear_count > 0).collect();
    worn.sort_by(|a, b| {
        b.wear_count
            .cmp(&a.wear_count)
            .then_with(|| b.last_worn_on.cmp(&a.last_worn_on))
            .then_with(|| a.name.cmp(&b.name))
    });
    worn.into_iter().take(PODIUM_SIZE).cloned().collect()
}

/// Les moins portées : le moins de jours portés d'abord (donc les jamais
/// portées en tête), sans celles déjà dans « les plus portées » (utile quand
/// la garde-robe est petite). À égalité : portée il y a le plus longtemps
/// d'abord, puis ajoutée il y a le plus longtemps.
fn least_worn(garments: &[GarmentStat], most_worn: &[GarmentStat]) -> Vec<GarmentStat> {
    let on_podium: HashSet<i64> = most_worn.iter().map(|g| g.id).collect();
    let mut rest: Vec<&GarmentStat> = garments
        .iter()
        .filter(|g| !on_podium.contains(&g.id))
        .collect();
    // `None` (jamais portée) se range avant n'importe quelle date.
    rest.sort_by(|a, b| {
        a.wear_count
            .cmp(&b.wear_count)
            .then_with(|| a.last_worn_on.cmp(&b.last_worn_on))
            .then_with(|| a.added_on.cmp(&b.added_on))
            .then_with(|| a.name.cmp(&b.name))
    });
    rest.into_iter().take(PODIUM_SIZE).cloned().collect()
}

/// Les pièces pas portées depuis `since` : portées pour la dernière fois
/// avant ce jour, ou jamais portées et ajoutées avant ce jour. Renvoie aussi
/// le nombre de pièces jamais portées mais ajoutées depuis (trop récentes).
fn dormant(garments: &[GarmentStat], since: &str) -> (Vec<GarmentStat>, i64) {
    let mut recent_unworn = 0;
    let mut dormant: Vec<&GarmentStat> = Vec::new();
    for garment in garments {
        // Les dates « AAAA-MM-JJ » se comparent comme des textes.
        match &garment.last_worn_on {
            Some(day) if day.as_str() < since => dormant.push(garment),
            Some(_) => {} // portée récemment
            None if garment.added_on.as_str() < since => dormant.push(garment),
            None => recent_unworn += 1,
        }
    }
    // La plus oubliée d'abord : celle dont la dernière « activité » (dernier
    // jour porté, ou jour d'ajout si jamais portée) est la plus ancienne.
    let last_activity = |garment: &GarmentStat| -> String {
        garment
            .last_worn_on
            .clone()
            .unwrap_or_else(|| garment.added_on.clone())
    };
    dormant.sort_by(|a, b| {
        last_activity(a)
            .cmp(&last_activity(b))
            .then_with(|| a.name.cmp(&b.name))
    });
    (dormant.into_iter().cloned().collect(), recent_unworn)
}

/// Le nombre de pièces (et de « porté ») de chaque catégorie, y compris les
/// catégories vides, dans l'ordre des filtres de la garde-robe.
fn by_category(
    connection: &Connection,
    garments: &[GarmentStat],
) -> Result<Vec<CategoryShare>, AppError> {
    let mut statement =
        connection.prepare("SELECT code, label_plural FROM categories ORDER BY sort_order")?;
    let categories = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    let mut shares = Vec::new();
    for category in categories {
        let (code, label): (String, String) = category?;
        let of_category = garments.iter().filter(|g| g.category == code);
        shares.push(CategoryShare {
            garment_count: of_category.clone().count() as i64,
            wear_count: of_category.map(|g| g.wear_count).sum(),
            code,
            label,
        });
    }
    Ok(shares)
}

/// Le nombre de pièces de chaque couleur. À égalité, les couleurs suivent
/// l'ordre de la palette (des claires aux foncées, puis les vives).
fn by_color(garments: &[GarmentStat]) -> Vec<ColorShare> {
    let mut shares: Vec<ColorShare> = Vec::new();
    for garment in garments {
        match shares
            .iter_mut()
            .find(|share| share.name == garment.color_name)
        {
            Some(share) => share.garment_count += 1,
            None => shares.push(ColorShare {
                name: garment.color_name.clone(),
                // Le code de la palette, s'il existe : le même pour tous les « Bleu jean ».
                hex: colors::find(&garment.color_name)
                    .map(|color| color.hex.to_string())
                    .unwrap_or_else(|| garment.color_hex.clone()),
                garment_count: 1,
            }),
        }
    }
    // Rang dans la palette (une couleur inconnue passe après les autres).
    let rank = |name: &str| {
        colors::PALETTE
            .iter()
            .position(|color| color.name == name)
            .unwrap_or(usize::MAX)
    };
    shares.sort_by(|a, b| {
        b.garment_count
            .cmp(&a.garment_count)
            .then_with(|| rank(&a.name).cmp(&rank(&b.name)))
            .then_with(|| a.name.cmp(&b.name))
    });
    shares
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::garments::GarmentInput;

    /// Une date fixe : les tests donnent le même résultat quel que soit le jour.
    const TODAY: &str = "2026-12-15";

    fn photos() -> &'static Path {
        Path::new("photos")
    }

    /// Ajoute un vêtement, avec sa date d'ajout et les jours où il a été porté.
    fn add(
        connection: &Connection,
        name: &str,
        category: &str,
        color: &str,
        added_on: &str,
        worn: &[&str],
    ) -> i64 {
        let input = GarmentInput {
            name: name.into(),
            category: category.into(),
            brand: None,
            color_name: color.into(),
            color_hex: colors::find(color).unwrap().hex.into(),
            seasons: vec![],
            tags: vec![],
        };
        let id = garments::create(connection, &input, None).unwrap();
        connection
            .execute(
                "UPDATE garments SET created_at = ?1 || ' 10:00:00' WHERE id = ?2",
                params![added_on, id],
            )
            .unwrap();
        for day in worn {
            connection
                .execute(
                    "INSERT INTO garment_wears (garment_id, worn_on) VALUES (?1, ?2)",
                    params![id, day],
                )
                .unwrap();
        }
        id
    }

    fn names(list: &[GarmentStat]) -> Vec<&str> {
        list.iter().map(|g| g.name.as_str()).collect()
    }

    #[test]
    fn les_plus_et_les_moins_portees() {
        let connection = db::open_in_memory().unwrap();
        add(
            &connection,
            "Jean",
            "bottom",
            "Bleu jean",
            "2026-01-10",
            &["2026-12-01", "2026-12-08", "2026-12-14"],
        );
        add(
            &connection,
            "Pull",
            "top",
            "Vert sapin",
            "2026-01-10",
            &["2026-11-02"],
        );
        add(
            &connection,
            "Chemise",
            "top",
            "Blanc",
            "2026-01-10",
            &["2026-12-10"],
        );
        add(
            &connection,
            "Baskets",
            "shoes",
            "Blanc",
            "2026-01-10",
            &["2026-12-01", "2026-12-14"],
        );
        add(
            &connection,
            "Écharpe",
            "accessory",
            "Rouge",
            "2026-12-01",
            &[],
        );
        add(
            &connection,
            "Manteau",
            "outerwear",
            "Camel",
            "2026-02-01",
            &[],
        );

        let stats = compute(&connection, photos(), TODAY, 3).unwrap();
        assert_eq!(stats.garment_count, 6);
        assert_eq!(stats.never_worn_count, 2);
        // Portées depuis le 1er décembre : Jean, Chemise, Baskets.
        assert_eq!(stats.worn_this_month_count, 3);

        // 3 fois, 2 fois, puis deux pièces portées 1 fois : la plus récente d'abord.
        assert_eq!(
            names(&stats.most_worn),
            ["Jean", "Baskets", "Chemise", "Pull"]
        );
        // Les moins portées ne reprennent pas celles du podium. Jamais portée :
        // la plus anciennement ajoutée d'abord.
        assert_eq!(names(&stats.least_worn), ["Manteau", "Écharpe"]);
    }

    #[test]
    fn repartition_par_categorie_et_par_couleur() {
        let connection = db::open_in_memory().unwrap();
        add(
            &connection,
            "T-shirt",
            "top",
            "Blanc",
            "2026-01-10",
            &["2026-12-01"],
        );
        add(
            &connection,
            "Chemise",
            "top",
            "Bleu ciel",
            "2026-01-10",
            &["2026-12-02", "2026-12-03"],
        );
        add(&connection, "Baskets", "shoes", "Blanc", "2026-01-10", &[]);
        add(&connection, "Chino", "bottom", "Kaki", "2026-01-10", &[]);

        let stats = compute(&connection, photos(), TODAY, 3).unwrap();
        let categories: Vec<(&str, i64, i64)> = stats
            .by_category
            .iter()
            .map(|c| (c.label.as_str(), c.garment_count, c.wear_count))
            .collect();
        // Toutes les catégories, même vides, dans l'ordre des filtres.
        assert_eq!(
            categories,
            [
                ("Hauts", 2, 3),
                ("Bas", 1, 0),
                ("Vestes", 0, 0),
                ("Chaussures", 1, 0),
                ("Accessoires", 0, 0)
            ]
        );

        let colors: Vec<(&str, i64)> = stats
            .by_color
            .iter()
            .map(|c| (c.name.as_str(), c.garment_count))
            .collect();
        // Blanc (2) d'abord ; à égalité, l'ordre de la palette (Bleu ciel avant Kaki).
        assert_eq!(colors, [("Blanc", 2), ("Bleu ciel", 1), ("Kaki", 1)]);
        assert_eq!(stats.by_color[0].hex, "#F5F5F0");
    }

    #[test]
    fn pas_portees_depuis_x_mois() {
        let connection = db::open_in_memory().unwrap();
        add(
            &connection,
            "Portée hier",
            "top",
            "Blanc",
            "2026-01-10",
            &["2026-12-14"],
        );
        add(
            &connection,
            "Portée en août",
            "top",
            "Blanc",
            "2026-01-10",
            &["2026-08-20"],
        );
        add(
            &connection,
            "Portée en mai",
            "bottom",
            "Kaki",
            "2026-01-10",
            &["2026-05-02"],
        );
        add(
            &connection,
            "Jamais, ajoutée en mars",
            "shoes",
            "Noir",
            "2026-03-01",
            &[],
        );
        add(
            &connection,
            "Jamais, toute neuve",
            "accessory",
            "Rouge",
            "2026-12-10",
            &[],
        );

        let stats = compute(&connection, photos(), TODAY, 3).unwrap();
        assert_eq!(stats.dormant_since, "2026-09-15");
        // La plus oubliée d'abord (dernière activité la plus ancienne).
        assert_eq!(
            names(&stats.dormant),
            ["Jamais, ajoutée en mars", "Portée en mai", "Portée en août"]
        );
        // La pièce toute neuve n'est pas « oubliée » : elle est juste comptée.
        assert_eq!(stats.recent_unworn_count, 1);

        let stats = compute(&connection, photos(), TODAY, 6).unwrap();
        assert_eq!(stats.dormant_since, "2026-06-15");
        // Un mois avant le 31 mars : le 28 février (pas le « 31 février »).
        let stats = compute(&connection, photos(), "2026-03-31", 1).unwrap();
        assert_eq!(stats.dormant_since, "2026-02-28");
        let stats = compute(&connection, photos(), TODAY, 6).unwrap();
        assert_eq!(
            names(&stats.dormant),
            ["Jamais, ajoutée en mars", "Portée en mai"]
        );

        // Seules les durées proposées sont acceptées.
        assert!(compute(&connection, photos(), TODAY, 2).is_err());
    }
}
