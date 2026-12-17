//! Le format des sauvegardes et de l'export des données : un fichier .zip
//! ordinaire, que Windows, macOS et Linux savent ouvrir sans Penderie.
//!
//! Ce qu'il contient :
//! - `penderie-sauvegarde.json` : la fiche de l'archive (date, version de
//!   Penderie, nombre de vêtements…) ;
//! - `LISEZMOI.txt` : comment remettre ces données dans Penderie ;
//! - `data/penderie.db` : la base de données ;
//! - `data/photos/…` : les photos des vêtements.
//!
//! Décompressé, il redonne donc un dossier `data/` identique à celui de
//! l'application.
//!
//! Une archive s'écrit en deux temps (voir backups.rs) : `snapshot` fait une
//! copie de la base (un instant), puis `write` écrit le zip avec cette copie
//! et les photos (plus long, mais la base n'est plus occupée).
//!
//! À la lecture (`extract`), Penderie se méfie : un zip peut avoir été
//! abîmé, modifié, ou fabriqué exprès pour nuire.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, ErrorKind, Read, Seek, Write};
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

use crate::dates;
use crate::db;
use crate::error::AppError;

/// Le nom de la fiche de l'archive.
const MANIFEST_NAME: &str = "penderie-sauvegarde.json";
/// Le mot qui identifie une archive de Penderie dans sa fiche.
const FORMAT: &str = "penderie-sauvegarde";
/// La version du format : à augmenter si le contenu de l'archive change un jour.
const FORMAT_VERSION: u32 = 1;
const README_NAME: &str = "LISEZMOI.txt";
/// Les noms dans le dossier des données (voir data_dir.rs).
pub const DATABASE_NAME: &str = "penderie.db";
const PHOTOS_FOLDER: &str = "photos";
/// Les extensions des photos acceptées.
const PHOTO_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp"];
/// Ajouté au nom d'un fichier en cours d'écriture (voir `write`).
pub const TEMPORARY_SUFFIX: &str = ".penderie-tmp";
/// La fiche d'une archive est un petit texte : au-delà, ce n'est pas la nôtre.
const MANIFEST_MAX_BYTES: u64 = 64 * 1024;

/// Le mode d'emploi glissé dans chaque archive.
const README: &str = "\
Données de Penderie
===================

Ce fichier zip contient toutes les données de Penderie :
- data/penderie.db : la base de données (vêtements, tenues, planning,
  galerie, réglages) ;
- data/photos/ : les photos des vêtements ;
- penderie-sauvegarde.json : la fiche de cette sauvegarde (date, version).

Pour remettre ces données dans Penderie
---------------------------------------

Le plus simple : dans Penderie, clique sur « Données stockées sur ce PC »
(ou « sur ce Mac »), en bas du menu, puis sur « Importer un fichier zip… »
et choisis ce fichier. Attention : l'import REMPLACE les données actuelles
(Penderie en fait d'abord une copie de sécurité).

À la main : ferme Penderie, décompresse ce zip, puis remplace le dossier
« data » de Penderie par le dossier « data » du zip. Ce dossier est ici :
- Windows : %LOCALAPPDATA%\\Penderie\\data
- macOS : ~/Library/Application Support/Penderie/data
- Linux : ~/.local/share/penderie/data
";

/// La fiche d'une archive.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    /// Toujours « penderie-sauvegarde ».
    pub format: String,
    pub format_version: u32,
    /// La version de Penderie qui a écrit l'archive (ex. « 0.6.0 »).
    pub app_version: String,
    /// La version de la structure de la base (voir db.rs).
    pub schema_version: i64,
    /// Quand, à l'heure de l'ordinateur : « 2026-12-15 09:30:12 ».
    pub created_at: String,
    /// « auto », « manuelle », « avant-import » ou « export ».
    pub kind: String,
    /// Ce qu'elle contient.
    pub counts: DataCounts,
}

/// Ce que contiennent des données (affiché avant un import).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DataCounts {
    pub garments: i64,
    /// Parmi eux, les vêtements d'exemple.
    pub sample_garments: i64,
    pub looks: i64,
    pub moodboards: i64,
    /// Les jours du planning qui ont au moins une tenue.
    pub planned_days: i64,
    /// Les fichiers du dossier des photos.
    pub photos: i64,
}

