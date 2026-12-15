// La tenue en cours de composition (écran Tenues), et ce qui va avec :
// les emplacements, les saisons, la semaine affichée.
//
// Comme scanMemory, cet état est gardé tant que l'application reste ouverte :
// on peut aller voir la garde-robe et revenir sans perdre sa tenue.

import type { Garment } from "./api";
import { isWeekend, mondayOf } from "./days";

/** Les quatre emplacements principaux, dans l'ordre d'affichage. Ce sont
 *  aussi les codes des catégories (voir la table `categories`). */
export const MAIN_SLOTS = ["outerwear", "top", "bottom", "shoes"] as const;
export type MainSlot = (typeof MAIN_SLOTS)[number];
/** Les accessoires, seuls à pouvoir être plusieurs. */
export const ACCESSORY = "accessory";
export type Slot = MainSlot | typeof ACCESSORY;
/** Même limite que côté Rust (outfits.rs). */
export const ACCESSORIES_MAX = 4;

/** Une demande faite à l'écran Tenues depuis un autre écran. */
export type ComposerRequest =
  /** « Créer une tenue avec » (garde-robe) : partir de ce vêtement. */
  | { kind: "start"; garmentId: number }
  /** « Ouvrir dans Tenues » (planning ou galerie) : afficher cette tenue.
   *  Depuis le planning, `day` fait aussi afficher la semaine de ce jour. */
  | { kind: "open"; garmentIds: number[]; day?: string };

export const composer = $state({
  /** Le vêtement de chaque emplacement principal (son numéro), ou null. */
  slots: emptySlots(),
  /** Les accessoires choisis (numéros). */
  accessories: [] as number[],
  /** Les emplacements verrouillés : « Surprends-moi » n'y touche pas. */
  locked: [] as Slot[],
  /** La saison choisie (null = celle du mois en cours). */
  season: null as string | null,
  /** Le lundi de la semaine affichée dans « Planifier » (null = cette semaine). */
  week: null as string | null,
  /** Afficher aussi samedi et dimanche. */
  showWeekend: false,
  /** Le jour choisi dans le planning (« Composer une tenue pour ce jour ») :
   *  il est mis en avant dans « Planifier » jusqu'à ce qu'on y prévoie une tenue. */
  targetDay: null as string | null,
  request: null as ComposerRequest | null,
});

/** Affiche dans « Planifier » la semaine de ce jour, avec le week-end s'il le faut. */
export function showWeekOf(day: string) {
  composer.week = mondayOf(day);
  if (isWeekend(day)) composer.showWeekend = true;
}

function emptySlots(): Record<MainSlot, number | null> {
  return { outerwear: null, top: null, bottom: null, shoes: null };
}

export function isMainSlot(code: string): code is MainSlot {
  return (MAIN_SLOTS as readonly string[]).includes(code);
}

/** L'emplacement d'un vêtement dans une tenue : celui de sa catégorie. */
export function slotOf(garment: Garment): Slot {
  return isMainSlot(garment.category) ? garment.category : ACCESSORY;
}

/** Les numéros des vêtements de la tenue en cours. */
export function composedIds(): number[] {
  const main = MAIN_SLOTS.map((slot) => composer.slots[slot]).filter((id) => id !== null);
  return [...main, ...composer.accessories];
}

/**
 * Remplace la tenue par ces vêtements, chacun à l'emplacement de sa catégorie.
 * Les vêtements inconnus (supprimés entre-temps) sont ignorés.
 */
export function setComposition(ids: number[], wardrobe: Garment[]) {
  const slots = emptySlots();
  const accessories: number[] = [];
  for (const id of ids) {
    const garment = wardrobe.find((item) => item.id === id);
    if (!garment) continue;
    const slot = slotOf(garment);
    if (slot === ACCESSORY) {
      if (accessories.length < ACCESSORIES_MAX && !accessories.includes(id)) accessories.push(id);
    } else if (slots[slot] === null) {
      slots[slot] = id;
    }
  }
  composer.slots = slots;
  composer.accessories = accessories;
}

/** Vrai si les deux listes contiennent les mêmes vêtements (dans n'importe quel ordre). */
export function samePieces(a: number[], b: number[]): boolean {
  return a.length === b.length && a.every((id) => b.includes(id));
}

// --- Les saisons -------------------------------------------------------------

/** La saison d'un jour, d'après son mois (hémisphère nord, mois entiers) :
 *  mars à mai = printemps, juin à août = été, septembre à novembre = automne,
 *  décembre à février = hiver. */
export function seasonOfDay(day: string): string {
  const month = Number(day.slice(5, 7));
  if (month >= 3 && month <= 5) return "spring";
  if (month >= 6 && month <= 8) return "summer";
  if (month >= 9 && month <= 11) return "autumn";
  return "winter";
}

/** Vrai si le vêtement se porte pendant cette saison (même règle que côté
 *  Rust : un vêtement sans saison indiquée va avec toutes). */
export function fitsSeason(garment: Garment, season: string): boolean {
  return garment.seasons.length === 0 || garment.seasons.includes(season);
}

/**
 * Parmi les saisons d'un vêtement, la plus proche de `from` dans l'année.
 * À égalité, la saison à venir l'emporte (en hiver, un vêtement de printemps
 * et d'automne donne le printemps). `order` : les saisons dans l'ordre de l'année.
 */
export function nearestSeason(codes: string[], from: string, order: string[]): string {
  const start = order.indexOf(from);
  let best = codes[0] ?? from;
  let bestScore = Infinity;
  for (const code of codes) {
    const index = order.indexOf(code);
    if (index < 0 || start < 0) continue;
    const ahead = (index - start + order.length) % order.length;
    const behind = (start - index + order.length) % order.length;
    // Distance doublée, +1 si on recule : à distance égale, avancer gagne.
    const score = ahead <= behind ? ahead * 2 : behind * 2 + 1;
    if (score < bestScore) {
      bestScore = score;
      best = code;
    }
  }
  return best;
}
