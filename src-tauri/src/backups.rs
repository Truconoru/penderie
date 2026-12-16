//! Les sauvegardes : des copies complètes et datées des données (des
//! fichiers .zip, voir archive.rs), rangées dans le dossier `sauvegardes/`,
//! à côté de `data/`.
//!
//! Trois sortes, reconnaissables à la fin de leur nom :
//! - « auto » : faite par Penderie au démarrage, une fois par jour au plus
//!   (si la sauvegarde automatique est activée, ce qui est le cas au départ) ;
//! - « manuelle » : le bouton « Sauvegarder maintenant » ;
//! - « avant-import » : faite juste avant qu'un import remplace les données.
//!
//! Penderie garde les N dernières sauvegardes « auto » (5 au départ,
//! réglable) et efface les plus anciennes. Les autres ne sont jamais
//! effacées automatiquement : c'est toi qui décides.
//!
//! Ces copies protègent d'une erreur ou d'un fichier abîmé, mais pas de la
//! perte de l'ordinateur : pour ça, exporte tes données de temps en temps
//! (`export_to`) sur une clé USB ou un autre disque.
//!
//! Aucune tâche planifiée ni service : tout se passe pendant que Penderie
//! est ouverte.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::archive::{self, Manifest, TEMPORARY_SUFFIX};
use crate::data_dir::DataDir;
use crate::dates;
use crate::error::AppError;
use crate::export::Exports;
use crate::settings;
use crate::state::AppState;

/// Le délai avant la sauvegarde automatique, après l'ouverture : le temps
/// que la fenêtre s'affiche et que la garde-robe se charge.
const AUTOMATIC_DELAY: Duration = Duration::from_secs(5);

/// La copie de la base faite au début d'une sauvegarde (effacée à la fin).
const WORK_FILE: &str = "base-en-cours.db.penderie-tmp";

/// Les sortes de sauvegardes (le mot à la fin du nom du fichier).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Kind {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manuelle")]
    Manual,
    #[serde(rename = "avant-import")]
    BeforeImport,
}

impl Kind {
    const ALL: [Kind; 3] = [Kind::Auto, Kind::Manual, Kind::BeforeImport];

    pub fn code(self) -> &'static str {
        match self {
            Kind::Auto => "auto",
            Kind::Manual => "manuelle",
            Kind::BeforeImport => "avant-import",
        }
    }
}

/// Une sauvegarde du dossier, telle que l'affiche l'interface.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupFile {
    /// Ex. « penderie-2026-12-15-09h30-auto.zip ».
    pub file_name: String,
    pub kind: Kind,
    /// Quand, d'après son nom : « 2026-12-15 09:30 ».
    pub created_at: String,
    /// Taille en octets.
    pub size: u64,
    /// 2, 3… si plusieurs sauvegardes de la même sorte tombent dans la même minute.
    #[serde(skip)]
    attempt: u32,
}

/// Ce que l'écran « Tes données » affiche au sujet des sauvegardes.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupOverview {
    /// Le chemin complet du dossier des sauvegardes.
    pub folder: String,
    /// La sauvegarde automatique est-elle activée ?
    pub enabled: bool,
    /// Le nombre de sauvegardes automatiques gardées, et les choix possibles.
    pub keep: u32,
    pub keep_choices: Vec<u32>,
    /// Les sauvegardes, de la plus récente à la plus ancienne.
    pub backups: Vec<BackupFile>,
    /// La place prise par les données (base + photos), en octets.
    pub data_size: u64,
    /// Le problème de la dernière sauvegarde automatique (ex. disque plein).
    pub last_error: Option<String>,
}

/// Un export des données réussi.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exported {
    pub file_name: String,
    pub size: u64,
}