/// Compte ce que contient la base (les photos sont comptées à part).
pub fn count(connection: &Connection) -> Result<DataCounts, AppError> {
    let number = |sql: &str| -> Result<i64, AppError> {
        Ok(connection.query_row(sql, [], |row| row.get(0))?)
    };
    Ok(DataCounts {
        garments: number("SELECT COUNT(*) FROM garments")?,
        sample_garments: number("SELECT COUNT(*) FROM garments WHERE is_sample = 1")?,
        looks: number("SELECT COUNT(*) FROM looks")?,
        moodboards: number("SELECT COUNT(*) FROM moodboards")?,
        planned_days: number("SELECT COUNT(DISTINCT day) FROM outfit_days")?,
        photos: 0,
    })
}

// ---------------------------------------------------------------------------
// Écrire une archive
// ---------------------------------------------------------------------------

/// Première étape, la seule qui a besoin de la base : une copie de la base
/// dans le fichier `copy` (qui ne doit pas exister), et la fiche de l'archive.
/// C'est rapide : la base ne contient que du texte (les photos sont à part).
pub fn snapshot(
    connection: &Connection,
    copy: &Path,
    kind: &str,
    app_version: &str,
) -> Result<Manifest, AppError> {
    let target = copy.to_str().ok_or_else(|| {
        AppError::Invalid(
            "Le chemin du dossier des sauvegardes contient des caractères \
             que Penderie ne sait pas gérer."
                .into(),
        )
    })?;
    // « VACUUM INTO » : SQLite écrit dans un autre fichier une copie complète
    // et cohérente de la base (jamais au milieu d'une modification).
    connection.execute("VACUUM INTO ?1", [target])?;
    Ok(Manifest {
        format: FORMAT.into(),
        format_version: FORMAT_VERSION,
        app_version: app_version.into(),
        schema_version: db::schema_version(connection)?,
        created_at: dates::local_now()?,
        kind: kind.into(),
        counts: count(connection)?,
    })
}

/// Deuxième étape : écrit l'archive `destination` avec la fiche, la copie
/// de la base (`database_copy`) et les photos de `photos_dir`.
/// Renvoie la taille du fichier écrit, en octets.
///
/// Comme pour l'image d'un look, tout est d'abord écrit dans un fichier
/// temporaire, renommé à la fin : jamais de zip à moitié écrit, même si le
/// disque se remplit en cours de route.
pub fn write(
    destination: &Path,
    manifest: &Manifest,
    database_copy: &Path,
    photos_dir: &Path,
) -> Result<u64, AppError> {
    let temporary = temporary_path(destination)?;
    let result = write_zip(&temporary, manifest, database_copy, photos_dir)
        .and_then(|()| fs::rename(&temporary, destination).map_err(write_error));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result?;
    Ok(fs::metadata(destination)?.len())
}

/// « penderie-donnees.zip » devient « penderie-donnees.zip.penderie-tmp ».
pub fn temporary_path(path: &Path) -> Result<PathBuf, AppError> {
    let mut name = path
        .file_name()
        .ok_or_else(|| AppError::Invalid("Ce nom de fichier est invalide.".into()))?
        .to_os_string();
    name.push(TEMPORARY_SUFFIX);
    Ok(path.with_file_name(name))
}

