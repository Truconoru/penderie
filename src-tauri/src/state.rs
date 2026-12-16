//! L'« état » de l'application : l'emplacement des données et la connexion
//! à la base, partagés par toutes les commandes.

use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use crate::data_dir::{self, DataDir};
use crate::db;
use crate::error::AppError;
use crate::restore;
use crate::samples;

pub struct AppState {
    /// Le dossier des données (absent seulement si le système ne l'a pas fourni).
    pub data: Option<DataDir>,
    /// La connexion à la base. Le `Mutex` (« verrou ») garantit qu'une seule
    /// commande à la fois utilise la base. `None` si l'ouverture a échoué.
    connection: Mutex<Option<Connection>>,
    /// Le problème rencontré à l'ouverture des données, s'il y en a eu un.
    problem: Mutex<Option<StartupProblem>>,
    /// Un deuxième verrou, pour les opérations qui touchent à TOUT le dossier
    /// des données (sauvegarde, export, import) : une seule à la fois, sinon
    /// un import pourrait remplacer le dossier pendant qu'une sauvegarde le lit.
    files: Mutex<()>,
}

/// Le problème rencontré à l'ouverture des données.
#[derive(Debug, Clone)]
pub struct StartupProblem {
    /// Le message affiché (en français).
    pub message: String,
    /// Vrai si les données semblent abîmées : restaurer une sauvegarde peut
    /// alors tout réparer (voir l'écran d'erreur au démarrage).
    pub restorable: bool,
}

impl StartupProblem {
    pub fn from_error(error: &AppError) -> StartupProblem {
        StartupProblem {
            message: error.to_string(),
            restorable: error.is_damaged_data(),
        }
    }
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
                return AppState::new(
                    None,
                    Err(StartupProblem {
                        message: format!("Dossier des données introuvable ({error})."),
                        restorable: false,
                    }),
                )
            }
        };
        let state = AppState::open_at(DataDir::new(data_dir::default_root(&base)));
        state.allow_photos(app);
        state
    }

    /// Ouvre les données d'un dossier précis (utilisé aussi par les tests).
    pub fn open_at(data: DataDir) -> AppState {
        // Un import interrompu (coupure de courant…) a pu laisser des traces.
        restore::recover_interrupted_import(&data);
        let opened = open_database(&data).map_err(|error| StartupProblem::from_error(&error));
        AppState::new(Some(data), opened)
    }

    fn new(data: Option<DataDir>, opened: Result<Connection, StartupProblem>) -> AppState {
        let (connection, problem) = match opened {
            Ok(connection) => (Some(connection), None),
            Err(problem) => (None, Some(problem)),
        };
        AppState {
            data,
            connection: Mutex::new(connection),
            problem: Mutex::new(problem),
            files: Mutex::new(()),
        }
    }

    /// Autorise l'interface à afficher les images du dossier photos, et
    /// SEULEMENT celles-là (pas le reste du disque). Appelée au démarrage,
    /// et après un import qui a réparé des données illisibles.
    pub fn allow_photos(&self, app: &AppHandle) {
        if !self.is_available() {
            return;
        }
        if let Some(data) = &self.data {
            if let Err(error) = app
                .asset_protocol_scope()
                .allow_directory(data.photos_dir(), false)
            {
                eprintln!("Les photos ne pourront pas être affichées : {error}");
            }
        }
    }

    /// Vrai si les données sont ouvertes et utilisables.
    pub fn is_available(&self) -> bool {
        self.lock_connection().is_some()
    }

    /// Le problème rencontré à l'ouverture des données, s'il y en a un.
    pub fn problem(&self) -> Option<StartupProblem> {
        lock(&self.problem).clone()
    }

    pub fn set_problem(&self, problem: Option<StartupProblem>) {
        *lock(&self.problem) = problem;
    }

    /// Le dossier des données.
    pub fn data_dir(&self) -> Result<&DataDir, AppError> {
        self.data.as_ref().ok_or_else(|| self.unavailable())
    }

    /// Prend le verrou des opérations sur tout le dossier des données.
    /// Il est rendu automatiquement à la fin de l'opération.
    pub fn lock_files(&self) -> MutexGuard<'_, ()> {
        lock(&self.files)
    }

    /// La connexion elle-même, pour la fermer et la remplacer pendant un
    /// import (voir restore.rs). Les commandes ordinaires passent par `with_db`.
    pub fn lock_connection(&self) -> MutexGuard<'_, Option<Connection>> {
        lock(&self.connection)
    }

    /// Donne accès à la base (et au dossier des données) le temps d'une action.
    pub fn with_db<T>(
        &self,
        action: impl FnOnce(&Connection, &DataDir) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let guard = self.lock_connection();
        match (guard.as_ref(), self.data.as_ref()) {
            (Some(connection), Some(data)) => action(connection, data),
            _ => Err(self.unavailable()),
        }
    }

    fn unavailable(&self) -> AppError {
        AppError::Unavailable(self.problem().map(|p| p.message).unwrap_or_default())
    }
}

/// Prend un verrou. Si une commande précédente a planté en le tenant, on le
/// récupère quand même : la base, elle, reste cohérente grâce aux transactions.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Crée le dossier des données si besoin, puis ouvre la base.
pub fn open_database(data: &DataDir) -> Result<Connection, AppError> {
    data.create_all()?;
    let connection = db::open(&data.database_file())?;
    // Les exemples ne sont qu'un bonus : s'ils échouent, l'application démarre quand même.
    if let Err(error) = samples::load_on_first_launch(&connection, &data.photos_dir()) {
        eprintln!("Exemples non chargés : {error}");
    }
    Ok(connection)
}
