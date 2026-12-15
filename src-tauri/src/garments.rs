//! Les vêtements : lire, chercher, créer, modifier et supprimer leurs fiches.
//!
//! Toutes les fonctions reçoivent la connexion à la base (`&Connection`) :
//! les tests automatiques peuvent ainsi utiliser une base temporaire.

use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::colors;
use crate::error::AppError;
use crate::outfits;
use crate::reference_data;
use crate::text::fold;

/// Longueurs maximales acceptées.
const NAME_MAX: usize = 80;
const BRAND_MAX: usize = 60;
const COLOR_NAME_MAX: usize = 40;
const TAG_MAX: usize = 30;
const TAGS_PER_GARMENT_MAX: usize = 20;

/// La fiche complète d'un vêtement, telle qu'envoyée à l'interface.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Garment {
    pub id: i64,
    pub name: String,
    /// Code de la catégorie, ex. « top ».
    pub category: String,
    pub brand: Option<String>,
    pub color_name: String,
    pub color_hex: String,
    /// Codes des saisons, ex. ["autumn", "winter"].
    pub seasons: Vec<String>,
    pub tags: Vec<String>,
    /// Chemin complet de la photo sur le disque (ou rien).
    pub photo_path: Option<String>,
    /// Nombre de jours où le vêtement a été porté.
    pub wear_count: i64,
    /// Dernier jour porté, au format « AAAA-MM-JJ » (ou rien).
    pub last_worn_on: Option<String>,
    pub is_sample: bool,
    pub created_at: String,
}

/// Ce que l'interface envoie pour enregistrer une fiche.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GarmentInput {
    pub name: String,
    pub category: String,
    pub brand: Option<String>,
    pub color_name: String,
    pub color_hex: String,
    pub seasons: Vec<String>,
    pub tags: Vec<String>,
}

/// Le début de la requête qui lit les vêtements.
/// - `LEFT JOIN` rattache à chaque vêtement les jours où il a été porté
///   (« LEFT » : on garde aussi les vêtements jamais portés) ;
/// - `COUNT` compte ces jours, `MAX` donne le plus récent ;
/// - `GROUP BY g.id` regroupe le résultat : une ligne par vêtement.
const SELECT_GARMENTS: &str = "
    SELECT g.id, g.name, g.category, g.brand, g.color_name, g.color_hex,
           g.photo_file, g.is_sample, g.created_at,
           COUNT(w.id)    AS wear_count,
           MAX(w.worn_on) AS last_worn_on
    FROM garments AS g
    LEFT JOIN garment_wears AS w ON w.garment_id = g.id";

/// Liste les vêtements, du plus récent au plus ancien.
///
/// `query` : texte recherché (facultatif). Il est cherché dans le nom, la
/// marque, la couleur, la catégorie, les saisons et les étiquettes, sans
/// tenir compte des majuscules ni des accents. S'il contient plusieurs mots,
/// un vêtement doit les contenir TOUS (« pull vert »).
pub fn list(
    connection: &Connection,
    photos_dir: &Path,
    query: Option<&str>,
) -> Result<Vec<Garment>, AppError> {
    let sql = format!("{SELECT_GARMENTS} GROUP BY g.id ORDER BY g.created_at DESC, g.id DESC");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], |row| read_row(row, photos_dir))?;

    let mut garments = Vec::new();
    for row in rows {
        let mut garment = row?;
        garment.seasons = seasons_of(connection, garment.id)?;
        garment.tags = tags_of(connection, garment.id)?;
        garments.push(garment);
    }

    if let Some(query) = query {
        keep_matching(connection, &mut garments, query)?;
    }
    Ok(garments)
}