fn write_zip(
    path: &Path,
    manifest: &Manifest,
    database_copy: &Path,
    photos_dir: &Path,
) -> Result<(), AppError> {
    let photos = list_photos(photos_dir)?;
    let mut manifest = manifest.clone();
    manifest.counts.photos = photos.len() as i64;
    let manifest_json = serde_json::to_vec_pretty(&manifest).map_err(|error| {
        AppError::Invalid(format!(
            "La fiche de l'archive n'a pas pu être écrite ({error})."
        ))
    })?;

    // Les textes et la base sont compressés (« deflate ») ; les photos, déjà
    // compressées par leur format (PNG, JPEG), sont rangées telles quelles.
    let packed = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(zip_time(&manifest.created_at));
    let stored = packed.compression_method(CompressionMethod::Stored);

    let file = File::create(path).map_err(write_error)?;
    let mut zip = ZipWriter::new(BufWriter::new(file));
    zip.start_file(MANIFEST_NAME, packed)
        .map_err(zip_write_error)?;
    zip.write_all(&manifest_json).map_err(write_error)?;
    zip.start_file(README_NAME, packed)
        .map_err(zip_write_error)?;
    // Fins de ligne de Windows : le Bloc-notes, même ancien, les affiche bien.
    zip.write_all(README.replace('\n', "\r\n").as_bytes())
        .map_err(write_error)?;

    zip.add_directory("data/", packed)
        .map_err(zip_write_error)?;
    zip.start_file(format!("data/{DATABASE_NAME}"), packed)
        .map_err(zip_write_error)?;
    io::copy(&mut File::open(database_copy)?, &mut zip).map_err(write_error)?;

    zip.add_directory(format!("data/{PHOTOS_FOLDER}/"), packed)
        .map_err(zip_write_error)?;
    for name in &photos {
        let mut photo = match File::open(photos_dir.join(name)) {
            Ok(photo) => photo,
            // Supprimée entre-temps (un vêtement supprimé pendant la
            // sauvegarde) : il n'y a plus rien à copier.
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(AppError::File(error)),
        };
        zip.start_file(format!("data/{PHOTOS_FOLDER}/{name}"), stored)
            .map_err(zip_write_error)?;
        io::copy(&mut photo, &mut zip).map_err(write_error)?;
    }

    let mut writer = zip.finish().map_err(zip_write_error)?;
    writer.flush().map_err(write_error)?;
    // S'assure que tout est vraiment écrit sur le disque avant de renommer.
    writer.get_ref().sync_all().map_err(write_error)?;
    Ok(())
}

/// Les photos d'un dossier, triées par nom : seulement des fichiers au nom
/// sûr (voir `is_safe_photo_name`), donc pas les fichiers que le système
/// ajoute parfois (« Thumbs.db », « .DS_Store »…).
pub fn list_photos(photos_dir: &Path) -> Result<Vec<String>, AppError> {
    let entries = match fs::read_dir(photos_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue; // un dossier ou un raccourci
        }
        if let Ok(name) = entry.file_name().into_string() {
            if is_safe_photo_name(&name) {
                names.push(name);
            }
        }
    }
    names.sort();
    Ok(names)
}

/// La date des fichiers dans le zip : celle de l'archive (« 2026-12-15 09:30:12 »).
fn zip_time(created_at: &str) -> DateTime {
    let number =
        |start: usize, end: usize| -> Option<u16> { created_at.get(start..end)?.parse().ok() };
    let time = || -> Option<DateTime> {
        DateTime::from_date_and_time(
            number(0, 4)?,
            number(5, 7)? as u8,
            number(8, 10)? as u8,
            number(11, 13)? as u8,
            number(14, 16)? as u8,
            number(17, 19)? as u8,
        )
        .ok()
    };
    time().unwrap_or_default()
}

/// Un message clair quand le zip n'a pas pu être écrit.
fn write_error(error: io::Error) -> AppError {
    let reason = match error.kind() {
        ErrorKind::StorageFull => "le disque est plein. Libère de la place, puis réessaie",
        ErrorKind::PermissionDenied => {
            "accès refusé (dossier protégé, ou fichier ouvert dans une autre application)"
        }
        ErrorKind::ReadOnlyFilesystem => "ce disque est en lecture seule",
        ErrorKind::NotFound => "ce dossier n'existe plus",
        _ => return AppError::Invalid(format!("Le fichier zip n'a pas pu être écrit ({error}).")),
    };
    AppError::Invalid(format!("Le fichier zip n'a pas pu être écrit : {reason}."))
}

fn zip_write_error(error: ZipError) -> AppError {
    match error {
        ZipError::Io(error) => write_error(error),
        other => AppError::Invalid(format!("Le fichier zip n'a pas pu être écrit ({other}).")),
    }
}

// ---------------------------------------------------------------------------
// Lire une archive
// ---------------------------------------------------------------------------

/// Les limites à la lecture d'un zip. Un zip piégé peut annoncer quelques
/// kilo-octets et en contenir des milliards une fois décompressé (une
/// « bombe zip ») : on s'arrête bien avant de remplir le disque.
pub struct Limits {
    /// Nombre de fichiers dans le zip.
    pub entries: usize,
    pub database_bytes: u64,
    pub photo_bytes: u64,
    /// Tout ce qui est décompressé, ensemble.
    pub total_bytes: u64,
}

