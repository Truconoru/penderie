// L'image d'un look, exportée en PNG pour la partager.
//
// Elle est dessinée dans un « canvas » (une zone de dessin de la page) : la
// mise à plat (exactement celle de la galerie, voir flatlay.ts), puis les
// occasions, le nom du look et la liste de ses pièces. Les couleurs sont
// celles du thème clair, quel que soit le thème choisi : l'image est faite
// pour être envoyée à quelqu'un.
//
// Les photos des vêtements arrivent en octets, envoyés par Rust : une image
// affichée avec une adresse « asset » viendrait d'une autre « origine », et
// le navigateur interdirait alors de transformer le dessin en fichier.

import { api, type Look, type LookPiece } from "./api";
import { BOARD_HEIGHT, BOARD_WIDTH, layoutFlatlay } from "./flatlay";

/** Largeur de l'image, en pixels (sa hauteur dépend de la longueur du texte). */
const WIDTH = 1200;
const PADDING = 64;
/** Pixels par unité de la planche (elle fait 100 × 125 unités, voir flatlay.ts). */
const UNIT = (WIDTH - 2 * PADDING) / BOARD_WIDTH;
const BOARD_PIXEL_HEIGHT = BOARD_HEIGHT * UNIT;
const TEXT_WIDTH = WIDTH - 2 * PADDING;

/** La palette de l'application (thème clair). */
const COLORS = {
  background: "#F4F2EE",
  board: "#FFFFFF",
  border: "#DDD8CF",
  text: "#1C1B19",
  muted: "#6B675F",
  accent: "#2F5D50",
};

const LABEL_FONT = '600 22px "Inter", sans-serif';
const TITLE_FONT = '600 54px "Space Grotesk", sans-serif';
const TEXT_FONT = '400 26px "Inter", sans-serif';

type TextLine = { text: string; font: string; color: string; y: number };

/**
 * Dessine l'image d'un look et la renvoie au format PNG (en octets).
 * `occasionLabels` : les noms de ses occasions (« Bureau »…), écrits au-dessus du nom.
 */
export async function drawLookImage(look: Look, occasionLabels: string[]): Promise<Uint8Array> {
  // Les polices doivent être chargées avant d'écrire, sinon le navigateur
  // en prendrait une autre.
  await Promise.all([LABEL_FONT, TITLE_FONT, TEXT_FONT].map((font) => document.fonts.load(font)));
  const photos = await loadPhotos(look.pieces);
  try {
    const canvas = document.createElement("canvas");
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Le dessin de l'image n'est pas disponible sur cet ordinateur.");

    // 1. Le texte d'abord : sa longueur donne la hauteur de l'image.
    const text = layoutText(context, look, occasionLabels);
    canvas.width = WIDTH;
    canvas.height = text.height; // (changer la taille remet le dessin à zéro)
    context.imageSmoothingQuality = "high";

    // 2. Le fond, et la planche : une carte blanche aux coins arrondis.
    context.fillStyle = COLORS.background;
    context.fillRect(0, 0, WIDTH, text.height);
    roundedRectangle(context, PADDING, PADDING, TEXT_WIDTH, BOARD_PIXEL_HEIGHT, 28);
    context.fillStyle = COLORS.board;
    context.fill();
    context.lineWidth = 2;
    context.strokeStyle = COLORS.border;
    context.stroke();

    // 3. Les vêtements, posés sur la planche.
    drawPieces(context, look.pieces, photos);

    // 4. Le texte.
    context.textBaseline = "top";
    for (const line of text.lines) {
      context.font = line.font;
      context.fillStyle = line.color;
      context.fillText(line.text, PADDING, line.y);
    }
    return await toPng(canvas);
  } finally {
    for (const photo of photos.values()) URL.revokeObjectURL(photo.src);
  }
}

/** Place les lignes de texte sous la planche et calcule la hauteur de l'image. */
function layoutText(
  context: CanvasRenderingContext2D,
  look: Look,
  occasionLabels: string[],
): { lines: TextLine[]; height: number } {
  const lines: TextLine[] = [];
  let y = PADDING + BOARD_PIXEL_HEIGHT + 46;

  if (occasionLabels.length > 0) {
    context.font = LABEL_FONT;
    const label = ellipsize(context, occasionLabels.join(" · ").toUpperCase(), TEXT_WIDTH);
    lines.push({ text: label, font: LABEL_FONT, color: COLORS.accent, y });
    y += 40;
  }
  context.font = TITLE_FONT;
  for (const text of wrapText(context, look.name, TEXT_WIDTH, 2)) {
    lines.push({ text, font: TITLE_FONT, color: COLORS.text, y });
    y += 64;
  }
  y += 6;
  context.font = TEXT_FONT;
  const pieceNames = look.pieces.map((piece) => piece.name).join(" · ");
  for (const text of wrapText(context, pieceNames, TEXT_WIDTH, 2)) {
    lines.push({ text, font: TEXT_FONT, color: COLORS.muted, y });
    y += 38;
  }
  return { lines, height: Math.ceil(y + PADDING - 20) };
}

