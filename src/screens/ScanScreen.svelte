<!--
  L'écran « Numériser » : un assistant en 3 étapes.
    1. Photo      (PhotoStep)   : webcam, choix de fichiers ou glisser-déposer ;
    2. Détourage  (CutoutStep)  : le fond est retiré par le cœur Rust, on peut
                  retoucher le contour (MaskEditor) ;
    3. Fiche      (DetailsStep) : nom, catégorie, couleur détectée… puis Enregistrer.

  Import en lot : les photos choisies ensemble attendent dans une « file » et
  passent l'une après l'autre (« Photo 2 sur 5 »).
  Rien n'est écrit sur le disque avant « Enregistrer » : quitter l'écran en
  cours de route ne laisse aucune trace.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import Icon from "../components/Icon.svelte";
  import CutoutStep from "./scan/CutoutStep.svelte";
  import DetailsStep from "./scan/DetailsStep.svelte";
  import MaskEditor from "./scan/MaskEditor.svelte";
  import PhotoStep from "./scan/PhotoStep.svelte";
  import {
    api,
    errorMessage,
    type Category,
    type GarmentInput,
    type NamedColor,
    type ScanResult,
    type Season,
  } from "../lib/api";
  import { plural } from "../lib/format";
  import {
    MAX_PHOTO_BYTES,
    droppedFiles,
    isDraggingFiles,
    looksLikePhoto,
    readBytes,
    splitPixels,
    TOO_HEAVY,
    type DraftPixels,
    type PendingPhoto,
  } from "../lib/scan";
  import { showToast } from "../lib/toasts.svelte";
  import { scanMemory } from "../lib/scanMemory.svelte";

  let {
    os,
    takeFiles,
    ondone,
  }: {
    os: string;
    /** Les photos glissées sur un autre écran, à numériser en arrivant. */
    takeFiles: () => File[];
    /** Appelé après « Enregistrer » : retour à la garde-robe sur ce vêtement. */
    ondone: (garmentId: number) => void;
  } = $props();

  type Stage = "photo" | "working" | "cutout" | "editing" | "details";
  type Current = {
    name: string;
    result: ScanResult;
    pixels: DraftPixels;
    /** Le masque calculé automatiquement, pour pouvoir y revenir. */
    autoMask: Uint8Array;
  };

  let categories = $state<Category[]>([]);
  let seasons = $state<Season[]>([]);
  let palette = $state<NamedColor[]>([]);

  let stage = $state<Stage>("photo");
  /** Les photos en attente (import en lot). */
  let queue = $state<PendingPhoto[]>([]);
  /** Nombre de photos déjà traitées dans la série. */
  let done = $state(0);
  /** La photo en cours. `$state.raw` : les pixels ne sont pas « surveillés » un par un. */
  let current = $state.raw<Current | null>(null);
  let workingName = $state("");
  let error = $state<string | null>(null);
  let dragging = $state(false);
  /** Fiche en attente de confirmation (« Enregistrer et arrêter » avec une file non vide). */
  let pendingStop = $state<GarmentInput | null>(null);

  const total = $derived(done + queue.length + (current || stage === "working" ? 1 : 0));
  const stepNumber = $derived(stage === "photo" || stage === "working" ? 1 : stage === "details" ? 3 : 2);
  const STEPS = ["Photo", "Détourage", "Fiche"];

  onMount(() => {
    loadReferenceData();
    const files = takeFiles();
    if (files.length > 0) addPhotos(files);
    // En quittant l'écran : on libère la photo gardée en mémoire par Rust.
    return () => {
      if (current) api.scanDiscard(current.result.draftId).catch(() => {});
    };
  });

  async function loadReferenceData() {
    try {
      [categories, seasons, palette] = await Promise.all([
        api.listCategories(),
        api.listSeasons(),
        api.colorPalette(),
      ]);
    } catch (failure) {
      error = errorMessage(failure);
    }
  }

  // --- Les photos qui arrivent ---

  function addPhotos(files: File[]) {
    const photos = files.filter(looksLikePhoto);
    const ignored = files.length - photos.length;
    if (ignored > 0) {
      showToast(`${plural(ignored, "fichier ignoré", "fichiers ignorés")} : ce ne sont pas des photos.`, "error");
    }
    if (photos.length === 0) return;
    // Rien en attente : c'est une nouvelle série, le compteur repart de zéro.
    if (stage === "photo" && queue.length === 0) done = 0;
    queue.push(...photos.map((file) => ({ name: file.name, file })));
    if (stage === "photo") {
      next();
    } else {
      showToast(`${plural(photos.length, "photo ajoutée", "photos ajoutées")} à la série`);
    }
  }

  /** Passe à la photo suivante de la file (ou revient à l'étape 1 si elle est vide). */
  function next() {
    const photo = queue.shift();
    if (!photo) {
      stage = "photo";
      done = 0;
      return;
    }
    analyze(photo.name, () => readBytes(photo.file));
  }

  /** Envoie la photo au cœur Rust, qui la détoure, puis affiche le résultat. */
  async function analyze(name: string, getBytes: () => Promise<Uint8Array>) {
    stage = "working";
    workingName = name;
    error = null;
    try {
      const bytes = await getBytes();
      if (bytes.length > MAX_PHOTO_BYTES) throw new Error(TOO_HEAVY);
      const result = await api.scanPhoto(bytes);
      const buffer = await api.scanPixels(result.draftId);
      const pixels = splitPixels(buffer, result.width, result.height);
      current = { name, result, pixels, autoMask: pixels.mask };
      stage = "cutout";
    } catch (failure) {
      // La photo est mise de côté ; la suite de la série reste disponible.
      error = `« ${name} » : ${errorMessage(failure)}`;
      done = queue.length > 0 ? done + 1 : 0;
      stage = "photo";
    }
  }

  function onCapture(bytes: Uint8Array) {
    analyze("Photo de la webcam", async () => bytes);
  }

  // --- Étape 2 : détourage ---

  function retake() {
    if (current) api.scanDiscard(current.result.draftId).catch(() => {});
    current = null;
    error = null;
    stage = "photo";
  }

  /** Après « Valider le contour » : Rust garde le nouveau masque et recalcule les couleurs. */
  async function applyMask(mask: Uint8Array) {
    if (!current) return;
    const colors = await api.scanSetMask(current.result.draftId, mask);
    current = {
      ...current,
      result: { ...current.result, colors },
      pixels: { ...current.pixels, mask },
    };
    stage = "cutout";
  }

  // --- Étape 3 : enregistrement ---

  async function save(input: GarmentInput, another: boolean) {
    if (!current) return;
    if (!another && queue.length > 0 && pendingStop === null) {
      pendingStop = input; // on demande d'abord confirmation
      return;
    }
    const garment = await api.scanSave(current.result.draftId, input);
    scanMemory.category = input.category;
    scanMemory.seasons = input.seasons;
    showToast(`« ${garment.name} » a été ajouté à ta garde-robe`);
    current = null;
    done += 1;
    if (another) {
      next();
    } else {
      queue = [];
      ondone(garment.id);
    }
  }

  async function confirmStop() {
    const input = pendingStop;
    if (!input) return;
    try {
      await save(input, false);
    } catch (failure) {
      showToast(errorMessage(failure), "error");
    } finally {
      pendingStop = null;
    }
  }

  function clearQueue() {
    queue = [];
    done = 0;
    error = null;
  }

  // --- Glisser-déposer, sur tout l'écran ---

  function onDragOver(event: DragEvent) {
    if (!isDraggingFiles(event)) return;
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = "copy";
    dragging = true;
  }

  function onDragLeave(event: DragEvent) {
    // On quitte vraiment la fenêtre (et pas seulement un élément de l'écran).
    if (event.relatedTarget === null) dragging = false;
  }

  function onDrop(event: DragEvent) {
    event.preventDefault();
    dragging = false;
    const files = droppedFiles(event);
    if (files.length > 0) addPhotos(files);
  }
