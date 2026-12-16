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
  /** Vrai si les données semblent abîmées : on propose de restaurer une sauvegarde. */
  canRestore: boolean;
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

/** Une occasion de la galerie : Bureau, Soirée, Week-end ou Sport. */
export type Occasion = { code: string; label: string };

/** Un vêtement d'un look, avec la taille de sa photo (pour la mise à plat). */
export type LookPiece = OutfitPiece & {
  /** Largeur et hauteur de la photo en pixels (null si elle manque). */
  photoWidth: number | null;
  photoHeight: number | null;
};

/** Un look de la galerie : une tenue enregistrée (voir src-tauri/src/looks.rs). */
export type Look = {
  id: number;
  outfitId: number;
  name: string;
  isFavorite: boolean;
  isSample: boolean;
  /** Codes des occasions, ex. ["office"]. */
  occasions: string[];
  /** Les moodboards où figure le look. */
  moodboardIds: number[];
  /** Les vêtements : veste, haut, bas, chaussures, puis accessoires. */
  pieces: LookPiece[];
  /** Nombre de jours où le look a été porté (d'après le planning). 0 = une « idée ». */
  wearCount: number;
  /** Dernier jour porté, "AAAA-MM-JJ". */
  lastWornOn: string | null;
  /** Prochain jour où il est prévu (aujourd'hui compris). */
  nextPlannedOn: string | null;
  createdAt: string;
};

/** Ce qu'on envoie pour enregistrer ou modifier un look. */
export type LookInput = {
  name: string;
  occasions: string[];
  isFavorite: boolean;
  moodboardIds: number[];
};

/** La réponse à « Ajouter à la galerie ». */
export type SavedLook = {
  look: Look;
  /** Faux si cette tenue était déjà dans la galerie (rien n'a changé). */
  created: boolean;
};

/** Un moodboard : des looks regroupés autour d'un thème. */
export type Moodboard = {
  id: number;
  name: string;
  /** Ses looks, du dernier ajouté au premier. */
  lookIds: number[];
  isSample: boolean;
  createdAt: string;
};

/** Un vêtement dans les statistiques (voir src-tauri/src/stats.rs). */
export type GarmentStat = {
  id: number;
  name: string;
  category: string;
  colorName: string;
  colorHex: string;
  photoPath: string | null;
  /** Nombre de jours où il a été porté. */
  wearCount: number;
  /** Dernier jour porté, "AAAA-MM-JJ". */
  lastWornOn: string | null;
  /** Le jour où il a été ajouté, "AAAA-MM-JJ". */
  addedOn: string;
};

/** Une catégorie et son nombre de pièces. */
export type CategoryShare = {
  code: string;
  /** Le nom au pluriel, ex. "Hauts". */
  label: string;
  garmentCount: number;
  /** Le total des « porté » de ses pièces. */
  wearCount: number;
};

/** Une couleur et son nombre de pièces. */
export type ColorShare = { name: string; hex: string; garmentCount: number };

/** Tout ce qu'affiche l'écran Statistiques. */
export type Stats = {
  garmentCount: number;
  neverWornCount: number;
  /** Pièces portées au moins une fois depuis le 1er du mois. */
  wornThisMonthCount: number;
  /** Les plus portées (5 au plus), de la plus portée à la moins portée. */
  mostWorn: GarmentStat[];
  /** Les moins portées (5 au plus), jamais portées d'abord, sans celles du podium. */
  leastWorn: GarmentStat[];
  /** Toutes les catégories, dans l'ordre des filtres. */
  byCategory: CategoryShare[];
  /** Les couleurs, de la plus fréquente à la plus rare. */
  byColor: ColorShare[];
  /** La durée choisie pour « pas portées depuis… » (1, 3, 6 ou 12 mois). */
  dormantMonths: number;
  /** Le jour limite, "AAAA-MM-JJ". */
  dormantSince: string;
  /** Les pièces pas portées depuis ce jour, de la plus oubliée à la moins oubliée. */
  dormant: GarmentStat[];
  /** Pièces ajoutées depuis ce jour et jamais portées (pas comptées dans `dormant`). */
  recentUnwornCount: number;
};

/** Les sortes de sauvegardes (la fin du nom du fichier). */
export type BackupKind = "auto" | "manuelle" | "avant-import";

/** Une sauvegarde du dossier « sauvegardes » (voir src-tauri/src/backups.rs). */
export type BackupFile = {
  /** Ex. "penderie-2026-12-15-09h30-auto.zip". */
  fileName: string;
  kind: BackupKind;
  /** "AAAA-MM-JJ HH:MM", à l'heure de l'ordinateur. */
  createdAt: string;
  /** Taille en octets. */
  size: number;
};

