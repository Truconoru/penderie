// TEMPORAIRE (branche essai-safari) : de fausses réponses à la place du cœur Rust,
// pour afficher la vraie interface dans Safari.
import type { Garment, Look, LookPiece, Stats, CalendarEntry, GarmentStat } from "../src/lib/api";
import tshirt from "../src-tauri/samples/t-shirt-blanc.png";
import chemise from "../src-tauri/samples/chemise-en-jean.png";
import pull from "../src-tauri/samples/pull-col-roule.png";
import jean from "../src-tauri/samples/jean-brut.png";
import chino from "../src-tauri/samples/chino-kaki.png";
import velours from "../src-tauri/samples/pantalon-velours.png";
import blazer from "../src-tauri/samples/blazer-gris.png";
import trench from "../src-tauri/samples/trench-beige.png";
import manteau from "../src-tauri/samples/manteau-camel.png";
import baskets from "../src-tauri/samples/baskets-blanches.png";
import bottines from "../src-tauri/samples/bottines-marron.png";
import echarpe from "../src-tauri/samples/echarpe-moutarde.png";
import sac from "../src-tauri/samples/sac-cuir-camel.png";

const TODAY = "2026-12-17";

type Row = [string, string, string, string, string, string[], string[], number, string | null, number, number];
// photo, nom, catégorie, couleur, hex, saisons, étiquettes, porté, dernier jour, largeur, hauteur
const ROWS: Row[] = [
  [tshirt, "T-shirt blanc", "top", "Blanc", "#F1EEE6", ["spring", "summer"], ["basique", "coton"], 15, "2026-12-15", 506, 494],
  [chemise, "Chemise en jean", "top", "Bleu jean", "#4A6A8F", ["spring", "autumn", "winter"], ["décontracté", "denim"], 9, "2026-12-12", 510, 518],
  [pull, "Pull col roulé", "top", "Vert sapin", "#2F5D4F", ["autumn", "winter"], ["laine", "chaud"], 6, "2026-12-05", 522, 525],
  [jean, "Jean brut", "bottom", "Bleu nuit", "#1F2A44", [], ["basique", "denim"], 18, "2026-12-15", 306, 569],
  [chino, "Chino kaki", "bottom", "Kaki", "#7C7A45", ["spring", "summer"], ["bureau"], 4, "2026-10-02", 280, 551],
  [velours, "Pantalon en velours", "bottom", "Bordeaux", "#6E1F2E", ["autumn", "winter"], ["velours", "chaud"], 2, "2026-11-20", 280, 557],
  [blazer, "Blazer gris", "outerwear", "Gris", "#8A8D91", ["spring", "autumn", "winter"], ["bureau", "habillé"], 5, "2026-12-12", 494, 548],
  [trench, "Trench beige", "outerwear", "Beige", "#C9B48F", ["spring", "autumn"], ["pluie"], 0, null, 504, 581],
  [manteau, "Manteau en laine", "outerwear", "Camel", "#B07A45", ["autumn", "winter"], ["laine", "chaud"], 3, "2026-12-10", 510, 583],
  [baskets, "Baskets blanches", "shoes", "Blanc", "#EFEFEA", ["spring", "summer", "autumn"], ["confort", "basique"], 20, "2026-12-15", 569, 356],
  [bottines, "Bottines Chelsea", "shoes", "Marron", "#6B4A32", ["autumn", "winter"], ["cuir"], 7, "2026-12-10", 518, 438],
  [echarpe, "Écharpe moutarde", "accessory", "Moutarde", "#D4A23A", ["autumn", "winter"], ["laine"], 1, "2026-11-28", 277, 524],
  [sac, "Sac en cuir", "accessory", "Camel", "#A8743F", [], ["cuir", "bureau"], 8, "2026-12-12", 416, 449],
];

