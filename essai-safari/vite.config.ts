// TEMPORAIRE (branche essai-safari) : pages d'essai pour Safari.
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  root: here("."),
  base: "./",
  plugins: [svelte({ configFile: here("../svelte.config.js") })],
  build: {
    target: ["safari15"],
    emptyOutDir: true,
    rollupOptions: { input: { index: here("index.html"), app: here("app.html") } },
  },
});