/// Ce que Penderie retient pendant qu'elle est ouverte.
#[derive(Default)]
pub struct Backups {
    /// Le problème de la dernière sauvegarde automatique, s'il y en a eu un.
    last_error: Mutex<Option<String>>,
    /// Le dossier du dernier export des données (la fenêtre « Enregistrer
    /// sous » s'y rouvre, et « Ouvrir le dossier » y mène).
    pub exports: Exports,
}

impl Backups {
    fn last_error(&self) -> Option<String> {
        self.last_error
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    fn set_last_error(&self, error: Option<String>) {
        *self
            .last_error
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = error;
    }
}

// ---------------------------------------------------------------------------
// La sauvegarde automatique
// ---------------------------------------------------------------------------

/// Lance la sauvegarde automatique en arrière-plan, quelques secondes après
/// l'ouverture de Penderie (appelée par lib.rs).
pub fn start_automatic(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(AUTOMATIC_DELAY);
        let version = app.package_info().version.to_string();
        let state = app.state::<AppState>();
        let backups = app.state::<Backups>();
        if let Err(error) = run_automatic(&state, &backups, &version) {
            eprintln!("Sauvegarde automatique : {error}");
        }
    });
}

/// La sauvegarde automatique : si elle est activée et qu'il n'y en a pas
/// encore eu aujourd'hui, fait une sauvegarde, puis efface les plus
/// anciennes. Renvoie la sauvegarde faite, ou rien.
pub fn run_automatic(
    state: &AppState,
    backups: &Backups,
    app_version: &str,
) -> Result<Option<BackupFile>, AppError> {
    if !state.is_available() {
        return Ok(None); // données illisibles : l'écran d'erreur s'en occupe
    }
    let result = automatic(state, app_version);
    // Retenu pour l'écran « Tes données » (ex. « le disque est plein »).
    backups.set_last_error(result.as_ref().err().map(AppError::to_string));
    result
}

fn automatic(state: &AppState, app_version: &str) -> Result<Option<BackupFile>, AppError> {
    let _files = state.lock_files();
    let (enabled, keep, today) = state.with_db(|connection, _| {
        Ok((
            settings::backup_enabled(connection)?,
            settings::backup_keep(connection)?,
            dates::today(connection)?,
        ))
    })?;
    if !enabled {
        return Ok(None);
    }
    let folder = state.data_dir()?.backups_dir();
    if !is_due(&list(&folder)?, &today) {
        return Ok(None);
    }
    let created = create_unlocked(state, Kind::Auto, app_version)?;
    prune(&folder, keep, &created.file_name)?;
    Ok(Some(created))
}

/// Vrai s'il faut faire la sauvegarde automatique : aucune n'a encore été
/// faite aujourd'hui (`today` : « 2026-12-15 »).
///
/// Pourquoi « une par jour » et pas « si la dernière a plus de 24 heures » ?
/// Si tu ouvres Penderie chaque matin vers 9 h, la sauvegarde de la veille
/// aurait parfois 23 h 58 : elle ne se ferait alors qu'un jour sur deux.
fn is_due(backups: &[BackupFile], today: &str) -> bool {
    !backups
        .iter()
        .any(|backup| backup.kind == Kind::Auto && backup.created_at.starts_with(today))
}

/// Efface les sauvegardes automatiques les plus anciennes pour n'en garder
/// que `keep`, dont celle qui vient d'être faite (`just_made`), quoi qu'il
/// arrive (même si l'horloge de l'ordinateur s'est trompée de date).
/// Renvoie le nombre de fichiers effacés.
fn prune(folder: &Path, keep: u32, just_made: &str) -> Result<usize, AppError> {
    let others: Vec<BackupFile> = list(folder)?
        .into_iter()
        .filter(|backup| backup.kind == Kind::Auto && backup.file_name != just_made)
        .collect();
    let mut removed = 0;
    // `list` donne les plus récentes d'abord : on garde les premières.
    for old in others.iter().skip((keep as usize).saturating_sub(1)) {
        match fs::remove_file(folder.join(&old.file_name)) {
            Ok(()) => removed += 1,
            Err(error) => eprintln!("Sauvegarde {} non effacée : {error}", old.file_name),
        }
    }
    Ok(removed)
}

