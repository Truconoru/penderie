<!--
  La « mise à plat » d'un look : ses vêtements posés sur une planche, comme
  une photo prise d'en haut. Le placement est calculé par src/lib/flatlay.ts,
  le même calcul que pour l'image exportée.

  La planche garde toujours la même forme (4:5) ; c'est le parent qui fixe sa largeur.
-->
<script lang="ts">
  import PieceImage from "../outfits/PieceImage.svelte";
  import type { LookPiece } from "../../lib/api";
  import { BOARD_HEIGHT, BOARD_WIDTH, layoutFlatlay } from "../../lib/flatlay";

  let {
    pieces,
    label = "",
  }: {
    pieces: LookPiece[];
    /** Texte lu par les lecteurs d'écran (vide si le nom du look est écrit à côté). */
    label?: string;
  } = $props();

  const placed = $derived(layoutFlatlay(pieces));

  /** Une position en unités de la planche -> en pourcentage. */
  const across = (value: number) => `${(value / BOARD_WIDTH) * 100}%`;
  const down = (value: number) => `${(value / BOARD_HEIGHT) * 100}%`;
</script>

<div class="flatlay" role={label ? "img" : undefined} aria-label={label || undefined}>
  {#each placed as item (item.piece.garmentId)}
    <div
      class="piece"
      style:left={across(item.x)}
      style:top={down(item.y)}
      style:width={across(item.width)}
      style:height={down(item.height)}
      style:transform="rotate({item.rotation}deg)"
    >
      <PieceImage path={item.piece.photoPath} colorHex={item.piece.colorHex} margin="0%" />
    </div>
  {/each}
</div>

<style>
  .flatlay {
    position: relative;
    aspect-ratio: 4 / 5;
    overflow: hidden;
    border-radius: var(--radius-sm);
    background: var(--color-photo-bg);
  }

  .piece {
    position: absolute;
  }
</style>
