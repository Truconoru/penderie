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

/** Les couleurs proposées pour un vêtement numérisé. */
export type ColorSuggestions = {
  /** La couleur mesurée sur la photo, ex. "#3B4A6B". */
  measuredHex: string;
  /** La couleur de la palette retenue, puis deux alternatives proches. */
  choices: NamedColor[];
};

/** Le résultat de l'analyse d'une photo (voir src-tauri/src/scan/mod.rs). */
export type ScanResult = {
  /** Le numéro du brouillon gardé en mémoire par Rust. */
  draftId: number;
  width: number;
  height: number;
  /** Vrai si la photo avait déjà un fond transparent (gardé tel quel). */
  keptTransparency: boolean;
  /** Part de l'image gardée, de 0 à 1. */
  coverage: number;
  colors: ColorSuggestions;
};

/** Un vêtement d'une tenue du planning (voir src-tauri/src/outfits.rs). */
export type OutfitPiece = {
  garmentId: number;
  /** L'emplacement dans la tenue : "outerwear", "top", "bottom", "shoes" ou "accessory". */
  slot: string;
  name: string;
  colorHex: string;
  photoPath: string | null;
};

/** Une tenue placée sur un jour du planning. */
export type CalendarEntry = {
  id: number;
  /** "AAAA-MM-JJ" */
  day: string;
  outfitId: number;
  /** Vrai : portée. Faux : seulement prévue. */
  worn: boolean;
  pieces: OutfitPiece[];
};

export type Calendar = {
  /** La date du jour selon l'ordinateur, "AAAA-MM-JJ". */
  today: string;
  entries: CalendarEntry[];
};

/** Le résultat d'une modification du planning. */
export type CalendarChange = {
  entry: CalendarEntry;
  /** Nombre de vêtements dont le compteur « porté » a changé. */
  countersChanged: number;
  /** Vrai si rien n'a changé (la tenue était déjà dans cet état). */
  unchanged: boolean;
};

/** Une tenue proposée autour d'une pièce délaissée (voir src-tauri/src/suggestions.rs). */
export type Suggestion = { pieces: number[]; highlight: number };

export type SurpriseRequest = {
  season: string;
  /** Les vêtements de la tenue affichée. */
  current: number[];
  /** Les emplacements à ne pas changer. */
  locked: string[];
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

  // Tenues et planning
  surpriseOutfit: (request: SurpriseRequest) => invoke<number[]>("surprise_outfit", { request }),
  suggestOutfits: (season: string) => invoke<Suggestion[]>("suggest_outfits", { season }),
  listCalendar: (from: string, to: string) => invoke<Calendar>("list_calendar", { from, to }),
  /** Prévoit la tenue pour ce jour (`worn` faux), ou la note comme portée (`worn` vrai). */
  addToCalendar: (garmentIds: number[], day: string, worn: boolean) =>
    invoke<CalendarChange>("add_to_calendar", { garmentIds, day, worn }),
  setCalendarWorn: (entryId: number, worn: boolean) =>
    invoke<CalendarChange>("set_calendar_worn", { entryId, worn }),
  removeFromCalendar: (entryId: number) => invoke<number>("remove_from_calendar", { entryId }),

  // Numériser : la photo et le contour retouché sont envoyés en octets bruts
  // (bien plus rapide que du texte JSON pour des millions de pixels).
  scanPhoto: (bytes: Uint8Array) => invoke<ScanResult>("scan_photo", bytes),
  /** Les pixels du brouillon : 4 octets par pixel (rouge, vert, bleu, masque). */
  scanPixels: (draftId: number) => invoke<ArrayBuffer>("scan_pixels", { draftId }),
  scanSetMask: (draftId: number, mask: Uint8Array) =>
    invoke<ColorSuggestions>("scan_set_mask", mask, { headers: { "draft-id": String(draftId) } }),
  scanSave: (draftId: number, input: GarmentInput) => invoke<Garment>("scan_save", { draftId, input }),
  scanDiscard: (draftId: number) => invoke<void>("scan_discard", { draftId }),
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