/// Lit la fiche d'un seul vêtement.
pub fn get(connection: &Connection, photos_dir: &Path, id: i64) -> Result<Garment, AppError> {
    // `?1` est un « paramètre » : SQLite y place la valeur de `id` lui-même,
    // ce qui évite tout mélange entre la requête et les données.
    let sql = format!("{SELECT_GARMENTS} WHERE g.id = ?1 GROUP BY g.id");
    let mut garment = connection
        .query_row(&sql, [id], |row| read_row(row, photos_dir))
        .optional()?
        .ok_or(AppError::NotFound)?;
    garment.seasons = seasons_of(connection, id)?;
    garment.tags = tags_of(connection, id)?;
    Ok(garment)
}

/// Crée une fiche et renvoie le numéro (id) du nouveau vêtement.
/// `photo_file` : le nom du fichier photo dans data/photos/ (ou rien).
pub fn create(
    connection: &Connection,
    input: &GarmentInput,
    photo_file: Option<&str>,
) -> Result<i64, AppError> {
    let transaction = connection.unchecked_transaction()?;
    let id = insert(&transaction, input, photo_file, false)?;
    transaction.commit()?;
    Ok(id)
}

/// Ajoute un vêtement SANS ouvrir de transaction : c'est à l'appelant de le faire
/// (utile pour ajouter plusieurs vêtements d'un coup, comme les exemples).
pub(crate) fn insert(
    connection: &Connection,
    input: &GarmentInput,
    photo_file: Option<&str>,
    is_sample: bool,
) -> Result<i64, AppError> {
    let clean = validate(connection, input)?;
    connection.execute(
        "INSERT INTO garments (name, category, brand, color_name, color_hex, photo_file, is_sample)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            clean.name,
            clean.category,
            clean.brand,
            clean.color_name,
            clean.color_hex,
            photo_file,
            is_sample
        ],
    )?;
    let id = connection.last_insert_rowid();
    save_seasons(connection, id, &clean.seasons)?;
    save_tags(connection, id, &clean.tags)?;
    Ok(id)
}

