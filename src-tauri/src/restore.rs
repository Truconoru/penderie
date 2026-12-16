//! Importer des données (un zip exporté par Penderie) ou restaurer une
//! sauvegarde : les deux reviennent au même, REMPLACER toutes les données
//! par celles du zip. (Pas de mélange : deux garde-robes mélangées, avec
//! leurs tenues et leur planning, donneraient vite un résultat incohérent.)
//!
//! En deux temps, pour ne jamais rien perdre :
//! 1. `prepare` : le zip est décompressé dans `import-en-cours/`, à côté de
//!    `data/`, puis vérifié : une base lisible, créée par Penderie, et pas par
//!    une version plus récente. Si elle vient d'une version plus ancienne,
//!    cette COPIE est mise à jour (migrations). Tes données ne sont pas
//!    touchées, et l'interface te montre ce que contient le zip.
//! 2. `confirm`, si tu confirmes : une sauvegarde « avant import » de tes
//!    données est faite, puis `import-en-cours/` prend la place de `data/`.
//!    Si quelque chose échoue en route, tout est remis comme avant.
//!
//! Si la sauvegarde « avant import » est impossible (base abîmée, disque
//! plein…), l'ancien dossier `data/` n'est pas effacé : il est renommé
//! « data-mis-de-cote-… » et reste à côté.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};
use serde::Serialize;

use crate::archive::{self, DataCounts, Limits};
use crate::backups::{self, Kind};
use crate::data_dir::DataDir;
use crate::db;
use crate::error::AppError;
use crate::garments;
use crate::settings;
use crate::state::{self, AppState, StartupProblem};

/// Ce que contient un zip prêt à être importé (affiché pour confirmation).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    /// Le nom du fichier choisi (ex. « penderie-donnees-2026-12-15.zip »).
    pub file_name: String,
    /// Quand l'archive a été faite et par quelle version de Penderie
    /// (seulement si elle a une fiche : un zip fait à la main n'en a pas).
    pub created_at: Option<String>,
    pub app_version: Option<String>,
    /// Ce que contient le zip.
    pub incoming: DataCounts,
    /// Vêtements dont la photo manque dans le zip (ils s'afficheront sans photo).
    pub missing_photos: i64,
    /// Ce que contiennent tes données actuelles (rien si elles sont illisibles).
    pub current: Option<DataCounts>,
}

/// Le résultat d'un import réussi.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportDone {
    /// La sauvegarde « avant import » de tes anciennes données.
    pub safety_backup: Option<String>,
    /// Le dossier où tes anciennes données ont été mises de côté, quand la
    /// sauvegarde « avant import » n'a pas pu être faite.
    pub set_aside: Option<String>,
}

/// L'import en attente de ta confirmation (un seul à la fois).
#[derive(Default)]
pub struct Imports {
    pending: Mutex<Option<ImportPreview>>,
}

impl Imports {
    fn set(&self, preview: Option<ImportPreview>) {
        *self
            .pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = preview;
    }

    fn take(&self) -> Option<ImportPreview> {
        self.pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
    }
}

/// 1re étape : décompresse et vérifie le zip, sans toucher à tes données.
pub fn prepare(
    state: &AppState,
    imports: &Imports,
    zip_path: &Path,
) -> Result<ImportPreview, AppError> {
    let data = state.data_dir()?;
    let _files = state.lock_files();
    imports.set(None);
    let staging = data.import_dir();
    remove_folder(&staging)?; // un import précédent, jamais terminé
    match inspect(state, &staging, zip_path) {
        Ok(preview) => {
            imports.set(Some(preview.clone()));
            Ok(preview)
        }
        Err(error) => {
            let _ = fs::remove_dir_all(&staging);
            Err(error)
        }
    }
}

fn inspect(state: &AppState, staging: &Path, zip_path: &Path) -> Result<ImportPreview, AppError> {
    let extracted = archive::extract(zip_path, staging, &Limits::DEFAULT)?;
    let incoming_data = DataDir::new(staging.to_path_buf());
    let database = incoming_data.database_file();
    check_database(&database)?;
    // La copie est mise à jour si elle vient d'une version plus ancienne.
    let connection = db::open(&database)?;
    let mut incoming = archive::count(&connection)?;
    incoming.photos = extracted.photos;
    let missing_photos = count_missing_photos(&connection, &incoming_data.photos_dir())?;
    drop(connection);

    let current = state
        .with_db(|connection, data| {
            let mut counts = archive::count(connection)?;
            counts.photos = archive::list_photos(&data.photos_dir())?.len() as i64;
            Ok(counts)
        })
        .ok();
    let manifest = extracted.manifest;
    Ok(ImportPreview {
        file_name: zip_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        created_at: manifest.as_ref().map(|m| m.created_at.clone()),
        app_version: manifest.as_ref().map(|m| m.app_version.clone()),
        incoming,
        missing_photos,
        current,
    })
}

