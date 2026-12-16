// Les écrans de l'application et leur place dans le menu latéral.

import type { IconName } from "./icons";

/**
 * Tous les écrans : les 5 du menu, « Numériser » (le gros bouton jaune)
 * et « Tes données » (la mention « Données stockées sur ce PC », en bas du menu).
 */
export type ScreenId = "wardrobe" | "outfits" | "gallery" | "planning" | "stats" | "scan" | "data";

export type MenuEntry = {
  id: ScreenId;
  label: string;
  icon: IconName;
};

/** Les écrans du menu, dans l'ordre. */
export const MENU: MenuEntry[] = [
  { id: "wardrobe", label: "Garde-robe", icon: "hanger" },
  { id: "outfits", label: "Tenues", icon: "outfit" },
  { id: "gallery", label: "Galerie", icon: "gallery" },
  { id: "planning", label: "Planning", icon: "calendar" },
  { id: "stats", label: "Statistiques", icon: "chart" },
];
