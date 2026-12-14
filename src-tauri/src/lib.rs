//! Cœur de l'application Penderie (partie Rust).
//!
//! Ce fichier assemble l'application : il crée la fenêtre, branche le
//! garde-fou réseau et déclare les « commandes », c'est-à-dire les fonctions
//! Rust que l'interface a le droit d'appeler avec `invoke(...)`.

mod network_guard;

use serde::Serialize;

/// Réponse de la commande `app_info`.
///
/// `Serialize` permet de transformer cette structure en JSON pour l'envoyer
/// à l'interface. `rename_all = "camelCase"` renomme `app_name` en `appName`,
/// l'écriture habituelle en TypeScript.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    app_name: String,
    version: String,
    os: String,
    message: String,
}

/// Commande de test de l'étape 1 : prouve que l'interface et Rust se parlent.
///
/// L'interface l'appelle avec `invoke("app_info")`.
#[tauri::command]
fn app_info(app: tauri::AppHandle) -> AppInfo {
    let package = app.package_info();
    AppInfo {
        app_name: package.name.clone(),
        version: package.version.to_string(),
        // "windows", "macos" ou "linux" : connu au moment de la compilation.
        os: std::env::consts::OS.to_string(),
        message: "Bonjour depuis Rust !".to_string(),
    }
}

/// Démarre l'application (appelée par src/main.rs).
pub fn run() {
    tauri::Builder::default()
        // Empêche la fenêtre d'aller sur un site web (voir network_guard.rs).
        .plugin(network_guard::init())
        // Liste des commandes Rust accessibles depuis l'interface.
        .invoke_handler(tauri::generate_handler![app_info])
        // `generate_context!` lit tauri.conf.json au moment de la compilation
        // et embarque l'interface (le dossier dist/) dans l'exécutable.
        .run(tauri::generate_context!())
        .expect("Penderie n'a pas pu démarrer");
}
