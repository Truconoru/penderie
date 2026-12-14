<!--
  Numériser, étape 2 : le résultat du détourage, sur un damier (les cases
  visibles sont les zones devenues transparentes).
  Boutons : « Reprendre » (une autre photo), « Retoucher le contour », « Continuer ».
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import { drawCutout, makeCanvas, maskToImageData, type DraftPixels } from "../../lib/scan";

  let {
    pixels,
    keptTransparency,
    onretake,
    onedit,
    oncontinue,
  }: {
    pixels: DraftPixels;
    keptTransparency: boolean;
    onretake: () => void;
    onedit: () => void;
    oncontinue: () => void;
  } = $props();

  let canvas: HTMLCanvasElement;

  /** Part de l'image gardée (de 0 à 1). */
  const coverage = $derived.by(() => {
    let kept = 0;
    for (const value of pixels.mask) if (value >= 128) kept++;
    return kept / pixels.mask.length;
  });
  /** Vrai s'il reste au moins un pixel visible (sinon, rien à enregistrer). */
  const hasContent = $derived(pixels.mask.some((value) => value > 16));

  // Redessine le détourage quand les pixels changent (après une retouche).
  $effect(() => {
    const { width, height, photo, mask } = pixels;
    canvas.width = width;
    canvas.height = height;
    const photoCanvas = makeCanvas(width, height);
    photoCanvas.getContext("2d")?.putImageData(photo, 0, 0);
    const maskCanvas = makeCanvas(width, height);
    maskCanvas.getContext("2d")?.putImageData(maskToImageData(mask, width, height), 0, 0);
    const context = canvas.getContext("2d");
    if (context) drawCutout(context, photoCanvas, maskCanvas);
  });
</script>

<div class="cutout">
  <div class="stage checkerboard">
    <canvas bind:this={canvas} aria-label="Le vêtement détouré"></canvas>
  </div>

  {#if !hasContent}
    <p class="notice warning" role="status">
      <Icon name="alert" size={18} />
      Aucun vêtement n'a été trouvé sur cette photo. Indique-le avec « Retoucher le contour »
      (le pinceau), ou reprends la photo sur un fond uni.
    </p>
  {:else if keptTransparency}
    <p class="notice" role="status">
      <Icon name="info" size={18} />
      Cette image avait déjà un fond transparent : il a été gardé tel quel.
    </p>
  {:else if coverage > 0.97}
    <p class="notice warning" role="status">
      <Icon name="alert" size={18} />
      Le fond ne semble pas avoir été retiré. Utilise la gomme de « Retoucher le contour » si besoin.
    </p>
  {:else}
    <p class="notice" role="status">
      <Icon name="check" size={18} />
      Le fond a été retiré automatiquement. S'il reste un morceau de fond, ou s'il manque un
      bout du vêtement, retouche le contour.
    </p>
  {/if}

  <div class="actions">
    <button type="button" class="button secondary" onclick={onretake}>
      <Icon name="arrowLeft" />
      Reprendre
    </button>
    <button type="button" class="button secondary" onclick={onedit}>
      <Icon name="eraser" />
      Retoucher le contour
    </button>
    <button type="button" class="button primary next" onclick={oncontinue} disabled={!hasContent}>
      Continuer
      <Icon name="arrowRight" />
    </button>
  </div>
</div>

<style>
  .cutout {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
    flex: 1;
  }

  .stage {
    flex: 1;
    min-height: 260px;
    display: grid;
    place-items: center;
    padding: 16px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--color-border);
    overflow: hidden;
  }

  canvas {
    max-width: 100%;
    max-height: calc(100vh - 330px);
    min-height: 0;
    object-fit: contain;
    filter: var(--photo-shadow);
  }

  .notice {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .notice :global(svg) {
    margin-top: 2px;
  }

  .notice.warning {
    color: var(--color-danger);
    font-weight: 500;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }

  .next {
    margin-left: auto;
  }
</style>
