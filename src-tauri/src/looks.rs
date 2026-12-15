//! Les looks de la galerie : des tenues enregistrées avec un nom, des
//! occasions (Bureau, Soirée…) et un cœur pour les favoris.
//!
//! - Un look est lié à UNE tenue (table `outfits`, voir outfits.rs), et une
//!   tenue a un look au plus : la même combinaison n'est jamais deux fois
//!   dans la galerie.
//! - Les vêtements d'un look ne changent pas. Pour faire une variante, on
//!   ouvre le look dans l'écran Tenues et on enregistre un nouveau look.
//! - « Porté N fois » n'est rangé nulle part : c'est le nombre de jours où la
//!   tenue a été notée « portée » dans le planning (table `outfit_days`).
//!   Un look jamais porté est une « idée ».

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::outfits::{self, OutfitPiece};
use crate::reference_data;

/// Longueur maximale du nom d'un look.
pub const NAME_MAX: usize = 60;

/// Une pièce d'un look, avec la taille de sa photo en pixels : la mise à plat
/// en a besoin (une écharpe est longue, des chaussures sont larges).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LookPiece {
    pub garment_id: i64,
    /// L'emplacement dans la tenue (« top », « accessory »…).
    pub slot: String,
    pub name: String,
    pub color_hex: String,
    pub photo_path: Option<String>,
    /// Largeur et hauteur de la photo (rien si elle manque ou est illisible).
    pub photo_width: Option<u32>,
    pub photo_height: Option<u32>,
}

/// Un look, tel qu'envoyé à l'interface.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub id: i64,
    pub outfit_id: i64,
    pub name: String,
    pub is_favorite: bool,
    pub is_sample: bool,
    /// Codes des occasions (« office »…), dans l'ordre des filtres.
    pub occasions: Vec<String>,
    /// Numéros des moodboards où figure le look.
    pub moodboard_ids: Vec<i64>,
    /// Les vêtements, dans l'ordre : veste, haut, bas, chaussures, accessoires.
    pub pieces: Vec<LookPiece>,
    /// Nombre de jours où le look a été porté (d'après le planning).
    pub wear_count: i64,
    /// Dernier jour porté, « AAAA-MM-JJ » (ou rien).
    pub last_worn_on: Option<String>,
    /// Prochain jour où il est prévu, aujourd'hui compris (ou rien).
    pub next_planned_on: Option<String>,
    pub created_at: String,
}

/// Ce que l'interface envoie pour enregistrer ou modifier un look.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LookInput {
    pub name: String,
    pub occasions: Vec<String>,
    pub is_favorite: bool,
    pub moodboard_ids: Vec<i64>,
}

/// La réponse à « Enregistrer dans la galerie ».
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedLook {
    pub look: Look,
    /// Faux si cette tenue était déjà un look : rien n'a été modifié.
    pub created: bool,
}

/// La requête qui lit les looks. Les trois sous-requêtes `(SELECT …)` lisent
/// le planning de la tenue : nombre de jours portés, dernier jour porté et
/// prochain jour prévu (`?1` = la date du jour).
const SELECT_LOOKS: &str = "
    SELECT l.id, l.outfit_id, l.name, l.is_favorite, l.is_sample, l.created_at,
           (SELECT COUNT(*) FROM outfit_days AS d
             WHERE d.outfit_id = l.outfit_id AND d.worn = 1) AS wear_count,
           (SELECT MAX(d.day) FROM outfit_days AS d
             WHERE d.outfit_id = l.outfit_id AND d.worn = 1) AS last_worn_on,
           (SELECT MIN(d.day) FROM outfit_days AS d
             WHERE d.outfit_id = l.outfit_id AND d.worn = 0 AND d.day >= ?1) AS next_planned_on
    FROM looks AS l";

/// Tous les looks, du plus récent au plus ancien.
/// `today` : la date du jour (« AAAA-MM-JJ »), pour le prochain jour prévu.
pub fn list(
    connection: &Connection,
    photos_dir: &Path,
    today: &str,
) -> Result<Vec<Look>, AppError> {
    let sql = format!("{SELECT_LOOKS} ORDER BY l.created_at DESC, l.id DESC");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([today], read_row)?;
    let mut looks: Vec<Look> = rows.collect::<Result<_, _>>()?;

    // La taille d'une photo n'est lue qu'une fois, même si le vêtement figure
    // dans plusieurs looks.
    let mut sizes = PhotoSizes::default();
    for look in &mut looks {
        complete(connection, photos_dir, look, &mut sizes)?;
    }
    Ok(looks)
}

