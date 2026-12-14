// Outils pour l'écran « Numériser » : lire les fichiers choisis, préparer les
// pixels reçus de Rust pour les dessiner, proposer un nom de vêtement, et
// traduire les erreurs de la webcam en phrases compréhensibles.

/** Poids maximal d'une photo (le même que côté Rust, dans scan/photo.rs). */
export const MAX_PHOTO_BYTES = 50 * 1024 * 1024;

/** Ce qu'accepte le sélecteur de fichiers. Les photos HEIC d'iPhone sont
 *  proposées aussi : Rust expliquera comment les convertir. */
export const PHOTO_ACCEPT = "image/*,.heic,.heif";

/** Une photo en attente, avec son nom pour les messages. */
export type PendingPhoto = { name: string; file: File };

/** Le message affiché pour une photo de plus de 50 Mo. */
export const TOO_HEAVY = "Cette photo est trop lourde (plus de 50 Mo).";

/** Le contenu d'un fichier, en octets. */
export async function readBytes(file: Blob): Promise<Uint8Array> {
  // Vérifié avant de lire : inutile de charger 2 Go en mémoire pour les refuser.
  if (file.size > MAX_PHOTO_BYTES) throw new Error(TOO_HEAVY);
  try {
    return new Uint8Array(await file.arrayBuffer());
  } catch {
    // La WebView donne un message technique, en anglais (« The object can not
    // be found here »…) : on le remplace par une explication.
    throw new Error(
      "Le fichier n'a pas pu être lu : il a peut-être été déplacé, renommé ou supprimé, ou il se trouve sur un disque débranché.",
    );
  }
}

/** Vrai si le fichier ressemble à une image (d'après son type ou son extension). */
export function looksLikePhoto(file: File): boolean {
  return file.type.startsWith("image/") || /\.(jpe?g|png|webp|heic|heif|avif)$/i.test(file.name);
}

/** Les fichiers glissés-déposés, s'il y en a (et pas un texte ou un lien). */
export function droppedFiles(event: DragEvent): File[] {
  return Array.from(event.dataTransfer?.files ?? []);
}

/** Vrai si ce qu'on fait glisser au-dessus de la fenêtre contient des fichiers. */
export function isDraggingFiles(event: DragEvent): boolean {
  return Array.from(event.dataTransfer?.types ?? []).includes("Files");
}

/** Les pixels d'un brouillon, séparés en deux : la photo et le masque. */
export type DraftPixels = {
  width: number;
  height: number;
  /** La photo entière, opaque. */
  photo: ImageData;
  /** Le masque : un octet par pixel, 255 = vêtement, 0 = fond. */
  mask: Uint8Array;
};

/** Sépare les pixels reçus de Rust (rouge, vert, bleu, masque) en photo + masque. */
export function splitPixels(buffer: ArrayBuffer, width: number, height: number): DraftPixels {
  const rgba = new Uint8ClampedArray(buffer);
  const photo = new Uint8ClampedArray(rgba.length);
  const mask = new Uint8Array(width * height);
  for (let pixel = 0, index = 0; pixel < mask.length; pixel++, index += 4) {
    photo[index] = rgba[index];
    photo[index + 1] = rgba[index + 1];
    photo[index + 2] = rgba[index + 2];
    photo[index + 3] = 255;
    mask[pixel] = rgba[index + 3];
  }
  return { width, height, photo: new ImageData(photo, width, height), mask };
}

/** Un masque sous forme d'image : blanc, avec le masque comme transparence. */
export function maskToImageData(mask: Uint8Array, width: number, height: number): ImageData {
  const data = new Uint8ClampedArray(width * height * 4).fill(255);
  for (let pixel = 0; pixel < mask.length; pixel++) data[pixel * 4 + 3] = mask[pixel];
  return new ImageData(data, width, height);
}

/** L'inverse : la transparence d'une image redevient un masque. */
export function imageDataToMask(image: ImageData): Uint8Array {
  const mask = new Uint8Array(image.width * image.height);
  for (let pixel = 0; pixel < mask.length; pixel++) mask[pixel] = image.data[pixel * 4 + 3];
  return mask;
}