const garments: Garment[] = ROWS.map(([photo, name, category, colorName, colorHex, seasons, tags, wearCount, lastWornOn], index) => ({
  id: index + 1, name, category, brand: null, colorName, colorHex, seasons, tags, photoPath: photo,
  wearCount, lastWornOn, isSample: true, createdAt: "2026-11-01 10:00:00",
}));

function piece(id: number): LookPiece {
  const garment = garments[id - 1];
  const row = ROWS[id - 1];
  return {
    garmentId: id, slot: garment.category, name: garment.name, colorHex: garment.colorHex,
    photoPath: garment.photoPath, photoWidth: row[9], photoHeight: row[10],
  };
}

function look(id: number, name: string, ids: number[], occasions: string[], wearCount: number, lastWornOn: string | null, favorite = false): Look {
  return {
    id, outfitId: id, name, isFavorite: favorite, isSample: true, occasions, moodboardIds: id === 4 || id === 3 ? [1] : [],
    pieces: ids.map(piece), wearCount, lastWornOn, nextPlannedOn: id === 1 ? "2026-12-18" : null, createdAt: `2026-11-0${id} 10:00:00`,
  };
}

const looks: Look[] = [
  look(1, "Bureau chic", [7, 2, 5, 11, 13], ["office"], 2, "2026-12-12", true),
  look(2, "Balade au marché", [8, 1, 4, 10], ["weekend"], 1, "2026-11-17"),
  look(3, "Dîner en ville", [9, 3, 6, 11], ["evening"], 0, null),
  look(4, "Week-end au chalet", [9, 3, 4, 11, 12], ["weekend"], 0, null, true),
];

function entry(id: number, day: string, outfitId: number, worn: boolean): CalendarEntry {
  return { id, day, outfitId, worn, pieces: looks[outfitId - 1].pieces };
}

const calendar = {
  today: TODAY,
  entries: [
    entry(1, "2026-12-05", 2, true),
    entry(2, "2026-12-12", 1, true),
    entry(3, "2026-12-15", 2, true),
    entry(4, "2026-12-18", 1, false),
    entry(5, "2026-12-20", 4, false),
  ],
};

function stat(id: number): GarmentStat {
  const garment = garments[id - 1];
  return {
    id, name: garment.name, category: garment.category, colorName: garment.colorName, colorHex: garment.colorHex,
    photoPath: garment.photoPath, wearCount: garment.wearCount, lastWornOn: garment.lastWornOn, addedOn: "2026-06-01",
  };
}

const stats: Stats = {
  garmentCount: 13, neverWornCount: 1, wornThisMonthCount: 9,
  mostWorn: [10, 4, 1, 2, 11].map(stat),
  leastWorn: [8, 12, 6, 9, 5].map(stat),
  byCategory: [
    { code: "top", label: "Hauts", garmentCount: 3, wearCount: 30 },
    { code: "bottom", label: "Bas", garmentCount: 3, wearCount: 24 },
    { code: "outerwear", label: "Vestes", garmentCount: 3, wearCount: 8 },
    { code: "shoes", label: "Chaussures", garmentCount: 2, wearCount: 27 },
    { code: "accessory", label: "Accessoires", garmentCount: 2, wearCount: 9 },
  ],
  byColor: [
    { name: "Blanc", hex: "#F1EEE6", garmentCount: 2 },
    { name: "Camel", hex: "#B07A45", garmentCount: 2 },
    { name: "Bleu jean", hex: "#4A6A8F", garmentCount: 1 },
    { name: "Vert sapin", hex: "#2F5D4F", garmentCount: 1 },
    { name: "Bleu nuit", hex: "#1F2A44", garmentCount: 1 },
    { name: "Kaki", hex: "#7C7A45", garmentCount: 1 },
    { name: "Bordeaux", hex: "#6E1F2E", garmentCount: 1 },
    { name: "Gris", hex: "#8A8D91", garmentCount: 1 },
    { name: "Beige", hex: "#C9B48F", garmentCount: 1 },
    { name: "Marron", hex: "#6B4A32", garmentCount: 1 },
  ],
  dormantMonths: 1, dormantSince: "2026-11-17",
  dormant: [8, 5, 12].map(stat),
  recentUnwornCount: 0,
};