/// Vérifie la base d'un zip, SANS la modifier : c'est bien une base de
/// Penderie, lisible, et pas d'une version plus récente que l'application.
fn check_database(path: &Path) -> Result<(), AppError> {
    let not_penderie =
        || AppError::Invalid("Ce zip ne contient pas des données de Penderie.".into());
    let damaged = || {
        AppError::Invalid(
            "La base de données de ce zip est abîmée : elle ne peut pas être importée.".into(),
        )
    };
    // Les 16 premiers octets de toute base SQLite : « SQLite format 3 ».
    let mut header = [0u8; 16];
    let readable = File::open(path).and_then(|mut file| file.read_exact(&mut header));
    if readable.is_err() || &header != b"SQLite format 3\0" {
        return Err(not_penderie());
    }
    // Ouverte en lecture seule : la vérification ne change rien.
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| damaged())?;
    let checks = || -> rusqlite::Result<(String, i64, i64)> {
        // « quick_check » : SQLite relit toute la base et répond « ok » si elle est saine.
        let integrity: String = connection.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let tables: i64 = connection.query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name IN ('garments', 'categories', 'settings')",
            [],
            |row| row.get(0),
        )?;
        Ok((integrity, version, tables))
    };
    let (integrity, version, tables) = checks().map_err(|_| damaged())?;
    if integrity != "ok" {
        return Err(damaged());
    }
    if version == 0 || tables < 3 {
        return Err(not_penderie());
    }
    if version > db::latest_version() {
        return Err(AppError::Invalid(
            "Ces données viennent d'une version plus récente de Penderie. Installe la dernière \
             version de l'application, puis importe-les."
                .into(),
        ));
    }
    Ok(())
}

/// Le nombre de vêtements dont la photo n'est pas dans le zip.
fn count_missing_photos(connection: &Connection, photos_dir: &Path) -> Result<i64, AppError> {
    let mut statement =
        connection.prepare("SELECT photo_file FROM garments WHERE photo_file IS NOT NULL")?;
    let files = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(files
        .iter()
        .filter(|name| !garments::is_plain_file_name(name) || !photos_dir.join(name).is_file())
        .count() as i64)
}

/// Abandonne l'import préparé (bouton « Annuler »).
pub fn cancel(state: &AppState, imports: &Imports) -> Result<(), AppError> {
    let data = state.data_dir()?;
    let _files = state.lock_files();
    imports.set(None);
    remove_folder(&data.import_dir())
}

