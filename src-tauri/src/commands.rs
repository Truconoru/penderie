//! Les « commandes » : les fonctions Rust que l'interface a le droit d'appeler,
//! avec `invoke("nom_de_la_commande", { paramètres })` (voir src/lib/api.ts).
//!
//! La plupart sont `async` : Tauri les exécute alors en arrière-plan, sans
//! figer la fenêtre pendant qu'elles travaillent. Elles renvoient un
//! `Result` : soit la réponse, soit une erreur (une phrase en français).

use std::collections::HashMap;
use std::path::Path;

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::colors::{self, NamedColor};
use crate::error::AppError;
use crate::garments::{self, Garment, GarmentInput};
use crate::reference_data::{self, Category, Season};
use crate::samples;
use crate::settings;
use crate::state::AppState;

/// Informations générales, affichées dans la fenêtre « Tes données ».
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    app_name: String,
    version: String,
    /// "windows", "macos" ou "linux".
    os: String,
    /// Le chemin complet du dossier des données.
    data_dir: Option<String>,
    /// Le problème rencontré au démarrage, s'il y en a eu un.
    startup_error: Option<String>,
}

#[tauri::command]
pub fn app_info(app: AppHandle, state: State<'_, AppState>) -> AppInfo {
    let package = app.package_info();
    AppInfo {
        app_name: package.name.clone(),
        version: package.version.to_string(),
        os: std::env::consts::OS.to_string(),
        data_dir: state
            .data
            .as_ref()
            .map(|data| data.root.to_string_lossy().into_owned()),
        startup_error: state.startup_error.clone(),
    }
}

#[tauri::command]
pub async fn list_categories(state: State<'_, AppState>) -> Result<Vec<Category>, AppError> {
    state.with_db(|connection, _| reference_data::categories(connection))
}

#[tauri::command]
pub async fn list_seasons(state: State<'_, AppState>) -> Result<Vec<Season>, AppError> {
    state.with_db(|connection, _| reference_data::seasons(connection))
}

#[tauri::command]
pub fn color_palette() -> Vec<NamedColor> {
    colors::PALETTE.to_vec()
}

/// La liste des vêtements, éventuellement filtrée par une recherche.
#[tauri::command]
pub async fn list_garments(
    state: State<'_, AppState>,
    query: Option<String>,
) -> Result<Vec<Garment>, AppError> {
    state.with_db(|connection, data| {
        garments::list(connection, &data.photos_dir(), query.as_deref())
    })
}

#[tauri::command]
pub async fn get_garment(state: State<'_, AppState>, id: i64) -> Result<Garment, AppError> {
    state.with_db(|connection, data| garments::get(connection, &data.photos_dir(), id))
}

/// Enregistre les modifications d'une fiche et renvoie la fiche à jour.
#[tauri::command]
pub async fn update_garment(
    state: State<'_, AppState>,
    id: i64,
    input: GarmentInput,
) -> Result<Garment, AppError> {
    state.with_db(|connection, data| {
        garments::update(connection, id, &input)?;
        garments::get(connection, &data.photos_dir(), id)
    })
}

#[tauri::command]
pub async fn delete_garment(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.with_db(|connection, data| garments::delete(connection, &data.photos_dir(), id))
}

#[tauri::command]
pub async fn load_samples(state: State<'_, AppState>) -> Result<usize, AppError> {
    state.with_db(|connection, data| samples::load(connection, &data.photos_dir()))
}

#[tauri::command]
pub async fn remove_samples(state: State<'_, AppState>) -> Result<usize, AppError> {
    state.with_db(|connection, data| samples::remove(connection, &data.photos_dir()))
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<HashMap<String, String>, AppError> {
    state.with_db(|connection, _| settings::all(connection))
}

#[tauri::command]
pub async fn set_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<(), AppError> {
    state.with_db(|connection, _| settings::set(connection, &key, &value))
}

/// Ouvre le dossier des données dans l'Explorateur (Windows), le Finder (macOS)
/// ou le gestionnaire de fichiers (Linux).
#[tauri::command]
pub async fn open_data_folder(state: State<'_, AppState>) -> Result<(), AppError> {
    let data = state
        .data
        .as_ref()
        .ok_or_else(|| AppError::Unavailable(String::new()))?;
    std::fs::create_dir_all(&data.root)?;
    open_in_file_manager(&data.root)
}

fn open_in_file_manager(folder: &Path) -> Result<(), AppError> {
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = std::process::Command::new(program)
        .arg(folder)
        .spawn()
        .map_err(|error| {
            AppError::Invalid(format!(
                "Impossible d'ouvrir le dossier des données ({error})."
            ))
        })?;
    // On attend la fin du programme en arrière-plan, pour ne rien laisser traîner.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
