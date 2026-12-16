//! L'export d'un look en image PNG, pour le partager.
//!
//! L'image est dessinée par l'interface (voir src/lib/lookImage.ts) avec les
//! photos des vêtements, que Rust lui envoie en octets (`garment_photo`).
//! Rust vérifie ensuite que c'est bien un PNG, demande où l'enregistrer
//! (fenêtre « Enregistrer sous », voir file_dialog.rs) et écrit le fichier.
//!
//! Rien ne quitte l'ordinateur : c'est toi qui envoies le fichier ensuite,
//! avec l'application de ton choix.

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension};

use crate::error::AppError;
use crate::garments;
use crate::text;

/// Les 8 premiers octets de tout fichier PNG (sa « signature »).
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Taille maximale d'une image exportée : 40 Mo, très large (l'image d'un
/// look pèse d'habitude 1 à 3 Mo).
const IMAGE_MAX_BYTES: usize = 40 * 1024 * 1024;

/// Le dossier de la dernière image exportée, gardé tant que l'application est
/// ouverte : la fenêtre « Enregistrer sous » s'y rouvre la fois suivante, et
/// le bouton « Ouvrir le dossier » y mène.
#[derive(Default)]
pub struct Exports {
    last_folder: Mutex<Option<PathBuf>>,
}

