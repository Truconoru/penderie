<!--
  Numériser, étape 3 : la fiche du vêtement, pré-remplie.
  - la couleur détectée est choisie d'office, avec deux alternatives proches ;
  - la catégorie et les saisons reprennent celles du vêtement précédent ;
  - le nom est proposé d'après la catégorie et la couleur, tant qu'on ne l'a pas changé.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import GarmentFields from "../wardrobe/GarmentFields.svelte";
  import {
    errorMessage,
    type Category,
    type ColorSuggestions,
    type GarmentInput,
    type NamedColor,
    type Season,
  } from "../../lib/api";
  import { drawCutout, makeCanvas, maskToImageData, suggestName, type DraftPixels } from "../../lib/scan";

  let {
    pixels,
    colors,
    categories,
    seasons,
    palette,
    lastCategory,
    lastSeasons,
    queueCount,
    onback,
    onsave,
  }: {
    pixels: DraftPixels;
    colors: ColorSuggestions;
    categories: Category[];
    seasons: Season[];
    palette: NamedColor[];
    /** La catégorie et les saisons du vêtement précédent (ou rien). */
    lastCategory: string;
    lastSeasons: string[];
    /** Nombre de photos en attente après celle-ci. */
    queueCount: number;
    onback: () => void;
    /** `another` : vrai pour « Enregistrer et en ajouter un autre ». */
    onsave: (input: GarmentInput, another: boolean) => Promise<void>;
  } = $props();

  const uid = $props.id();
  const detected = untrack(() => colors.choices[0]);

  let name = $state("");
  let category = $state(untrack(() => lastCategory));
  let brand = $state("");
  let colorName = $state(detected?.name ?? "");
  let colorHex = $state(detected?.hex ?? "");
  let chosenSeasons = $state<string[]>(untrack(() => [...lastSeasons]));
  let tags = $state<string[]>([]);
  let saving = $state(false);
  let error = $state<string | null>(null);
  let fields: GarmentFields;
  let preview: HTMLCanvasElement;

  // Le nom proposé suit la catégorie et la couleur… tant qu'on ne l'a pas modifié.
  let lastSuggestion = "";
  $effect(() => {
    const label = categories.find((item) => item.code === category)?.label ?? "Vêtement";
    const suggestion = suggestName(category, label, colorName);
    if (untrack(() => name) === lastSuggestion) name = suggestion;
    lastSuggestion = suggestion;
  });

  const missing = $derived(
    !category ? "Choisis une catégorie." : !name.trim() ? "Donne un nom au vêtement." : !colorName ? "Choisis une couleur." : "",
  );

  onMount(() => {
    // Aperçu du vêtement détouré, à gauche de la fiche.
    const { width, height, photo, mask } = pixels;
    preview.width = width;
    preview.height = height;
    const photoCanvas = makeCanvas(width, height);
    photoCanvas.getContext("2d")?.putImageData(photo, 0, 0);
    const maskCanvas = makeCanvas(width, height);
    maskCanvas.getContext("2d")?.putImageData(maskToImageData(mask, width, height), 0, 0);
    const context = preview.getContext("2d");
    if (context) drawCutout(context, photoCanvas, maskCanvas);
  });

  async function save(another: boolean) {
    fields.flushTag();
    if (missing) {
      error = missing;
      return;
    }
    saving = true;
    error = null;
    try {
      await onsave(
        {
          name,
          category,
          brand: brand.trim() || null,
          colorName,
          colorHex,
          // Dans l'ordre de l'année, quel que soit l'ordre des clics.
          seasons: seasons.map((season) => season.code).filter((code) => chosenSeasons.includes(code)),
          tags,
        },
        another,
      );
    } catch (failure) {
      error = errorMessage(failure);
      saving = false;
    }
  }

  function onSubmit(event: SubmitEvent) {
    event.preventDefault();
    save(false);
  }
</script>

<div class="details">
  <figure class="preview">
    <div class="photo checkerboard">
      <canvas bind:this={preview} aria-label="Le vêtement détouré"></canvas>
    </div>
    <figcaption>
      <span class="color-dot" style:background-color={colors.measuredHex}></span>
      Couleur mesurée sur la photo
    </figcaption>
  </figure>

  <form id="{uid}-form" class="form" onsubmit={onSubmit} novalidate>
    {#if error}
      <p class="form-error" role="alert"><Icon name="alert" size={18} />{error}</p>
    {/if}
    <GarmentFields
      bind:this={fields}
      bind:name
      bind:category
      bind:brand
      bind:colorName
      bind:colorHex
      bind:chosenSeasons
      bind:tags
      {categories}
      {seasons}
      {palette}
      suggestedColors={colors.choices}
      onerror={(message) => (error = message)}
    />
  </form>
</div>

<div class="actions">
  <button type="button" class="button secondary" onclick={onback} disabled={saving}>
    <Icon name="arrowLeft" />
    Retour au détourage
  </button>
  <span class="hint" aria-live="polite">{missing}</span>
  <button type="submit" form="{uid}-form" class="button secondary" disabled={saving}>
    {queueCount > 0 ? "Enregistrer et arrêter" : "Enregistrer"}
  </button>
  <button type="button" class="button primary" onclick={() => save(true)} disabled={saving}>
    <Icon name="plus" />
    {queueCount > 0 ? "Enregistrer et passer à la suivante" : "Enregistrer et en ajouter un autre"}
  </button>
</div>

<style>
  .details {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(220px, 34%) minmax(0, 1fr);
    gap: 24px;
    overflow: auto;
    /* Place pour le contour du champ actif, sinon coupé au bord droit
       (même astuce que la zone principale de l'écran Numériser). */
    padding-right: 6px;
    margin-right: -6px;
  }

  .preview {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
    position: sticky;
    top: 0;
    align-self: start;
  }

  .photo {
    position: relative;
    aspect-ratio: 1;
    border-radius: var(--radius-lg);
    border: 1px solid var(--color-border);
    overflow: hidden;
  }

  /* Le canevas occupe tout le carré (moins une marge) et l'image s'y loge
     sans être déformée ni coupée (« contain »), qu'elle soit en hauteur ou
     en largeur. Le placement absolu évite de dépendre de la hauteur du carré,
     que certaines WebViews (WebKit) calculent mal avec aspect-ratio. */
  .photo canvas {
    position: absolute;
    top: 14px;
    left: 14px;
    width: calc(100% - 28px);
    height: calc(100% - 28px);
    object-fit: contain;
    filter: var(--photo-shadow);
  }

  figcaption {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: 18px;
    padding-bottom: 8px;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    padding-top: 14px;
    border-top: 1px solid var(--color-border);
  }

  .hint {
    flex: 1;
    min-width: 0;
    text-align: right;
    color: var(--color-text-muted);
    font-size: 14px;
  }
</style>
