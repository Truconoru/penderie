// Configuration de Svelte (le framework de l'interface).
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default {
  // Permet d'écrire du TypeScript dans les balises <script lang="ts"> des fichiers .svelte.
  preprocess: vitePreprocess(),
};