/** Dessine les pièces à leur place, avec une ombre douce sous chacune. */
function drawPieces(
  context: CanvasRenderingContext2D,
  pieces: LookPiece[],
  photos: Map<number, HTMLImageElement>,
) {
  // Si Rust n'a pas pu lire la taille d'une photo, on prend celle de l'image chargée.
  const measured = pieces.map((piece) => {
    const photo = photos.get(piece.garmentId);
    return photo && !piece.photoWidth
      ? { ...piece, photoWidth: photo.naturalWidth, photoHeight: photo.naturalHeight }
      : piece;
  });

  for (const item of layoutFlatlay(measured)) {
    const width = item.width * UNIT;
    const height = item.height * UNIT;
    context.save();
    // On se place au centre de la pièce, et on tourne autour de ce point.
    context.translate(PADDING + item.x * UNIT + width / 2, PADDING + item.y * UNIT + height / 2);
    context.rotate((item.rotation * Math.PI) / 180);
    const photo = photos.get(item.piece.garmentId);
    if (photo) {
      context.shadowColor = "rgba(28, 27, 25, 0.16)";
      context.shadowBlur = 26;
      context.shadowOffsetY = 12;
      context.drawImage(photo, -width / 2, -height / 2, width, height);
    } else {
      // Pas de photo : une pastille de la couleur du vêtement, comme à l'écran.
      context.beginPath();
      context.arc(0, 0, Math.min(width, height) * 0.3, 0, Math.PI * 2);
      context.fillStyle = item.piece.colorHex;
      context.fill();
      context.lineWidth = 2;
      context.strokeStyle = "rgba(0, 0, 0, 0.18)";
      context.stroke();
    }
    context.restore();
  }
}

/** Les photos des pièces, prêtes à dessiner. Une photo manquante ou illisible
 *  n'y figure pas : la pièce sera dessinée en pastille de couleur. */
async function loadPhotos(pieces: LookPiece[]): Promise<Map<number, HTMLImageElement>> {
  const photos = new Map<number, HTMLImageElement>();
  await Promise.all(
    pieces
      .filter((piece) => piece.photoPath)
      .map(async (piece) => {
        const photo = await loadPhoto(piece.garmentId);
        if (photo) photos.set(piece.garmentId, photo);
      }),
  );
  return photos;
}

async function loadPhoto(garmentId: number): Promise<HTMLImageElement | null> {
  let url: string | null = null;
  try {
    const bytes = await api.garmentPhoto(garmentId);
    // Une adresse « blob: » désigne des octets gardés en mémoire par la page.
    url = URL.createObjectURL(new Blob([bytes]));
    const image = new Image();
    image.src = url;
    await image.decode();
    return image;
  } catch {
    if (url) URL.revokeObjectURL(url);
    return null;
  }
}

/** Transforme le dessin en fichier PNG (en octets). */
function toPng(canvas: HTMLCanvasElement): Promise<Uint8Array> {
  return new Promise((resolve, reject) => {
    canvas.toBlob((blob) => {
      if (!blob) {
        reject(new Error("L'image n'a pas pu être créée (mémoire insuffisante ?)."));
        return;
      }
      blob.arrayBuffer().then((buffer) => resolve(new Uint8Array(buffer)), reject);
    }, "image/png");
  });
}

/** Coupe un texte en lignes d'au plus `maxWidth` pixels, dans la police du
 *  contexte. Au-delà de `maxLines` lignes, la dernière finit par « … ». */
function wrapText(
  context: CanvasRenderingContext2D,
  text: string,
  maxWidth: number,
  maxLines: number,
): string[] {
  const lines: string[] = [];
  let current = "";
  for (const word of text.split(/\s+/).filter(Boolean)) {
    const candidate = current ? `${current} ${word}` : word;
    if (current && context.measureText(candidate).width > maxWidth) {
      lines.push(current);
      current = word;
    } else {
      current = candidate;
    }
  }
  if (current) lines.push(current);

  const kept = lines.slice(0, maxLines).map((line) => ellipsize(context, line, maxWidth));
  if (lines.length > maxLines) {
    const last = maxLines - 1;
    kept[last] = ellipsize(context, `${lines[last]} ${lines.slice(maxLines).join(" ")}`, maxWidth, true);
  }
  return kept;
}

/** Raccourcit un texte trop long et ajoute « … » (`force` : même s'il tient). */
function ellipsize(context: CanvasRenderingContext2D, text: string, maxWidth: number, force = false): string {
  if (!force && context.measureText(text).width <= maxWidth) return text;
  let end = text.length;
  while (end > 0 && context.measureText(`${text.slice(0, end).trimEnd()}…`).width > maxWidth) end--;
  return `${text.slice(0, end).trimEnd()}…`;
}

/** Trace un rectangle aux coins arrondis (à remplir ou à entourer ensuite). */
function roundedRectangle(
  context: CanvasRenderingContext2D,
  x: number,
  y: number,
  width: number,
  height: number,
  radius: number,
) {
  context.beginPath();
  context.moveTo(x + radius, y);
  context.arcTo(x + width, y, x + width, y + height, radius);
  context.arcTo(x + width, y + height, x, y + height, radius);
  context.arcTo(x, y + height, x, y, radius);
  context.arcTo(x, y, x + width, y, radius);
  context.closePath();
}
