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
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::backups::{self, BackupFile, BackupOverview, Backups, Exported, Kind};
use crate::colors::{self, NamedColor};
use crate::dates;
use crate::error::AppError;
use crate::export::{self, Exports};
use crate::file_dialog::{self, DialogOptions};
use crate::garments::{self, Garment, GarmentInput};
use crate::looks::{self, Look, LookInput, SavedLook};
use crate::moodboards::{self, Moodboard};
use crate::outfits::{self, Calendar, CalendarChange};
use crate::random::Random;
use crate::reference_data::{self, Category, Occasion, Season};
use crate::restore::{self, ImportDone, ImportPreview, Imports};
use crate::samples;
use crate::scan::{self, ColorSuggestions, Drafts, ScanResult};
use crate::settings;
use crate::state::AppState;
use crate::stats::{self, Stats};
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
    /// Vrai si les données semblent abîmées : l'écran d'erreur propose alors
    /// de restaurer une sauvegarde.
    can_restore: bool,
}

#[tauri::command]
pub fn app_info(app: AppHandle, state: State<'_, AppState>) -> AppInfo {
    let package = app.package_info();
    let problem = state.problem();
    AppInfo {
        app_name: package.name.clone(),
        version: package.version.to_string(),
        os: std::env::consts::OS.to_string(),
        data_dir: state
            .data
            .as_ref()
            .map(|data| data.root.to_string_lossy().into_owned()),
        can_restore: problem
            .as_ref()
            .is_some_and(|p| p.restorable && state.data.is_some()),
        startup_error: problem.map(|p| p.message),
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
// Galerie : looks et moodboards (voir looks.rs et moodboards.rs)
// ---------------------------------------------------------------------------

/// Les occasions des filtres de la galerie (Bureau, Soirée, Week-end, Sport).
#[tauri::command]
pub async fn list_occasions(state: State<'_, AppState>) -> Result<Vec<Occasion>, AppError> {
    state.with_db(|connection, _| reference_data::occasions(connection))
}

/// Tous les looks, du plus récent au plus ancien.
#[tauri::command]
pub async fn list_looks(state: State<'_, AppState>) -> Result<Vec<Look>, AppError> {
    state.with_db(|connection, data| {
        let today = dates::today(connection)?;
        looks::list(connection, &data.photos_dir(), &today)
    })
}

/// « Enregistrer dans la galerie » : fait un look de la tenue formée par ces vêtements.
#[tauri::command]
pub async fn save_look(
    state: State<'_, AppState>,
    garment_ids: Vec<i64>,
    input: LookInput,
) -> Result<SavedLook, AppError> {
    state.with_db(|connection, data| {
        let today = dates::today(connection)?;
        looks::save(connection, &data.photos_dir(), &garment_ids, &input, &today)
    })
}

/// Modifie le nom, les occasions, le cœur et les moodboards d'un look.
#[tauri::command]
pub async fn update_look(
    state: State<'_, AppState>,
    id: i64,
    input: LookInput,
) -> Result<Look, AppError> {
    state.with_db(|connection, data| {
        let today = dates::today(connection)?;
        looks::update(connection, &data.photos_dir(), id, &input, &today)
    })
}

/// Met le cœur sur un look, ou l'enlève.
#[tauri::command]
pub async fn set_look_favorite(
    state: State<'_, AppState>,
    id: i64,
    favorite: bool,
) -> Result<Look, AppError> {
    state.with_db(|connection, data| {
        let today = dates::today(connection)?;
        looks::set_favorite(connection, &data.photos_dir(), id, favorite, &today)
    })
}

/// Retire un look de la galerie (le planning n'est pas touché).
#[tauri::command]
pub async fn delete_look(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.with_db(|connection, _| looks::delete(connection, id))
}

#[tauri::command]
pub async fn list_moodboards(state: State<'_, AppState>) -> Result<Vec<Moodboard>, AppError> {
    state.with_db(|connection, _| moodboards::list(connection))
}

#[tauri::command]
pub async fn create_moodboard(
    state: State<'_, AppState>,
    name: String,
) -> Result<Moodboard, AppError> {
    state.with_db(|connection, _| moodboards::create(connection, &name))
}

#[tauri::command]
pub async fn rename_moodboard(
    state: State<'_, AppState>,
    id: i64,
    name: String,
) -> Result<Moodboard, AppError> {
    state.with_db(|connection, _| moodboards::rename(connection, id, &name))
}

/// Supprime un moodboard (ses looks restent dans la galerie).
#[tauri::command]
pub async fn delete_moodboard(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.with_db(|connection, _| moodboards::delete(connection, id))
}

/// Choisit les looks d'un moodboard (la liste complète).
#[tauri::command]
pub async fn set_moodboard_looks(
    state: State<'_, AppState>,
    id: i64,
    look_ids: Vec<i64>,
) -> Result<Moodboard, AppError> {
    state.with_db(|connection, _| moodboards::set_looks(connection, id, &look_ids))
}

// ---------------------------------------------------------------------------
// Statistiques (voir stats.rs)
// ---------------------------------------------------------------------------

/// Les statistiques de la garde-robe. `months` : la durée choisie pour
/// « pas portées depuis… » (1, 3, 6 ou 12 mois).
#[tauri::command]
pub async fn get_stats(state: State<'_, AppState>, months: u32) -> Result<Stats, AppError> {
    state.with_db(|connection, data| {
        let today = dates::today(connection)?;
        stats::compute(connection, &data.photos_dir(), &today, months)
    })
}

// ---------------------------------------------------------------------------
// Tes données : sauvegardes, export et import (voir backups.rs, archive.rs
// et restore.rs). Ces opérations copient parfois beaucoup de fichiers : elles
// tournent en arrière-plan (`in_background`), sans figer la fenêtre.
// ---------------------------------------------------------------------------

/// Les sauvegardes et leurs réglages, pour l'écran « Tes données ».
#[tauri::command]
pub async fn backup_overview(
    state: State<'_, AppState>,
    backups: State<'_, Backups>,
) -> Result<BackupOverview, AppError> {
    backups::overview(&state, &backups)
}

/// « Sauvegarder maintenant ».
#[tauri::command]
pub async fn backup_now(app: AppHandle) -> Result<BackupFile, AppError> {
    let version = app.package_info().version.to_string();
    in_background(move || backups::create(&app.state::<AppState>(), Kind::Manual, &version)).await
}

/// Efface une sauvegarde (après confirmation dans l'interface).
#[tauri::command]
pub async fn delete_backup(state: State<'_, AppState>, file_name: String) -> Result<(), AppError> {
    backups::delete(&state, &file_name)
}

/// Ouvre le dossier des sauvegardes.
#[tauri::command]
pub async fn open_backups_folder(state: State<'_, AppState>) -> Result<(), AppError> {
    let folder = state.data_dir()?.backups_dir();
    std::fs::create_dir_all(&folder)?;
    open_in_file_manager(&folder)
}

/// Exporte toutes les données dans un fichier .zip : demande d'abord où
/// l'enregistrer (fenêtre « Enregistrer sous »). Rien si tu as annulé.
#[tauri::command]
pub async fn export_data(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    backups: State<'_, Backups>,
) -> Result<Option<Exported>, AppError> {
    let today = state.with_db(|connection, _| dates::today(connection))?;
    let options = DialogOptions {
        title: "Exporter toutes tes données".into(),
        file_name: Some(format!("penderie-donnees-{today}.zip")),
        filter_name: "Archive zip".into(),
        extensions: vec!["zip".into()],
        // Le dossier du dernier export, sinon le dossier Documents.
        folder: backups
            .exports
            .last_folder()
            .or_else(|| app.path().document_dir().ok()),
    };
    let dialog_app = app.clone();
    let chosen =
        in_background(move || file_dialog::ask_save_path(&dialog_app, &window, options)).await?;
    let Some(path) = chosen else {
        return Ok(None); // tu as annulé
    };

    let version = app.package_info().version.to_string();
    let export_app = app.clone();
    let (path, size) = in_background(move || {
        let path = export::with_extension(path, "zip")?;
        let size = backups::export_to(&export_app.state::<AppState>(), &path, &version)?;
        Ok((path, size))
    })
    .await?;
    backups.exports.remember(&path);
    Ok(Some(Exported {
        file_name: path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        size,
    }))
}

/// Ouvre le dossier du dernier export des données.
#[tauri::command]
pub async fn open_data_export_folder(backups: State<'_, Backups>) -> Result<(), AppError> {
    let folder = backups
        .exports
        .last_folder()
        .ok_or_else(|| AppError::Invalid("Aucun export n'a encore été fait.".into()))?;
    open_in_file_manager(&folder)
}

/// « Importer un fichier zip… » : choisis un fichier .zip (fenêtre « Ouvrir »),
/// puis Penderie le décompresse et le vérifie, sans toucher à tes données.
/// Renvoie ce qu'il contient, pour confirmation (rien si tu as annulé).
#[tauri::command]
pub async fn choose_import_file(
    app: AppHandle,
    window: WebviewWindow,
) -> Result<Option<ImportPreview>, AppError> {
    let options = DialogOptions {
        title: "Importer des données Penderie".into(),
        file_name: None,
        filter_name: "Archive zip".into(),
        extensions: vec!["zip".into()],
        // Un fichier reçu par message arrive d'habitude dans Téléchargements.
        folder: app.path().download_dir().ok(),
    };
    let dialog_app = app.clone();
    let chosen =
        in_background(move || file_dialog::ask_open_path(&dialog_app, &window, options)).await?;
    let Some(path) = chosen else {
        return Ok(None);
    };
    let preview = in_background(move || {
        restore::prepare(&app.state::<AppState>(), &app.state::<Imports>(), &path)
    })
    .await?;
    Ok(Some(preview))
}

/// « Restaurer » une sauvegarde de la liste : comme un import.
#[tauri::command]
pub async fn prepare_restore(app: AppHandle, file_name: String) -> Result<ImportPreview, AppError> {
    in_background(move || {
        let state = app.state::<AppState>();
        let path = backups::path_of(state.data_dir()?, &file_name)?;
        restore::prepare(&state, &app.state::<Imports>(), &path)
    })
    .await
}

/// Remplace les données par celles de l'import préparé (après ta confirmation).
#[tauri::command]
pub async fn confirm_import(app: AppHandle) -> Result<ImportDone, AppError> {
    let version = app.package_info().version.to_string();
    let import_app = app.clone();
    let done = in_background(move || {
        restore::confirm(
            &import_app.state::<AppState>(),
            &import_app.state::<Imports>(),
            &version,
        )
    })
    .await?;
    // Si les données étaient illisibles au démarrage, leurs photos n'étaient
    // pas encore autorisées à l'affichage.
    app.state::<AppState>().allow_photos(&app);
    Ok(done)
}

/// Abandonne l'import préparé.
#[tauri::command]
pub async fn cancel_import(app: AppHandle) -> Result<(), AppError> {
    in_background(move || restore::cancel(&app.state::<AppState>(), &app.state::<Imports>())).await
}

// ---------------------------------------------------------------------------
// Exporter un look en image PNG (voir export.rs)
// ---------------------------------------------------------------------------

/// Les octets de la photo d'un vêtement, pour dessiner l'image d'un look.
#[tauri::command]
pub async fn garment_photo(
    state: State<'_, AppState>,
    garment_id: i64,
) -> Result<Response, AppError> {
    let photo = state.with_db(|connection, data| {
        export::garment_photo(connection, &data.photos_dir(), garment_id)
    })?;
    Ok(Response::new(photo))
}

/// Enregistre l'image d'un look : le PNG dessiné par l'interface arrive en
/// octets bruts, avec le numéro du look dans l'en-tête « look-id ».
/// Demande d'abord où l'enregistrer (fenêtre « Enregistrer sous »).
/// Renvoie le nom du fichier écrit, ou rien si tu as annulé.
#[tauri::command]
pub async fn export_look_image(
    request: Request<'_>,
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    exports: State<'_, Exports>,
) -> Result<Option<String>, AppError> {
    let look_id: i64 = header_number(&request, "look-id", "Numéro de look manquant.")?;
    let png = raw_bytes(&request)?;
    export::check_png(&png)?;
    let look_name = state.with_db(|connection, _| looks::name_of(connection, look_id))?;

    let options = DialogOptions {
        title: "Enregistrer l'image du look".into(),
        file_name: Some(export::look_file_name(&look_name)),
        filter_name: "Image PNG".into(),
        extensions: vec!["png".into()],
        // Le dossier du dernier export, sinon le dossier Images de ton compte.
        folder: exports
            .last_folder()
            .or_else(|| app.path().picture_dir().ok()),
    };
    let dialog_app = app.clone();
    let chosen =
        in_background(move || file_dialog::ask_save_path(&dialog_app, &window, options)).await?;
    let Some(path) = chosen else {
        return Ok(None); // tu as annulé
    };

    let written = in_background(move || {
        let path = export::with_extension(path, "png")?;
        export::write_file(&path, &png)?;
        Ok(path)
    })
    .await?;
    exports.remember(&written);
    Ok(Some(
        written
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
    ))
}

/// Ouvre le dossier de la dernière image exportée.
#[tauri::command]
pub async fn open_export_folder(exports: State<'_, Exports>) -> Result<(), AppError> {
    let folder = exports
        .last_folder()
        .ok_or_else(|| AppError::Invalid("Aucune image n'a encore été exportée.".into()))?;
    open_in_file_manager(&folder)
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
    let draft_id: u32 = header_number(&request, "draft-id", "Numéro de brouillon manquant.")?;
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

/// Lit un nombre dans un en-tête de la requête (ex. « draft-id »).
/// `missing` : le message si l'en-tête manque ou n'est pas un nombre.
fn header_number<T: std::str::FromStr>(
    request: &Request<'_>,
    name: &str,
    missing: &str,
) -> Result<T, AppError> {
    request
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| AppError::Invalid(missing.into()))
}

/// Lance un calcul long sur un autre fil d'exécution et attend son résultat.
async fn in_background<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|_| {
            AppError::Invalid("Le traitement s'est arrêté brutalement. Réessaie.".into())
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
        .map_err(|error| AppError::Invalid(format!("Impossible d'ouvrir le dossier ({error}).")))?;
    // On attend la fin du programme en arrière-plan, pour ne rien laisser traîner.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