/** Les sauvegardes et leurs réglages. */
export type BackupOverview = {
  /** Chemin complet du dossier des sauvegardes. */
  folder: string;
  enabled: boolean;
  /** Nombre de sauvegardes automatiques gardées, et les choix possibles. */
  keep: number;
  keepChoices: number[];
  /** De la plus récente à la plus ancienne. */
  backups: BackupFile[];
  /** La place prise par les données (base + photos), en octets. */
  dataSize: number;
  /** Le problème de la dernière sauvegarde automatique (ex. disque plein). */
  lastError: string | null;
};

/** Ce que contiennent des données (affiché avant un import). */
export type DataCounts = {
  garments: number;
  sampleGarments: number;
  looks: number;
  moodboards: number;
  /** Jours du planning qui ont au moins une tenue. */
  plannedDays: number;
  photos: number;
};

/** Un zip prêt à être importé, en attente de confirmation (voir src-tauri/src/restore.rs). */
export type ImportPreview = {
  fileName: string;
  /** Quand et par quelle version le zip a été fait (null pour un zip fait à la main). */
  createdAt: string | null;
  appVersion: string | null;
  /** Ce que contient le zip. */
  incoming: DataCounts;
  /** Vêtements dont la photo manque dans le zip. */
  missingPhotos: number;
  /** Ce que contiennent les données actuelles (null si elles sont illisibles). */
  current: DataCounts | null;
};

/** Le résultat d'un import réussi. */
export type ImportDone = {
  /** La sauvegarde « avant import » des anciennes données. */
  safetyBackup: string | null;
  /** Le dossier où les anciennes données ont été mises de côté (si la sauvegarde a échoué). */
  setAside: string | null;
};

/** Un export des données réussi. */
export type Exported = { fileName: string; size: number };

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

  // Galerie : looks et moodboards
  listOccasions: () => invoke<Occasion[]>("list_occasions"),
  listLooks: () => invoke<Look[]>("list_looks"),
  saveLook: (garmentIds: number[], input: LookInput) =>
    invoke<SavedLook>("save_look", { garmentIds, input }),
  updateLook: (id: number, input: LookInput) => invoke<Look>("update_look", { id, input }),
  setLookFavorite: (id: number, favorite: boolean) =>
    invoke<Look>("set_look_favorite", { id, favorite }),
  deleteLook: (id: number) => invoke<void>("delete_look", { id }),
  listMoodboards: () => invoke<Moodboard[]>("list_moodboards"),
  createMoodboard: (name: string) => invoke<Moodboard>("create_moodboard", { name }),
  renameMoodboard: (id: number, name: string) => invoke<Moodboard>("rename_moodboard", { id, name }),
  deleteMoodboard: (id: number) => invoke<void>("delete_moodboard", { id }),
  setMoodboardLooks: (id: number, lookIds: number[]) =>
    invoke<Moodboard>("set_moodboard_looks", { id, lookIds }),

  // Statistiques
  getStats: (months: number) => invoke<Stats>("get_stats", { months }),

  // Tes données : sauvegardes, export et import
  backupOverview: () => invoke<BackupOverview>("backup_overview"),
  backupNow: () => invoke<BackupFile>("backup_now"),
  deleteBackup: (fileName: string) => invoke<void>("delete_backup", { fileName }),
  openBackupsFolder: () => invoke<void>("open_backups_folder"),
  /** Demande où enregistrer le zip, puis l'écrit (null = annulé). */
  exportData: () => invoke<Exported | null>("export_data"),
  openDataExportFolder: () => invoke<void>("open_data_export_folder"),
  /** Choisir un zip, puis le décompresser et le vérifier (null = annulé). Rien n'est encore remplacé. */
  chooseImportFile: () => invoke<ImportPreview | null>("choose_import_file"),
  /** Préparer la restauration d'une sauvegarde de la liste (comme un import). */
  prepareRestore: (fileName: string) => invoke<ImportPreview>("prepare_restore", { fileName }),
  /** Remplacer les données par celles de l'import préparé. */
  confirmImport: () => invoke<ImportDone>("confirm_import"),
  cancelImport: () => invoke<void>("cancel_import"),

  // Exporter un look en image : les photos arrivent en octets bruts, et l'image
  // dessinée repart de la même façon (numéro du look dans l'en-tête « look-id »).
  garmentPhoto: (garmentId: number) => invoke<ArrayBuffer>("garment_photo", { garmentId }),
  /** Demande où enregistrer l'image, puis l'écrit. Renvoie le nom du fichier (null = annulé). */
  exportLookImage: (lookId: number, png: Uint8Array) =>
    invoke<string | null>("export_look_image", png, { headers: { "look-id": String(lookId) } }),
  openExportFolder: () => invoke<void>("open_export_folder"),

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