// ---------------------------------------------------------------------------
// Faire une sauvegarde, exporter
// ---------------------------------------------------------------------------

/// Fait une sauvegarde. La base n'est occupée que le temps d'en faire une
/// copie (un instant) : les photos sont copiées ensuite, sans bloquer
/// l'application.
pub fn create(state: &AppState, kind: Kind, app_version: &str) -> Result<BackupFile, AppError> {
    let _files = state.lock_files();
    create_unlocked(state, kind, app_version)
}

/// Comme `create`, pour qui tient déjà le verrou des fichiers.
fn create_unlocked(
    state: &AppState,
    kind: Kind,
    app_version: &str,
) -> Result<BackupFile, AppError> {
    let data = state.data_dir()?;
    let folder = prepare_folder(data)?;
    let work = folder.join(WORK_FILE);
    let manifest = state
        .with_db(|connection, _| archive::snapshot(connection, &work, kind.code(), app_version));
    finish(data, &folder, &work, manifest, kind)
}

/// Comme `create`, avec une connexion déjà en main : pendant un import
/// (voir restore.rs), qui tient déjà le verrou des fichiers et la base.
pub fn create_from(
    connection: &Connection,
    data: &DataDir,
    kind: Kind,
    app_version: &str,
) -> Result<BackupFile, AppError> {
    let folder = prepare_folder(data)?;
    let work = folder.join(WORK_FILE);
    let manifest = archive::snapshot(connection, &work, kind.code(), app_version);
    finish(data, &folder, &work, manifest, kind)
}

/// Crée le dossier des sauvegardes si besoin, et efface les fichiers
/// temporaires d'une sauvegarde interrompue (Penderie fermée en pleine
/// sauvegarde, par exemple).
fn prepare_folder(data: &DataDir) -> Result<PathBuf, AppError> {
    let folder = data.backups_dir();
    fs::create_dir_all(&folder)?;
    if let Ok(entries) = fs::read_dir(&folder) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .ends_with(TEMPORARY_SUFFIX)
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    Ok(folder)
}

/// Écrit le zip d'une sauvegarde à partir de la copie de la base.
fn finish(
    data: &DataDir,
    folder: &Path,
    work: &Path,
    manifest: Result<Manifest, AppError>,
    kind: Kind,
) -> Result<BackupFile, AppError> {
    let result = manifest.and_then(|manifest| {
        let stamp = stamp_of(&manifest.created_at);
        // Le premier nom libre (deux sauvegardes dans la même minute : « -2 »).
        let attempt = (1..)
            .find(|attempt| !folder.join(file_name(&stamp, kind, *attempt)).exists())
            .unwrap_or(1);
        let name = file_name(&stamp, kind, attempt);
        let size = archive::write(&folder.join(&name), &manifest, work, &data.photos_dir())?;
        Ok(BackupFile {
            created_at: parse_name(&name).map(|parsed| parsed.0).unwrap_or_default(),
            file_name: name,
            kind,
            size,
            attempt,
        })
    });
    let _ = fs::remove_file(work);
    result
}

/// Exporte toutes les données dans le fichier `destination` (un .zip que tu
/// as choisi). Même contenu qu'une sauvegarde. Renvoie sa taille.
pub fn export_to(state: &AppState, destination: &Path, app_version: &str) -> Result<u64, AppError> {
    let _files = state.lock_files();
    let data = state.data_dir()?;
    let folder = prepare_folder(data)?;
    let work = folder.join(WORK_FILE);
    let result = state
        .with_db(|connection, _| archive::snapshot(connection, &work, "export", app_version))
        .and_then(|manifest| archive::write(destination, &manifest, &work, &data.photos_dir()));
    let _ = fs::remove_file(&work);
    result
}

