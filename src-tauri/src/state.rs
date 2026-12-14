//! L'« état » de l'application : l'emplacement des données et la connexion
//! à la base, partagés par toutes les commandes.

use std::sync::Mutex;

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use crate::data_dir::{self, DataDir};
use crate::db;
use crate::error::AppError;
use crate::samples;

pub struct AppState {
    /// Le dossier des données (absent seulement si le système ne l'a pas fourni).
    pub data: Option<DataDir>,
    /// La connexion à la base. Le `Mutex` (« verrou ») garantit qu'une seule
    /// commande à la fois utilise la base. `None` si l'ouverture a échoué.
    connection: Mutex<Option<Connection>>,
    /// Le problème rencontré au démarrage, s'il y en a eu un.
    pub startup_error: Option<String>,
}

impl AppState {
    /// Ouvre les données au démarrage.
    ///
    /// En cas de problème (disque plein, base abîmée…), l'application démarre
    /// quand même et affiche l'erreur, au lieu de se fermer sans explication.
    pub fn open(app: &AppHandle) -> AppState {
        let base = match app.path().local_data_dir() {
            Ok(base) => base,
            Err(error) => {
                return AppState::failed(
                    None,
                    format!("Dossier des données introuvable ({error})."),
                )
            }
        };
        let data = DataDir::new(data_dir::default_root(&base));

        match open_database(&data) {
            Ok(connection) => {
                // Autorise l'interface à afficher les images du dossier photos,
                // et SEULEMENT celles-là (pas le reste du disque).
                if let Err(error) = app
                    .asset_protocol_scope()
                    .allow_directory(data.photos_dir(), false)
                {
                    eprintln!("Les photos ne pourront pas être affichées : {error}");
                }
                AppState {
                    data: Some(data),
                    connection: Mutex::new(Some(connection)),
                    startup_error: None,
                }
            }
            Err(error) => AppState::failed(Some(data), error.to_string()),
        }
    }

    fn failed(data: Option<DataDir>, message: String) -> AppState {
        AppState {
            data,
            connection: Mutex::new(None),
            startup_error: Some(message),
        }
    }

    /// Donne accès à la base (et au dossier des données) le temps d'une action.
    pub fn with_db<T>(
        &self,
        action: impl FnOnce(&Connection, &DataDir) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        // Si une commande précédente a planté en tenant le verrou, on le
        // récupère quand même : la base, elle, reste cohérente grâce aux transactions.
        let guard = self
            .connection
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match (guard.as_ref(), self.data.as_ref()) {
            (Some(connection), Some(data)) => action(connection, data),
            _ => Err(AppError::Unavailable(
                self.startup_error.clone().unwrap_or_default(),
            )),
        }
    }
}

/// Crée le dossier des données si besoin, puis ouvre la base.
fn open_database(data: &DataDir) -> Result<Connection, AppError> {
    data.create_all()?;
    let connection = db::open(&data.database_file())?;
    // Les exemples ne sont qu'un bonus : s'ils échouent, l'application démarre quand même.
    if let Err(error) = samples::load_on_first_launch(&connection, &data.photos_dir()) {
        eprintln!("Exemples non chargés : {error}");
    }
    Ok(connection)
}
