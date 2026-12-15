// La « mise à plat » d'un look : ses vêtements posés côte à côte sur une
// planche, comme sur une photo prise d'en haut (un « flat lay »).
//
// Ce calcul sert deux fois : pour afficher les looks dans la galerie (HTML)
// et pour dessiner l'image exportée (canvas, voir lookImage.ts). Les deux
// montrent donc exactement la même composition.
//
// Le principe :
// 1. chaque pièce reçoit une taille « naturelle » : une surface qui dépend de
//    son type (un manteau est plus grand qu'un sac) et la forme de sa photo
//    (un pantalon est haut et étroit, des baskets sont larges et basses) ;
// 2. les pièces sont rangées en deux colonnes : à gauche la veste et le bas,
//    à droite le haut, les accessoires (deux par rangée) et les chaussures
//    (sans veste, le haut passe à gauche, au-dessus du bas) ;
// 3. le tout est agrandi ou réduit pour remplir la planche, puis centré ;
// 4. chaque pièce est un peu inclinée (entre -3 et +3 degrés), toujours de la
//    même façon pour un même vêtement : l'ensemble paraît posé à la main.

/** La planche, en « unités » : 100 de large, 125 de haut (format 4:5). */
export const BOARD_WIDTH = 100;
export const BOARD_HEIGHT = 125;

/** Ce que la mise à plat doit savoir d'une pièce. */
export type FlatPiece = {
  garmentId: number;
  /** L'emplacement : "outerwear", "top", "bottom", "shoes" ou "accessory". */
  slot: string;
  /** La taille de la photo en pixels (null si inconnue). */
  photoWidth: number | null;
  photoHeight: number | null;
};

/** Une pièce placée sur la planche : rectangle en unités de la planche
 *  (x, y = coin en haut à gauche), et inclinaison en degrés. */
export type PlacedPiece<T extends FlatPiece> = {
  piece: T;
  x: number;
  y: number;
  width: number;
  height: number;
  rotation: number;
};

/** La surface « naturelle » de chaque type de pièce (1 = celle d'une veste). */
const NATURAL_AREA: Record<string, number> = {
  outerwear: 1,
  top: 0.8,
  bottom: 0.9,
  shoes: 0.42,
  accessory: 0.32,
};

/** La forme supposée (largeur / hauteur) quand la photo manque. */
const DEFAULT_RATIO: Record<string, number> = {
  outerwear: 0.85,
  top: 1,
  bottom: 0.5,
  shoes: 1.4,
  accessory: 1,
};

/** L'espace entre deux pièces, en unités « naturelles » (comme les tailles). */
const GAP = 0.1;
/** La marge autour de la composition, en unités de la planche. */
const MARGIN = 8;
/** Agrandissement maximal : une tenue de une ou deux pièces ne devient pas géante. */
const MAX_SCALE = 58;

type Box<T> = { piece: T; width: number; height: number };
type Row<T> = { boxes: Box<T>[]; width: number; height: number };

