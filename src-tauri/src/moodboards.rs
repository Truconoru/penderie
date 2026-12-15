//! Les moodboards : des groupes de looks autour d'un thème (« Automne 2026 »,
//! « Vacances à la mer »…).
//!
//! Un look peut figurer dans plusieurs moodboards. Supprimer un moodboard ne
//! supprime pas ses looks ; retirer un look de la galerie le retire de ses
//! moodboards (« ON DELETE CASCADE », voir la migration 003).

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;

use crate::error::AppError;
use crate::text::fold;

/// Longueur maximale du nom d'un moodboard.
pub const NAME_MAX: usize = 40;

/// Un moodboard, tel qu'envoyé à l'interface.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Moodboard {
    pub id: i64,
    pub name: String,
    /// Ses looks, du dernier ajouté au premier.
    pub look_ids: Vec<i64>,
    pub is_sample: bool,
    pub created_at: String,
}

/// Tous les moodboards, du plus récent au plus ancien.
pub fn list(connection: &Connection) -> Result<Vec<Moodboard>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, name, is_sample, created_at FROM moodboards
         ORDER BY created_at DESC, id DESC",
    )?;
    let rows = statement.query_map([], read_row)?;
    let mut moodboards: Vec<Moodboard> = rows.collect::<Result<_, _>>()?;
    for moodboard in &mut moodboards {
        moodboard.look_ids = looks_of(connection, moodboard.id)?;
    }
    Ok(moodboards)
}

/// Lit un seul moodboard.
pub fn get(connection: &Connection, id: i64) -> Result<Moodboard, AppError> {
    let mut moodboard = connection
        .query_row(
            "SELECT id, name, is_sample, created_at FROM moodboards WHERE id = ?1",
            [id],
            read_row,
        )
        .optional()?
        .ok_or(AppError::NotFound)?;
    moodboard.look_ids = looks_of(connection, id)?;
    Ok(moodboard)
}

/// Crée un moodboard vide.
pub fn create(connection: &Connection, name: &str) -> Result<Moodboard, AppError> {
    let id = insert(connection, name, false)?;
    get(connection, id)
}

/// Ajoute un moodboard (vérifie son nom) et renvoie son numéro.
/// `is_sample` : vrai pour le moodboard d'exemple (voir samples.rs).
pub(crate) fn insert(
    connection: &Connection,
    name: &str,
    is_sample: bool,
) -> Result<i64, AppError> {
    let name = check_name(connection, name, None)?;
    connection.execute(
        "INSERT INTO moodboards (name, is_sample) VALUES (?1, ?2)",
        params![name, is_sample],
    )?;
    Ok(connection.last_insert_rowid())
}

/// Change le nom d'un moodboard.
pub fn rename(connection: &Connection, id: i64, name: &str) -> Result<Moodboard, AppError> {
    let name = check_name(connection, name, Some(id))?;
    let changed = connection.execute(
        "UPDATE moodboards SET name = ?1 WHERE id = ?2",
        params![name, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    get(connection, id)
}

/// Supprime un moodboard. Ses looks restent dans la galerie.
pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    let removed = connection.execute("DELETE FROM moodboards WHERE id = ?1", [id])?;
    if removed == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

/// Choisit les looks d'un moodboard (la liste complète, cochée dans l'interface).
/// Les looks déjà présents gardent leur date d'ajout, donc leur place.
pub fn set_looks(
    connection: &Connection,
    id: i64,
    look_ids: &[i64],
) -> Result<Moodboard, AppError> {
    let transaction = connection.unchecked_transaction()?;
    let exists: bool = transaction.query_row(
        "SELECT EXISTS (SELECT 1 FROM moodboards WHERE id = ?1)",
        [id],
        |row| row.get(0),
    )?;
    if !exists {
        return Err(AppError::NotFound);
    }
    for &look_id in look_ids {
        let look_exists: bool = transaction.query_row(
            "SELECT EXISTS (SELECT 1 FROM looks WHERE id = ?1)",
            [look_id],
            |row| row.get(0),
        )?;
        if !look_exists {
            return Err(AppError::Invalid(
                "Un des looks choisis n'existe plus (il a peut-être été retiré de la galerie)."
                    .into(),
            ));
        }
    }

    // Les looks décochés quittent le moodboard…
    for current in looks_of(&transaction, id)? {
        if !look_ids.contains(&current) {
            transaction.execute(
                "DELETE FROM moodboard_looks WHERE moodboard_id = ?1 AND look_id = ?2",
                params![id, current],
            )?;
        }
    }
    // …et les nouveaux y entrent (« OR IGNORE » saute ceux qui y sont déjà).
    for look_id in look_ids {
        transaction.execute(
            "INSERT OR IGNORE INTO moodboard_looks (moodboard_id, look_id) VALUES (?1, ?2)",
            params![id, look_id],
        )?;
    }
    transaction.commit()?;
    get(connection, id)
}

// ---------------------------------------------------------------------------
// Fonctions internes
// ---------------------------------------------------------------------------

/// Vérifie un nom de moodboard : obligatoire, 40 caractères au plus, et
/// différent des autres sans tenir compte des majuscules ni des accents
/// (« Été » et « ete » sont le même nom). Renvoie le nom sans espaces autour.
/// `except` : le moodboard qu'on renomme (il peut garder son propre nom).
fn check_name(
    connection: &Connection,
    name: &str,
    except: Option<i64>,
) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Invalid("Donne un nom au moodboard.".into()));
    }
    if name.chars().count() > NAME_MAX {
        return Err(AppError::Invalid(format!(
            "Le nom est trop long ({NAME_MAX} caractères au maximum)."
        )));
    }
    let mut statement = connection.prepare("SELECT id, name FROM moodboards")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (other_id, other_name) = row?;
        if Some(other_id) != except && fold(&other_name) == fold(name) {
            return Err(AppError::Invalid(format!(
                "Un moodboard s'appelle déjà « {other_name} »."
            )));
        }
    }
    Ok(name.to_string())
}