impl Limits {
    /// Des limites très larges : une garde-robe de 1 000 pièces, c'est une
    /// base de quelques Mo et des photos de moins de 2 Mo chacune.
    pub const DEFAULT: Limits = Limits {
        entries: 200_000,
        database_bytes: 1 << 30, // 1 Go
        photo_bytes: 100 << 20,  // 100 Mo
        total_bytes: 32 << 30,   // 32 Go
    };
}

/// Ce qu'on a trouvé dans un zip.
#[derive(Debug)]
pub struct Extracted {
    /// Sa fiche, s'il en a une (un zip fait à la main n'en a pas).
    pub manifest: Option<Manifest>,
    /// Le nombre de photos décompressées.
    pub photos: i64,
}

/// Décompresse la base et les photos d'une archive dans le dossier
/// `target`, créé ici (il ne doit pas exister).
///
/// Par prudence :
/// - seuls `penderie.db` et les photos du dossier `photos/` sont décompressés,
///   sous des noms vérifiés : le zip ne peut rien écrire ailleurs que dans
///   `target`, ni sous un nom dangereux. Le reste est ignoré ;
/// - la base peut être à la racine du zip ou dans un dossier (« data/ » dans
///   nos archives, n'importe quel nom dans un zip fait à la main) ;
/// - les tailles sont limitées (voir `Limits`).
pub fn extract(zip_path: &Path, target: &Path, limits: &Limits) -> Result<Extracted, AppError> {
    let file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(BufReader::new(file)).map_err(read_error)?;
    if archive.len() > limits.entries {
        return Err(AppError::Invalid(
            "Ce zip contient beaucoup trop de fichiers pour être une sauvegarde de Penderie."
                .into(),
        ));
    }

    // 1. Les fichiers du zip, avec leur chemin découpé en morceaux
    //    (« data/photos/pull.png » → « data », « photos », « pull.png »).
    let mut files: Vec<(usize, Vec<String>)> = Vec::new();
    for index in 0..archive.len() {
        let entry = archive.by_index_data(index).map_err(read_error)?;
        if entry.is_dir() || entry.is_symlink() {
            continue;
        }
        let Ok(name) = entry.name() else { continue };
        if let Some(parts) = split_path(&name) {
            files.push((index, parts));
        }
    }

    // 2. Où est la base ? Son dossier (« data » dans nos archives) est le
    //    point de départ : les photos sont dans son sous-dossier « photos ».
    let databases: Vec<&[String]> = files
        .iter()
        .map(|(_, parts)| parts.as_slice())
        .filter(|parts| parts.last().is_some_and(|name| name == DATABASE_NAME))
        .collect();
    let folder: Vec<String> = match databases.as_slice() {
        [] => {
            return Err(AppError::Invalid(
                "Ce zip ne contient pas de données Penderie : le fichier « penderie.db » \
                 est introuvable."
                    .into(),
            ))
        }
        [parts] => parts[..parts.len() - 1].to_vec(),
        _ => {
            return Err(AppError::Invalid(
                "Ce zip contient plusieurs bases de données Penderie : impossible de savoir \
                 laquelle importer."
                    .into(),
            ))
        }
    };

    // 3. Décompresse, en ne gardant que ce qui nous intéresse.
    fs::create_dir(target)?;
    fs::create_dir(target.join(PHOTOS_FOLDER))?;
    let mut extracted = Extracted {
        manifest: None,
        photos: 0,
    };
    let mut total: u64 = 0;
    for (index, parts) in &files {
        if is_manifest_of(parts, &folder) {
            extracted.manifest = read_manifest(&mut archive, *index);
            continue;
        }
        let Some(inside) = parts.strip_prefix(folder.as_slice()) else {
            continue; // en dehors du dossier des données : ignoré
        };
        // Le nom écrit sur le disque est fabriqué ici, jamais repris tel quel du zip.
        let (destination, limit, is_photo) = match inside {
            [name] if name == DATABASE_NAME => {
                (target.join(DATABASE_NAME), limits.database_bytes, false)
            }
            [photos, name] if photos == PHOTOS_FOLDER && is_safe_photo_name(name) => (
                target.join(PHOTOS_FOLDER).join(name),
                limits.photo_bytes,
                true,
            ),
            _ => continue, // un autre fichier : ignoré
        };
        let mut entry = archive.by_index(*index).map_err(read_error)?;
        let limit = limit.min(limits.total_bytes.saturating_sub(total));
        total += copy_limited(&mut entry, &destination, limit)?;
        if is_photo {
            extracted.photos += 1;
        }
    }
    Ok(extracted)
}

