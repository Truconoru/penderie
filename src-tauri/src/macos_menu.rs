//! La barre de menus de la version Mac, en français.
//!
//! Sur un Mac, chaque application a ses menus tout en haut de l'écran
//! (« Penderie », « Édition », « Fenêtre »…). Tauri en crée par défaut, mais
//! en anglais (« Edit », « Copy »…). Ce module les recrée en français, avec
//! les mêmes commandes : ce sont les menus « standard » de macOS, que le
//! système sait faire fonctionner tout seul (copier, coller, masquer,
//! quitter…). Ils donnent aussi les raccourcis clavier habituels (⌘C, ⌘V,
//! ⌘Q…) : sans menu « Édition », ⌘C et ⌘V ne marcheraient pas dans les champs
//! de texte.
//!
//! Le module est utilisé seulement sous macOS (voir lib.rs), mais il est
//! compilé partout : les tests et les vérifications sous Linux et Windows
//! contrôlent donc aussi ce code.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use tauri::menu::{AboutMetadata, Menu, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Wry};

/// Fabrique la barre de menus. Appelée une fois, au démarrage.
pub fn build(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    // Ce qu'affiche « À propos de Penderie » : nom, version et mention légale.
    let about = AboutMetadata {
        name: Some("Penderie".into()),
        version: Some(app.package_info().version.to_string()),
        copyright: app.config().bundle.copyright.clone(),
        ..Default::default()
    };

    // Le menu au nom de l'application, à côté de la pomme.
    let app_menu = Submenu::with_items(
        app,
        "Penderie",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("À propos de Penderie"), Some(about))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, Some("Services"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some("Masquer Penderie"))?,
            &PredefinedMenuItem::hide_others(app, Some("Masquer les autres"))?,
            &PredefinedMenuItem::show_all(app, Some("Tout afficher"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, Some("Quitter Penderie"))?,
        ],
    )?;

    let file_menu = Submenu::with_items(
        app,
        "Fichier",
        true,
        &[&PredefinedMenuItem::close_window(
            app,
            Some("Fermer la fenêtre"),
        )?],
    )?;

    // Les commandes du texte : elles agissent sur le champ de saisie actif.
    let edit_menu = Submenu::with_items(
        app,
        "Édition",
        true,
        &[
            &PredefinedMenuItem::undo(app, Some("Annuler"))?,
            &PredefinedMenuItem::redo(app, Some("Rétablir"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some("Couper"))?,
            &PredefinedMenuItem::copy(app, Some("Copier"))?,
            &PredefinedMenuItem::paste(app, Some("Coller"))?,
            &PredefinedMenuItem::select_all(app, Some("Tout sélectionner"))?,
        ],
    )?;

    let view_menu = Submenu::with_items(
        app,
        "Présentation",
        true,
        &[&PredefinedMenuItem::fullscreen(app, Some("Plein écran"))?],
    )?;

    let window_menu = Submenu::with_items(
        app,
        "Fenêtre",
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some("Placer dans le Dock"))?,
            &PredefinedMenuItem::maximize(app, Some("Réduire/agrandir"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::bring_all_to_front(app, Some("Tout ramener au premier plan"))?,
        ],
    )?;

    Menu::with_items(
        app,
        &[&app_menu, &file_menu, &edit_menu, &view_menu, &window_menu],
    )
}

#[cfg(test)]
mod tests {
    /// Le menu n'est branché que sous macOS : ce test vérifie, sur tous les
    /// systèmes, que `build` a bien la forme attendue par Tauri.
    #[test]
    fn le_menu_se_branche_sur_tauri() {
        let _builder = tauri::Builder::<tauri::Wry>::default().menu(super::build);
    }
}
