// Script exécuté AVANT la compilation de l'application.
// Il lit tauri.conf.json et prépare ce dont Tauri a besoin
// (icône du .exe sous Windows, liste des permissions, etc.).
fn main() {
    tauri_build::build()
}