/// Lit un seul look.
pub fn get(
    connection: &Connection,
    photos_dir: &Path,
    id: i64,
    today: &str,
) -> Result<Look, AppError> {
    let sql = format!("{SELECT_LOOKS} WHERE l.id = ?2");
    let mut look = connection
        .query_row(&sql, params![today, id], read_row)
        .optional()?
        .ok_or(AppError::NotFound)?;
    complete(
        connection,
        photos_dir,
        &mut look,
        &mut PhotoSizes::default(),
    )?;
    Ok(look)
}

/// « Enregistrer dans la galerie » : fait un look de la tenue formée par ces
/// vêtements. Si cette tenue est déjà un look, il est renvoyé tel quel
/// (`created` faux) : on ne l'enregistre jamais deux fois.
pub fn save(
    connection: &Connection,
    photos_dir: &Path,
    garment_ids: &[i64],
    input: &LookInput,
    today: &str,
) -> Result<SavedLook, AppError> {
    // Une transaction : si le nom est refusé, la tenue n'est pas créée non plus.
    let transaction = connection.unchecked_transaction()?;
    let pieces = outfits::check_pieces(&transaction, garment_ids)?;
    let outfit_id = outfits::find_or_create(&transaction, &pieces)?;
    let (id, created) = match look_of_outfit(&transaction, outfit_id)? {
        Some(id) => (id, false),
        None => (insert(&transaction, outfit_id, input, false)?, true),
    };
    transaction.commit()?;

    Ok(SavedLook {
        look: get(connection, photos_dir, id, today)?,
        created,
    })
}

/// Ajoute un look à une tenue, SANS ouvrir de transaction : c'est à
/// l'appelant de le faire (voir `save`, et samples.rs pour les exemples).
/// Renvoie le numéro du nouveau look.
pub(crate) fn insert(
    connection: &Connection,
    outfit_id: i64,
    input: &LookInput,
    is_sample: bool,
) -> Result<i64, AppError> {
    let clean = validate(connection, input)?;
    connection.execute(
        "INSERT INTO looks (outfit_id, name, is_favorite, is_sample) VALUES (?1, ?2, ?3, ?4)",
        params![outfit_id, clean.name, input.is_favorite, is_sample],
    )?;
    let id = connection.last_insert_rowid();
    save_occasions(connection, id, &clean.occasions)?;
    save_moodboards(connection, id, &clean.moodboard_ids)?;
    Ok(id)
}

