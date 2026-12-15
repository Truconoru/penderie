//! Les tenues et le planning : prévoir une tenue pour un jour, la noter
//! comme portée (ce qui met à jour les compteurs de ses pièces), annuler,
//! retirer du planning.
//!
//! Vocabulaire :
//! - une **tenue** (table `outfits`) est un ensemble de vêtements, chacun à son
//!   emplacement : Veste, Haut, Bas, Chaussures, et des accessoires ;
//! - une **entrée du planning** (table `outfit_days`) place une tenue sur un
//!   jour, « prévue » ou « portée » ;
//! - un **look** (table `looks`, voir looks.rs) est une tenue enregistrée dans
//!   la galerie, avec un nom.
//!
//! Les compteurs « porté » des vêtements restent calculés à partir de la table
//! `garment_wears` (voir garments.rs) : noter une tenue comme portée y ajoute
//! le jour pour chacune de ses pièces, marqué `from_outfit = 1` ; annuler ne
//! retire que les jours marqués ainsi.

use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::dates;
use crate::error::AppError;
use crate::garments;
use crate::looks;

/// Les emplacements principaux, dans l'ordre d'affichage.
/// Ce sont aussi les codes des catégories (table `categories`).
pub const MAIN_SLOTS: [&str; 4] = ["outerwear", "top", "bottom", "shoes"];
/// L'emplacement des accessoires, les seuls à pouvoir être plusieurs.
pub const ACCESSORY_SLOT: &str = "accessory";
/// Nombre maximal d'accessoires dans une tenue.
pub const ACCESSORIES_MAX: usize = 4;

/// Un vêtement d'une tenue, avec ce qu'il faut pour l'afficher.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutfitPiece {
    pub garment_id: i64,
    /// L'emplacement dans la tenue (« top », « accessory »…).
    pub slot: String,
    pub name: String,
    pub color_hex: String,
    pub photo_path: Option<String>,
}

/// Une entrée du planning : une tenue placée sur un jour.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEntry {
    pub id: i64,
    /// Le jour, au format « AAAA-MM-JJ ».
    pub day: String,
    pub outfit_id: i64,
    /// Vrai si la tenue a été portée, faux si elle est seulement prévue.
    pub worn: bool,
    pub pieces: Vec<OutfitPiece>,
}

/// Le planning d'une période, avec la date du jour (celle de l'ordinateur).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Calendar {
    pub today: String,
    pub entries: Vec<CalendarEntry>,
}

/// Le résultat d'une modification du planning, pour le message affiché.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarChange {
    pub entry: CalendarEntry,
    /// Nombre de vêtements dont le compteur « porté » a changé.
    pub counters_changed: usize,
    /// Vrai si rien n'a changé (la tenue était déjà dans cet état ce jour-là).
    pub unchanged: bool,
}

/// Les entrées du planning entre deux jours (inclus), dans l'ordre des jours.
pub fn calendar(
    connection: &Connection,
    photos_dir: &Path,
    from: &str,
    to: &str,
) -> Result<Vec<CalendarEntry>, AppError> {
    dates::check_day(from)?;
    dates::check_day(to)?;
    let mut statement = connection.prepare(
        "SELECT id, day, outfit_id, worn FROM outfit_days
         WHERE day BETWEEN ?1 AND ?2
         ORDER BY day, worn DESC, id",
    )?;
    let rows = statement.query_map(params![from, to], read_entry)?;
    let mut entries: Vec<CalendarEntry> = rows.collect::<Result<_, _>>()?;

    // Les pièces de chaque tenue, lues une seule fois même si elle revient souvent.
    let mut pieces_by_outfit: HashMap<i64, Vec<OutfitPiece>> = HashMap::new();
    for entry in &mut entries {
        entry.pieces = match pieces_by_outfit.entry(entry.outfit_id) {
            Entry::Occupied(known) => known.get().clone(),
            Entry::Vacant(slot) => slot
                .insert(pieces_of(connection, photos_dir, entry.outfit_id)?)
                .clone(),
        };
    }
    Ok(entries)
}