/// Modifie la fiche d'un vêtement (la photo et l'historique ne changent pas).
pub fn update(connection: &Connection, id: i64, input: &GarmentInput) -> Result<(), AppError> {
    let clean = validate(connection, input)?;
    // Si une étape échoue, la transaction est annulée : rien n'est modifié à moitié.
    let transaction = connection.unchecked_transaction()?;
    let changed = transaction.execute(
        "UPDATE garments
         SET name = ?1, category = ?2, brand = ?3, color_name = ?4, color_hex = ?5,
             updated_at = datetime('now', 'localtime')
         WHERE id = ?6",
        params![
            clean.name,
            clean.category,
            clean.brand,
            clean.color_name,
            clean.color_hex,
            id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    save_seasons(&transaction, id, &clean.seasons)?;
    save_tags(&transaction, id, &clean.tags)?;
    remove_unused_tags(&transaction)?;
    transaction.commit()?;
    Ok(())
}

/// Supprime un vêtement, son historique et sa photo.
pub fn delete(connection: &Connection, photos_dir: &Path, id: i64) -> Result<(), AppError> {
    let photo_file: Option<String> = connection
        .query_row(
            "SELECT photo_file FROM garments WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(AppError::NotFound)?;

    let transaction = connection.unchecked_transaction()?;
    // Grâce à « ON DELETE CASCADE », les saisons, étiquettes et jours portés
    // de ce vêtement sont supprimés en même temps, et il quitte ses tenues.
    transaction.execute("DELETE FROM garments WHERE id = ?1", [id])?;
    remove_unused_tags(&transaction)?;
    // Les tenues qui le contenaient sont rangées (tenue vide supprimée, etc.).
    outfits::tidy(&transaction)?;
    transaction.commit()?;

    // La fiche n'existe plus : on supprime aussi le fichier photo.
    if let Some(file_name) = photo_file {
        delete_photo_quietly(photos_dir, &file_name);
    }
    Ok(())
}

/// Le chemin complet d'une photo du dossier des photos.
pub(crate) fn photo_path(photos_dir: &Path, file_name: &str) -> String {
    photos_dir.join(file_name).to_string_lossy().into_owned()
}

/// Supprime un fichier photo, seulement s'il est bien DANS le dossier des photos.
///
/// Appelée APRÈS la suppression de la fiche : si le fichier ne peut pas être
/// effacé (fichier ouvert ailleurs…), on n'affiche pas d'erreur, car le
/// vêtement est bien supprimé ; il reste juste une image inutile dans le dossier.
pub fn delete_photo_quietly(photos_dir: &Path, file_name: &str) {
    if !is_plain_file_name(file_name) {
        return; // nom suspect (« ../… ») : on ne touche à rien
    }
    match std::fs::remove_file(photos_dir.join(file_name)) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {} // déjà supprimée
        Err(error) => eprintln!("Photo {file_name} non supprimée : {error}"),
    }
}

/// Vrai si `name` est un simple nom de fichier, sans dossier (« a.png », pas « ../a.png »).
pub(crate) fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(['/', '\\'])
        && Path::new(name).file_name().is_some_and(|file| file == name)
}

// ---------------------------------------------------------------------------
// Fonctions internes
// ---------------------------------------------------------------------------

/// Transforme une ligne du résultat SQL en `Garment` (sans saisons ni étiquettes).
fn read_row(row: &Row<'_>, photos_dir: &Path) -> rusqlite::Result<Garment> {
    let photo_file: Option<String> = row.get("photo_file")?;
    Ok(Garment {
        id: row.get("id")?,
        name: row.get("name")?,
        category: row.get("category")?,
        brand: row.get("brand")?,
        color_name: row.get("color_name")?,
        color_hex: row.get("color_hex")?,
        seasons: Vec::new(),
        tags: Vec::new(),
        photo_path: photo_file.map(|file| photo_path(photos_dir, &file)),
        wear_count: row.get("wear_count")?,
        last_worn_on: row.get("last_worn_on")?,
        is_sample: row.get("is_sample")?,
        created_at: row.get("created_at")?,
    })
}

/// Les codes de saison d'un vêtement, dans l'ordre de l'année.
fn seasons_of(connection: &Connection, id: i64) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT gs.season FROM garment_seasons AS gs
         JOIN seasons AS s ON s.code = gs.season
         WHERE gs.garment_id = ?1
         ORDER BY s.sort_order",
    )?;
    let rows = statement.query_map([id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Les étiquettes d'un vêtement, par ordre alphabétique.
fn tags_of(connection: &Connection, id: i64) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT t.name FROM garment_tags AS gt
         JOIN tags AS t ON t.id = gt.tag_id
         WHERE gt.garment_id = ?1
         ORDER BY t.name COLLATE NOCASE",
    )?;
    let rows = statement.query_map([id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Garde seulement les vêtements qui contiennent tous les mots de `query`.
fn keep_matching(
    connection: &Connection,
    garments: &mut Vec<Garment>,
    query: &str,
) -> Result<(), AppError> {
    let folded_query = fold(query);
    let words: Vec<&str> = folded_query.split_whitespace().collect();
    if words.is_empty() {
        return Ok(());
    }
    let category_words = reference_data::category_words(connection)?;
    let season_words = reference_data::season_words(connection)?;
    garments.retain(|garment| {
        let text = searchable_text(garment, &category_words, &season_words);
        words.iter().all(|word| text.contains(word))
    });
    Ok(())
}

/// Tout le texte où chercher pour un vêtement, sans accents ni majuscules.
fn searchable_text(
    garment: &Garment,
    category_words: &HashMap<String, String>,
    season_words: &HashMap<String, String>,
) -> String {
    let mut parts: Vec<&str> = vec![&garment.name, &garment.color_name];
    if let Some(brand) = &garment.brand {
        parts.push(brand);
    }
    if let Some(words) = category_words.get(&garment.category) {
        parts.push(words);
    }
    for code in &garment.seasons {
        if let Some(label) = season_words.get(code) {
            parts.push(label);
        }
    }
    parts.extend(garment.tags.iter().map(String::as_str));
    fold(&parts.join(" "))
}

/// Une fiche vérifiée et nettoyée (espaces en trop retirés, doublons supprimés…).
struct CleanInput {
    name: String,
    category: String,
    brand: Option<String>,
    color_name: String,
    color_hex: String,
    seasons: Vec<String>,
    tags: Vec<String>,
}

/// Vérifie une fiche avant de l'enregistrer. En cas de problème, renvoie un
/// message clair, affiché tel quel dans l'interface.
fn validate(connection: &Connection, input: &GarmentInput) -> Result<CleanInput, AppError> {
    let invalid = |message: String| Err(AppError::Invalid(message));

    let name = input.name.trim();
    if name.is_empty() {
        return invalid("Le nom du vêtement est obligatoire.".into());
    }
    if name.chars().count() > NAME_MAX {
        return invalid(format!(
            "Le nom est trop long ({NAME_MAX} caractères au maximum)."
        ));
    }

    let category_exists: bool = connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM categories WHERE code = ?1)",
        [&input.category],
        |row| row.get(0),
    )?;
    if !category_exists {
        return invalid("Choisis une catégorie dans la liste.".into());
    }

    let brand = input
        .brand
        .as_deref()
        .map(str::trim)
        .filter(|brand| !brand.is_empty());
    if brand.is_some_and(|brand| brand.chars().count() > BRAND_MAX) {
        return invalid(format!(
            "La marque est trop longue ({BRAND_MAX} caractères au maximum)."
        ));
    }

    let color_name = input.color_name.trim();
    if color_name.is_empty() || color_name.chars().count() > COLOR_NAME_MAX {
        return invalid("Choisis une couleur.".into());
    }
    if !colors::is_hex_color(&input.color_hex) {
        return invalid("Le code de la couleur est invalide.".into());
    }

    // Saisons : seulement des codes connus, sans doublon.
    let known_seasons: HashSet<String> = reference_data::seasons(connection)?
        .into_iter()
        .map(|season| season.code)
        .collect();
    let mut seasons: Vec<String> = Vec::new();
    for season in &input.seasons {
        if !known_seasons.contains(season) {
            return invalid("Une des saisons choisies est inconnue.".into());
        }
        if !seasons.contains(season) {
            seasons.push(season.clone());
        }
    }

    // Étiquettes : espaces retirés, vides ignorées, doublons supprimés
    // (« Coton » et « coton » comptent pour une seule).
    let mut tags: Vec<String> = Vec::new();
    for tag in &input.tags {
        let tag = tag.trim();
        if tag.is_empty() {
            continue;
        }
        if tag.chars().count() > TAG_MAX {
            return invalid(format!(
                "L'étiquette « {tag} » est trop longue ({TAG_MAX} caractères au maximum)."
            ));
        }
        if !tags.iter().any(|existing| fold(existing) == fold(tag)) {
            tags.push(tag.to_string());
        }
    }
    if tags.len() > TAGS_PER_GARMENT_MAX {
        return invalid(format!(
            "{TAGS_PER_GARMENT_MAX} étiquettes au maximum par vêtement."
        ));
    }

    Ok(CleanInput {
        name: name.to_string(),
        category: input.category.clone(),
        brand: brand.map(str::to_string),
        color_name: color_name.to_string(),
        color_hex: input.color_hex.to_uppercase(),
        seasons,
        tags,
    })
}

/// Remplace les saisons d'un vêtement.
fn save_seasons(connection: &Connection, id: i64, seasons: &[String]) -> Result<(), AppError> {
    connection.execute("DELETE FROM garment_seasons WHERE garment_id = ?1", [id])?;
    for season in seasons {
        connection.execute(
            "INSERT INTO garment_seasons (garment_id, season) VALUES (?1, ?2)",
            params![id, season],
        )?;
    }
    Ok(())
}

/// Remplace les étiquettes d'un vêtement (en créant les nouvelles étiquettes).
fn save_tags(connection: &Connection, id: i64, tags: &[String]) -> Result<(), AppError> {
    connection.execute("DELETE FROM garment_tags WHERE garment_id = ?1", [id])?;
    for tag in tags {
        // Crée l'étiquette si elle n'existe pas encore…
        connection.execute(
            "INSERT INTO tags (name) VALUES (?1) ON CONFLICT (name) DO NOTHING",
            [tag],
        )?;
        // …puis récupère son numéro et la relie au vêtement.
        let tag_id: i64 =
            connection.query_row("SELECT id FROM tags WHERE name = ?1", [tag], |row| {
                row.get(0)
            })?;
        connection.execute(
            "INSERT OR IGNORE INTO garment_tags (garment_id, tag_id) VALUES (?1, ?2)",
            params![id, tag_id],
        )?;
    }
    Ok(())
}

/// Supprime les étiquettes qui ne servent plus à aucun vêtement.
pub(crate) fn remove_unused_tags(connection: &Connection) -> Result<(), AppError> {
    connection.execute(
        "DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM garment_tags)",
        [],
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn photos() -> &'static Path {
        Path::new("photos-de-test")
    }

    fn input(name: &str, category: &str, seasons: &[&str], tags: &[&str]) -> GarmentInput {
        GarmentInput {
            name: name.into(),
            category: category.into(),
            brand: None,
            color_name: "Vert sapin".into(),
            color_hex: "#2f5d50".into(),
            seasons: seasons.iter().map(|s| s.to_string()).collect(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
        }
    }

    #[test]
    fn creer_puis_relire_une_fiche() {
        let connection = db::open_in_memory().unwrap();
        let id = create(
            &connection,
            &input(
                "  Pull col roulé ",
                "top",
                &["winter", "autumn"],
                &["laine", " Laine ", "chaud"],
            ),
            Some("pull.png"),
        )
        .unwrap();

        let garment = get(&connection, photos(), id).unwrap();
        assert_eq!(garment.name, "Pull col roulé"); // espaces retirés
        assert_eq!(garment.seasons, vec!["autumn", "winter"]); // ordre de l'année
        assert_eq!(garment.tags, vec!["chaud", "laine"]); // doublon retiré, ordre alphabétique
        assert_eq!(garment.color_hex, "#2F5D50"); // code mis en majuscules
        assert_eq!(garment.wear_count, 0);
        assert_eq!(garment.last_worn_on, None);
        assert!(garment.photo_path.unwrap().ends_with("pull.png"));
    }

    #[test]
    fn refuse_une_fiche_incomplete() {
        let connection = db::open_in_memory().unwrap();
        let sans_nom = input("   ", "top", &[], &[]);
        assert!(matches!(
            create(&connection, &sans_nom, None),
            Err(AppError::Invalid(_))
        ));
        let mauvaise_categorie = input("Robe", "robe", &[], &[]);
        assert!(matches!(
            create(&connection, &mauvaise_categorie, None),
            Err(AppError::Invalid(_))
        ));
        let mauvaise_saison = input("Short", "bottom", &["mousson"], &[]);
        assert!(matches!(
            create(&connection, &mauvaise_saison, None),
            Err(AppError::Invalid(_))
        ));
    }

    /// Note un jour porté directement dans la table (les tenues le font dans outfits.rs).
    /// Renvoie faux si ce jour était déjà noté.
    fn wear(connection: &Connection, id: i64, day: &str) -> bool {
        let added = connection
            .execute(
                "INSERT OR IGNORE INTO garment_wears (garment_id, worn_on) VALUES (?1, ?2)",
                params![id, day],
            )
            .unwrap();
        added == 1
    }

    #[test]
    fn compte_les_jours_portes() {
        let connection = db::open_in_memory().unwrap();
        let id = create(&connection, &input("Jean", "bottom", &[], &[]), None).unwrap();
        assert!(wear(&connection, id, "2026-12-01"));
        assert!(wear(&connection, id, "2026-12-10"));
        // Même jour : compté une seule fois (règle UNIQUE de la table).
        assert!(!wear(&connection, id, "2026-12-10"));
        let garment = get(&connection, photos(), id).unwrap();
        assert_eq!(garment.wear_count, 2);
        assert_eq!(garment.last_worn_on.as_deref(), Some("2026-12-10"));
    }

    #[test]
    fn la_recherche_ignore_accents_et_majuscules() {
        let connection = db::open_in_memory().unwrap();
        create(
            &connection,
            &input("Pull col roulé", "top", &["winter"], &["laine"]),
            None,
        )
        .unwrap();
        create(
            &connection,
            &input("T-shirt", "top", &["summer"], &["coton"]),
            None,
        )
        .unwrap();
        create(
            &connection,
            &input("Baskets", "shoes", &["summer"], &[]),
            None,
        )
        .unwrap();

        let names = |query: &str| -> Vec<String> {
            list(&connection, photos(), Some(query))
                .unwrap()
                .into_iter()
                .map(|garment| garment.name)
                .collect()
        };
        assert_eq!(names("ROULE"), vec!["Pull col roulé"]); // nom, sans accent
        assert_eq!(names("été"), vec!["Baskets", "T-shirt"]); // saison
        assert_eq!(names("coton"), vec!["T-shirt"]); // étiquette
        assert_eq!(names("chaussures"), vec!["Baskets"]); // catégorie
        assert_eq!(names("pull vert"), vec!["Pull col roulé"]); // deux mots : nom + couleur
        assert!(names("robe").is_empty());
        assert_eq!(names("   ").len(), 3); // recherche vide : tout
    }

    #[test]
    fn modifier_une_fiche() {
        let connection = db::open_in_memory().unwrap();
        let id = create(
            &connection,
            &input("Chemise", "top", &["spring"], &["bureau"]),
            None,
        )
        .unwrap();
        let mut changes = input("Chemise en lin", "top", &["summer"], &["lin"]);
        changes.brand = Some("Atelier Nord".into());
        update(&connection, id, &changes).unwrap();

        let garment = get(&connection, photos(), id).unwrap();
        assert_eq!(garment.name, "Chemise en lin");
        assert_eq!(garment.brand.as_deref(), Some("Atelier Nord"));
        assert_eq!(garment.seasons, vec!["summer"]);
        assert_eq!(garment.tags, vec!["lin"]);
        // L'étiquette « bureau » ne sert plus : elle a été supprimée.
        let tag_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM tags", [], |row| row.get(0))
            .unwrap();
        assert_eq!(tag_count, 1);
        // Modifier un vêtement qui n'existe pas : erreur claire.
        assert!(matches!(
            update(&connection, 999, &changes),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn supprimer_efface_aussi_historique_et_photo() {
        let connection = db::open_in_memory().unwrap();
        let folder = std::env::temp_dir().join(format!("penderie-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("veste.png"), b"image").unwrap();

        let id = create(
            &connection,
            &input("Veste", "outerwear", &["autumn"], &["pluie"]),
            Some("veste.png"),
        )
        .unwrap();
        wear(&connection, id, "2026-11-30");
        delete(&connection, &folder, id).unwrap();

        assert!(matches!(
            get(&connection, &folder, id),
            Err(AppError::NotFound)
        ));
        assert!(!folder.join("veste.png").exists());
        let wears: i64 = connection
            .query_row("SELECT COUNT(*) FROM garment_wears", [], |row| row.get(0))
            .unwrap();
        assert_eq!(wears, 0);
        assert!(matches!(
            delete(&connection, &folder, id),
            Err(AppError::NotFound)
        ));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn ne_supprime_jamais_hors_du_dossier_photos() {
        assert!(is_plain_file_name("veste.png"));
        assert!(!is_plain_file_name("../penderie.db"));
        assert!(!is_plain_file_name("..\\penderie.db"));
        assert!(!is_plain_file_name(".."));
        assert!(!is_plain_file_name(""));
    }
}
