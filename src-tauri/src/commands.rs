//! Les « commandes » : les fonctions Rust que l'interface a le droit d'appeler,
//! avec `invoke("nom_de_la_commande", { paramètres })` (voir src/lib/api.ts).
//!
//! La plupart sont `async` : Tauri les exécute alors en arrière-plan, sans
//! figer la fenêtre pendant qu'elles travaillent. Elles renvoient un
//! `Result` : soit la réponse, soit une erreur (une phrase en français).

use std::collections::HashMap;
use std::path::Path;

use serde::Serialize;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{AppHandle, State};

use crate::colors::{self, NamedColor};
use crate::dates;
use crate::error::AppError;
use crate::garments::{self, Garment, GarmentInput};
use crate::outfits::{self, Calendar, CalendarChange};
use crate::random::Random;
use crate::reference_data::{self, Category, Season};
use crate::samples;
use crate::scan::{self, ColorSuggestions, Drafts, ScanResult};
use crate::settings;
use crate::state::AppState;
use crate::suggestions::{self, Suggestion, SurpriseRequest};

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

// ---------------------------------------------------------------------------
// Tenues et planning (voir outfits.rs et suggestions.rs)
// ---------------------------------------------------------------------------

/// « Surprends-moi » : une tenue tirée au hasard (les numéros de ses vêtements).
#[tauri::command]
pub async fn surprise_outfit(
    state: State<'_, AppState>,
    request: SurpriseRequest,
) -> Result<Vec<i64>, AppError> {
    state.with_db(|connection, data| {
        suggestions::check_season(connection, &request.season)?;
        let wardrobe = garments::list(connection, &data.photos_dir(), None)?;
        Ok(suggestions::surprise(
            &wardrobe,
            &request,
            &mut Random::from_clock(),
        ))
    })
}

/// Des tenues construites autour des pièces délaissées de la saison.
#[tauri::command]
pub async fn suggest_outfits(
    state: State<'_, AppState>,
    season: String,
) -> Result<Vec<Suggestion>, AppError> {
    state.with_db(|connection, data| {
        suggestions::check_season(connection, &season)?;
        let wardrobe = garments::list(connection, &data.photos_dir(), None)?;
        Ok(suggestions::suggest(
            &wardrobe,
            &season,
            suggestions::SUGGESTION_COUNT,
        ))
    })
}