/// Modifie le nom, les occasions, le cœur et les moodboards d'un look
/// (ses vêtements, eux, ne changent pas).
pub fn update(
    connection: &Connection,
    photos_dir: &Path,
    id: i64,
    input: &LookInput,
    today: &str,
) -> Result<Look, AppError> {
    let clean = validate(connection, input)?;
    let transaction = connection.unchecked_transaction()?;
    let changed = transaction.execute(
        "UPDATE looks SET name = ?1, is_favorite = ?2 WHERE id = ?3",
        params![clean.name, input.is_favorite, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    save_occasions(&transaction, id, &clean.occasions)?;
    save_moodboards(&transaction, id, &clean.moodboard_ids)?;
    transaction.commit()?;
    get(connection, photos_dir, id, today)
}

/// Met le cœur (favori) sur un look, ou l'enlève.
pub fn set_favorite(
    connection: &Connection,
    photos_dir: &Path,
    id: i64,
    favorite: bool,
    today: &str,
) -> Result<Look, AppError> {
    let changed = connection.execute(
        "UPDATE looks SET is_favorite = ?1 WHERE id = ?2",
        params![favorite, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    get(connection, photos_dir, id, today)
}

/// Retire un look de la galerie (et de ses moodboards).
///
/// Sa tenue reste dans le planning : les jours prévus ou portés ne bougent
/// pas, les compteurs des vêtements non plus. Si elle n'est pas dans le
/// planning, elle est oubliée (voir outfits::tidy).
pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    let transaction = connection.unchecked_transaction()?;
    // « ON DELETE CASCADE » retire aussi ses occasions et ses places dans les moodboards.
    let removed = transaction.execute("DELETE FROM looks WHERE id = ?1", [id])?;
    if removed == 0 {
        return Err(AppError::NotFound);
    }
    outfits::tidy(&transaction)?;
    transaction.commit()?;
    Ok(())
}

/// Le nom d'un look (pour le nom du fichier de son image).
pub fn name_of(connection: &Connection, id: i64) -> Result<String, AppError> {
    connection
        .query_row("SELECT name FROM looks WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?
        .ok_or(AppError::NotFound)
}

/// Le numéro du look d'une tenue, si elle en a un.
pub(crate) fn look_of_outfit(
    connection: &Connection,
    outfit_id: i64,
) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT id FROM looks WHERE outfit_id = ?1",
            [outfit_id],
            |row| row.get(0),
        )
        .optional()?)
}

/// Deux tenues devenues identiques vont être fusionnées (voir outfits::tidy) :
/// leurs looks aussi. Appelée AVANT la suppression de la tenue en double.
///
/// - Si seule la tenue en double était un look, il passe à la tenue gardée.
/// - Si les deux en étaient, on garde celui de la tenue gardée, avec son nom ;
///   il reçoit le cœur, les occasions et les moodboards de l'autre.
pub(crate) fn merge(
    connection: &Connection,
    kept_outfit: i64,
    duplicate_outfit: i64,
) -> Result<(), AppError> {
    let Some(duplicate) = look_of_outfit(connection, duplicate_outfit)? else {
        return Ok(()); // la tenue en double n'était pas un look : rien à faire
    };
    let Some(kept) = look_of_outfit(connection, kept_outfit)? else {
        connection.execute(
            "UPDATE looks SET outfit_id = ?1 WHERE id = ?2",
            params![kept_outfit, duplicate],
        )?;
        return Ok(());
    };

    // MAX : favori si l'un des deux l'était. MIN : look d'exemple seulement si
    // les deux l'étaient (un look à toi n'est jamais retiré avec les exemples).
    connection.execute(
        "UPDATE looks
         SET is_favorite = MAX(is_favorite, (SELECT is_favorite FROM looks WHERE id = ?2)),
             is_sample   = MIN(is_sample,   (SELECT is_sample   FROM looks WHERE id = ?2))
         WHERE id = ?1",
        params![kept, duplicate],
    )?;
    // « OR IGNORE » saute ce que le look gardé a déjà.
    connection.execute(
        "INSERT OR IGNORE INTO look_occasions (look_id, occasion)
         SELECT ?1, occasion FROM look_occasions WHERE look_id = ?2",
        params![kept, duplicate],
    )?;
    connection.execute(
        "INSERT OR IGNORE INTO moodboard_looks (moodboard_id, look_id, added_at)
         SELECT moodboard_id, ?1, added_at FROM moodboard_looks WHERE look_id = ?2",
        params![kept, duplicate],
    )?;
    connection.execute("DELETE FROM looks WHERE id = ?1", [duplicate])?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Fonctions internes
// ---------------------------------------------------------------------------

/// Un look vérifié, prêt à être enregistré.
struct CleanInput {
    name: String,
    occasions: Vec<String>,
    moodboard_ids: Vec<i64>,
}

/// Vérifie ce que l'interface envoie. En cas de problème, renvoie un message
/// clair, affiché tel quel.
fn validate(connection: &Connection, input: &LookInput) -> Result<CleanInput, AppError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Invalid("Donne un nom au look.".into()));
    }
    if name.chars().count() > NAME_MAX {
        return Err(AppError::Invalid(format!(
            "Le nom est trop long ({NAME_MAX} caractères au maximum)."
        )));
    }

    // Occasions : seulement des codes connus, sans doublon.
    let known: Vec<String> = reference_data::occasions(connection)?
        .into_iter()
        .map(|occasion| occasion.code)
        .collect();
    let mut occasions: Vec<String> = Vec::new();
    for occasion in &input.occasions {
        if !known.contains(occasion) {
            return Err(AppError::Invalid(
                "Une des occasions choisies est inconnue.".into(),
            ));
        }
        if !occasions.contains(occasion) {
            occasions.push(occasion.clone());
        }
    }

    // Moodboards : ils doivent exister (un autre écran a pu en supprimer un).
    let mut moodboard_ids: Vec<i64> = Vec::new();
    for &moodboard_id in &input.moodboard_ids {
        let exists: bool = connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM moodboards WHERE id = ?1)",
            [moodboard_id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(AppError::Invalid(
                "Un des moodboards choisis n'existe plus.".into(),
            ));
        }
        if !moodboard_ids.contains(&moodboard_id) {
            moodboard_ids.push(moodboard_id);
        }
    }

    Ok(CleanInput {
        name: name.to_string(),
        occasions,
        moodboard_ids,
    })
}

