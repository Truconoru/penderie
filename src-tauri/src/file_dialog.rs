//! Les fenêtres « Enregistrer sous » et « Ouvrir » du système (Windows, macOS,
//! Linux), grâce à la bibliothèque rfd (« Rusty File Dialog »).
//!
//! C'est le système qui affiche ces fenêtres : Penderie reçoit seulement le
//! chemin que tu as choisi (ou rien si tu as annulé). La page de l'interface,
//! elle, ne voit jamais aucun chemin : tout se passe côté Rust.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::mpsc;

use tauri::{AppHandle, WebviewWindow};

use crate::error::AppError;

/// Ce qu'affiche la fenêtre.
pub struct DialogOptions {
    pub title: String,
    /// Le nom de fichier proposé (ex. « look-bureau-chic.png »), seulement
    /// pour « Enregistrer sous ».
    pub file_name: Option<String>,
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
    options: DialogOptions,
) -> Result<Option<PathBuf>, AppError> {
    ask(app, parent, options, Purpose::Save)
}

/// Affiche la fenêtre « Ouvrir » (choisir un fichier existant) et attend ta
/// réponse. Mêmes règles que `ask_save_path`.
pub fn ask_open_path(
    app: &AppHandle,
    parent: &WebviewWindow,
    options: DialogOptions,
) -> Result<Option<PathBuf>, AppError> {
    ask(app, parent, options, Purpose::Open)
}

/// La réponse attendue d'une fenêtre : le fichier choisi, ou rien.
type Answer = Pin<Box<dyn Future<Output = Option<rfd::FileHandle>> + Send>>;

#[derive(Clone, Copy)]
enum Purpose {
    Save,
    Open,
}

fn ask(
    app: &AppHandle,
    parent: &WebviewWindow,
    options: DialogOptions,
    purpose: Purpose,
) -> Result<Option<PathBuf>, AppError> {
    let window_name = match purpose {
        Purpose::Save => "« Enregistrer sous »",
        Purpose::Open => "« Ouvrir »",
    };
    // Un « canal » : le fil qui attend la fenêtre y dépose la réponse.
    let (sender, receiver) = mpsc::channel();
    let parent = parent.clone();
    app.run_on_main_thread(move || {
        let extensions: Vec<&str> = options.extensions.iter().map(String::as_str).collect();
        let mut dialog = rfd::AsyncFileDialog::new()
            .set_title(&options.title)
            .add_filter(&options.filter_name, &extensions)
            .set_parent(&parent);
        if let Some(folder) = &options.folder {
            dialog = dialog.set_directory(folder);
        }
        // Les deux fenêtres renvoient une « promesse » de réponse ; `Box::pin`
        // les range dans une même boîte pour les traiter de la même façon.
        let answer: Answer = match purpose {
            Purpose::Save => {
                let mut dialog = dialog.set_can_create_directories(true);
                if let Some(file_name) = &options.file_name {
                    dialog = dialog.set_file_name(file_name);
                }
                Box::pin(dialog.save_file())
            }
            Purpose::Open => Box::pin(dialog.pick_file()),
        };
        // On attend la réponse sur un autre fil, pour ne pas bloquer le fil principal.
        std::thread::spawn(move || {
            let path = tauri::async_runtime::block_on(answer).map(|file| file.path().to_path_buf());
            let _ = sender.send(path);
        });
    })
    .map_err(|error| {
        AppError::Invalid(format!(
            "La fenêtre {window_name} n'a pas pu s'ouvrir ({error})."
        ))
    })?;

    receiver.recv().map_err(|_| {
        AppError::Invalid(format!(
            "La fenêtre {window_name} s'est fermée brutalement."
        ))
    })
}