// ---------------------------------------------------------------------------
// Lister, effacer
// ---------------------------------------------------------------------------

/// Tout ce que l'écran « Tes données » affiche au sujet des sauvegardes.
/// Marche aussi quand la base est illisible (écran d'erreur au démarrage).
pub fn overview(state: &AppState, backups: &Backups) -> Result<BackupOverview, AppError> {
    let data = state.data_dir()?;
    let folder = data.backups_dir();
    let (enabled, keep) = state
        .with_db(|connection, _| {
            Ok((
                settings::backup_enabled(connection)?,
                settings::backup_keep(connection)?,
            ))
        })
        .unwrap_or((true, settings::BACKUP_KEEP_DEFAULT));
    Ok(BackupOverview {
        folder: folder.to_string_lossy().into_owned(),
        enabled,
        keep,
        keep_choices: settings::BACKUP_KEEP_CHOICES.to_vec(),
        backups: list(&folder)?,
        data_size: data_size(data),
        last_error: backups.last_error(),
    })
}

/// Les sauvegardes du dossier, de la plus récente à la plus ancienne.
/// Les autres fichiers (que tu y aurais copiés, par exemple) sont ignorés.
pub fn list(folder: &Path) -> Result<Vec<BackupFile>, AppError> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut backups = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let Some((created_at, kind, attempt)) = parse_name(&name) else {
            continue;
        };
        let metadata = entry.metadata()?;
        if metadata.is_file() {
            // L'heure d'écriture du fichier, à la seconde près ou mieux.
            let written = metadata.modified().ok();
            let backup = BackupFile {
                file_name: name,
                kind,
                created_at,
                size: metadata.len(),
                attempt,
            };
            backups.push((backup, written));
        }
    }
    // Les plus récentes d'abord. Le nom ne donne que la minute : deux
    // sauvegardes de la même minute (une automatique, puis une « avant un
    // import », par exemple) sont départagées par l'heure d'écriture du
    // fichier, puis par leur numéro (« -2 » a été faite après la première).
    backups.sort_by(|(a, a_written), (b, b_written)| {
        (&b.created_at, b_written, b.attempt, &b.file_name).cmp(&(
            &a.created_at,
            a_written,
            a.attempt,
            &a.file_name,
        ))
    });
    Ok(backups.into_iter().map(|(backup, _)| backup).collect())
}

/// Efface une sauvegarde (bouton « Supprimer »).
pub fn delete(state: &AppState, file_name: &str) -> Result<(), AppError> {
    let path = path_of(state.data_dir()?, file_name)?;
    let _files = state.lock_files();
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()), // déjà effacée
        Err(error) => Err(error.into()),
    }
}

/// Le chemin d'une sauvegarde d'après son nom, après avoir vérifié que c'en
/// est bien une : jamais « ../data/penderie.db ».
pub fn path_of(data: &DataDir, file_name: &str) -> Result<PathBuf, AppError> {
    if parse_name(file_name).is_none() {
        return Err(AppError::Invalid(
            "Ce fichier n'est pas une sauvegarde de Penderie.".into(),
        ));
    }
    Ok(data.backups_dir().join(file_name))
}

/// La place prise par les données : la base et les photos.
fn data_size(data: &DataDir) -> u64 {
    let size = |path: &Path| {
        fs::metadata(path)
            .map(|metadata| metadata.len())
            .unwrap_or(0)
    };
    let photos: u64 = fs::read_dir(data.photos_dir())
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| entry.metadata().ok())
                .filter(|metadata| metadata.is_file())
                .map(|metadata| metadata.len())
                .sum()
        })
        .unwrap_or(0);
    size(&data.database_file()) + photos
}

// ---------------------------------------------------------------------------
// Les noms des fichiers
// ---------------------------------------------------------------------------