/// 2e étape : remplace tes données par celles du zip préparé.
pub fn confirm(
    state: &AppState,
    imports: &Imports,
    app_version: &str,
) -> Result<ImportDone, AppError> {
    let data = state.data_dir()?.clone();
    let _files = state.lock_files();
    let staging = data.import_dir();
    if imports.take().is_none() || !staging.join(archive::DATABASE_NAME).is_file() {
        return Err(AppError::Invalid(
            "Aucun import n'est prêt : choisis à nouveau le fichier à importer.".into(),
        ));
    }
    let stamp = backups::stamp_now()?;
    let mut connection = state.lock_connection();

    // 1. Ce qu'on garde de cet ordinateur (thème, réglages des sauvegardes),
    //    puis une sauvegarde de tes données actuelles.
    let local_settings = connection
        .as_ref()
        .and_then(|current| settings::local(current).ok())
        .unwrap_or_default();
    let safety_backup = connection.as_ref().and_then(|current| {
        match backups::create_from(current, &data, Kind::BeforeImport, app_version) {
            Ok(backup) => Some(backup.file_name),
            Err(error) => {
                eprintln!("Sauvegarde avant import impossible ({error}) : données mises de côté.");
                None
            }
        }
    });
    let label = if safety_backup.is_some() {
        "remplace"
    } else {
        "mis-de-cote"
    };
    let old_data = unused_path(data.set_aside_dir(label, &stamp));

    // 2. Ferme la base : sous Windows, un fichier ouvert ne peut pas être déplacé.
    *connection = None;

    // 3. L'échange : data/ → data-remplace-…/, puis import-en-cours/ → data/.
    let had_data = data.root.exists();
    if had_data {
        if let Err(error) = rename_folder(&data.root, &old_data) {
            *connection = reopen(state, &data);
            let _ = fs::remove_dir_all(&staging);
            return Err(swap_error(&error));
        }
    }
    if let Err(error) = rename_folder(&staging, &data.root) {
        if had_data {
            let _ = rename_folder(&old_data, &data.root);
        }
        *connection = reopen(state, &data);
        let _ = fs::remove_dir_all(&staging);
        return Err(swap_error(&error));
    }

    // 4. Ouvre les nouvelles données (vérifiées à la 1re étape).
    match state::open_database(&data) {
        Ok(new_connection) => {
            if let Err(error) = settings::restore_local(&new_connection, &local_settings) {
                eprintln!("Réglages de cet ordinateur non repris : {error}");
            }
            *connection = Some(new_connection);
        }
        Err(error) => {
            // Ne devrait pas arriver : on remet tout comme avant.
            let _ = rename_folder(&data.root, &staging);
            if had_data {
                let _ = rename_folder(&old_data, &data.root);
            }
            *connection = reopen(state, &data);
            let _ = fs::remove_dir_all(&staging);
            return Err(error);
        }
    }
    drop(connection);
    state.set_problem(None);

    // 5. L'ancien dossier : effacé s'il a sa sauvegarde, gardé sinon.
    let mut set_aside = None;
    if had_data {
        if safety_backup.is_some() {
            if let Err(error) = fs::remove_dir_all(&old_data) {
                eprintln!("Ancien dossier des données non effacé : {error}");
            }
        } else {
            set_aside = old_data
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
        }
    }
    Ok(ImportDone {
        safety_backup,
        set_aside,
    })
}

/// Rouvre les données après un échec (en retenant le problème s'il y en a un).
fn reopen(state: &AppState, data: &DataDir) -> Option<Connection> {
    match state::open_database(data) {
        Ok(connection) => Some(connection),
        Err(error) => {
            state.set_problem(Some(StartupProblem::from_error(&error)));
            None
        }
    }
}

fn swap_error(error: &io::Error) -> AppError {
    AppError::Invalid(format!(
        "Impossible de remplacer le dossier des données ({error}). Un de ses fichiers est \
         peut-être ouvert dans une autre application : ferme-la, puis réessaie."
    ))
}

/// Renomme un dossier. Sous Windows, cela échoue tant qu'un de ses fichiers
/// est ouvert ailleurs (l'antivirus qui examine les photos qu'on vient de
/// décompresser, par exemple) : on réessaie, pendant 5 secondes au plus.
fn rename_folder(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempts = 0;
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(error) if attempts < 10 && error.kind() != ErrorKind::NotFound => {
                attempts += 1;
                std::thread::sleep(Duration::from_millis(500));
            }
            Err(error) => return Err(error),
        }
    }
}

/// Le premier nom libre : « data-remplace-2026-12-15-09h30 », sinon avec « -2 », « -3 »…
fn unused_path(path: PathBuf) -> PathBuf {
    if !path.exists() {
        return path;
    }
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    (2..)
        .map(|number| path.with_file_name(format!("{name}-{number}")))
        .find(|candidate| !candidate.exists())
        .unwrap_or(path)
}

