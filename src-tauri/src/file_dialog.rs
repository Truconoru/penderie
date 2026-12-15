//! La fenêtre « Enregistrer sous » du système (Windows, macOS, Linux), grâce
//! à la bibliothèque rfd (« Rusty File Dialog »).
//!
//! C'est le système qui affiche cette fenêtre : Penderie reçoit seulement le
//! chemin que tu as choisi (ou rien si tu as annulé). La page de l'interface,
//! elle, ne voit jamais aucun chemin : tout se passe côté Rust.

use std::path::PathBuf;
use std::sync::mpsc;

use tauri::{AppHandle, WebviewWindow};

use crate::error::AppError;

/// Ce que demande la fenêtre « Enregistrer sous ».
pub struct SaveDialog {
    pub title: String,
    /// Le nom de fichier proposé (ex. « look-bureau-chic.png »).
    pub file_name: String,
    /// Le type de fichier (ex. « Image PNG ») et ses extensions (ex. ["png"]).
    pub filter_name: String,
    pub extensions: Vec<String>,
    /// Le dossier où la fenêtre s'ouvre (sinon, le système choisit).
    pub folder: Option<PathBuf>,
}

/// Affiche la fenêtre « Enregistrer sous » par-dessus la fenêtre de Penderie
/// et attend ta réponse. Renvoie le chemin choisi, ou `None` si tu as annulé.
///
/// À n'appeler qu'en arrière-plan (voir `in_background` dans commands.rs) :
/// la fenêtre est créée par le fil principal de l'application, pendant que
/// ce fil-ci attend la réponse.
pub fn ask_save_path(
    app: &AppHandle,
    parent: &WebviewWindow,
    options: SaveDialog,
) -> Result<Option<PathBuf>, AppError> {
    // Un « canal » : le fil qui attend la fenêtre y dépose la réponse.
    let (sender, receiver) = mpsc::channel();
    let parent = parent.clone();
    app.run_on_main_thread(move || {
        let extensions: Vec<&str> = options.extensions.iter().map(String::as_str).collect();
        let mut dialog = rfd::AsyncFileDialog::new()
            .set_title(&options.title)
            .set_file_name(&options.file_name)
            .add_filter(&options.filter_name, &extensions)
            .set_can_create_directories(true)
            .set_parent(&parent);
        if let Some(folder) = &options.folder {
            dialog = dialog.set_directory(folder);
        }
        let answer = dialog.save_file();
        // On attend la réponse sur un autre fil, pour ne pas bloquer le fil principal.
        std::thread::spawn(move || {
            let path = tauri::async_runtime::block_on(answer).map(|file| file.path().to_path_buf());
            let _ = sender.send(path);
        });
    })
    .map_err(|error| {
        AppError::Invalid(format!(
            "La fenêtre « Enregistrer sous » n'a pas pu s'ouvrir ({error})."
        ))
    })?;

    receiver.recv().map_err(|_| {
        AppError::Invalid("La fenêtre « Enregistrer sous » s'est fermée brutalement.".into())
    })
}
