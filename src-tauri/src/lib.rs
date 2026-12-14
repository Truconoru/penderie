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
//! - samples.rs        : les vêtements d'exemple ;
//! - reference_data.rs : catégories et saisons ;
//! - colors.rs         : la palette de couleurs ;
//! - settings.rs       : les réglages (thème…) ;
//! - text.rs           : comparaison de textes sans accents ;
//! - error.rs          : les messages d'erreur ;
//! - network_guard.rs  : le garde-fou qui empêche d'aller sur internet.

mod colors;
mod commands;
mod data_dir;
mod db;
mod error;
mod garments;
mod network_guard;
mod reference_data;
mod samples;
mod settings;
mod state;
mod text;

use tauri::Manager;

/// Démarre l'application (appelée par src/main.rs).
pub fn run() {
    tauri::Builder::default()
        // Empêche la fenêtre d'aller sur un site web (voir network_guard.rs).
        .plugin(network_guard::init())
        // Au démarrage : ouvre le dossier des données et la base (voir state.rs).
        .setup(|app| {
            let state = state::AppState::open(app.handle());
            app.manage(state);
            Ok(())
        })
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
        ])
        // `generate_context!` lit tauri.conf.json au moment de la compilation
        // et embarque l'interface (le dossier dist/) dans l'exécutable.
        .run(tauri::generate_context!())
        .expect("Penderie n'a pas pu démarrer");
}
