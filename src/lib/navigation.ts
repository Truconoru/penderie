// Les écrans de l'application et leur place dans le menu latéral.

import type { IconName } from "./icons";

export type ScreenId = "wardrobe" | "outfits" | "gallery" | "planning" | "stats" | "scan";

export type ScreenInfo = {
  id: ScreenId;
  label: string;
  icon: IconName;
  /** Étape du plan où l'écran sera construit. */
  step: number;
  /** Ce que fera l'écran (affiché tant qu'il n'est pas construit). */
  description: string;
};

/** Les écrans du menu, dans l'ordre. */
export const MENU: ScreenInfo[] = [
  {
    id: "wardrobe",
    label: "Garde-robe",
    icon: "hanger",
    step: 2,
    description: "Tous tes vêtements, avec leurs fiches.",
  },
  {
    id: "outfits",
    label: "Tenues",
    icon: "outfit",
    step: 4,
    description:
      "Assembler une veste, un haut, un bas et des chaussures, avec des idées de combinaisons adaptées à la saison.",
  },
  {
    id: "gallery",
    label: "Galerie",
    icon: "gallery",
    step: 5,
    description: "Tes looks en « mise à plat », tes favoris, tes moodboards et l'export d'un look en image.",
  },
  {
    id: "planning",
    label: "Planning",
    icon: "calendar",
    step: 4,
    description: "Prévoir quoi porter dans la semaine, et noter ce que tu as porté.",
  },
  {
    id: "stats",
    label: "Statistiques",
    icon: "chart",
    step: 6,
    description: "Les pièces les plus et les moins portées, la répartition par catégorie et par couleur.",
  },
];

/** L'écran du gros bouton jaune « Numériser ». */
export const SCAN: ScreenInfo = {
  id: "scan",
  label: "Numériser",
  icon: "camera",
  step: 3,
  description:
    "Photographier un vêtement (webcam ou fichier), retirer le fond automatiquement, puis remplir sa fiche.",
};

export function screenInfo(id: ScreenId): ScreenInfo {
  return id === "scan" ? SCAN : (MENU.find((screen) => screen.id === id) ?? MENU[0]);
}