/** Un canevas (une zone de dessin) hors écran, de la taille donnée. */
export function makeCanvas(width: number, height: number): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  return canvas;
}

/**
 * Dessine le vêtement détouré : la photo, seulement là où le masque est opaque.
 * `photo` et `mask` sont deux canevas de même taille (le masque : blanc + transparence).
 */
export function drawCutout(
  context: CanvasRenderingContext2D,
  photo: HTMLCanvasElement,
  mask: HTMLCanvasElement,
) {
  context.clearRect(0, 0, context.canvas.width, context.canvas.height);
  context.drawImage(mask, 0, 0);
  // « source-in » : la photo ne se dessine que là où il y a déjà quelque chose (le masque).
  context.globalCompositeOperation = "source-in";
  context.drawImage(photo, 0, 0);
  context.globalCompositeOperation = "source-over";
}

// --- Le nom proposé pour le vêtement ----------------------------------------

/** Genre et nombre de chaque catégorie, pour accorder la couleur. */
const CATEGORY_AGREEMENT: Record<string, "m" | "f" | "fp"> = {
  top: "m", // un haut
  bottom: "m", // un bas
  outerwear: "f", // une veste
  shoes: "fp", // des chaussures
  accessory: "m", // un accessoire
};

/** Les couleurs qui s'accordent : [féminin, féminin pluriel].
 *  Les autres (marron, kaki, bleu marine…) ne changent jamais. */
const COLOR_AGREEMENT: Record<string, [string, string]> = {
  Blanc: ["blanche", "blanches"],
  Écru: ["écrue", "écrues"],
  Beige: ["beige", "beiges"],
  Noir: ["noire", "noires"],
  Rouge: ["rouge", "rouges"],
  Violet: ["violette", "violettes"],
};

/** Propose un nom de vêtement, ex. « Veste blanche », « Chaussures noires ». */
export function suggestName(categoryCode: string, categoryLabel: string, colorName: string): string {
  const agreement = CATEGORY_AGREEMENT[categoryCode] ?? "m";
  const forms = COLOR_AGREEMENT[colorName];
  let color = colorName.toLocaleLowerCase("fr");
  if (forms && agreement === "f") color = forms[0];
  if (forms && agreement === "fp") color = forms[1];
  return `${categoryLabel} ${color}`;
}

// --- La webcam ----------------------------------------------------------------

/** Traduit une erreur de la webcam en phrase compréhensible. */
export function cameraErrorMessage(error: unknown, os: string): string {
  // Le nom de l'erreur dit ce qui s'est passé. Attention : selon la WebView,
  // toutes les erreurs ne sont pas des DOMException (sous WebKit,
  // « OverconstrainedError » n'en est pas une) : on lit donc juste leur nom.
  const name =
    typeof error === "object" && error !== null && "name" in error && typeof error.name === "string"
      ? error.name
      : "";
  switch (name) {
    case "NotAllowedError":
    case "SecurityError":
      return os === "macos"
        ? "Penderie n'a pas le droit d'utiliser la caméra. Autorise-la dans Réglages Système › Confidentialité et sécurité › Caméra, puis réessaie."
        : "Penderie n'a pas le droit d'utiliser la caméra. Sous Windows : Paramètres › Confidentialité et sécurité › Caméra, autorise l'accès des applications de bureau, puis réessaie.";
    case "NotFoundError":
    case "OverconstrainedError":
      return "Aucune webcam n'a été trouvée. Branche une webcam, ou choisis plutôt des photos.";
    case "NotReadableError":
    case "AbortError":
      return "La webcam ne répond pas : une autre application l'utilise peut-être (visioconférence…). Ferme-la, puis réessaie.";
    default: {
      // Cas imprévu : une explication simple, puis le détail technique (utile pour chercher).
      const detail = error instanceof Error ? error.message : String(error);
      return `La webcam n'a pas pu démarrer. Vérifie qu'elle est bien branchée, puis réessaie (détail technique : ${detail}).`;
    }
  }
}

/** Vrai si la WebView sait utiliser une webcam. */
export function cameraSupported(): boolean {
  return typeof navigator.mediaDevices?.getUserMedia === "function";
}