/// Efface un dossier s'il existe.
fn remove_folder(folder: &Path) -> Result<(), AppError> {
    match fs::remove_dir_all(folder) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Au démarrage : répare ce qu'un import interrompu (coupure de courant,
/// plantage) a pu laisser derrière lui.
pub fn recover_interrupted_import(data: &DataDir) {
    let staging = data.import_dir();
    if !staging.exists() {
        return; // rien à réparer : le cas normal
    }
    // Coupure entre les deux renommages : `data/` manque. On remet l'ancien
    // dossier, mis de côté juste avant (le plus récent).
    if !data.root.exists() {
        if let Some(previous) = latest_set_aside(data) {
            if let Err(error) = fs::rename(&previous, &data.root) {
                eprintln!("Données mises de côté non remises en place : {error}");
            }
        }
    }
    // L'import préparé, jamais terminé, est abandonné.
    if let Err(error) = fs::remove_dir_all(&staging) {
        eprintln!("Import interrompu non effacé : {error}");
    }
}

/// Le dossier « data-remplace-… » ou « data-mis-de-cote-… » le plus récent.
fn latest_set_aside(data: &DataDir) -> Option<PathBuf> {
    let parent = data.root.parent()?;
    let mut candidates: Vec<(String, PathBuf)> = fs::read_dir(parent)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let stamp = name
                .strip_prefix("data-remplace-")
                .or_else(|| name.strip_prefix("data-mis-de-cote-"))?
                .to_string();
            Some((stamp, entry.path()))
        })
        .collect();
    candidates.sort();
    candidates.pop().map(|(_, path)| path)
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garments::GarmentInput;

    /// Un dossier temporaire propre à chaque test.
    fn temp_folder(test_name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!(
            "penderie-test-{}-restore-{test_name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn garment(name: &str) -> GarmentInput {
        GarmentInput {
            name: name.into(),
            category: "top".into(),
            brand: None,
            color_name: "Blanc".into(),
            color_hex: "#F5F5F0".into(),
            seasons: vec![],
            tags: vec![],
        }
    }

    /// Les noms des vêtements (hors exemples), triés.
    fn own_garments(state: &AppState) -> Vec<String> {
        state
            .with_db(|connection, _| {
                let mut statement = connection
                    .prepare("SELECT name FROM garments WHERE is_sample = 0 ORDER BY name")?;
                let names = statement
                    .query_map([], |row| row.get(0))?
                    .collect::<Result<Vec<String>, _>>()?;
                Ok(names)
            })
            .unwrap()
    }

    /// Des données dans `folder/<name>/data`, avec ces vêtements, exportées
    /// dans `folder/<name>.zip`.
    fn exported_wardrobe(folder: &Path, name: &str, garments: &[&str]) -> PathBuf {
        let state = AppState::open_at(DataDir::new(folder.join(name).join("data")));
        state
            .with_db(|connection, data| {
                for garment_name in garments {
                    let photo = format!("{}.png", garment_name.to_lowercase());
                    fs::write(data.photos_dir().join(&photo), b"photo").unwrap();
                    garments::create(connection, &garment(garment_name), Some(&photo))?;
                }
                Ok(())
            })
            .unwrap();
        let zip_path = folder.join(format!("{name}.zip"));
        backups::export_to(&state, &zip_path, "0.6.0").unwrap();
        zip_path
    }

    #[test]
    fn importer_remplace_les_donnees_et_garde_une_copie() {
        let folder = temp_folder("remplace");
        let other = exported_wardrobe(&folder, "autre-pc", &["Robe", "Sandales"]);

        // Mes données : un pull, et le thème sombre choisi sur CET ordinateur.
        let state = AppState::open_at(DataDir::new(folder.join("moi").join("data")));
        state
            .with_db(|connection, _| {
                garments::create(connection, &garment("Pull"), None)?;
                settings::set(connection, "theme", "dark")
            })
            .unwrap();
        let imports = Imports::default();

        // 1. Préparer : rien ne change encore.
        let preview = prepare(&state, &imports, &other).unwrap();
        assert_eq!(preview.file_name, "autre-pc.zip");
        assert_eq!(preview.app_version.as_deref(), Some("0.6.0"));
        assert_eq!(
            preview.incoming.garments - preview.incoming.sample_garments,
            2
        );
        assert_eq!(preview.missing_photos, 0);
        assert_eq!(
            preview.current.as_ref().unwrap().garments
                - preview.current.as_ref().unwrap().sample_garments,
            1
        );
        assert_eq!(own_garments(&state), ["Pull"]);

        // 2. Confirmer : les données du zip remplacent les miennes.
        let done = confirm(&state, &imports, "0.6.0").unwrap();
        assert_eq!(own_garments(&state), ["Robe", "Sandales"]);
        assert!(folder.join("moi/data/photos/robe.png").exists());
        // Le thème de cet ordinateur est gardé.
        let theme = state
            .with_db(|connection, _| Ok(settings::all(connection)?.get("theme").cloned()))
            .unwrap();
        assert_eq!(theme.as_deref(), Some("dark"));
        // Une copie de mes anciennes données a été faite, et rien ne traîne.
        let safety = done.safety_backup.expect("sauvegarde avant import");
        assert!(safety.ends_with("-avant-import.zip"));
        assert!(folder.join("moi/sauvegardes").join(&safety).exists());
        assert_eq!(done.set_aside, None);
        assert!(!folder.join("moi/import-en-cours").exists());
        let leftovers: Vec<String> = fs::read_dir(folder.join("moi"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| name.starts_with("data-"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");

        // 3. Et on peut revenir en arrière avec la sauvegarde « avant import ».
        let backup_path = backups::path_of(state.data_dir().unwrap(), &safety).unwrap();
        prepare(&state, &imports, &backup_path).unwrap();
        confirm(&state, &imports, "0.6.0").unwrap();
        assert_eq!(own_garments(&state), ["Pull"]);

        // Confirmer sans avoir préparé : refusé.
        assert!(confirm(&state, &imports, "0.6.0").is_err());
        drop(state);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn annuler_ne_change_rien() {
        let folder = temp_folder("annuler");
        let other = exported_wardrobe(&folder, "autre-pc", &["Robe"]);
        let state = AppState::open_at(DataDir::new(folder.join("moi").join("data")));
        let imports = Imports::default();
        prepare(&state, &imports, &other).unwrap();
        assert!(folder.join("moi/import-en-cours").exists());
        cancel(&state, &imports).unwrap();
        assert!(!folder.join("moi/import-en-cours").exists());
        assert!(own_garments(&state).is_empty());
        assert!(confirm(&state, &imports, "0.6.0").is_err());
        drop(state);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn refuse_les_bases_inutilisables() {
        let folder = temp_folder("refus");
        let state = AppState::open_at(DataDir::new(folder.join("moi").join("data")));
        let imports = Imports::default();
        let attempt = |database: &Path| -> String {
            let zip_path = folder.join("essai.zip");
            let mut zip = zip::ZipWriter::new(File::create(&zip_path).unwrap());
            zip.start_file("data/penderie.db", zip::write::SimpleFileOptions::default())
                .unwrap();
            io::copy(&mut File::open(database).unwrap(), &mut zip).unwrap();
            zip.finish().unwrap();
            match prepare(&state, &imports, &zip_path) {
                Err(AppError::Invalid(message)) => message,
                other => panic!("erreur attendue, obtenu {other:?}"),
            }
        };

        // Une base d'une version plus récente de Penderie.
        let future = folder.join("futur.db");
        let connection = db::open(&future).unwrap();
        connection.pragma_update(None, "user_version", 999).unwrap();
        drop(connection);
        assert!(attempt(&future).contains("plus récente"));

        // Une base SQLite qui n'est pas celle de Penderie.
        let foreign = folder.join("autre.db");
        let connection = Connection::open(&foreign).unwrap();
        connection
            .execute_batch("CREATE TABLE notes (texte TEXT);")
            .unwrap();
        drop(connection);
        assert!(attempt(&foreign).contains("pas des données de Penderie"));

        // Pas une base du tout.
        let text = folder.join("texte.db");
        fs::write(&text, "Bonjour").unwrap();
        assert!(attempt(&text).contains("pas des données de Penderie"));

        // Une base abîmée : son contenu est brouillé au milieu.
        let broken = folder.join("abimee.db");
        let connection = db::open(&broken).unwrap();
        for index in 0..200 {
            garments::create(&connection, &garment(&format!("Pull {index}")), None).unwrap();
        }
        drop(connection);
        let mut bytes = fs::read(&broken).unwrap();
        let middle = bytes.len() / 2;
        bytes[middle..middle + 3000].fill(0xAB);
        fs::write(&broken, &bytes).unwrap();
        assert!(attempt(&broken).contains("abîmée"));

        // Après tous ces refus : mes données sont intactes, rien ne traîne.
        assert!(state.is_available());
        assert!(!folder.join("moi/import-en-cours").exists());
        drop(state);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn une_ancienne_sauvegarde_est_mise_a_jour() {
        // Une base de l'étape 2 (migration n° 1 seulement), zippée à la main.
        let folder = temp_folder("ancienne");
        let old = folder.join("ancienne.db");
        let connection = Connection::open(&old).unwrap();
        connection
            .execute_batch(include_str!("../migrations/001_garde_robe.sql"))
            .unwrap();
        connection.pragma_update(None, "user_version", 1).unwrap();
        connection
            .execute_batch(
                "INSERT INTO garments (name, category, color_name, color_hex)
                 VALUES ('Jean de 2025', 'bottom', 'Bleu marine', '#1F2A44');",
            )
            .unwrap();
        drop(connection);
        let zip_path = folder.join("ancienne.zip");
        let mut zip = zip::ZipWriter::new(File::create(&zip_path).unwrap());
        zip.start_file("penderie.db", zip::write::SimpleFileOptions::default())
            .unwrap();
        io::copy(&mut File::open(&old).unwrap(), &mut zip).unwrap();
        zip.finish().unwrap();

        let state = AppState::open_at(DataDir::new(folder.join("moi").join("data")));
        let imports = Imports::default();
        let preview = prepare(&state, &imports, &zip_path).unwrap();
        assert_eq!(preview.created_at, None); // pas de fiche
        confirm(&state, &imports, "0.6.0").unwrap();
        assert_eq!(own_garments(&state), ["Jean de 2025"]);
        let version = state
            .with_db(|connection, _| db::schema_version(connection))
            .unwrap();
        assert_eq!(version, db::latest_version());
        drop(state);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn restaure_quand_la_base_est_abimee() {
        let folder = temp_folder("abimee");
        let backup = exported_wardrobe(&folder, "sauvegarde", &["Robe"]);
        // Au démarrage, la base est illisible : l'application le signale.
        let data = DataDir::new(folder.join("moi").join("data"));
        fs::create_dir_all(data.photos_dir()).unwrap();
        fs::write(data.database_file(), vec![0x42; 8192]).unwrap();
        let state = AppState::open_at(data);
        assert!(!state.is_available());
        let problem = state.problem().expect("problème au démarrage");
        assert!(problem.restorable, "{}", problem.message);

        // Restaurer : les données abîmées sont mises de côté, pas effacées.
        let imports = Imports::default();
        let preview = prepare(&state, &imports, &backup).unwrap();
        assert!(preview.current.is_none());
        let done = confirm(&state, &imports, "0.6.0").unwrap();
        assert_eq!(done.safety_backup, None);
        let set_aside = done.set_aside.expect("dossier mis de côté");
        assert!(set_aside.starts_with("data-mis-de-cote-"));
        assert_eq!(
            fs::read(folder.join("moi").join(&set_aside).join("penderie.db")).unwrap(),
            vec![0x42; 8192]
        );
        assert!(state.is_available());
        assert!(state.problem().is_none());
        assert_eq!(own_garments(&state), ["Robe"]);
        drop(state);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn une_version_trop_ancienne_de_l_application_ne_propose_pas_de_restaurer() {
        let folder = temp_folder("trop-recente");
        let data = DataDir::new(folder.join("data"));
        fs::create_dir_all(data.photos_dir()).unwrap();
        let connection = db::open(&data.database_file()).unwrap();
        connection.pragma_update(None, "user_version", 999).unwrap();
        drop(connection);
        let state = AppState::open_at(data);
        let problem = state.problem().expect("problème au démarrage");
        assert!(!problem.restorable);
        drop(state);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn repare_un_import_interrompu() {
        let folder = temp_folder("interrompu");
        let data = DataDir::new(folder.join("data"));
        // La situation après une coupure de courant entre les deux renommages :
        // « data » a été mis de côté, « import-en-cours » n'a pas pris sa place.
        let previous = data.set_aside_dir("remplace", "2026-12-15-09h30");
        fs::create_dir_all(previous.join("photos")).unwrap();
        fs::write(previous.join("penderie.db"), b"mes donnees").unwrap();
        let older = data.set_aside_dir("remplace", "2026-11-02-10h00");
        fs::create_dir_all(&older).unwrap();
        fs::create_dir_all(data.import_dir().join("photos")).unwrap();

        recover_interrupted_import(&data);
        assert_eq!(fs::read(data.database_file()).unwrap(), b"mes donnees");
        assert!(!data.import_dir().exists());
        assert!(!previous.exists());
        assert!(older.exists()); // seulement le plus récent est remis

        // Un import préparé mais jamais confirmé : simplement effacé.
        fs::create_dir_all(data.import_dir()).unwrap();
        recover_interrupted_import(&data);
        assert!(!data.import_dir().exists());
        assert_eq!(fs::read(data.database_file()).unwrap(), b"mes donnees");
        fs::remove_dir_all(&folder).unwrap();
    }
}
