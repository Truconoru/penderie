//! Cœur de l'application Penderie (partie Rust).
//!
//! Ce fichier assemble l'application : il ouvre les données, crée la fenêtre,
//! branche le garde-fou réseau et déclare les « commandes », c'est-à-dire les
//! fonctions Rust que l'interface a le droit d'appeler avec `invoke(...)`.
//!
//! Plan des fichiers (un « module » par fichier) :
//! - commands.rs       : les commandes appelées par l'interface ;
//! - state.rs          : l'état partagé (dossier des données + connexion à la base) ;
//! - data_dir.rs       : l'emplacement du dossier des données ;
//! - db.rs             : l'ouverture de la base et ses migrations ;
//! - garments.rs       : les fiches des vêtements (lire, chercher, modifier, supprimer) ;
//! - outfits.rs        : les tenues et le planning (prévue, portée, compteurs) ;
//! - looks.rs          : les looks de la galerie (nom, occasions, favori) ;
//! - moodboards.rs     : les moodboards (groupes de looks par thème) ;
//! - export.rs         : l'export d'un look en image PNG ;
//! - stats.rs          : les statistiques (pièces les plus / moins portées…) ;
//! - backups.rs        : les sauvegardes (automatique, manuelle) et l'export des données ;
//! - archive.rs        : le format des sauvegardes (un fichier .zip) ;
//! - restore.rs        : l'import des données et la restauration d'une sauvegarde ;
//! - file_dialog.rs    : les fenêtres « Enregistrer sous » et « Ouvrir » du système ;
//! - suggestions.rs    : « Surprends-moi » et les suggestions de tenues ;
//! - random.rs         : le petit générateur de hasard de « Surprends-moi » ;
//! - dates.rs          : la date du jour et la vérification des dates ;
//! - scan/             : la numérisation (lecture des photos, détourage, couleur) ;
//! - samples.rs        : les vêtements d'exemple ;
//! - reference_data.rs : catégories, saisons et occasions ;
//! - colors.rs         : la palette de couleurs ;
//! - settings.rs       : les réglages (thème…) ;
//! - text.rs           : comparaison de textes sans accents ;
//! - error.rs          : les messages d'erreur ;
//! - macos_menu.rs     : la barre de menus en français (version Mac) ;
//! - network_guard.rs  : le garde-fou qui empêche d'aller sur internet.

mod archive;
mod backups;
mod colors;
mod commands;
mod data_dir;
mod dates;
mod db;
mod error;
mod export;
mod file_dialog;
mod garments;
mod looks;
mod macos_menu;
mod moodboards;
mod network_guard;
mod outfits;
mod random;
mod reference_data;
mod restore;
mod samples;
mod scan;
mod settings;
mod state;
mod stats;
mod suggestions;
mod text;

use tauri::webview::{PermissionKind, PermissionResponse};
use tauri::Manager;

/// Démarre l'application (appelée par src/main.rs).
pub fn run() {
    let builder = tauri::Builder::default()
        // Empêche la fenêtre d'aller sur un site web (voir network_guard.rs).
        .plugin(network_guard::init())
        // Les autorisations demandées par la WebView : la webcam est acceptée
        // (seul notre code peut la demander, quand tu cliques sur « Webcam ») ;
        // tout le reste (micro, position, notifications…) est refusé d'office.
        .on_permission_request(|_webview, kind| match kind {
            PermissionKind::Camera => PermissionResponse::Allow,
            _ => PermissionResponse::Deny,
        })
        // Les brouillons de numérisation, gardés en mémoire (voir scan/mod.rs).
        .manage(scan::Drafts::default())
        // Le dossier de la dernière image exportée (voir export.rs).
        .manage(export::Exports::default())
        // Les sauvegardes et l'export des données (voir backups.rs).
        .manage(backups::Backups::default())
        // L'import en attente de confirmation (voir restore.rs).
        .manage(restore::Imports::default())
        // Au démarrage : ouvre le dossier des données et la base (voir state.rs),
        // puis lance la sauvegarde automatique, quelques secondes plus tard.
        .setup(|app| {
            let state = state::AppState::open(app.handle());
            app.manage(state);
            backups::start_automatic(app.handle().clone());
            #[cfg(target_os = "linux")]
            enable_webcam_on_linux(app);
            Ok(())
        });

    // Sur Mac : la barre de menus en haut de l'écran, en français (voir macos_menu.rs).
    #[cfg(target_os = "macos")]
    let builder = builder.menu(macos_menu::build);

    builder
        // Liste des commandes Rust accessibles depuis l'interface (voir commands.rs).
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::list_categories,
            commands::list_seasons,
            commands::color_palette,
            commands::list_garments,
            commands::get_garment,
            commands::update_garment,
            commands::delete_garment,
            commands::load_samples,
            commands::remove_samples,
            commands::get_settings,
            commands::set_setting,
            commands::open_data_folder,
            commands::get_stats,
            commands::backup_overview,
            commands::backup_now,
            commands::delete_backup,
            commands::open_backups_folder,
            commands::export_data,
            commands::open_data_export_folder,
            commands::choose_import_file,
            commands::prepare_restore,
            commands::confirm_import,
            commands::cancel_import,
            commands::surprise_outfit,
            commands::suggest_outfits,
            commands::list_calendar,
            commands::add_to_calendar,
            commands::set_calendar_worn,
            commands::remove_from_calendar,
            commands::list_occasions,
            commands::list_looks,
            commands::save_look,
            commands::update_look,
            commands::set_look_favorite,
            commands::delete_look,
            commands::list_moodboards,
            commands::create_moodboard,
            commands::rename_moodboard,
            commands::delete_moodboard,
            commands::set_moodboard_looks,
            commands::garment_photo,
            commands::export_look_image,
            commands::open_export_folder,
            commands::scan_photo,
            commands::scan_pixels,
            commands::scan_set_mask,
            commands::scan_save,
            commands::scan_discard,
        ])
        // `generate_context!` lit tauri.conf.json au moment de la compilation
        // et embarque l'interface (le dossier dist/) dans l'exécutable.
        .run(tauri::generate_context!())
        .expect("Penderie n'a pas pu démarrer");
}

/// Sous Linux, la WebView (WebKitGTK) n'active pas la webcam par défaut :
/// on l'active pour la fenêtre principale. (Windows et macOS n'en ont pas besoin.)
#[cfg(target_os = "linux")]
fn enable_webcam_on_linux(app: &tauri::App) {
    use webkit2gtk::{SettingsExt, WebViewExt};
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.with_webview(|webview| {
            if let Some(settings) = webview.inner().settings() {
                settings.set_enable_media_stream(true);
            }
        });
    }
}
