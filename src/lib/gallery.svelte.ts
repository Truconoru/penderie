// Ce que l'écran Galerie garde en mémoire tant que l'application est ouverte :
// la vue (looks ou moodboards), le filtre choisi, le moodboard ouvert et le
// look affiché à droite. On peut ainsi aller composer une tenue et revenir
// au même endroit.

import type { Look } from "./api";

export type GalleryView = "looks" | "moodboards";

/** Les filtres des looks : « all », « favorites », « ideas », ou le code d'une occasion. */
export type LookFilter = string;

export const gallery = $state({
  view: "looks" as GalleryView,
  filter: "all" as LookFilter,
  /** Le moodboard ouvert (null = la liste des moodboards). */
  moodboardId: null as number | null,
  /** Le look affiché dans le panneau de droite. */
  selectedLookId: null as number | null,
  /** Le look à montrer en arrivant (celui qu'on vient d'ajouter depuis Tenues). */
  focusLookId: null as number | null,
});

/** Vrai si le look fait partie du filtre choisi. */
export function matchesFilter(look: Look, filter: LookFilter): boolean {
  if (filter === "all") return true;
  if (filter === "favorites") return look.isFavorite;
  // « Idées » : les looks imaginés mais jamais portés (même s'ils sont prévus).
  if (filter === "ideas") return look.wearCount === 0;
  return look.occasions.includes(filter);
}