const responses: Record<string, (args: Record<string, unknown>) => unknown> = {
  app_info: () => ({
    appName: "Penderie", version: "0.8.0", os: "macos",
    dataDir: "/Users/essai/Library/Application Support/Penderie/data", startupError: null, canRestore: false,
  }),
  get_settings: () => ({}),
  set_setting: () => null,
  list_categories: () => [
    { code: "top", label: "Haut", labelPlural: "Hauts" },
    { code: "bottom", label: "Bas", labelPlural: "Bas" },
    { code: "outerwear", label: "Veste", labelPlural: "Vestes" },
    { code: "shoes", label: "Chaussures", labelPlural: "Chaussures" },
    { code: "accessory", label: "Accessoire", labelPlural: "Accessoires" },
  ],
  list_seasons: () => [
    { code: "spring", label: "Printemps" },
    { code: "summer", label: "Été" },
    { code: "autumn", label: "Automne" },
    { code: "winter", label: "Hiver" },
  ],
  color_palette: () => stats.byColor.map(({ name, hex }) => ({ name, hex })),
  list_garments: ({ query }) =>
    typeof query === "string" && query
      ? garments.filter((garment) => garment.name.toLowerCase().includes(query.toLowerCase()))
      : garments,
  surprise_outfit: () => [7, 2, 5, 11],
  suggest_outfits: () => [
    { pieces: [8, 1, 4, 10], highlight: 8 },
    { pieces: [9, 3, 6, 11, 12], highlight: 12 },
    { pieces: [7, 2, 5, 10], highlight: 5 },
  ],
  list_calendar: () => calendar,
  list_occasions: () => [
    { code: "office", label: "Bureau" },
    { code: "evening", label: "Soirée" },
    { code: "weekend", label: "Week-end" },
    { code: "sport", label: "Sport" },
  ],
  list_looks: () => looks,
  list_moodboards: () => [{ id: 1, name: "Envies d'hiver", lookIds: [4, 3], isSample: true, createdAt: "2026-11-05 10:00:00" }],
  get_stats: () => stats,
  backup_overview: () => ({
    folder: "/Users/essai/Library/Application Support/Penderie/sauvegardes",
    enabled: true, keep: 5, keepChoices: [3, 5, 10, 20],
    backups: [
      { fileName: "penderie-2026-12-17-09h05-auto.zip", kind: "auto", createdAt: "2026-12-17 09:05", size: 1_250_000 },
      { fileName: "penderie-2026-12-16-18h30-manuelle.zip", kind: "manuelle", createdAt: "2026-12-16 18:30", size: 1_240_000 },
    ],
    dataSize: 1_400_000, lastError: null,
  }),
};

const calls: string[] = [];
(window as unknown as { __calls: string[] }).__calls = calls;
(window as unknown as { __TAURI_INTERNALS__: unknown }).__TAURI_INTERNALS__ = {
  convertFileSrc: (path: string) => path,
  invoke: async (command: string, args: Record<string, unknown> = {}) => {
    calls.push(command);
    // ?latence=1 : un petit délai, comme les vraies réponses de Rust.
    if (new URLSearchParams(location.search).has("latence")) {
      await new Promise((done) => setTimeout(done, command === "list_garments" ? 120 : 40));
    }
    const answer = responses[command];
    if (!answer) throw `« ${command} » n'existe pas dans la page d'essai`;
    return structuredClone(answer(args));
  },
};

// Les erreurs de la page, lues par le script d'essai.
const errors: string[] = [];
(window as unknown as { __errors: string[] }).__errors = errors;
window.addEventListener("error", (event) => errors.push(event.message));
window.addEventListener("unhandledrejection", (event) => errors.push(String(event.reason)));
