//! Où sont rangées les données de Penderie (base de données + photos).
//!
//! Le dossier `data/` est SÉPARÉ de l'application : mettre l'application à
//! jour (remplacer le .exe ou le .app) ne touche jamais à tes données.
//!
//! Emplacements (version finale) :
//! - Windows : `C:\Users\<toi>\AppData\Local\Penderie\data`
//! - macOS   : `~/Library/Application Support/Penderie/data`
//! - Linux   : `~/.local/share/penderie/data`
//!
//! En mode développement (`npm run tauri dev`), le dossier s'appelle
//! `Penderie-dev` : tes essais n'abîment pas tes vraies données.

use std::path::{Path, PathBuf};

/// Le dossier des données et les chemins qu'il contient.
#[derive(Debug, Clone)]
pub struct DataDir {
    /// Le dossier `data/` lui-même.
    pub root: PathBuf,
}

impl DataDir {
    pub fn new(root: PathBuf) -> Self {
        DataDir { root }
    }

    /// Le fichier de la base de données SQLite.
    pub fn database_file(&self) -> PathBuf {
        self.root.join("penderie.db")
    }

    /// Le dossier des photos de vêtements.
    pub fn photos_dir(&self) -> PathBuf {
        self.root.join("photos")
    }

    /// Crée les dossiers s'ils n'existent pas encore (sans effacer quoi que ce soit).
    pub fn create_all(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(self.photos_dir())
    }
}

/// Nom du dossier de l'application, selon le système et le mode.
pub fn app_folder_name() -> &'static str {
    // Sous Linux, l'habitude est d'écrire les noms de dossiers en minuscules.
    match (cfg!(debug_assertions), cfg!(target_os = "linux")) {
        (true, true) => "penderie-dev",
        (true, false) => "Penderie-dev",
        (false, true) => "penderie",
        (false, false) => "Penderie",
    }
}

/// Calcule l'emplacement du dossier `data/` à partir du dossier « données
/// locales » du système (fourni par Tauri au démarrage).
pub fn default_root(local_data_base: &Path) -> PathBuf {
    local_data_base.join(app_folder_name()).join("data")
}