/// « 2026-12-15 09:30:12 » (heure de l'ordinateur) → « 2026-12-15-09h30 ».
pub fn stamp_of(date_time: &str) -> String {
    let part = |start: usize, end: usize| date_time.get(start..end).unwrap_or("00");
    format!("{}-{}h{}", part(0, 10), part(11, 13), part(14, 16))
}

/// La date et l'heure actuelles, pour un nom : « 2026-12-15-09h30 ».
pub fn stamp_now() -> Result<String, AppError> {
    Ok(stamp_of(&dates::local_now()?))
}

/// Le nom du fichier : « penderie-2026-12-15-09h30-auto.zip », avec « -2 »,
/// « -3 »… à la fin si ce nom est déjà pris.
fn file_name(stamp: &str, kind: Kind, attempt: u32) -> String {
    match attempt {
        1 => format!("penderie-{stamp}-{}.zip", kind.code()),
        _ => format!("penderie-{stamp}-{}-{attempt}.zip", kind.code()),
    }
}

/// Reconnaît un nom de sauvegarde. Renvoie sa date (« 2026-12-15 09:30 »),
/// sa sorte et son numéro (1, ou 2, 3… pour « -2 », « -3 »…).
fn parse_name(name: &str) -> Option<(String, Kind, u32)> {
    let rest = name.strip_prefix("penderie-")?.strip_suffix(".zip")?;
    // « 2026-12-15-09h30-auto » : la date, un tiret, l'heure, un tiret, la sorte.
    let (day, time, tail) = (rest.get(0..10)?, rest.get(11..16)?, rest.get(16..)?);
    if !dates::is_valid_day(day) || rest.get(10..11)? != "-" || !is_time(time) {
        return None;
    }
    let tail = tail.strip_prefix('-')?;
    for kind in Kind::ALL {
        let Some(after) = tail.strip_prefix(kind.code()) else {
            continue;
        };
        let attempt = match after.strip_prefix('-') {
            None if after.is_empty() => 1,
            Some(number) if !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) => {
                number.parse().ok()?
            }
            _ => continue,
        };
        return Some((
            format!("{day} {}:{}", &time[0..2], &time[3..5]),
            kind,
            attempt,
        ));
    }
    None
}