impl Exports {
    pub fn last_folder(&self) -> Option<PathBuf> {
        self.last_folder
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Retient le dossier d'un fichier qui vient d'être écrit.
    pub fn remember(&self, file: &Path) {
        if let Some(folder) = file.parent() {
            *self
                .last_folder
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(folder.to_path_buf());
        }
    }
}

/// Les octets de la photo d'un vêtement, pour dessiner l'image d'un look.
///
/// Pourquoi ne pas réutiliser l'adresse de la photo affichée à l'écran ? Le
/// navigateur interdit de faire un fichier d'un dessin qui contient des images
/// venues d'une autre « origine » (le protocole asset en est une). Des octets
/// envoyés par Rust, eux, appartiennent à la page.
pub fn garment_photo(
    connection: &Connection,
    photos_dir: &Path,
    garment_id: i64,
) -> Result<Vec<u8>, AppError> {
    let photo_file: Option<String> = connection
        .query_row(
            "SELECT photo_file FROM garments WHERE id = ?1",
            [garment_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(AppError::NotFound)?;
    let file_name =
        photo_file.ok_or_else(|| AppError::Invalid("Ce vêtement n'a pas de photo.".into()))?;
    // Seulement un fichier DU dossier des photos (jamais « ../penderie.db »).
    if !garments::is_plain_file_name(&file_name) {
        return Err(AppError::Invalid("Le nom de la photo est invalide.".into()));
    }
    Ok(std::fs::read(photos_dir.join(file_name))?)
}

/// Vérifie que les octets reçus sont bien une image PNG d'un poids raisonnable.
pub fn check_png(bytes: &[u8]) -> Result<(), AppError> {
    if bytes.len() > IMAGE_MAX_BYTES {
        return Err(AppError::Invalid(
            "L'image est trop lourde pour être enregistrée.".into(),
        ));
    }
    if !bytes.starts_with(&PNG_SIGNATURE) {
        return Err(AppError::Invalid(
            "L'image reçue n'est pas un PNG valide.".into(),
        ));
    }
    Ok(())
}

/// Le nom de fichier proposé pour l'image d'un look :
/// « Dîner en ville » donne « look-diner-en-ville.png ».
pub fn look_file_name(look_name: &str) -> String {
    let slug = text::slug_or(look_name, 40, "");
    if slug.is_empty() {
        "look.png".to_string()
    } else {
        format!("look-{slug}.png")
    }
}

/// Si le nom choisi ne finit pas par la bonne extension (« mon look » au
/// lieu de « mon look.png »), l'ajoute : sans elle, le fichier ne s'ouvrirait
/// pas d'un double-clic. `extension` : « png » pour une image, « zip » pour
/// l'export des données.
///
/// Si un fichier porte déjà ce nouveau nom, on refuse : la fenêtre
/// « Enregistrer sous » n'a demandé de confirmation que pour le nom tapé.
pub fn with_extension(path: PathBuf, extension: &str) -> Result<PathBuf, AppError> {
    let has_extension = path
        .extension()
        .is_some_and(|current| current.eq_ignore_ascii_case(extension));
    if has_extension {
        return Ok(path);
    }
    let mut file_name: OsString = path
        .file_name()
        .ok_or_else(|| AppError::Invalid("Ce nom de fichier est invalide.".into()))?
        .to_os_string();
    file_name.push(format!(".{extension}"));
    let with_extension = path.with_file_name(&file_name);
    if with_extension.exists() {
        return Err(AppError::Invalid(format!(
            "Un fichier « {} » existe déjà : choisis un autre nom.",
            file_name.to_string_lossy()
        )));
    }
    Ok(with_extension)
}

/// Écrit le fichier sans jamais laisser d'image à moitié écrite : d'abord
/// dans un fichier temporaire à côté, puis on le renomme, en une seule fois.
/// Si quelque chose échoue (disque plein…), le fichier temporaire est effacé.
pub fn write_file(path: &Path, bytes: &[u8]) -> Result<(), AppError> {
    let mut temporary_name: OsString = path
        .file_name()
        .ok_or_else(|| AppError::Invalid("Ce nom de fichier est invalide.".into()))?
        .to_os_string();
    temporary_name.push(".penderie-tmp");
    let temporary = path.with_file_name(temporary_name);

    let result = std::fs::write(&temporary, bytes).and_then(|()| std::fs::rename(&temporary, path));
    if let Err(error) = result {
        let _ = std::fs::remove_file(&temporary);
        return Err(write_error(&error));
    }
    Ok(())
}

/// Un message clair quand l'image n'a pas pu être écrite.
fn write_error(error: &std::io::Error) -> AppError {
    let reason = match error.kind() {
        ErrorKind::StorageFull => {
            "le disque est plein. Libère de la place, ou choisis un autre emplacement"
        }
        ErrorKind::PermissionDenied => {
            "accès refusé. Le dossier est peut-être protégé, ou le fichier ouvert dans \
             une autre application : choisis un autre dossier ou un autre nom"
        }
        ErrorKind::ReadOnlyFilesystem => "ce disque est en lecture seule",
        ErrorKind::NotFound => "ce dossier n'existe plus",
        _ => return AppError::Invalid(format!("L'image n'a pas pu être enregistrée ({error}).")),
    };
    AppError::Invalid(format!("L'image n'a pas pu être enregistrée : {reason}."))
}

// ---------------------------------------------------------------------------
// Tests automatiques : `cargo test` (dans src-tauri)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::garments::GarmentInput;
    use rusqlite::params;

    /// Un dossier temporaire, propre à chaque test.
    fn temp_folder(test_name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!(
            "penderie-test-{}-export-{test_name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// Une vraie petite image PNG (2 × 2 pixels).
    fn tiny_png() -> Vec<u8> {
        let mut bytes = Vec::new();
        image::RgbaImage::new(2, 2)
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .unwrap();
        bytes
    }

    #[test]
    fn reconnait_une_image_png() {
        assert!(check_png(&tiny_png()).is_ok());
        assert!(check_png(b"GIF89a, pas un PNG").is_err());
        assert!(check_png(&[]).is_err());
    }

    #[test]
    fn propose_un_nom_de_fichier() {
        assert_eq!(look_file_name("Bureau chic"), "look-bureau-chic.png");
        assert_eq!(look_file_name("Dîner en ville"), "look-diner-en-ville.png");
        assert_eq!(look_file_name("???"), "look.png");
    }

    #[test]
    fn ajoute_l_extension_png() {
        let folder = temp_folder("extension");
        let png = |name: &str| with_extension(folder.join(name), "png").unwrap();
        assert_eq!(png("mon look"), folder.join("mon look.png"));
        assert_eq!(png("Look.PNG"), folder.join("Look.PNG")); // déjà la bonne extension
        assert_eq!(png("photo.jpg"), folder.join("photo.jpg.png"));
        // « pris.png » existe : taper « pris » ne doit pas l'écraser sans prévenir.
        std::fs::write(folder.join("pris.png"), b"ancien").unwrap();
        assert!(matches!(
            with_extension(folder.join("pris"), "png"),
            Err(AppError::Invalid(_))
        ));
        // Pareil pour l'export des données, en « .zip ».
        assert_eq!(
            with_extension(folder.join("mes donnees"), "zip").unwrap(),
            folder.join("mes donnees.zip")
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn ecrit_l_image_en_entier() {
        let folder = temp_folder("ecrire");
        let path = folder.join("look.png");
        write_file(&path, &tiny_png()).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), tiny_png());
        // Remplacer un fichier existant (confirmé dans « Enregistrer sous ») marche aussi.
        write_file(&path, b"nouveau").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"nouveau");
        // Aucun fichier temporaire ne traîne.
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);

        // Un dossier qui n'existe pas : un message clair, et rien d'écrit.
        let missing = folder.join("disparu").join("look.png");
        match write_file(&missing, b"x") {
            Err(AppError::Invalid(message)) => assert!(message.contains("n'existe plus")),
            other => panic!("erreur attendue, obtenu {other:?}"),
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn envoie_seulement_les_photos_du_dossier() {
        let connection = db::open_in_memory().unwrap();
        let photos = temp_folder("photos");
        std::fs::write(photos.join("pull.png"), tiny_png()).unwrap();
        let input = GarmentInput {
            name: "Pull".into(),
            category: "top".into(),
            brand: None,
            color_name: "Noir".into(),
            color_hex: "#1E1E1E".into(),
            seasons: vec![],
            tags: vec![],
        };
        let with_photo = garments::create(&connection, &input, Some("pull.png")).unwrap();
        let without_photo = garments::create(&connection, &input, None).unwrap();
        let suspicious = garments::create(&connection, &input, Some("x.png")).unwrap();
        connection
            .execute(
                "UPDATE garments SET photo_file = ?1 WHERE id = ?2",
                params!["../penderie.db", suspicious],
            )
            .unwrap();

        assert_eq!(
            garment_photo(&connection, &photos, with_photo).unwrap(),
            tiny_png()
        );
        assert!(garment_photo(&connection, &photos, without_photo).is_err());
        assert!(matches!(
            garment_photo(&connection, &photos, suspicious),
            Err(AppError::Invalid(_))
        ));
        assert!(matches!(
            garment_photo(&connection, &photos, 999),
            Err(AppError::NotFound)
        ));
        std::fs::remove_dir_all(&photos).unwrap();
    }
}