/// Ajoute une tenue au planning d'un jour.
///
/// - `garment_ids` : les vêtements de la tenue ;
/// - `worn` : vrai pour la noter comme portée (le jour ne doit pas être dans
///   le futur), faux pour la prévoir (le jour ne doit pas être passé) ;
/// - `today` : la date du jour, passée en paramètre pour que les tests
///   puissent choisir la leur.
///
/// Si la même tenue est déjà prévue ce jour-là, elle passe à « portée » :
/// on ne crée jamais deux fois la même entrée.
pub fn add_to_calendar(
    connection: &Connection,
    photos_dir: &Path,
    garment_ids: &[i64],
    day: &str,
    worn: bool,
    today: &str,
) -> Result<CalendarChange, AppError> {
    dates::check_day(day)?;
    if worn && day > today {
        return Err(not_yet(day));
    }
    if !worn && day < today {
        return Err(AppError::Invalid(
            "Ce jour est passé : on ne peut plus y prévoir de tenue.".into(),
        ));
    }

    // Une transaction : si une étape échoue, rien n'est enregistré à moitié.
    let transaction = connection.unchecked_transaction()?;
    let pieces = check_pieces(&transaction, garment_ids)?;
    let outfit_id = find_or_create(&transaction, &pieces)?;
    let existing: Option<(i64, bool)> = transaction
        .query_row(
            "SELECT id, worn FROM outfit_days WHERE day = ?1 AND outfit_id = ?2",
            params![day, outfit_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let (entry_id, unchanged) = match existing {
        None => {
            transaction.execute(
                "INSERT INTO outfit_days (day, outfit_id, worn) VALUES (?1, ?2, ?3)",
                params![day, outfit_id, worn],
            )?;
            (transaction.last_insert_rowid(), false)
        }
        // Déjà prévue ce jour-là, et on la note maintenant comme portée.
        Some((id, false)) if worn => {
            transaction.execute("UPDATE outfit_days SET worn = 1 WHERE id = ?1", [id])?;
            (id, false)
        }
        // Déjà là, dans l'état demandé (ou déjà portée) : rien à faire.
        Some((id, _)) => (id, true),
    };
    let counters_changed = if worn && !unchanged {
        record_wears(&transaction, outfit_id, day)?
    } else {
        0
    };
    transaction.commit()?;

    Ok(CalendarChange {
        entry: entry(connection, photos_dir, entry_id)?,
        counters_changed,
        unchanged,
    })
}

/// Note une entrée du planning comme portée (`worn` vrai), ou annule (`worn` faux).
pub fn set_worn(
    connection: &Connection,
    photos_dir: &Path,
    entry_id: i64,
    worn: bool,
    today: &str,
) -> Result<CalendarChange, AppError> {
    let current = entry(connection, photos_dir, entry_id)?;
    if current.worn == worn {
        return Ok(CalendarChange {
            entry: current,
            counters_changed: 0,
            unchanged: true,
        });
    }
    if worn && current.day.as_str() > today {
        return Err(not_yet(&current.day));
    }

    let transaction = connection.unchecked_transaction()?;
    transaction.execute(
        "UPDATE outfit_days SET worn = ?1 WHERE id = ?2",
        params![worn, entry_id],
    )?;
    let counters_changed = if worn {
        record_wears(&transaction, current.outfit_id, &current.day)?
    } else {
        forget_wears(&transaction, current.outfit_id, &current.day)?
    };
    transaction.commit()?;

    Ok(CalendarChange {
        entry: entry(connection, photos_dir, entry_id)?,
        counters_changed,
        unchanged: false,
    })
}

/// Retire une entrée du planning. Si la tenue avait été portée ce jour-là,
/// les compteurs de ses pièces sont corrigés. Renvoie le nombre de compteurs corrigés.
pub fn remove_from_calendar(connection: &Connection, entry_id: i64) -> Result<usize, AppError> {
    let (day, outfit_id, worn): (String, i64, bool) = connection
        .query_row(
            "SELECT day, outfit_id, worn FROM outfit_days WHERE id = ?1",
            [entry_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?
        .ok_or(AppError::NotFound)?;

    let transaction = connection.unchecked_transaction()?;
    let counters_changed = if worn {
        forget_wears(&transaction, outfit_id, &day)?
    } else {
        0
    };
    transaction.execute("DELETE FROM outfit_days WHERE id = ?1", [entry_id])?;
    tidy(&transaction)?;
    transaction.commit()?;
    Ok(counters_changed)
}

/// Range les tenues après une suppression (d'un vêtement, d'une entrée du
/// planning ou d'un look) :
/// 1. une tenue qui a perdu toutes ses pièces est supprimée (son look aussi) ;
/// 2. deux tenues devenues identiques (un vêtement supprimé faisait la seule
///    différence) sont fusionnées : leurs jours, et leurs looks, sont
///    regroupés sur la plus ancienne ;
/// 3. une tenue qui n'est ni dans le planning ni dans la galerie est supprimée.
///
/// N'ouvre pas de transaction : l'appelant le fait (voir garments::delete).
pub(crate) fn tidy(connection: &Connection) -> Result<(), AppError> {
    connection.execute(
        "DELETE FROM outfits WHERE id NOT IN (SELECT outfit_id FROM outfit_items)",
        [],
    )?;

    // Pour chaque composition, la première tenue rencontrée (la plus ancienne) est gardée.
    let mut kept_for: HashMap<Vec<i64>, i64> = HashMap::new();
    for (outfit_id, garment_ids) in compositions(connection)? {
        match kept_for.entry(garment_ids) {
            Entry::Vacant(slot) => {
                slot.insert(outfit_id);
            }
            Entry::Occupied(kept) => merge(connection, *kept.get(), outfit_id)?,
        }
    }

    connection.execute(
        "DELETE FROM outfits
         WHERE id NOT IN (SELECT outfit_id FROM outfit_days)
           AND id NOT IN (SELECT outfit_id FROM looks)",
        [],
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Fonctions internes
// ---------------------------------------------------------------------------

/// Le message d'erreur pour une tenue « portée » dans le futur.
fn not_yet(day: &str) -> AppError {
    AppError::Invalid(format!(
        "Le {day} n'est pas encore arrivé : la tenue ne peut pas déjà avoir été portée."
    ))
}

/// Vérifie les vêtements d'une tenue et renvoie, pour chacun, son emplacement
/// (sa catégorie actuelle). Les doublons sont ignorés.
pub(crate) fn check_pieces(
    connection: &Connection,
    garment_ids: &[i64],
) -> Result<Vec<(i64, String)>, AppError> {
    let mut pieces: Vec<(i64, String)> = Vec::new();
    for &garment_id in garment_ids {
        if pieces.iter().any(|(id, _)| *id == garment_id) {
            continue;
        }
        let category: String = connection
            .query_row(
                "SELECT category FROM garments WHERE id = ?1",
                [garment_id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| {
                AppError::Invalid(
                    "Un vêtement de la tenue n'existe plus (il a peut-être été supprimé).".into(),
                )
            })?;
        pieces.push((garment_id, category));
    }

    let count = |slot: &str| {
        pieces
            .iter()
            .filter(|(_, piece_slot)| piece_slot == slot)
            .count()
    };
    if pieces.is_empty() {
        return Err(AppError::Invalid(
            "La tenue est vide : choisis au moins un vêtement.".into(),
        ));
    }
    if MAIN_SLOTS.iter().any(|slot| count(slot) > 1) {
        return Err(AppError::Invalid(
            "Une tenue compte un seul vêtement par emplacement \
             (une veste, un haut, un bas, une paire de chaussures)."
                .into(),
        ));
    }
    if count(ACCESSORY_SLOT) > ACCESSORIES_MAX {
        return Err(AppError::Invalid(format!(
            "{ACCESSORIES_MAX} accessoires au maximum par tenue."
        )));
    }
    Ok(pieces)
}

/// Le numéro de la tenue formée exactement de ces pièces ; elle est créée si
/// elle n'existe pas encore. Ainsi, une combinaison n'est jamais enregistrée deux fois.
pub(crate) fn find_or_create(
    connection: &Connection,
    pieces: &[(i64, String)],
) -> Result<i64, AppError> {
    let mut wanted: Vec<i64> = pieces.iter().map(|(id, _)| *id).collect();
    wanted.sort_unstable();
    if let Some((outfit_id, _)) = compositions(connection)?
        .into_iter()
        .find(|(_, garment_ids)| *garment_ids == wanted)
    {
        return Ok(outfit_id);
    }

    connection.execute("INSERT INTO outfits DEFAULT VALUES", [])?;
    let outfit_id = connection.last_insert_rowid();
    for (garment_id, slot) in pieces {
        connection.execute(
            "INSERT INTO outfit_items (outfit_id, garment_id, slot) VALUES (?1, ?2, ?3)",
            params![outfit_id, garment_id, slot],
        )?;
    }
    Ok(outfit_id)
}

/// Toutes les tenues, de la plus ancienne à la plus récente, chacune avec la
/// liste triée des numéros de ses vêtements (sa « composition »).
fn compositions(connection: &Connection) -> Result<Vec<(i64, Vec<i64>)>, AppError> {
    let mut statement = connection
        .prepare("SELECT outfit_id, garment_id FROM outfit_items ORDER BY outfit_id, garment_id")?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;
    let mut result: Vec<(i64, Vec<i64>)> = Vec::new();
    for row in rows {
        let (outfit_id, garment_id) = row?;
        match result.last_mut() {
            Some((id, garment_ids)) if *id == outfit_id => garment_ids.push(garment_id),
            _ => result.push((outfit_id, vec![garment_id])),
        }
    }
    Ok(result)
}

/// Fusionne la tenue `duplicate` dans la tenue `kept` (elles ont les mêmes vêtements).
fn merge(connection: &Connection, kept: i64, duplicate: i64) -> Result<(), AppError> {
    // Un jour où les deux figurent : « portée » l'emporte sur « prévue ».
    connection.execute(
        "UPDATE outfit_days SET worn = 1
         WHERE outfit_id = ?1 AND worn = 0
           AND day IN (SELECT day FROM outfit_days WHERE outfit_id = ?2 AND worn = 1)",
        params![kept, duplicate],
    )?;
    // Les autres jours passent à la tenue gardée. « OR IGNORE » saute les jours
    // où elle figure déjà ; ceux-là disparaissent avec la tenue en double.
    connection.execute(
        "UPDATE OR IGNORE outfit_days SET outfit_id = ?1 WHERE outfit_id = ?2",
        params![kept, duplicate],
    )?;
    // Si la tenue en double était un look de la galerie, il rejoint la tenue gardée.
    looks::merge(connection, kept, duplicate)?;
    connection.execute("DELETE FROM outfits WHERE id = ?1", [duplicate])?;
    Ok(())
}

/// Ajoute le jour à l'historique de chaque pièce de la tenue, marqué « noté
/// par une tenue » (`from_outfit = 1`).
/// Renvoie le nombre de pièces dont le compteur a augmenté : une pièce déjà
/// notée portée ce jour-là (dans une autre tenue, ou dans l'historique des
/// exemples) n'est pas comptée deux fois.
pub(crate) fn record_wears(
    connection: &Connection,
    outfit_id: i64,
    day: &str,
) -> Result<usize, AppError> {
    // Une seule requête pour toutes les pièces. « OR IGNORE » saute celles qui
    // ont déjà ce jour (règle UNIQUE de la table) : `execute` renvoie le nombre
    // de lignes vraiment ajoutées.
    Ok(connection.execute(
        "INSERT OR IGNORE INTO garment_wears (garment_id, worn_on, from_outfit)
         SELECT garment_id, ?2, 1 FROM outfit_items WHERE outfit_id = ?1",
        params![outfit_id, day],
    )?)
}

/// Retire le jour de l'historique des pièces de la tenue, SAUF :
/// - pour les pièces qui font aussi partie d'une autre tenue portée ce jour-là ;
/// - pour un jour qui n'a pas été noté par une tenue (`from_outfit = 0`).
///
/// Renvoie le nombre de pièces dont le compteur a diminué.
fn forget_wears(connection: &Connection, outfit_id: i64, day: &str) -> Result<usize, AppError> {
    Ok(connection.execute(
        "DELETE FROM garment_wears
         WHERE worn_on = ?2
           AND from_outfit = 1
           AND garment_id IN (SELECT garment_id FROM outfit_items WHERE outfit_id = ?1)
           AND garment_id NOT IN (
               SELECT items.garment_id
               FROM outfit_days AS days
               JOIN outfit_items AS items ON items.outfit_id = days.outfit_id
               WHERE days.day = ?2 AND days.worn = 1 AND days.outfit_id <> ?1)",
        params![outfit_id, day],
    )?)
}

/// Lit une entrée du planning (avec ses pièces).
fn entry(
    connection: &Connection,
    photos_dir: &Path,
    entry_id: i64,
) -> Result<CalendarEntry, AppError> {
    let mut entry = connection
        .query_row(
            "SELECT id, day, outfit_id, worn FROM outfit_days WHERE id = ?1",
            [entry_id],
            read_entry,
        )
        .optional()?
        .ok_or(AppError::NotFound)?;
    entry.pieces = pieces_of(connection, photos_dir, entry.outfit_id)?;
    Ok(entry)
}

/// Transforme une ligne de `outfit_days` en entrée (sans les pièces).
fn read_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<CalendarEntry> {
    Ok(CalendarEntry {
        id: row.get(0)?,
        day: row.get(1)?,
        outfit_id: row.get(2)?,
        worn: row.get(3)?,
        pieces: Vec::new(),
    })
}

/// Les pièces d'une tenue, dans l'ordre : Veste, Haut, Bas, Chaussures, Accessoires.
pub(crate) fn pieces_of(
    connection: &Connection,
    photos_dir: &Path,
    outfit_id: i64,
) -> Result<Vec<OutfitPiece>, AppError> {
    let mut statement = connection.prepare(
        "SELECT items.garment_id, items.slot, g.name, g.color_hex, g.photo_file
         FROM outfit_items AS items
         JOIN garments AS g ON g.id = items.garment_id
         WHERE items.outfit_id = ?1
         ORDER BY CASE items.slot
                    WHEN 'outerwear' THEN 1 WHEN 'top' THEN 2
                    WHEN 'bottom' THEN 3 WHEN 'shoes' THEN 4 ELSE 5
                  END, g.name",
    )?;
    let rows = statement.query_map([outfit_id], |row| {
        let photo_file: Option<String> = row.get(4)?;
        Ok(OutfitPiece {
            garment_id: row.get(0)?,
            slot: row.get(1)?,
            name: row.get(2)?,
            color_hex: row.get(3)?,
            photo_path: photo_file.map(|file| garments::photo_path(photos_dir, &file)),
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::garments::GarmentInput;

    /// Une date fixe pour « aujourd'hui » : les tests ne dépendent pas du calendrier.
    const TODAY: &str = "2026-12-14";
    const TOMORROW: &str = "2026-12-15";
    const YESTERDAY: &str = "2026-12-13";

    fn photos() -> &'static Path {
        Path::new("photos-de-test")
    }

    fn garment(connection: &Connection, name: &str, category: &str) -> i64 {
        let input = GarmentInput {
            name: name.into(),
            category: category.into(),
            brand: None,
            color_name: "Noir".into(),
            color_hex: "#1E1E1E".into(),
            seasons: vec![],
            tags: vec![],
        };
        garments::create(connection, &input, Some(&format!("{name}.png"))).unwrap()
    }

    /// Le nombre de fois où un vêtement a été porté, et la dernière fois.
    fn worn(connection: &Connection, id: i64) -> (i64, Option<String>) {
        let garment = garments::get(connection, photos(), id).unwrap();
        (garment.wear_count, garment.last_worn_on)
    }

    fn count(connection: &Connection, table: &str) -> i64 {
        connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    #[test]
    fn porter_une_tenue_met_a_jour_les_compteurs() {
        let connection = db::open_in_memory().unwrap();
        let ids = [
            garment(&connection, "Blazer", "outerwear"),
            garment(&connection, "Pull", "top"),
            garment(&connection, "Jean", "bottom"),
            garment(&connection, "Bottines", "shoes"),
        ];
        let change = add_to_calendar(&connection, photos(), &ids, TODAY, true, TODAY).unwrap();
        assert_eq!(change.counters_changed, 4);
        assert!(!change.unchanged);
        assert!(change.entry.worn);
        for id in ids {
            assert_eq!(worn(&connection, id), (1, Some(TODAY.to_string())));
        }

        // Deuxième clic le même jour : rien ne change, rien n'est compté deux fois.
        let again = add_to_calendar(&connection, photos(), &ids, TODAY, true, TODAY).unwrap();
        assert!(again.unchanged);
        assert_eq!(again.counters_changed, 0);
        assert_eq!(worn(&connection, ids[0]).0, 1);
    }

    #[test]
    fn une_combinaison_n_est_enregistree_qu_une_fois() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Chemise", "top");
        let bottom = garment(&connection, "Chino", "bottom");
        let monday = add_to_calendar(
            &connection,
            photos(),
            &[top, bottom],
            TOMORROW,
            false,
            TODAY,
        )
        .unwrap();
        // Même tenue, pièces dans l'autre ordre, un autre jour : même tenue.
        let tuesday = add_to_calendar(
            &connection,
            photos(),
            &[bottom, top],
            "2026-12-16",
            false,
            TODAY,
        )
        .unwrap();
        assert_eq!(monday.entry.outfit_id, tuesday.entry.outfit_id);
        assert_eq!(count(&connection, "outfits"), 1);
        assert_eq!(count(&connection, "outfit_days"), 2);
        // Prévoir n'est pas porter : les compteurs ne bougent pas.
        assert_eq!(worn(&connection, top), (0, None));
    }

    #[test]
    fn prevue_puis_portee_reutilise_la_meme_entree() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "T-shirt", "top");
        let bottom = garment(&connection, "Jean", "bottom");
        let planned =
            add_to_calendar(&connection, photos(), &[top, bottom], TODAY, false, TODAY).unwrap();
        assert!(!planned.entry.worn);

        let worn_today =
            add_to_calendar(&connection, photos(), &[top, bottom], TODAY, true, TODAY).unwrap();
        assert_eq!(worn_today.entry.id, planned.entry.id);
        assert!(worn_today.entry.worn);
        assert_eq!(worn_today.counters_changed, 2);
        assert_eq!(count(&connection, "outfit_days"), 1);
    }

    #[test]
    fn marquer_puis_annuler_portee() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let bottom = garment(&connection, "Jean", "bottom");
        let planned =
            add_to_calendar(&connection, photos(), &[top, bottom], TODAY, false, TODAY).unwrap();

        let marked = set_worn(&connection, photos(), planned.entry.id, true, TODAY).unwrap();
        assert!(marked.entry.worn);
        assert_eq!(marked.counters_changed, 2);
        assert_eq!(worn(&connection, top), (1, Some(TODAY.to_string())));

        let cancelled = set_worn(&connection, photos(), planned.entry.id, false, TODAY).unwrap();
        assert!(!cancelled.entry.worn);
        assert_eq!(cancelled.counters_changed, 2);
        assert_eq!(worn(&connection, top), (0, None));
        assert_eq!(worn(&connection, bottom), (0, None));

        // Une tenue prévue demain ne peut pas déjà être « portée ».
        let tomorrow = add_to_calendar(
            &connection,
            photos(),
            &[top, bottom],
            TOMORROW,
            false,
            TODAY,
        )
        .unwrap();
        assert!(matches!(
            set_worn(&connection, photos(), tomorrow.entry.id, true, TODAY),
            Err(AppError::Invalid(_))
        ));
    }

    #[test]
    fn annuler_garde_les_pieces_d_une_autre_tenue_du_jour() {
        let connection = db::open_in_memory().unwrap();
        let shirt = garment(&connection, "Chemise", "top");
        let sweat = garment(&connection, "Sweat", "top");
        let jeans = garment(&connection, "Jean", "bottom");
        // Le même jour : une tenue pour le travail, une autre pour le sport.
        let work =
            add_to_calendar(&connection, photos(), &[shirt, jeans], TODAY, true, TODAY).unwrap();
        let sport =
            add_to_calendar(&connection, photos(), &[sweat, jeans], TODAY, true, TODAY).unwrap();
        assert_eq!(sport.counters_changed, 1); // le jean était déjà compté pour ce jour
        assert_eq!(worn(&connection, jeans).0, 1);

        // On annule la tenue de travail : la chemise perd ce jour, pas le jean.
        set_worn(&connection, photos(), work.entry.id, false, TODAY).unwrap();
        assert_eq!(worn(&connection, shirt).0, 0);
        assert_eq!(worn(&connection, jeans).0, 1);

        // On retire la tenue de sport du planning : le jean perd ce jour aussi.
        assert_eq!(
            remove_from_calendar(&connection, sport.entry.id).unwrap(),
            2
        );
        assert_eq!(worn(&connection, jeans).0, 0);
        assert_eq!(worn(&connection, sweat).0, 0);
    }

    #[test]
    fn annuler_garde_un_jour_note_sans_tenue() {
        let connection = db::open_in_memory().unwrap();
        let sneakers = garment(&connection, "Baskets", "shoes");
        let jeans = garment(&connection, "Jean", "bottom");
        // Les baskets ont déjà ce jour dans leur historique, noté sans tenue
        // (comme l'historique des vêtements d'exemple).
        connection
            .execute(
                "INSERT INTO garment_wears (garment_id, worn_on) VALUES (?1, ?2)",
                params![sneakers, TODAY],
            )
            .unwrap();

        let outfit = [sneakers, jeans];
        let marked = add_to_calendar(&connection, photos(), &outfit, TODAY, true, TODAY).unwrap();
        assert_eq!(marked.counters_changed, 1); // seul le jean gagne un « porté »

        // Annuler « portée » : le jean perd ce jour, les baskets le gardent.
        let cancelled = set_worn(&connection, photos(), marked.entry.id, false, TODAY).unwrap();
        assert_eq!(cancelled.counters_changed, 1);
        assert_eq!(worn(&connection, sneakers), (1, Some(TODAY.to_string())));
        assert_eq!(worn(&connection, jeans), (0, None));

        // Même chose en retirant la tenue du planning.
        set_worn(&connection, photos(), marked.entry.id, true, TODAY).unwrap();
        assert_eq!(
            remove_from_calendar(&connection, marked.entry.id).unwrap(),
            1
        );
        assert_eq!(worn(&connection, sneakers), (1, Some(TODAY.to_string())));
        assert_eq!(worn(&connection, jeans), (0, None));
    }

    #[test]
    fn refuse_les_tenues_et_les_dates_impossibles() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let other_top = garment(&connection, "Chemise", "top");
        let accessories: Vec<i64> = (1..=5)
            .map(|n| garment(&connection, &format!("Bracelet {n}"), "accessory"))
            .collect();
        let refused = |ids: &[i64], day: &str, worn: bool| {
            matches!(
                add_to_calendar(&connection, photos(), ids, day, worn, TODAY),
                Err(AppError::Invalid(_))
            )
        };

        assert!(refused(&[], TODAY, true)); // tenue vide
        assert!(refused(&[top, other_top], TODAY, true)); // deux hauts
        assert!(refused(&accessories, TODAY, true)); // 5 accessoires
        assert!(refused(&[top, 999], TODAY, true)); // vêtement inconnu
        assert!(refused(&[top], "2026-02-30", false)); // date qui n'existe pas
        assert!(refused(&[top], TOMORROW, true)); // portée dans le futur
        assert!(refused(&[top], YESTERDAY, false)); // prévue dans le passé

        // 4 accessoires, c'est permis ; et noter une tenue portée hier aussi.
        assert!(!refused(&accessories[..4], YESTERDAY, true));
        assert_eq!(count(&connection, "outfits"), 1);
    }

    #[test]
    fn le_planning_d_une_periode() {
        let connection = db::open_in_memory().unwrap();
        let shoes = garment(&connection, "Baskets", "shoes");
        let scarf = garment(&connection, "Écharpe", "accessory");
        let top = garment(&connection, "Pull", "top");
        let jacket = garment(&connection, "Manteau", "outerwear");
        add_to_calendar(
            &connection,
            photos(),
            &[shoes, scarf, top, jacket],
            YESTERDAY,
            true,
            TODAY,
        )
        .unwrap();
        add_to_calendar(&connection, photos(), &[top], TOMORROW, false, TODAY).unwrap();
        add_to_calendar(
            &connection,
            photos(),
            &[top, shoes],
            "2026-12-31",
            false,
            TODAY,
        )
        .unwrap();

        let entries = calendar(&connection, photos(), YESTERDAY, TOMORROW).unwrap();
        let days: Vec<&str> = entries.iter().map(|entry| entry.day.as_str()).collect();
        assert_eq!(days, vec![YESTERDAY, TOMORROW]); // le 31 est hors de la période

        // Les pièces sont rangées par emplacement : veste, haut, (bas), chaussures, accessoires.
        let names: Vec<&str> = entries[0]
            .pieces
            .iter()
            .map(|piece| piece.name.as_str())
            .collect();
        assert_eq!(names, vec!["Manteau", "Pull", "Baskets", "Écharpe"]);
        assert_eq!(entries[0].pieces[3].slot, "accessory");
        assert!(entries[0].pieces[0]
            .photo_path
            .as_deref()
            .unwrap()
            .ends_with("Manteau.png"));
        assert!(calendar(&connection, photos(), "hier", TODAY).is_err());
    }

    #[test]
    fn retirer_du_planning_oublie_la_tenue() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let planned =
            add_to_calendar(&connection, photos(), &[top], TOMORROW, false, TODAY).unwrap();
        assert_eq!(
            remove_from_calendar(&connection, planned.entry.id).unwrap(),
            0
        );
        assert_eq!(count(&connection, "outfit_days"), 0);
        assert_eq!(count(&connection, "outfits"), 0);
        assert!(matches!(
            remove_from_calendar(&connection, planned.entry.id),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn supprimer_un_vetement_range_les_tenues() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let bottom = garment(&connection, "Jean", "bottom");
        let scarf = garment(&connection, "Écharpe", "accessory");
        // Deux tenues qui ne diffèrent que par l'écharpe, sur deux jours…
        let with_scarf = add_to_calendar(
            &connection,
            photos(),
            &[top, bottom, scarf],
            YESTERDAY,
            true,
            TODAY,
        )
        .unwrap();
        let without = add_to_calendar(
            &connection,
            photos(),
            &[top, bottom],
            TOMORROW,
            false,
            TODAY,
        )
        .unwrap();
        // …et toutes les deux aujourd'hui : prévue avec, portée sans.
        add_to_calendar(
            &connection,
            photos(),
            &[top, bottom, scarf],
            TODAY,
            false,
            TODAY,
        )
        .unwrap();
        add_to_calendar(&connection, photos(), &[top, bottom], TODAY, true, TODAY).unwrap();
        assert_eq!(count(&connection, "outfits"), 2);

        // On supprime l'écharpe : les deux tenues deviennent identiques et fusionnent.
        garments::delete(&connection, photos(), scarf).unwrap();
        assert_eq!(count(&connection, "outfits"), 1);
        let entries = calendar(&connection, photos(), YESTERDAY, TOMORROW).unwrap();
        let summary: Vec<(&str, bool)> = entries
            .iter()
            .map(|entry| (entry.day.as_str(), entry.worn))
            .collect();
        // Un seul jour par date, et « portée » l'emporte aujourd'hui.
        assert_eq!(
            summary,
            vec![(YESTERDAY, true), (TODAY, true), (TOMORROW, false)]
        );
        // La tenue gardée est la plus ancienne (celle qui avait l'écharpe).
        assert!(entries
            .iter()
            .all(|entry| entry.outfit_id == with_scarf.entry.outfit_id));
        assert_ne!(without.entry.outfit_id, with_scarf.entry.outfit_id);
        assert_eq!(worn(&connection, top).0, 2); // hier et aujourd'hui, inchangé

        // On supprime le reste : la tenue vide disparaît, avec son planning.
        garments::delete(&connection, photos(), top).unwrap();
        garments::delete(&connection, photos(), bottom).unwrap();
        assert_eq!(count(&connection, "outfits"), 0);
        assert_eq!(count(&connection, "outfit_days"), 0);
    }
}