/** Place les pièces d'un look sur la planche (dans l'ordre où les dessiner). */
export function layoutFlatlay<T extends FlatPiece>(pieces: T[]): PlacedPiece<T>[] {
  const boxes = (slot: string) => pieces.filter((piece) => slotOf(piece) === slot).map(naturalBox);
  const outerwear = boxes("outerwear");
  const tops = boxes("top");
  const bottoms = boxes("bottom");
  const shoes = boxes("shoes");
  const accessories = boxes("accessory");

  // Les deux colonnes, chacune faite de rangées (une pièce par rangée, sauf
  // les accessoires, posés deux par deux).
  const left: Row<T>[] = [];
  const right: Row<T>[] = [];
  if (outerwear.length > 0) {
    left.push(...outerwear.map(single));
    right.push(...tops.map(single));
  } else {
    left.push(...tops.map(single));
  }
  left.push(...bottoms.map(single));
  for (let index = 0; index < accessories.length; index += 2) {
    right.push(makeRow(accessories.slice(index, index + 2)));
  }
  right.push(...shoes.map(single));

  const columns = [left, right]
    .filter((rows) => rows.length > 0)
    .map((rows) => ({
      rows,
      width: Math.max(...rows.map((row) => row.width)),
      height: sum(rows.map((row) => row.height)) + GAP * (rows.length - 1),
    }));
  if (columns.length === 0) return [];

  // Taille totale, puis échelle qui fait tenir le tout dans la planche.
  const totalWidth = sum(columns.map((column) => column.width)) + GAP * (columns.length - 1);
  const totalHeight = Math.max(...columns.map((column) => column.height));
  const scale = Math.min(
    (BOARD_WIDTH - 2 * MARGIN) / totalWidth,
    (BOARD_HEIGHT - 2 * MARGIN) / totalHeight,
    MAX_SCALE,
  );
  const originX = (BOARD_WIDTH - scale * totalWidth) / 2;
  const originY = (BOARD_HEIGHT - scale * totalHeight) / 2;

  const placed: PlacedPiece<T>[] = [];
  let columnX = 0;
  for (const column of columns) {
    // La colonne la moins haute répartit sa place libre entre ses rangées :
    // la première en haut, la dernière en bas. Seule, une rangée est centrée
    // (des chaussures seules restent en bas, comme sur une vraie mise à plat).
    const free = totalHeight - column.height;
    let rowY: number;
    let spacing = GAP;
    if (column.rows.length > 1) {
      rowY = 0;
      spacing = GAP + free / (column.rows.length - 1);
    } else {
      rowY = isShoesOnly(column.rows[0]) ? free : free / 2;
    }

    for (const row of column.rows) {
      let boxX = columnX + (column.width - row.width) / 2;
      for (const box of row.boxes) {
        placed.push({
          piece: box.piece,
          x: originX + scale * boxX,
          y: originY + scale * (rowY + (row.height - box.height) / 2),
          width: scale * box.width,
          height: scale * box.height,
          rotation: tilt(box.piece.garmentId),
        });
        boxX += box.width + GAP;
      }
      rowY += row.height + spacing;
    }
    columnX += column.width + GAP;
  }
  return placed;
}

/** L'emplacement d'une pièce ; un code inconnu compte comme un accessoire. */
function slotOf(piece: FlatPiece): string {
  return piece.slot in NATURAL_AREA ? piece.slot : "accessory";
}

/** La taille naturelle d'une pièce : sa surface, avec la forme de sa photo. */
function naturalBox<T extends FlatPiece>(piece: T): Box<T> {
  const slot = slotOf(piece);
  const ratio =
    piece.photoWidth && piece.photoHeight ? piece.photoWidth / piece.photoHeight : DEFAULT_RATIO[slot];
  // Une forme extrême (photo très étroite ou très large) est limitée :
  // sinon, la pièce deviendrait un trait minuscule.
  const shape = Math.min(Math.max(ratio, 0.25), 4);
  const area = NATURAL_AREA[slot];
  return { piece, width: Math.sqrt(area * shape), height: Math.sqrt(area / shape) };
}

function single<T>(box: Box<T>): Row<T> {
  return makeRow([box]);
}

function makeRow<T>(boxes: Box<T>[]): Row<T> {
  return {
    boxes,
    width: sum(boxes.map((box) => box.width)) + GAP * (boxes.length - 1),
    height: Math.max(...boxes.map((box) => box.height)),
  };
}

function isShoesOnly<T extends FlatPiece>(row: Row<T>): boolean {
  return row.boxes.every((box) => slotOf(box.piece) === "shoes");
}

/** Une petite inclinaison, toujours la même pour un même vêtement : de -3 à +3 degrés. */
export function tilt(garmentId: number): number {
  // Multiplier par un grand nombre « mélange » les numéros qui se suivent.
  return ((Math.imul(garmentId, 2654435761) >>> 0) % 7) - 3;
}

function sum(values: number[]): number {
  return values.reduce((total, value) => total + value, 0);
}
