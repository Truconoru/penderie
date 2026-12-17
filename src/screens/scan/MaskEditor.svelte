<!--
  « Retoucher le contour » : une gomme pour retirer un reste de fond, un
  pinceau pour rajouter un morceau de vêtement oublié.

  Comment ça marche : le « masque » (ce qui est gardé) est dessiné dans un
  canevas invisible. La gomme y efface, le pinceau y peint. À chaque trait,
  l'image affichée est recomposée : le vêtement gardé en couleurs, et le fond
  retiré en transparence teintée de rouge, pour voir où repeindre.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import {
    drawCutout,
    imageDataToMask,
    makeCanvas,
    maskToImageData,
    type DraftPixels,
  } from "../../lib/scan";

  let {
    pixels,
    autoMask,
    os,
    onapply,
    oncancel,
  }: {
    pixels: DraftPixels;
    /** Le masque calculé automatiquement (pour « Revenir au détourage automatique »). */
    autoMask: Uint8Array;
    /** "windows", "macos" ou "linux" : pour écrire le bon raccourci clavier. */
    os: string;
    onapply: (mask: Uint8Array) => Promise<void>;
    oncancel: () => void;
  } = $props();

  // Sur Mac, le raccourci s'écrit avec la touche Commande (⌘).
  const undoHint = $derived(os === "macos" ? "Annuler (⌘Z)" : "Annuler (Ctrl+Z)");

  type Tool = "erase" | "restore";
  type Point = { x: number; y: number };
  const HISTORY_MAX = 15;

  // Valeurs fixées à l'ouverture (le composant est recréé à chaque retouche).
  const { width, height } = untrack(() => pixels);
  const largest = Math.max(width, height);
  const sizeMin = 4;
  const sizeMax = Math.max(40, Math.round(largest / 5));

  let view: HTMLCanvasElement;
  let photoCanvas: HTMLCanvasElement;
  let maskCanvas: HTMLCanvasElement;
  let cutoutCanvas: HTMLCanvasElement;
  let maskContext: CanvasRenderingContext2D;

  let tool = $state<Tool>("erase");
  let size = $state(Math.round(largest / 28));
  let canUndo = $state(false);
  let applying = $state(false);
  let error = $state<string | null>(null);
  /** Le cercle qui montre la taille de l'outil sous la souris. */
  let brush = $state({ x: 0, y: 0, diameter: 0, visible: false });

  let history: Uint8Array[] = [];
  let last: Point | null = null;
  let renderPending = false;

  onMount(() => {
    photoCanvas = makeCanvas(width, height);
    photoCanvas.getContext("2d")?.putImageData(pixels.photo, 0, 0);
    maskCanvas = makeCanvas(width, height);
    // « willReadFrequently » : ce canevas est relu souvent (pour « Annuler »).
    maskContext = maskCanvas.getContext("2d", { willReadFrequently: true })!;
    maskContext.putImageData(maskToImageData(pixels.mask, width, height), 0, 0);
    cutoutCanvas = makeCanvas(width, height);
    view.width = width;
    view.height = height;
    render();
  });

  /** Recompose l'image affichée à partir de la photo et du masque. */
  function render() {
    renderPending = false;
    const context = view.getContext("2d");
    const cutoutContext = cutoutCanvas.getContext("2d");
    if (!context || !cutoutContext) return;
    drawCutout(cutoutContext, photoCanvas, maskCanvas);
    context.clearRect(0, 0, width, height);
    // Le fond retiré : la photo en transparence, teintée de rouge…
    context.globalAlpha = 0.35;
    context.drawImage(photoCanvas, 0, 0);
    context.globalAlpha = 1;
    context.fillStyle = "rgba(200, 40, 40, 0.18)";
    context.fillRect(0, 0, width, height);
    // …et par-dessus, le vêtement gardé, en couleurs.
    context.drawImage(cutoutCanvas, 0, 0);
  }

  /** Redessine au prochain affichage de l'écran (au plus 60 fois par seconde). */
  function scheduleRender() {
    if (renderPending) return;
    renderPending = true;
    requestAnimationFrame(render);
  }

  // --- Dessin ---

  /** Position de la souris en pixels de l'image (et non de l'écran). */
  function toImage(event: PointerEvent): Point {
    const rect = view.getBoundingClientRect();
    return {
      x: ((event.clientX - rect.left) * width) / rect.width,
      y: ((event.clientY - rect.top) * height) / rect.height,
    };
  }

  function prepareTool() {
    // « destination-out » efface ; « source-over » peint par-dessus.
    maskContext.globalCompositeOperation = tool === "erase" ? "destination-out" : "source-over";
    maskContext.fillStyle = "#ffffff";
    maskContext.strokeStyle = "#ffffff";
    maskContext.lineWidth = size;
    maskContext.lineCap = "round";
    maskContext.lineJoin = "round";
  }

  function dot(point: Point) {
    prepareTool();
    maskContext.beginPath();
    maskContext.arc(point.x, point.y, size / 2, 0, Math.PI * 2);
    maskContext.fill();
  }

  function line(from: Point, to: Point) {
    prepareTool();
    maskContext.beginPath();
    maskContext.moveTo(from.x, from.y);
    maskContext.lineTo(to.x, to.y);
    maskContext.stroke();
  }

  function onPointerDown(event: PointerEvent) {
    if (event.button !== 0 || applying) return;
    view.setPointerCapture(event.pointerId);
    remember();
    last = toImage(event);
    dot(last);
    scheduleRender();
  }

  function onPointerMove(event: PointerEvent) {
    moveBrush(event);
    if (!last) return;
    const point = toImage(event);
    line(last, point);
    last = point;
    scheduleRender();
  }

  function onPointerUp() {
    last = null;
  }

  function moveBrush(event: PointerEvent) {
    const rect = view.getBoundingClientRect();
    brush = {
      x: event.clientX - rect.left,
      y: event.clientY - rect.top,
      diameter: (size * rect.width) / width,
      visible: true,
    };
  }

  // --- Annuler, tout garder, revenir au détourage automatique ---

  function readMask(): Uint8Array {
    return imageDataToMask(maskContext.getImageData(0, 0, width, height));
  }

  function writeMask(mask: Uint8Array) {
    maskContext.putImageData(maskToImageData(mask, width, height), 0, 0);
    scheduleRender();
  }

  /** Garde une copie du masque avant de le modifier (pour « Annuler »). */
  function remember() {
    history.push(readMask());
    if (history.length > HISTORY_MAX) history.shift();
    canUndo = true;
  }

  function undo() {
    const previous = history.pop();
    if (previous) writeMask(previous);
    canUndo = history.length > 0;
  }

  function keepWholePhoto() {
    remember();
    writeMask(new Uint8Array(width * height).fill(255));
  }

  function backToAutomatic() {
    remember();
    writeMask(autoMask);
  }

  async function apply() {
    applying = true;
    error = null;
    try {
      await onapply(readMask());
    } catch (failure) {
      error = failure instanceof Error ? failure.message : String(failure);
      applying = false;
    }
  }

  // Raccourcis clavier : Ctrl+Z (Cmd+Z sur Mac) annule, E = gomme, P = pinceau.
  function onKeydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    if (target?.tagName === "INPUT" && (target as HTMLInputElement).type !== "range") return;
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "z") {
      event.preventDefault();
      undo();
    } else if (!event.ctrlKey && !event.metaKey && event.key.toLowerCase() === "e") {
      tool = "erase";
    } else if (!event.ctrlKey && !event.metaKey && event.key.toLowerCase() === "p") {
      tool = "restore";
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="editor">
  <div class="toolbar" role="toolbar" aria-label="Outils de retouche">
    <div class="tools" role="radiogroup" aria-label="Outil">
      <button
        type="button"
        class="chip"
        role="radio"
        aria-checked={tool === "erase"}
        title="Gomme (touche E) : retire un morceau de fond"
        onclick={() => (tool = "erase")}
      >
        <Icon name="eraser" />
        Gomme
      </button>
      <button
        type="button"
        class="chip"
        role="radio"
        aria-checked={tool === "restore"}
        title="Pinceau (touche P) : rajoute un morceau du vêtement"
        onclick={() => (tool = "restore")}
      >
        <Icon name="brush" />
        Pinceau
      </button>
    </div>

    <label class="size">
      Taille
      <input type="range" min={sizeMin} max={sizeMax} bind:value={size} />
    </label>

    <div class="history">
      <button type="button" class="button ghost" onclick={undo} disabled={!canUndo} title={undoHint}>
        <Icon name="undo" />
        Annuler
      </button>
      <button type="button" class="button ghost" onclick={keepWholePhoto} title="Garder toute la photo, sans retirer le fond">
        <Icon name="expand" />
        Tout garder
      </button>
      <button type="button" class="button ghost" onclick={backToAutomatic}>
        <Icon name="reset" />
        Détourage automatique
      </button>
    </div>
  </div>

  <p class="help">
    {#if tool === "erase"}
      Passe la <strong>gomme</strong> sur ce qui doit disparaître.
    {:else}
      Passe le <strong>pinceau</strong> sur ce qui doit être gardé.
    {/if}
    Les zones retirées sont pâles et teintées de rouge.
  </p>

  <div class="stage checkerboard">
    <div class="canvas-wrap">
      <canvas
        bind:this={view}
        aria-label="Photo à retoucher"
        onpointerdown={onPointerDown}
        onpointermove={onPointerMove}
        onpointerup={onPointerUp}
        onpointercancel={onPointerUp}
        onpointerleave={() => (brush.visible = false)}
      ></canvas>
      {#if brush.visible}
        <span
          class="brush"
          class:restore={tool === "restore"}
          style:left="{brush.x}px"
          style:top="{brush.y}px"
          style:width="{brush.diameter}px"
          style:height="{brush.diameter}px"
        ></span>
      {/if}
    </div>
  </div>

  {#if error}
    <p class="form-error" role="alert"><Icon name="alert" size={18} />{error}</p>
  {/if}

  <div class="actions">
    <button type="button" class="button secondary" onclick={oncancel} disabled={applying}>
      Annuler les retouches
    </button>
    <button type="button" class="button primary" onclick={apply} disabled={applying}>
      <Icon name="check" />
      {applying ? "Enregistrement…" : "Valider le contour"}
    </button>
  </div>
</div>

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: 12px;
    flex: 1;
    min-height: 0;
  }

  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 18px;
  }

  .tools {
    display: flex;
    gap: 8px;
  }

  .size {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    font-weight: 500;
    font-size: 14px;
  }

  .size input {
    width: 140px;
    accent-color: var(--color-accent);
  }

  .history {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-left: auto;
  }

  .help {
    color: var(--color-text-muted);
    font-size: 14px;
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

  .canvas-wrap {
    position: relative;
    display: flex;
    max-width: 100%;
    max-height: 100%;
  }

  canvas {
    max-width: 100%;
    max-height: calc(100vh - 370px);
    cursor: none;
    /* Sur un écran tactile, le doigt dessine au lieu de faire défiler la page. */
    touch-action: none;
  }

  /* Le cercle de l'outil : blanc et noir pour rester visible sur tous les fonds. */
  .brush {
    position: absolute;
    transform: translate(-50%, -50%);
    border-radius: 50%;
    border: 1.5px solid #ffffff;
    box-shadow:
      0 0 0 1px rgba(0, 0, 0, 0.7),
      inset 0 0 0 1px rgba(0, 0, 0, 0.7);
    pointer-events: none;
  }

  .brush.restore {
    border-color: var(--color-scan);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
  }
</style>