/// Remplace les occasions d'un look.
fn save_occasions(
    connection: &Connection,
    look_id: i64,
    occasions: &[String],
) -> Result<(), AppError> {
    connection.execute("DELETE FROM look_occasions WHERE look_id = ?1", [look_id])?;
    for occasion in occasions {
        connection.execute(
            "INSERT INTO look_occasions (look_id, occasion) VALUES (?1, ?2)",
            params![look_id, occasion],
        )?;
    }
    Ok(())
}

/// Range un look dans exactement ces moodboards. Ceux où il était déjà
/// gardent sa date d'ajout (l'ordre des looks dans le moodboard ne change pas).
fn save_moodboards(
    connection: &Connection,
    look_id: i64,
    moodboard_ids: &[i64],
) -> Result<(), AppError> {
    for current in moodboards_of(connection, look_id)? {
        if !moodboard_ids.contains(&current) {
            connection.execute(
                "DELETE FROM moodboard_looks WHERE moodboard_id = ?1 AND look_id = ?2",
                params![current, look_id],
            )?;
        }
    }
    for moodboard_id in moodboard_ids {
        connection.execute(
            "INSERT OR IGNORE INTO moodboard_looks (moodboard_id, look_id) VALUES (?1, ?2)",
            params![moodboard_id, look_id],
        )?;
    }
    Ok(())
}

/// Transforme une ligne du résultat SQL en `Look` (sans occasions, moodboards ni pièces).
fn read_row(row: &Row<'_>) -> rusqlite::Result<Look> {
    Ok(Look {
        id: row.get("id")?,
        outfit_id: row.get("outfit_id")?,
        name: row.get("name")?,
        is_favorite: row.get("is_favorite")?,
        is_sample: row.get("is_sample")?,
        created_at: row.get("created_at")?,
        wear_count: row.get("wear_count")?,
        last_worn_on: row.get("last_worn_on")?,
        next_planned_on: row.get("next_planned_on")?,
        occasions: Vec::new(),
        moodboard_ids: Vec::new(),
        pieces: Vec::new(),
    })
}

/// Ajoute à un look ses occasions, ses moodboards et ses pièces.
fn complete(
    connection: &Connection,
    photos_dir: &Path,
    look: &mut Look,
    sizes: &mut PhotoSizes,
) -> Result<(), AppError> {
    look.occasions = occasions_of(connection, look.id)?;
    look.moodboard_ids = moodboards_of(connection, look.id)?;
    look.pieces = outfits::pieces_of(connection, photos_dir, look.outfit_id)?
        .into_iter()
        .map(|piece| sizes.add_to(piece))
        .collect();
    Ok(())
}