/// Découpe un chemin du zip en morceaux. Les zips faits sous Windows
/// utilisent parfois « \ » au lieu de « / ». Un chemin qui remonte d'un
/// dossier (« .. ») est refusé : un zip piégé ne sort pas de son dossier.
fn split_path(name: &str) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    for part in name.split(['/', '\\']) {
        match part {
            "" | "." => continue,
            ".." => return None,
            _ => parts.push(part.to_string()),
        }
    }
    (!parts.is_empty()).then_some(parts)
}

/// Vrai si `parts` est la fiche de l'archive : à côté du dossier des
/// données (nos archives), ou dedans.
fn is_manifest_of(parts: &[String], data_folder: &[String]) -> bool {
    let Some((name, folder)) = parts.split_last() else {
        return false;
    };
    let parent = data_folder.split_last().map(|(_, parent)| parent);
    name == MANIFEST_NAME && (folder == data_folder || Some(folder) == parent)
}

/// Lit la fiche de l'archive. Si elle est illisible, tant pis : elle ne sert
/// qu'à afficher la date et la version.
fn read_manifest<R: Read + Seek>(archive: &mut ZipArchive<R>, index: usize) -> Option<Manifest> {
    let entry = archive.by_index(index).ok()?;
    let mut text = String::new();
    entry
        .take(MANIFEST_MAX_BYTES)
        .read_to_string(&mut text)
        .ok()?;
    let manifest: Manifest = serde_json::from_str(&text).ok()?;
    (manifest.format == FORMAT).then_some(manifest)
}

/// Copie un fichier du zip dans `destination`, sans dépasser `limit` octets.
/// Renvoie le nombre d'octets copiés.
fn copy_limited(entry: &mut impl Read, destination: &Path, limit: u64) -> Result<u64, AppError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true) // jamais d'écrasement
        .open(destination)
        .map_err(|error| match error.kind() {
            // Deux fois le même nom (« Pull.png » et « pull.png » sous Windows).
            ErrorKind::AlreadyExists => AppError::Invalid(
                "Ce zip contient deux fois la même photo : il ne peut pas être importé.".into(),
            ),
            _ => extract_error(error),
        })?;
    // `take` : on ne lit pas un octet de plus que la limite (+ 1 pour savoir
    // si elle est dépassée).
    let copied = io::copy(&mut entry.take(limit + 1), &mut file).map_err(extract_error)?;
    if copied > limit {
        return Err(AppError::Invalid(
            "Ce zip contient des fichiers anormalement gros : il n'a pas été importé.".into(),
        ));
    }
    Ok(copied)
}

/// Un message clair quand un zip ne peut pas être lu.
fn read_error(error: ZipError) -> AppError {
    match error {
        ZipError::Io(error) => extract_error(error),
        ZipError::UnsupportedArchive(_)
        | ZipError::CompressionMethodNotSupported(_)
        | ZipError::InvalidPassword => AppError::Invalid(
            "Ce zip utilise une option que Penderie ne sait pas lire (mot de passe, ou \
             compression particulière). Décompresse-le, puis recompresse le dossier avec \
             ton ordinateur."
                .into(),
        ),
        _ => AppError::Invalid("Ce fichier n'est pas un zip valide, ou il est abîmé.".into()),
    }
}

fn extract_error(error: io::Error) -> AppError {
    match error.kind() {
        // Le zip vérifie chaque fichier (une « somme de contrôle ») : un octet
        // abîmé, et la lecture échoue.
        ErrorKind::InvalidData | ErrorKind::UnexpectedEof => AppError::Invalid(
            "Ce zip est abîmé : un de ses fichiers ne se lit pas correctement.".into(),
        ),
        _ => AppError::File(error),
    }
}

