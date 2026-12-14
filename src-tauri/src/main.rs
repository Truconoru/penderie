// Sous Windows, en version finale, on ne veut pas de fenêtre noire de console
// en plus de la fenêtre de l'application.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Point d'entrée du programme : il lance simplement l'application
// définie dans src/lib.rs.
fn main() {
    penderie_lib::run()
}