/// Les occasions d'un look, dans l'ordre des filtres (Bureau, Soirée…).
fn occasions_of(connection: &Connection, look_id: i64) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT lo.occasion FROM look_occasions AS lo
         JOIN occasions AS o ON o.code = lo.occasion
         WHERE lo.look_id = ?1
         ORDER BY o.sort_order",
    )?;
    let rows = statement.query_map([look_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Les moodboards où figure un look.
fn moodboards_of(connection: &Connection, look_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection.prepare(
        "SELECT moodboard_id FROM moodboard_looks WHERE look_id = ?1 ORDER BY moodboard_id",
    )?;
    let rows = statement.query_map([look_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Les tailles des photos déjà lues : chemin -> (largeur, hauteur).
#[derive(Default)]
struct PhotoSizes(HashMap<String, Option<(u32, u32)>>);

impl PhotoSizes {
    /// La pièce, complétée par la taille de sa photo. Seul le début du
    /// fichier est lu (l'en-tête du PNG) : c'est très rapide.
    fn add_to(&mut self, piece: OutfitPiece) -> LookPiece {
        let size = piece.photo_path.as_ref().and_then(|path| {
            *self
                .0
                .entry(path.clone())
                .or_insert_with(|| image::image_dimensions(path).ok())
        });
        LookPiece {
            garment_id: piece.garment_id,
            slot: piece.slot,
            name: piece.name,
            color_hex: piece.color_hex,
            photo_path: piece.photo_path,
            photo_width: size.map(|(width, _)| width),
            photo_height: size.map(|(_, height)| height),
        }
    }
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::garments::{self, GarmentInput};
    use crate::moodboards;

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

    /// Un look sans occasion, sans cœur et sans moodboard.
    fn input(name: &str) -> LookInput {
        LookInput {
            name: name.into(),
            occasions: vec![],
            is_favorite: false,
            moodboard_ids: vec![],
        }
    }

    fn count(connection: &Connection, table: &str) -> i64 {
        connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    #[test]
    fn enregistrer_un_look_une_seule_fois() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Chemise", "top");
        let bottom = garment(&connection, "Chino", "bottom");
        let shoes = garment(&connection, "Bottines", "shoes");
        let mut details = input("  Bureau chic  ");
        details.occasions = vec!["evening".into(), "office".into(), "evening".into()];
        details.is_favorite = true;

        let saved = save(
            &connection,
            photos(),
            &[shoes, top, bottom],
            &details,
            TODAY,
        )
        .unwrap();
        assert!(saved.created);
        let look = saved.look;
        assert_eq!(look.name, "Bureau chic"); // espaces retirés
        assert_eq!(look.occasions, vec!["office", "evening"]); // ordre des filtres, sans doublon
        assert!(look.is_favorite);
        assert!(!look.is_sample);
        let names: Vec<&str> = look
            .pieces
            .iter()
            .map(|piece| piece.name.as_str())
            .collect();
        assert_eq!(names, vec!["Chemise", "Chino", "Bottines"]); // haut, bas, chaussures
        assert_eq!(look.wear_count, 0); // jamais porté : c'est une idée
        assert_eq!(look.last_worn_on, None);

        // La même tenue (dans un autre ordre) : le look existant est renvoyé, inchangé.
        let again = save(
            &connection,
            photos(),
            &[top, bottom, shoes],
            &input("Autre"),
            TODAY,
        )
        .unwrap();
        assert!(!again.created);
        assert_eq!(again.look.id, look.id);
        assert_eq!(again.look.name, "Bureau chic");
        assert_eq!(count(&connection, "looks"), 1);
        assert_eq!(count(&connection, "outfits"), 1);

        // Une autre tenue : un deuxième look, affiché en premier (le plus récent).
        save(
            &connection,
            photos(),
            &[top, bottom],
            &input("Simple"),
            TODAY,
        )
        .unwrap();
        let names: Vec<String> = list(&connection, photos(), TODAY)
            .unwrap()
            .into_iter()
            .map(|look| look.name)
            .collect();
        assert_eq!(names, vec!["Simple", "Bureau chic"]);
    }

    #[test]
    fn porte_n_fois_d_apres_le_planning() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let bottom = garment(&connection, "Jean", "bottom");
        let scarf = garment(&connection, "Écharpe", "accessory");
        let look = save(
            &connection,
            photos(),
            &[top, bottom],
            &input("Simple"),
            TODAY,
        )
        .unwrap()
        .look;

        // Porté hier et aujourd'hui, prévu demain et le 20.
        let plan = |ids: &[i64], day: &str, worn: bool| {
            outfits::add_to_calendar(&connection, photos(), ids, day, worn, TODAY).unwrap();
        };
        plan(&[top, bottom], YESTERDAY, true);
        plan(&[bottom, top], TODAY, true);
        plan(&[top, bottom], "2026-12-20", false);
        plan(&[top, bottom], TOMORROW, false);
        // Une autre tenue (avec l'écharpe) ne compte pas pour ce look.
        plan(&[top, bottom, scarf], "2026-12-01", true);

        let look = get(&connection, photos(), look.id, TODAY).unwrap();
        assert_eq!(look.wear_count, 2);
        assert_eq!(look.last_worn_on.as_deref(), Some(TODAY));
        assert_eq!(look.next_planned_on.as_deref(), Some(TOMORROW));

        // Le 16, le jour prévu le 15 est passé (sans avoir été porté) : le suivant est le 20.
        let later = get(&connection, photos(), look.id, "2026-12-16").unwrap();
        assert_eq!(later.next_planned_on.as_deref(), Some("2026-12-20"));
    }

    #[test]
    fn un_look_garde_sa_tenue_hors_du_planning() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let look = save(&connection, photos(), &[top], &input("Pull seul"), TODAY)
            .unwrap()
            .look;
        // Prévu demain, puis retiré du planning : la tenue reste, car c'est un look.
        let planned =
            outfits::add_to_calendar(&connection, photos(), &[top], TOMORROW, false, TODAY)
                .unwrap();
        assert_eq!(planned.entry.outfit_id, look.outfit_id);
        outfits::remove_from_calendar(&connection, planned.entry.id).unwrap();
        assert_eq!(count(&connection, "outfits"), 1);
        assert_eq!(list(&connection, photos(), TODAY).unwrap().len(), 1);
    }

    #[test]
    fn retirer_un_look_garde_le_planning() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let bottom = garment(&connection, "Jean", "bottom");
        let worn = save(
            &connection,
            photos(),
            &[top, bottom],
            &input("Porté"),
            TODAY,
        )
        .unwrap()
        .look;
        outfits::add_to_calendar(&connection, photos(), &[top, bottom], TODAY, true, TODAY)
            .unwrap();
        let idea = save(&connection, photos(), &[top], &input("Idée"), TODAY)
            .unwrap()
            .look;

        // Le look porté quitte la galerie, pas le planning : les compteurs ne bougent pas.
        delete(&connection, worn.id).unwrap();
        assert_eq!(count(&connection, "outfit_days"), 1);
        assert_eq!(
            garments::get(&connection, photos(), top)
                .unwrap()
                .wear_count,
            1
        );
        // L'idée n'était nulle part ailleurs : sa tenue est oubliée.
        delete(&connection, idea.id).unwrap();
        assert_eq!(count(&connection, "looks"), 0);
        assert_eq!(count(&connection, "outfits"), 1); // seule reste la tenue du planning
        assert!(matches!(
            delete(&connection, idea.id),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn supprimer_un_vetement_le_retire_du_look() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let bottom = garment(&connection, "Jean", "bottom");
        let scarf = garment(&connection, "Écharpe", "accessory");
        let look = save(
            &connection,
            photos(),
            &[top, bottom, scarf],
            &input("Hiver"),
            TODAY,
        )
        .unwrap()
        .look;

        garments::delete(&connection, photos(), scarf).unwrap();
        assert_eq!(
            get(&connection, photos(), look.id, TODAY)
                .unwrap()
                .pieces
                .len(),
            2
        );

        // Plus aucun vêtement : le look disparaît avec sa tenue.
        garments::delete(&connection, photos(), top).unwrap();
        garments::delete(&connection, photos(), bottom).unwrap();
        assert_eq!(count(&connection, "looks"), 0);
        assert_eq!(count(&connection, "outfits"), 0);
    }

    #[test]
    fn deux_looks_devenus_identiques_fusionnent() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let bottom = garment(&connection, "Jean", "bottom");
        let scarf = garment(&connection, "Écharpe", "accessory");
        let autumn = moodboards::create(&connection, "Automne").unwrap();
        let winter = moodboards::create(&connection, "Hiver").unwrap();

        let mut first = input("Avec écharpe");
        first.occasions = vec!["office".into()];
        first.moodboard_ids = vec![autumn.id];
        let with_scarf = save(&connection, photos(), &[top, bottom, scarf], &first, TODAY)
            .unwrap()
            .look;
        outfits::add_to_calendar(
            &connection,
            photos(),
            &[top, bottom, scarf],
            YESTERDAY,
            true,
            TODAY,
        )
        .unwrap();

        let mut second = input("Sans écharpe");
        second.occasions = vec!["weekend".into()];
        second.is_favorite = true;
        second.moodboard_ids = vec![winter.id];
        save(&connection, photos(), &[top, bottom], &second, TODAY).unwrap();
        outfits::add_to_calendar(&connection, photos(), &[top, bottom], TODAY, true, TODAY)
            .unwrap();

        // Sans l'écharpe, les deux looks ont les mêmes vêtements : ils fusionnent.
        garments::delete(&connection, photos(), scarf).unwrap();
        let looks = list(&connection, photos(), TODAY).unwrap();
        assert_eq!(looks.len(), 1);
        let merged = &looks[0];
        assert_eq!(merged.id, with_scarf.id); // celui de la tenue la plus ancienne, avec son nom
        assert_eq!(merged.name, "Avec écharpe");
        assert!(merged.is_favorite); // le cœur de l'autre est repris
        assert_eq!(merged.occasions, vec!["office", "weekend"]);
        assert_eq!(merged.moodboard_ids, vec![autumn.id, winter.id]);
        assert_eq!(merged.wear_count, 2); // hier et aujourd'hui
    }

    #[test]
    fn un_look_rejoint_la_tenue_gardee() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let scarf = garment(&connection, "Écharpe", "accessory");
        // D'abord une tenue du planning (la plus ancienne)…
        let planned =
            outfits::add_to_calendar(&connection, photos(), &[top, scarf], TOMORROW, false, TODAY)
                .unwrap();
        // …puis un look qui n'en diffère que par l'écharpe.
        let look = save(&connection, photos(), &[top], &input("Pull"), TODAY)
            .unwrap()
            .look;
        garments::delete(&connection, photos(), scarf).unwrap();

        let look = get(&connection, photos(), look.id, TODAY).unwrap();
        assert_eq!(look.outfit_id, planned.entry.outfit_id);
        assert_eq!(look.next_planned_on.as_deref(), Some(TOMORROW));
        assert_eq!(count(&connection, "outfits"), 1);
    }

    #[test]
    fn modifier_un_look() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let board = moodboards::create(&connection, "Hiver").unwrap();
        let look = save(&connection, photos(), &[top], &input("Pull"), TODAY)
            .unwrap()
            .look;

        let mut changes = input("Pull du dimanche");
        changes.occasions = vec!["weekend".into()];
        changes.moodboard_ids = vec![board.id];
        changes.is_favorite = true;
        let updated = update(&connection, photos(), look.id, &changes, TODAY).unwrap();
        assert_eq!(updated.name, "Pull du dimanche");
        assert_eq!(updated.occasions, vec!["weekend"]);
        assert_eq!(updated.moodboard_ids, vec![board.id]);
        assert!(updated.is_favorite);
        assert_eq!(
            moodboards::get(&connection, board.id).unwrap().look_ids,
            vec![look.id]
        );

        assert!(
            !set_favorite(&connection, photos(), look.id, false, TODAY)
                .unwrap()
                .is_favorite
        );
        // Sans occasion ni moodboard.
        let cleared = update(&connection, photos(), look.id, &input("Pull"), TODAY).unwrap();
        assert!(cleared.occasions.is_empty());
        assert!(cleared.moodboard_ids.is_empty());

        assert!(matches!(
            update(&connection, photos(), 999, &input("X"), TODAY),
            Err(AppError::NotFound)
        ));
        assert!(matches!(
            set_favorite(&connection, photos(), 999, true, TODAY),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn refuse_les_looks_invalides() {
        let connection = db::open_in_memory().unwrap();
        let top = garment(&connection, "Pull", "top");
        let refused = |garment_ids: &[i64], details: LookInput| {
            matches!(
                save(&connection, photos(), garment_ids, &details, TODAY),
                Err(AppError::Invalid(_))
            )
        };

        assert!(refused(&[top], input("   "))); // nom vide
        assert!(refused(&[top], input(&"x".repeat(NAME_MAX + 1)))); // nom trop long
        assert!(refused(&[], input("Vide"))); // aucun vêtement
        let mut unknown_occasion = input("Plage");
        unknown_occasion.occasions = vec!["beach".into()];
        assert!(refused(&[top], unknown_occasion));
        let mut unknown_board = input("Plage");
        unknown_board.moodboard_ids = vec![42];
        assert!(refused(&[top], unknown_board));
        // Rien n'a été enregistré, pas même la tenue.
        assert_eq!(count(&connection, "looks"), 0);
        assert_eq!(count(&connection, "outfits"), 0);

        // 60 caractères, c'est permis.
        assert!(!refused(&[top], input(&"x".repeat(NAME_MAX))));
    }

    #[test]
    fn lit_la_taille_des_photos() {
        let connection = db::open_in_memory().unwrap();
        let folder =
            std::env::temp_dir().join(format!("penderie-test-{}-tailles", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        // Une photo de 30 × 60 pixels pour le pull ; aucune pour le jean.
        image::RgbaImage::new(30, 60)
            .save(folder.join("Pull.png"))
            .unwrap();
        let top = garment(&connection, "Pull", "top");
        let bottom = garment(&connection, "Jean", "bottom");

        let look = save(&connection, &folder, &[top, bottom], &input("Test"), TODAY)
            .unwrap()
            .look;
        assert_eq!(look.pieces[0].photo_width, Some(30));
        assert_eq!(look.pieces[0].photo_height, Some(60));
        assert_eq!(look.pieces[1].photo_width, None); // fichier absent : pas d'erreur
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