/// Vrai si `name` peut être le nom d'une photo de Penderie : lettres sans
/// accents, chiffres, « - », « _ » et « . », une extension d'image, et pas
/// un nom réservé de Windows (« CON », « NUL », « COM1 »…).
/// Les photos enregistrées par Penderie s'appellent par exemple
/// « pull-col-roule-20261214-153012.png » ou « exemple-jean-brut.png ».
pub fn is_safe_photo_name(name: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.');
    if name.is_empty() || name.len() > 200 || !name.bytes().all(allowed) || name.starts_with('.') {
        return false;
    }
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    let is_image = PHOTO_EXTENSIONS
        .iter()
        .any(|image| extension.eq_ignore_ascii_case(image));
    // Windows refuse ces noms, avec n'importe quelle extension (« CON.png »).
    let base = stem.split('.').next().unwrap_or(stem).to_ascii_uppercase();
    let reserved = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (base.len() == 4
            && (base.starts_with("COM") || base.starts_with("LPT"))
            && base.as_bytes()[3].is_ascii_digit());
    is_image && !stem.is_empty() && !reserved
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garments::{self, GarmentInput};
    use zip::write::SimpleFileOptions;

    /// Un dossier temporaire, propre à chaque test.
    fn temp_folder(test_name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!(
            "penderie-test-{}-archive-{test_name}",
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

    /// Fabrique un zip avec ces fichiers (nom → contenu).
    fn make_zip(path: &Path, files: &[(&str, &[u8])]) {
        let mut zip = ZipWriter::new(File::create(path).unwrap());
        for (name, content) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(content).unwrap();
        }
        zip.finish().unwrap();
    }

    /// Une petite base de Penderie, avec un vêtement.
    fn tiny_database(folder: &Path) -> Vec<u8> {
        let path = folder.join("source.db");
        let connection = db::open(&path).unwrap();
        garments::create(&connection, &garment("Pull"), Some("pull.png")).unwrap();
        drop(connection);
        fs::read(&path).unwrap()
    }

    #[test]
    fn ecrit_puis_relit_une_archive() {
        let folder = temp_folder("aller-retour");
        let photos = folder.join("photos");
        fs::create_dir_all(&photos).unwrap();
        fs::write(photos.join("pull.png"), b"photo du pull").unwrap();
        fs::write(photos.join("jean.jpg"), b"photo du jean").unwrap();
        // Des fichiers que le système ajoute parfois : pas des photos.
        fs::write(photos.join("Thumbs.db"), b"x").unwrap();
        fs::write(photos.join(".DS_Store"), b"x").unwrap();

        let connection = db::open(&folder.join("penderie.db")).unwrap();
        garments::create(&connection, &garment("Pull"), Some("pull.png")).unwrap();
        garments::create(&connection, &garment("Jean"), Some("jean.jpg")).unwrap();

        // Écrire : copie de la base, puis le zip.
        let copy = folder.join("copie.db");
        let manifest = snapshot(&connection, &copy, "export", "0.6.0").unwrap();
        assert_eq!(manifest.counts.garments, 2);
        let zip_path = folder.join("export.zip");
        let size = write(&zip_path, &manifest, &copy, &photos).unwrap();
        assert!(size > 0);
        assert!(!temporary_path(&zip_path).unwrap().exists());

        // Relire.
        let target = folder.join("import");
        let extracted = extract(&zip_path, &target, &Limits::DEFAULT).unwrap();
        assert_eq!(extracted.photos, 2);
        let manifest = extracted.manifest.expect("fiche lue");
        assert_eq!(manifest.app_version, "0.6.0");
        assert_eq!(manifest.counts.garments, 2);
        assert_eq!(manifest.counts.photos, 2);
        assert_eq!(
            fs::read(target.join("photos/pull.png")).unwrap(),
            b"photo du pull"
        );
        assert!(!target.join("photos/Thumbs.db").exists());
        let restored = Connection::open(target.join(DATABASE_NAME)).unwrap();
        assert_eq!(count(&restored).unwrap().garments, 2);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn accepte_un_zip_fait_a_la_main() {
        // Le dossier « data » compressé avec l'Explorateur Windows : pas de
        // fiche, et des « \ » dans les chemins.
        let folder = temp_folder("a-la-main");
        let database = tiny_database(&folder);
        let zip_path = folder.join("data.zip");
        make_zip(
            &zip_path,
            &[
                ("data\\penderie.db", &database),
                ("data\\photos\\pull.png", b"photo"),
            ],
        );
        let extracted = extract(&zip_path, &folder.join("import"), &Limits::DEFAULT).unwrap();
        assert!(extracted.manifest.is_none());
        assert_eq!(extracted.photos, 1);
        assert!(folder.join("import/photos/pull.png").exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn ignore_les_chemins_pieges() {
        let folder = temp_folder("pieges");
        let database = tiny_database(&folder);
        let zip_path = folder.join("piege.zip");
        make_zip(
            &zip_path,
            &[
                ("data/penderie.db", &database),
                ("data/photos/pull.png", b"photo"),
                // Tentatives de sortir du dossier, ou de noms dangereux.
                ("data/photos/../../evil.png", b"x"),
                ("../evil.png", b"x"),
                ("/etc/evil.png", b"x"),
                ("data/photos/CON.png", b"x"),
                ("data/photos/script.exe", b"x"),
                ("data/photos/sous-dossier/photo.png", b"x"),
                ("data/autre.txt", b"x"),
            ],
        );
        let target = folder.join("import");
        let extracted = extract(&zip_path, &target, &Limits::DEFAULT).unwrap();
        assert_eq!(extracted.photos, 1);
        // Rien n'a été écrit ailleurs que dans le dossier d'import.
        assert!(!folder.join("evil.png").exists());
        let mut written: Vec<String> = fs::read_dir(target.join("photos"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        written.sort();
        assert_eq!(written, ["pull.png"]);
        assert_eq!(fs::read_dir(&target).unwrap().count(), 2); // penderie.db + photos
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn refuse_les_zips_inutilisables() {
        let folder = temp_folder("inutilisables");
        let database = tiny_database(&folder);
        let message = |path: &Path, limits: &Limits| -> String {
            let target = folder.join("import");
            let _ = fs::remove_dir_all(&target);
            match extract(path, &target, limits) {
                Err(AppError::Invalid(message)) => message,
                other => panic!("erreur attendue, obtenu {other:?}"),
            }
        };

        // Pas un zip du tout.
        let not_zip = folder.join("pas-un-zip.zip");
        fs::write(&not_zip, b"Bonjour, je suis un texte.").unwrap();
        assert!(message(&not_zip, &Limits::DEFAULT).contains("pas un zip valide"));

        // Un zip sans base.
        let empty = folder.join("sans-base.zip");
        make_zip(&empty, &[("photos/pull.png", b"photo")]);
        assert!(message(&empty, &Limits::DEFAULT).contains("introuvable"));

        // Deux bases : laquelle prendre ?
        let two = folder.join("deux-bases.zip");
        make_zip(
            &two,
            &[("a/penderie.db", &database), ("b/penderie.db", &database)],
        );
        assert!(message(&two, &Limits::DEFAULT).contains("plusieurs"));

        // Un fichier trop gros (avec des limites minuscules pour le test).
        let big = folder.join("gros.zip");
        make_zip(
            &big,
            &[
                ("data/penderie.db", &database),
                ("data/photos/pull.png", &[0u8; 5000]),
            ],
        );
        let small = Limits {
            photo_bytes: 1000,
            ..Limits::DEFAULT
        };
        assert!(message(&big, &small).contains("anormalement gros"));
        let small_total = Limits {
            total_bytes: database.len() as u64 + 100,
            ..Limits::DEFAULT
        };
        assert!(message(&big, &small_total).contains("anormalement gros"));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn reconnait_les_noms_de_photos() {
        assert!(is_safe_photo_name("pull-col-roule-20261214-153012.png"));
        assert!(is_safe_photo_name("exemple-jean-brut.png"));
        assert!(is_safe_photo_name("Photo_1.JPG"));
        assert!(is_safe_photo_name("vetement.webp"));
        assert!(!is_safe_photo_name(""));
        assert!(!is_safe_photo_name(".png"));
        assert!(!is_safe_photo_name(".DS_Store"));
        assert!(!is_safe_photo_name("Thumbs.db"));
        assert!(!is_safe_photo_name("pull"));
        assert!(!is_safe_photo_name("pull.exe"));
        assert!(!is_safe_photo_name("../pull.png"));
        assert!(!is_safe_photo_name("dossier/pull.png"));
        assert!(!is_safe_photo_name("pull é.png"));
        assert!(!is_safe_photo_name("CON.png"));
        assert!(!is_safe_photo_name("nul.tar.png"));
        assert!(!is_safe_photo_name("com1.png"));
        assert!(is_safe_photo_name("console.png")); // commence par « con », mais permis
    }
}
