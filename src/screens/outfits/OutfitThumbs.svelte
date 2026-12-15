<!--
  Les petites photos des pièces d'une tenue, côte à côte (semaine, suggestions,
  planning). Au-delà de `max` pièces, la dernière case indique « +2 ».
-->
<script lang="ts">
  import PieceImage from "./PieceImage.svelte";

  type ThumbPiece = { id: number; name: string; colorHex: string; photoPath: string | null };

  let { pieces, size = 40, max = 5 }: { pieces: ThumbPiece[]; size?: number; max?: number } = $props();

  const shown = $derived(pieces.length > max ? pieces.slice(0, max - 1) : pieces);
  const hidden = $derived(pieces.length - shown.length);
</script>

<ul class="thumbs" style:--size="{size}px" aria-label={pieces.map((piece) => piece.name).join(", ")}>
  {#each shown as piece (piece.id)}
    <li title={piece.name}>
      <PieceImage path={piece.photoPath} colorHex={piece.colorHex} margin="7%" />
    </li>
  {/each}
  {#if hidden > 0}
    <li class="more" title={pieces.slice(shown.length).map((piece) => piece.name).join(", ")}>+{hidden}</li>
  {/if}
</ul>

<style>
  .thumbs {
    display: flex;
    gap: 4px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    position: relative;
    flex: none;
    width: var(--size);
    height: var(--size);
    border-radius: 8px;
    background: var(--color-photo-bg);
  }

  .more {
    display: grid;
    place-items: center;
    color: var(--color-text-muted);
    font-size: 12.5px;
    font-weight: 600;
  }
</style>