/// Le planning entre deux jours (inclus), avec la date du jour.
#[tauri::command]
pub async fn list_calendar(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<Calendar, AppError> {
    state.with_db(|connection, data| {
        Ok(Calendar {
            today: dates::today(connection)?,
            entries: outfits::calendar(connection, &data.photos_dir(), &from, &to)?,
        })
    })
}

/// Prévoit une tenue pour un jour (`worn` faux), ou la note comme portée (`worn` vrai).
#[tauri::command]
pub async fn add_to_calendar(
    state: State<'_, AppState>,
    garment_ids: Vec<i64>,
    day: String,
    worn: bool,
) -> Result<CalendarChange, AppError> {
    state.with_db(|connection, data| {
        let today = dates::today(connection)?;
        outfits::add_to_calendar(
            connection,
            &data.photos_dir(),
            &garment_ids,
            &day,
            worn,
            &today,
        )
    })
}

/// Note une tenue du planning comme portée, ou annule.
#[tauri::command]
pub async fn set_calendar_worn(
    state: State<'_, AppState>,
    entry_id: i64,
    worn: bool,
) -> Result<CalendarChange, AppError> {
    state.with_db(|connection, data| {
        let today = dates::today(connection)?;
        outfits::set_worn(connection, &data.photos_dir(), entry_id, worn, &today)
    })
}

/// Retire une tenue du planning (renvoie le nombre de compteurs corrigés).
#[tauri::command]
pub async fn remove_from_calendar(
    state: State<'_, AppState>,
    entry_id: i64,
) -> Result<usize, AppError> {
    state.with_db(|connection, _| outfits::remove_from_calendar(connection, entry_id))
}

// ---------------------------------------------------------------------------
// Numériser un vêtement (voir scan/mod.rs)
//
// La photo et le contour retouché sont envoyés « en octets bruts » (et non
// en texte JSON, bien plus lent pour des millions de pixels). Les calculs
// longs (lecture de la photo, détourage, PNG) tournent « en arrière-plan »,
// sur un autre fil d'exécution, pour ne jamais figer l'application.
// ---------------------------------------------------------------------------

/// Reçoit une photo, la détoure et la garde en mémoire comme « brouillon ».
#[tauri::command]
pub async fn scan_photo(
    request: Request<'_>,
    drafts: State<'_, Drafts>,
) -> Result<ScanResult, AppError> {
    let bytes = raw_bytes(&request)?;
    let analysis = in_background(move || scan::analyze(&bytes)).await?;
    Ok(drafts.add(analysis))
}

/// Les pixels d'un brouillon (photo + masque), pour l'affichage.
#[tauri::command]
pub async fn scan_pixels(drafts: State<'_, Drafts>, draft_id: u32) -> Result<Response, AppError> {
    let draft = drafts.get(draft_id)?;
    let pixels = in_background(move || Ok(draft.rgba_pixels())).await?;
    Ok(Response::new(pixels))
}

/// Enregistre le contour retouché d'un brouillon (le numéro du brouillon est
/// dans l'en-tête « draft-id ») et renvoie les couleurs recalculées.
#[tauri::command]
pub async fn scan_set_mask(
    request: Request<'_>,
    drafts: State<'_, Drafts>,
) -> Result<ColorSuggestions, AppError> {
    let draft_id: u32 = request
        .headers()
        .get("draft-id")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| AppError::Invalid("Numéro de brouillon manquant.".into()))?;
    let mask = raw_bytes(&request)?;
    let draft = drafts.get(draft_id)?;
    let (draft, colors) = in_background(move || scan::with_mask(draft, mask)).await?;
    drafts.replace(draft_id, draft)?;
    Ok(colors)
}

/// Enregistre le vêtement : la photo détourée dans data/photos/ et sa fiche.
#[tauri::command]
pub async fn scan_save(
    state: State<'_, AppState>,
    drafts: State<'_, Drafts>,
    draft_id: u32,
    input: GarmentInput,
) -> Result<Garment, AppError> {
    let draft = drafts.get(draft_id)?;
    let png = in_background(move || draft.cutout_png()).await?;
    let garment = state
        .with_db(|connection, data| scan::save(connection, &data.photos_dir(), &input, &png))?;
    drafts.remove(draft_id);
    Ok(garment)
}

/// Oublie un brouillon (numérisation abandonnée).
#[tauri::command]
pub fn scan_discard(drafts: State<'_, Drafts>, draft_id: u32) {
    drafts.remove(draft_id);
}

/// Les octets bruts envoyés par l'interface.
fn raw_bytes(request: &Request<'_>) -> Result<Vec<u8>, AppError> {
    match request.body() {
        InvokeBody::Raw(bytes) => Ok(bytes.clone()),
        // Par précaution : si la WebView a envoyé les octets sous forme de
        // liste de nombres (JSON), on la convertit.
        InvokeBody::Json(serde_json::Value::Array(values)) => values
            .iter()
            .map(|value| value.as_u64().and_then(|number| u8::try_from(number).ok()))
            .collect::<Option<Vec<u8>>>()
            .ok_or_else(|| AppError::Invalid("Les données reçues sont invalides.".into())),
        InvokeBody::Json(_) => Err(AppError::Invalid("Aucune photo reçue.".into())),
    }
}

/// Lance un calcul long sur un autre fil d'exécution et attend son résultat.
async fn in_background<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|_| {
            AppError::Invalid("Le traitement de la photo s'est arrêté brutalement.".into())
        })?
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
