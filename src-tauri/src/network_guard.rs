//! Garde-fou réseau : la fenêtre de Penderie ne peut afficher QUE l'application.
//!
//! C'est une sécurité en plus de la CSP (voir tauri.conf.json) :
//! - la CSP empêche la page de *charger* quoi que ce soit depuis internet ;
//! - ce garde-fou empêche la fenêtre de *naviguer* vers un site web
//!   (par exemple si un lien `https://...` se glissait un jour dans l'interface).

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Runtime, Url};

/// Crée le petit « plugin » qui surveille chaque changement de page.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("network-guard")
        // Appelé AVANT chaque navigation : `true` = autorisée, `false` = refusée.
        .on_navigation(|_webview, url| {
            let allowed = is_app_url(url);
            if !allowed {
                eprintln!("[Penderie] Navigation refusée vers : {url}");
            }
            allowed
        })
        .build()
}

/// Vrai si l'adresse désigne l'application elle-même (et pas internet).
fn is_app_url(url: &Url) -> bool {
    match (url.scheme(), url.host_str()) {
        // Interface embarquée dans l'application (version finale) :
        //   macOS et Linux -> tauri://localhost
        //   Windows        -> http://tauri.localhost
        // Ces adresses ressemblent à des adresses web, mais Tauri les
        // intercepte : elles ne quittent jamais l'ordinateur.
        ("tauri", Some("localhost")) => true,
        ("http" | "https", Some("tauri.localhost")) => true,
        // Serveur de développement de Vite, autorisé SEULEMENT en mode
        // développement (`npm run tauri dev`) et seulement sur le port 1420.
        ("http", Some("127.0.0.1" | "localhost")) => {
            cfg!(debug_assertions) && url.port() == Some(1420)
        }
        // Page vide utilisée en interne par certains moteurs d'affichage.
        ("about", _) => url.as_str() == "about:blank",
        // Tout le reste (sites web, fichiers, etc.) est refusé.
        _ => false,
    }
}

// Tests automatiques : `cargo test` (dans le dossier src-tauri) les exécute.
#[cfg(test)]
mod tests {
    use super::*;

    fn check(address: &str) -> bool {
        is_app_url(&Url::parse(address).expect("adresse de test invalide"))
    }

    #[test]
    fn accepte_les_adresses_de_l_application() {
        assert!(check("tauri://localhost/index.html"));
        assert!(check("http://tauri.localhost/"));
        assert!(check("about:blank"));
    }

    #[test]
    fn refuse_internet() {
        assert!(!check("https://example.com/"));
        assert!(!check("http://tauri.localhost.example.com/"));
        assert!(!check("https://fonts.googleapis.com/css"));
        assert!(!check("file:///C:/Windows/System32/"));
    }

    #[test]
    fn serveur_de_dev_seulement_sur_le_port_1420() {
        // En mode test (comme en mode développement), le port 1420 est autorisé…
        assert_eq!(check("http://127.0.0.1:1420/"), cfg!(debug_assertions));
        // …mais jamais un autre port.
        assert!(!check("http://127.0.0.1:8080/"));
    }
}
