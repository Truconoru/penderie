// Configuration de Vite, l'outil qui « prépare » l'interface :
// il traduit le TypeScript et les fichiers .svelte en JavaScript et CSS
// ordinaires, que la WebView (le moteur d'affichage) sait lire.
// Documentation : https://vite.dev/config/
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [svelte()],

  // Ne pas effacer le terminal : on garde visibles les messages de Rust.
  clearScreen: false,

  // Serveur de développement (utilisé seulement avec `npm run tauri dev`).
  server: {
    // Tauri vient chercher l'interface à cette adresse précise (voir tauri.conf.json).
    port: 1420,
    strictPort: true,
    // 127.0.0.1 = « cet ordinateur uniquement » : le serveur n'est pas visible
    // depuis le réseau local.
    host: "127.0.0.1",
    // Le dossier Rust est surveillé par Tauri, pas par Vite.
    watch: { ignored: ["**/src-tauri/**"] },
  },

  build: {
    // Versions minimales des moteurs d'affichage visés :
    // WebView2 (Windows, basé sur Chrome) et WKWebView (macOS, basé sur Safari).
    target: ["chrome110", "safari15"],
  },
});
