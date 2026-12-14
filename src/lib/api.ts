// Le « pont » vers le cœur Rust : une fonction TypeScript par commande Rust.
//
// Chaque fonction appelle `invoke("nom_de_la_commande", { paramètres })`.
// Les types ci-dessous décrivent les données échangées : ils doivent
// correspondre aux structures Rust (src-tauri/src/commands.rs, garments.rs…).
// Si l'un change, il faut changer l'autre.
//
// En cas d'erreur, la promesse est rejetée avec une phrase en français,
// écrite côté Rust (src-tauri/src/error.rs). `errorMessage` la récupère.

import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export type AppInfo = {
  appName: string;
  version: string;
  /** "windows", "macos" ou "linux" */
  os: string;
  /** Chemin complet du dossier des données. */
  dataDir: string | null;
  /** Problème rencontré au démarrage (base abîmée, disque plein…). */
  startupError: string | null;
};

export type Category = { code: string; label: string; labelPlural: string };
export type Season = { code: string; label: string };
export type NamedColor = { name: string; hex: string };

export type Garment = {
  id: number;
  name: string;
  /** Code de la catégorie, ex. "top". */
  category: string;
  brand: string | null;
  colorName: string;
  colorHex: string;
  /** Codes des saisons, ex. ["autumn", "winter"]. */
  seasons: string[];
  tags: string[];
  /** Chemin complet de la photo sur le disque. */
  photoPath: string | null;
  wearCount: number;
  /** Dernier jour porté, au format "AAAA-MM-JJ". */
  lastWornOn: string | null;
  isSample: boolean;
  createdAt: string;
};

/** Ce qu'on envoie pour enregistrer une fiche. */
export type GarmentInput = {
  name: string;
  category: string;
  brand: string | null;
  colorName: string;
  colorHex: string;
  seasons: string[];
  tags: string[];
};

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  listCategories: () => invoke<Category[]>("list_categories"),
  listSeasons: () => invoke<Season[]>("list_seasons"),
  colorPalette: () => invoke<NamedColor[]>("color_palette"),
  listGarments: (query: string | null = null) => invoke<Garment[]>("list_garments", { query }),
  updateGarment: (id: number, input: GarmentInput) =>
    invoke<Garment>("update_garment", { id, input }),
  deleteGarment: (id: number) => invoke<void>("delete_garment", { id }),
  loadSamples: () => invoke<number>("load_samples"),
  removeSamples: () => invoke<number>("remove_samples"),
  getSettings: () => invoke<Record<string, string>>("get_settings"),
  setSetting: (key: string, value: string) => invoke<void>("set_setting", { key, value }),
  openDataFolder: () => invoke<void>("open_data_folder"),
};

/**
 * Adresse à donner à une balise <img> pour afficher une photo du dossier des données.
 * La WebView n'a pas le droit de lire le disque directement : elle passe par le
 * « protocole asset » de Tauri, limité au dossier des photos (voir state.rs).
 */
export function photoUrl(path: string | null): string | null {
  return path ? convertFileSrc(path) : null;
}

/** Le texte d'une erreur renvoyée par Rust (ou par la WebView). */
export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return String(error);
}