</script>

<svelte:window ondragover={onDragOver} ondragleave={onDragLeave} ondrop={onDrop} />

<section class="scan" aria-labelledby="scan-title">
  <header class="top">
    <div>
      <h1 id="scan-title">Numériser un vêtement</h1>
      <p class="subtitle">
        {#if total > 1}
          Photo {Math.min(done + 1, total)} sur {total}
        {:else}
          Photo, détourage, puis fiche : ton vêtement rejoint la garde-robe.
        {/if}
      </p>
    </div>
    <ol class="steps" aria-label="Étapes">
      {#each STEPS as label, index (label)}
        <li class:active={stepNumber === index + 1} class:past={stepNumber > index + 1}>
          <span class="number">
            {#if stepNumber > index + 1}<Icon name="check" size={16} strokeWidth={2.5} />{:else}{index + 1}{/if}
          </span>
          {label}
        </li>
      {/each}
    </ol>
  </header>

  <div class="body">
    {#if stage === "photo"}
      <PhotoStep
        {os}
        queueCount={queue.length}
        {error}
        onfiles={addPhotos}
        oncapture={onCapture}
        oncontinue={next}
        onclearqueue={clearQueue}
      />
    {:else if stage === "working"}
      <div class="working" role="status" aria-live="polite">
        <span class="spinner" aria-hidden="true"></span>
        <p><strong>Détourage en cours…</strong></p>
        <p class="muted">{workingName}</p>
      </div>
    {:else if current && stage === "cutout"}
      <CutoutStep
        pixels={current.pixels}
        keptTransparency={current.result.keptTransparency}
        onretake={retake}
        onedit={() => (stage = "editing")}
        oncontinue={() => (stage = "details")}
      />
    {:else if current && stage === "editing"}
      <MaskEditor
        pixels={current.pixels}
        autoMask={current.autoMask}
        {os}
        onapply={applyMask}
        oncancel={() => (stage = "cutout")}
      />
    {:else if current && stage === "details"}
      <DetailsStep
        pixels={current.pixels}
        colors={current.result.colors}
        {categories}
        {seasons}
        {palette}
        lastCategory={scanMemory.category}
        lastSeasons={scanMemory.seasons}
        queueCount={queue.length}
        onback={() => (stage = "cutout")}
        onsave={save}
      />
    {/if}
  </div>

  {#if dragging}
    <div class="drop-overlay" aria-hidden="true">
      <Icon name="upload" size={40} />
      <p>Dépose tes photos pour les numériser</p>
    </div>
  {/if}
</section>

{#if pendingStop}
  <ConfirmDialog
    title="Arrêter la série ?"
    message="Ce vêtement sera enregistré, mais {plural(queue.length, 'photo en attente ne sera pas numérisée', 'photos en attente ne seront pas numérisées')}."
    confirmLabel="Enregistrer et arrêter"
    onconfirm={confirmStop}
    oncancel={() => (pendingStop = null)}
  />
{/if}

<style>
  .scan {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 24px 28px;
    gap: 18px;
    overflow: hidden;
  }

  .top {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: 12px 24px;
  }

  h1 {
    font-size: 28px;
  }

  .subtitle {
    color: var(--color-text-muted);
  }

  .steps {
    display: flex;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .steps li {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 14px 6px 6px;
    border-radius: 999px;
    color: var(--color-text-muted);
    font-weight: 500;
    font-size: 14px;
  }

  .steps .number {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: 1px solid var(--color-border);
    background: var(--color-card);
    font-size: 13px;
    font-weight: 600;
  }

  .steps li.active {
    background: var(--color-accent-soft);
    color: var(--color-accent-text);
  }

  .steps li.active .number,
  .steps li.past .number {
    border-color: var(--color-accent);
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 14px;
    overflow: auto;
    /* Une zone qui défile coupe tout ce qui dépasse de ses bords, y compris
       le contour vert d'un bouton ou d'un champ actif. Ces 6 px de marge
       intérieure (compensés par la marge négative, donc rien ne bouge) lui
       laissent la place d'être vu en entier. */
    padding: 6px;
    margin: -6px;
  }

  .working {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .muted {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .spinner {
    width: 44px;
    height: 44px;
    margin-bottom: 8px;
    border-radius: 50%;
    border: 4px solid var(--color-border);
    border-top-color: var(--color-accent);
    animation: spin 0.9s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* Pour qui préfère les interfaces sans animation (réglage du système). */
  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation-duration: 3s;
    }
  }

  .drop-overlay {
    position: absolute;
    inset: 12px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    border: 3px dashed var(--color-accent);
    border-radius: var(--radius-lg);
    /* Première ligne : pour les moteurs qui ne comprennent pas color-mix (voir App.svelte). */
    background: var(--color-bg);
    background: color-mix(in srgb, var(--color-bg) 88%, transparent);
    color: var(--color-accent-text);
    font-family: var(--font-title);
    font-size: 22px;
    font-weight: 600;
    pointer-events: none;
  }
</style>