/// Vrai pour une heure écrite « 09h30 ».
fn is_time(time: &str) -> bool {
    let bytes = time.as_bytes();
    let digits = |start: usize, end: usize, max: u8| {
        time.get(start..end)
            .filter(|part| part.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|part| part.parse::<u8>().ok())
            .is_some_and(|number| number <= max)
    };
    bytes.len() == 5 && bytes[2] == b'h' && digits(0, 2, 23) && digits(3, 5, 59)
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Un dossier temporaire, propre à chaque test, avec des données ouvertes
    /// (et les vêtements d'exemple, comme au premier lancement).
    fn temp_state(test_name: &str) -> (PathBuf, AppState) {
        let folder = std::env::temp_dir().join(format!(
            "penderie-test-{}-backups-{test_name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let state = AppState::open_at(DataDir::new(folder.join("data")));
        assert!(state.is_available());
        (folder, state)
    }

    fn names(backups: &[BackupFile]) -> Vec<&str> {
        backups.iter().map(|b| b.file_name.as_str()).collect()
    }

    #[test]
    fn nomme_et_reconnait_les_sauvegardes() {
        assert_eq!(
            file_name("2026-12-15-09h30", Kind::Auto, 1),
            "penderie-2026-12-15-09h30-auto.zip"
        );
        assert_eq!(
            parse_name("penderie-2026-12-15-09h30-auto.zip"),
            Some(("2026-12-15 09:30".into(), Kind::Auto, 1))
        );
        assert_eq!(
            parse_name("penderie-2026-12-15-18h05-avant-import-2.zip"),
            Some(("2026-12-15 18:05".into(), Kind::BeforeImport, 2))
        );
        assert_eq!(
            parse_name("penderie-2026-12-15-18h05-manuelle.zip").map(|p| p.1),
            Some(Kind::Manual)
        );
        assert_eq!(stamp_of("2026-12-15 09:30:12"), "2026-12-15-09h30");
        // Tout le reste n'est pas une sauvegarde : jamais touché.
        for other in [
            "penderie-donnees-2026-12-15.zip",
            "penderie-2026-12-15-09h30-auto.zip.penderie-tmp",
            "penderie-2026-02-30-09h30-auto.zip",
            "penderie-2026-12-15-25h30-auto.zip",
            "penderie-2026-12-15-09h30-autre.zip",
            "penderie-2026-12-15-09h30-auto-.zip",
            "penderie-2026-12-15-09h30-auto-x.zip",
            "../penderie-2026-12-15-09h30-auto.zip",
            "vacances.zip",
        ] {
            assert_eq!(parse_name(other), None, "{other}");
        }
    }

    #[test]
    fn departage_deux_sauvegardes_de_la_meme_minute() {
        let folder = std::env::temp_dir().join(format!(
            "penderie-test-{}-backups-meme-minute",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let auto = "penderie-2026-12-16-08h57-auto.zip";
        let before_import = "penderie-2026-12-16-08h57-avant-import.zip";
        let earlier = "penderie-2026-12-16-08h56-manuelle.zip";
        for name in [auto, before_import, earlier] {
            fs::write(folder.join(name), b"z").unwrap();
        }
        let set_written = |name: &str, seconds_ago: u64| {
            let when = std::time::SystemTime::now() - Duration::from_secs(seconds_ago);
            fs::File::options()
                .write(true)
                .open(folder.join(name))
                .unwrap()
                .set_modified(when)
                .unwrap();
        };
        // L'automatique d'abord, puis celle d'avant un import : la plus
        // récente passe devant, quel que soit l'ordre des noms.
        set_written(earlier, 90);
        set_written(auto, 40);
        set_written(before_import, 10);
        assert_eq!(
            names(&list(&folder).unwrap()),
            [before_import, auto, earlier]
        );
        // Dans l'autre ordre.
        set_written(auto, 5);
        assert_eq!(
            names(&list(&folder).unwrap()),
            [auto, before_import, earlier]
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn une_sauvegarde_automatique_par_jour() {
        let backup = |name: &str| {
            let (created_at, kind, attempt) = parse_name(name).unwrap();
            BackupFile {
                file_name: name.into(),
                kind,
                created_at,
                size: 0,
                attempt,
            }
        };
        assert!(is_due(&[], "2026-12-15"));
        let yesterday = [backup("penderie-2026-12-14-23h59-auto.zip")];
        assert!(is_due(&yesterday, "2026-12-15"));
        let today = [backup("penderie-2026-12-15-00h01-auto.zip")];
        assert!(!is_due(&today, "2026-12-15"));
        // Une sauvegarde manuelle ne remplace pas l'automatique.
        let manual = [backup("penderie-2026-12-15-08h00-manuelle.zip")];
        assert!(is_due(&manual, "2026-12-15"));
    }

    #[test]
    fn garde_les_n_dernieres_sauvegardes_automatiques() {
        let folder = std::env::temp_dir().join(format!(
            "penderie-test-{}-backups-garder",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        for day in 10..=16 {
            fs::write(
                folder.join(format!("penderie-2026-12-{day}-09h00-auto.zip")),
                b"z",
            )
            .unwrap();
        }
        fs::write(folder.join("penderie-2026-12-01-09h00-manuelle.zip"), b"z").unwrap();
        fs::write(
            folder.join("penderie-2026-12-02-09h00-avant-import.zip"),
            b"z",
        )
        .unwrap();
        fs::write(folder.join("mes-photos.zip"), b"z").unwrap();

        let removed = prune(&folder, 5, "penderie-2026-12-16-09h00-auto.zip").unwrap();
        assert_eq!(removed, 2);
        assert_eq!(
            names(&list(&folder).unwrap()),
            [
                "penderie-2026-12-16-09h00-auto.zip",
                "penderie-2026-12-15-09h00-auto.zip",
                "penderie-2026-12-14-09h00-auto.zip",
                "penderie-2026-12-13-09h00-auto.zip",
                "penderie-2026-12-12-09h00-auto.zip",
                "penderie-2026-12-02-09h00-avant-import.zip",
                "penderie-2026-12-01-09h00-manuelle.zip",
            ]
        );
        // Un fichier qui n'est pas une sauvegarde n'est jamais touché.
        assert!(folder.join("mes-photos.zip").exists());

        // Horloge déréglée : la sauvegarde du jour porte une date ANCIENNE.
        // Elle est gardée quand même (ce sont les autres qui partent).
        fs::write(folder.join("penderie-2020-01-01-09h00-auto.zip"), b"z").unwrap();
        prune(&folder, 3, "penderie-2020-01-01-09h00-auto.zip").unwrap();
        let autos: Vec<String> = list(&folder)
            .unwrap()
            .into_iter()
            .filter(|b| b.kind == Kind::Auto)
            .map(|b| b.file_name)
            .collect();
        assert_eq!(
            autos,
            [
                "penderie-2026-12-16-09h00-auto.zip",
                "penderie-2026-12-15-09h00-auto.zip",
                "penderie-2020-01-01-09h00-auto.zip",
            ]
        );
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn sauvegarde_automatique_au_demarrage() {
        let (folder, state) = temp_state("auto");
        let backups = Backups::default();

        // Première fois : une sauvegarde est faite…
        let made = run_automatic(&state, &backups, "0.6.0").unwrap();
        let made = made.expect("une sauvegarde");
        assert_eq!(made.kind, Kind::Auto);
        assert!(made.size > 0);
        // … mais pas deux le même jour.
        assert!(run_automatic(&state, &backups, "0.6.0").unwrap().is_none());

        // Un fichier temporaire oublié est effacé à la sauvegarde suivante.
        let backups_dir = folder.join("sauvegardes");
        fs::write(backups_dir.join("vieux.zip.penderie-tmp"), b"x").unwrap();
        let manual = create(&state, Kind::Manual, "0.6.0").unwrap();
        assert!(!backups_dir.join("vieux.zip.penderie-tmp").exists());
        assert!(!backups_dir.join(WORK_FILE).exists());
        assert_eq!(list(&backups_dir).unwrap().len(), 2);

        // Le contenu est complet : la base et les photos d'exemple.
        let target = folder.join("controle");
        let extracted = archive::extract(
            &backups_dir.join(&manual.file_name),
            &target,
            &archive::Limits::DEFAULT,
        )
        .unwrap();
        assert_eq!(extracted.manifest.unwrap().kind, "manuelle");
        assert!(extracted.photos >= 13);

        // Désactivée : plus rien, même un autre jour.
        state
            .with_db(|connection, _| settings::set(connection, "backup_enabled", "off"))
            .unwrap();
        fs::remove_file(backups_dir.join(&made.file_name)).unwrap();
        assert!(run_automatic(&state, &backups, "0.6.0").unwrap().is_none());

        // L'aperçu pour l'écran « Tes données ».
        let overview = overview(&state, &backups).unwrap();
        assert!(!overview.enabled);
        assert_eq!(overview.keep, settings::BACKUP_KEEP_DEFAULT);
        assert_eq!(names(&overview.backups), [manual.file_name.as_str()]);
        assert!(overview.data_size > 0);
        assert_eq!(overview.last_error, None);

        // Effacer : seulement une vraie sauvegarde.
        assert!(delete(&state, "../data/penderie.db").is_err());
        delete(&state, &manual.file_name).unwrap();
        assert!(list(&backups_dir).unwrap().is_empty());
        drop(state);
        fs::remove_dir_all(&folder).unwrap();
    }
}
