//! Les erreurs de Penderie, traduites en messages compréhensibles.
//!
//! Chaque fonction qui peut échouer renvoie un `Result<…, AppError>` :
//! soit un résultat, soit une erreur. Quand une erreur remonte jusqu'à
//! l'interface, elle devient une phrase en français (voir `Display` plus bas).

use std::fmt;
use std::io::ErrorKind;

use rusqlite::ErrorCode;
use serde::{Serialize, Serializer};

/// Les familles d'erreurs possibles.
#[derive(Debug)]
pub enum AppError {
    /// Erreur de la base de données SQLite.
    Database(rusqlite::Error),
    /// Erreur de fichier ou de dossier (disque plein, droits insuffisants…).
    File(std::io::Error),
    /// Donnée refusée, avec l'explication à afficher (ex. « Le nom est obligatoire. »).
    Invalid(String),
    /// Élément introuvable (par exemple supprimé entre-temps).
    NotFound,
    /// La base a été créée par une version plus récente de Penderie.
    DatabaseTooNew,
    /// Les données n'ont pas pu être ouvertes au démarrage.
    Unavailable(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Database(error) => f.write_str(&database_message(error)),
            AppError::File(error) => f.write_str(&file_message(error)),
            AppError::Invalid(message) => f.write_str(message),
            AppError::NotFound => {
                f.write_str("Cet élément n'existe plus (il a peut-être été supprimé).")
            }
            AppError::DatabaseTooNew => f.write_str(
                "Ces données ont été créées par une version plus récente de Penderie. \
                 Installe la dernière version de l'application.",
            ),
            AppError::Unavailable(reason) => {
                write!(
                    f,
                    "Les données de Penderie ne sont pas disponibles. {reason}"
                )
            }
        }
    }
}

impl AppError {
    /// Vrai si l'erreur vient de données abîmées ou illisibles, et pas du
    /// disque, des droits ou d'une application trop ancienne : restaurer une
    /// sauvegarde peut alors tout réparer (voir l'écran d'erreur au démarrage).
    pub fn is_damaged_data(&self) -> bool {
        match self {
            AppError::Database(rusqlite::Error::SqliteFailure(failure, _)) => matches!(
                failure.code,
                // `Unknown` : l'erreur SQL générale (ex. « table introuvable »),
                // quand la base n'a pas la forme attendue.
                ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase | ErrorCode::Unknown
            ),
            _ => false,
        }
    }
}

/// Message pour une erreur SQLite, selon sa cause.
fn database_message(error: &rusqlite::Error) -> String {
    if let rusqlite::Error::SqliteFailure(failure, _) = error {
        let message = match failure.code {
            ErrorCode::DiskFull => Some("Le disque est plein : libère de la place, puis réessaie."),
            ErrorCode::ReadOnly | ErrorCode::CannotOpen | ErrorCode::PermissionDenied => {
                Some("Impossible d'écrire dans le dossier des données (droits insuffisants ?).")
            }
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => Some(
                "La base de données est occupée : Penderie est peut-être ouverte deux fois. \
                 Ferme l'autre fenêtre, puis réessaie.",
            ),
            ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase => {
                Some("Le fichier de la base de données est abîmé. Restaure une sauvegarde.")
            }
            _ => None,
        };
        if let Some(message) = message {
            return message.to_string();
        }
    }
    format!("Erreur de la base de données : {error}")
}

/// Message pour une erreur de fichier, selon sa cause.
fn file_message(error: &std::io::Error) -> String {
    match error.kind() {
        ErrorKind::StorageFull => "Le disque est plein : libère de la place, puis réessaie.".into(),
        ErrorKind::PermissionDenied => "Accès refusé à un fichier du dossier des données.".into(),
        ErrorKind::NotFound => "Un fichier est introuvable.".into(),
        _ => format!("Erreur de fichier : {error}"),
    }
}

impl std::error::Error for AppError {}

// Les lignes `From` permettent d'utiliser `?` : une erreur SQLite ou de fichier
// est automatiquement rangée dans la bonne famille d'AppError.
impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        AppError::Database(error)
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        AppError::File(error)
    }
}

// Pour l'interface, une erreur est simplement envoyée sous forme de phrase.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