/// Les looks d'un moodboard, du dernier ajouté au premier.
fn looks_of(connection: &Connection, moodboard_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection.prepare(
        "SELECT look_id FROM moodboard_looks WHERE moodboard_id = ?1
         ORDER BY added_at DESC, look_id DESC",
    )?;
    let rows = statement.query_map([moodboard_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Transforme une ligne du résultat SQL en `Moodboard` (sans ses looks).
fn read_row(row: &Row<'_>) -> rusqlite::Result<Moodboard> {
    Ok(Moodboard {
        id: row.get(0)?,
        name: row.get(1)?,
        is_sample: row.get(2)?,
        created_at: row.get(3)?,
        look_ids: Vec::new(),
    })
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::garments::{self, GarmentInput};
    use crate::looks::{self, LookInput};
    use std::path::Path;

    const TODAY: &str = "2026-12-14";

    fn photos() -> &'static Path {
        Path::new("photos-de-test")
    }

    /// Un look d'un seul vêtement (un vêtement différent à chaque fois).
    fn look(connection: &Connection, name: &str) -> i64 {
        let garment = GarmentInput {
            name: name.into(),
            category: "top".into(),
            brand: None,
            color_name: "Noir".into(),
            color_hex: "#1E1E1E".into(),
            seasons: vec![],
            tags: vec![],
        };
        let garment_id = garments::create(connection, &garment, None).unwrap();
        let details = LookInput {
            name: name.into(),
            occasions: vec![],
            is_favorite: false,
            moodboard_ids: vec![],
        };
        looks::save(connection, photos(), &[garment_id], &details, TODAY)
            .unwrap()
            .look
            .id
    }

    #[test]
    fn creer_renommer_et_supprimer() {
        let connection = db::open_in_memory().unwrap();
        let autumn = create(&connection, "  Automne 2026 ").unwrap();
        assert_eq!(autumn.name, "Automne 2026");
        assert!(autumn.look_ids.is_empty());
        assert!(!autumn.is_sample);

        let refused =
            |result: Result<Moodboard, AppError>| matches!(result, Err(AppError::Invalid(_)));
        // Le même nom, aux majuscules et aux accents près : refusé.
        assert!(refused(create(&connection, "automne 2026")));
        assert!(refused(create(&connection, "Àutomne 2026")));
        assert!(refused(create(&connection, "   ")));
        assert!(refused(create(&connection, &"x".repeat(NAME_MAX + 1))));

        let winter = create(&connection, "Hiver").unwrap();
        // Renommer : un nom libre est accepté, garder son propre nom aussi.
        assert_eq!(
            rename(&connection, autumn.id, "Automne doux").unwrap().name,
            "Automne doux"
        );
        assert_eq!(
            rename(&connection, winter.id, "HIVER").unwrap().name,
            "HIVER"
        );
        assert!(refused(rename(&connection, winter.id, "automne DOUX")));
        assert!(matches!(
            rename(&connection, 999, "Été"),
            Err(AppError::NotFound)
        ));

        // Le plus récent d'abord.
        let names: Vec<String> = list(&connection)
            .unwrap()
            .into_iter()
            .map(|moodboard| moodboard.name)
            .collect();
        assert_eq!(names, vec!["HIVER", "Automne doux"]);

        delete(&connection, winter.id).unwrap();
        assert_eq!(list(&connection).unwrap().len(), 1);
        assert!(matches!(
            delete(&connection, winter.id),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn choisir_les_looks_d_un_moodboard() {
        let connection = db::open_in_memory().unwrap();
        let first = look(&connection, "Look 1");
        let second = look(&connection, "Look 2");
        let board = create(&connection, "Week-ends").unwrap();

        // Un doublon dans la liste ne compte qu'une fois.
        assert_eq!(
            set_looks(&connection, board.id, &[first, second, first])
                .unwrap()
                .look_ids
                .len(),
            2
        );
        assert_eq!(
            set_looks(&connection, board.id, &[second])
                .unwrap()
                .look_ids,
            vec![second]
        );
        assert!(matches!(
            set_looks(&connection, board.id, &[999]),
            Err(AppError::Invalid(_))
        ));
        assert!(matches!(
            set_looks(&connection, 999, &[first]),
            Err(AppError::NotFound)
        ));

        // Supprimer le moodboard ne supprime pas ses looks.
        delete(&connection, board.id).unwrap();
        assert_eq!(looks::list(&connection, photos(), TODAY).unwrap().len(), 2);

        // Retirer un look de la galerie le retire de ses moodboards.
        let other = create(&connection, "Autre").unwrap();
        set_looks(&connection, other.id, &[first, second]).unwrap();
        looks::delete(&connection, first).unwrap();
        assert_eq!(get(&connection, other.id).unwrap().look_ids, vec![second]);
    }
}
