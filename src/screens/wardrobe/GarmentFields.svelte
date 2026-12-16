<!--
  Les champs d'une fiche de vêtement : nom, catégorie, marque, couleur,
  saisons, étiquettes. Utilisés par « Modifier la fiche » (GarmentForm) et
  par la dernière étape de « Numériser » (DetailsStep).

  Les valeurs sont « liées » (bind:) : quand on modifie un champ ici, la
  variable du composant parent change aussi.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import type { Category, NamedColor, Season } from "../../lib/api";

  let {
    name = $bindable(),
    category = $bindable(),
    brand = $bindable(),
    colorName = $bindable(),
    colorHex = $bindable(),
    chosenSeasons = $bindable(),
    tags = $bindable(),
    categories,
    seasons,
    palette,
    suggestedColors = [],
    onerror,
    nameInput = $bindable(),
  }: {
    name: string;
    category: string;
    brand: string;
    colorName: string;
    colorHex: string;
    chosenSeasons: string[];
    tags: string[];
    categories: Category[];
    seasons: Season[];
    palette: NamedColor[];
    /** Couleurs détectées sur la photo (la première est celle retenue). */
    suggestedColors?: NamedColor[];
    /** Affiche un message d'erreur (dans le formulaire parent). */
    onerror: (message: string) => void;
    nameInput?: HTMLInputElement;
  } = $props();

  const TAGS_MAX = 20;
  const TAG_LENGTH_MAX = 30;
  const uid = $props.id();
  let tagDraft = $state("");
  // Avec des couleurs détectées, la palette complète est repliée au départ.
  let showPalette = $state(untrack(() => suggestedColors.length === 0));

  // Si la couleur actuelle n'est pas dans la palette (ancienne fiche), on l'ajoute à la fin.
  const swatches = $derived(
    palette.some((color) => color.name === colorName) || !colorName
      ? palette
      : [...palette, { name: colorName, hex: colorHex }],
  );

  function chooseColor(color: NamedColor) {
    colorName = color.name;
    colorHex = color.hex;
  }

  function addTag(raw: string) {
    const tag = raw.trim().slice(0, TAG_LENGTH_MAX);
    tagDraft = "";
    if (!tag) return;
    const exists = tags.some((existing) => existing.toLocaleLowerCase("fr") === tag.toLocaleLowerCase("fr"));
    if (exists) return;
    if (tags.length >= TAGS_MAX) {
      onerror(`${TAGS_MAX} étiquettes au maximum par vêtement.`);
      return;
    }
    tags.push(tag);
  }

  /** Ajoute l'étiquette en cours de frappe (appelé avant d'enregistrer). */
  export function flushTag() {
    if (tagDraft.trim()) addTag(tagDraft);
  }

  function removeTag(tag: string) {
    tags = tags.filter((existing) => existing !== tag);
  }

  // Entrée ou virgule : ajoute l'étiquette tapée. Retour arrière dans un
  // champ vide : retire la dernière étiquette.
  function onTagKeydown(event: KeyboardEvent) {
    if (event.key === "Enter" || event.key === ",") {
      event.preventDefault();
      addTag(tagDraft);
    } else if (event.key === "Backspace" && tagDraft === "" && tags.length > 0) {
      tags.pop();
    }
  }
</script>

<div class="field">
  <label for="{uid}-name">Nom</label>
  <input
    id="{uid}-name"
    class="input"
    bind:this={nameInput}
    bind:value={name}
    maxlength="80"
    autocomplete="off"
    required
  />
</div>

<fieldset class="field">
  <legend>Catégorie</legend>
  <div class="choices">
    {#each categories as item (item.code)}
      <label class="choice">
        <input type="radio" name="{uid}-category" value={item.code} bind:group={category} />
        <span class="chip">{item.label}</span>
      </label>
    {/each}
  </div>
</fieldset>

<div class="field">
  <label for="{uid}-brand">Marque <span class="optional">(facultatif)</span></label>
  <input id="{uid}-brand" class="input" bind:value={brand} maxlength="60" autocomplete="off" />
</div>

<fieldset class="field">
  <legend>Couleur : <strong>{colorName || "à choisir"}</strong></legend>
  {#if suggestedColors.length > 0}
    <div class="choices" aria-label="Couleurs détectées">
      {#each suggestedColors as color, index (color.name)}
        <label class="choice">
          <input
            type="radio"
            name="{uid}-suggested"
            value={color.name}
            checked={colorName === color.name}
            onchange={() => chooseColor(color)}
          />
          <span class="chip color-chip">
            <span class="color-dot" style:background-color={color.hex}></span>
            {color.name}
            {#if index === 0}<span class="detected">détectée</span>{/if}
          </span>
        </label>
      {/each}
      <button type="button" class="chip more" aria-expanded={showPalette} onclick={() => (showPalette = !showPalette)}>
        {showPalette ? "Masquer les autres couleurs" : "Autres couleurs…"}
      </button>
    </div>
  {/if}
  {#if showPalette}
    <div class="swatches">
      {#each swatches as color (color.name)}
        <label class="swatch" title={color.name}>
          <input
            type="radio"
            name="{uid}-color"
            value={color.name}
            checked={colorName === color.name}
            onchange={() => chooseColor(color)}
          />
          <span class="swatch-dot" style:background-color={color.hex}>
            <Icon name="check" size={18} strokeWidth={2.5} />
          </span>
          <span class="visually-hidden">{color.name}</span>
        </label>
      {/each}
    </div>
  {/if}
</fieldset>

<fieldset class="field">
  <legend>Saisons</legend>
  <div class="choices">
    {#each seasons as season (season.code)}
      <label class="choice">
        <input type="checkbox" value={season.code} bind:group={chosenSeasons} />
        <span class="chip">{season.label}</span>
      </label>
    {/each}
  </div>
</fieldset>

<div class="field">
  <label for="{uid}-tags">Étiquettes</label>
  <div class="tag-editor">
    {#each tags as tag (tag)}
      <span class="tag">
        {tag}
        <button type="button" class="remove-tag" aria-label="Retirer l'étiquette {tag}" onclick={() => removeTag(tag)}>
          <Icon name="close" size={14} />
        </button>
      </span>
    {/each}
    <input
      id="{uid}-tags"
      class="tag-input"
      bind:value={tagDraft}
      onkeydown={onTagKeydown}
      onblur={() => addTag(tagDraft)}
      placeholder={tags.length ? "Ajouter…" : "Ex. coton, bureau… (Entrée pour ajouter)"}
      maxlength={TAG_LENGTH_MAX}
      autocomplete="off"
    />
  </div>
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 0;
    border: none;
    min-width: 0;
  }

  label,
  legend {
    font-weight: 600;
    font-size: 14px;
    padding: 0;
  }

  legend {
    margin-bottom: 8px;
  }

  legend strong {
    font-weight: 500;
    color: var(--color-text-muted);
  }

  .optional {
    font-weight: 400;
    color: var(--color-text-muted);
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  /* Les vrais boutons radio / cases à cocher sont cachés : on affiche
     des pastilles à la place, mais le clavier fonctionne comme d'habitude. */
  .choice input,
  .swatch input {
    position: absolute;
    opacity: 0;
    width: 1px;
    height: 1px;
  }

  .choice .chip {
    cursor: pointer;
    font-weight: 500;
  }

  .choice input:checked + .chip {
    background: var(--color-accent);
    border-color: var(--color-accent);
    color: var(--color-on-accent);
  }

  .choice input:focus-visible + .chip,
  .swatch input:focus-visible + .swatch-dot {
    outline: 3px solid var(--color-scan);
    outline-offset: 2px;
  }

  .color-chip {
    gap: 8px;
  }

  .color-chip .color-dot {
    box-shadow:
      0 0 0 2px var(--color-card),
      inset 0 0 0 1px var(--color-dot-ring);
  }

  .detected {
    font-size: 12px;
    font-weight: 500;
    opacity: 0.75;
  }

  .more {
    font-weight: 500;
    color: var(--color-text-muted);
    background: transparent;
    border-style: dashed;
  }

  .swatches {
    display: grid;
    grid-template-columns: repeat(auto-fill, var(--touch-min));
    gap: 4px;
  }

  .swatch {
    display: grid;
    place-items: center;
    width: var(--touch-min);
    height: var(--touch-min);
    cursor: pointer;
  }

  .swatch-dot {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px var(--color-dot-ring);
    color: transparent;
    transition: transform 0.1s;
  }

  .swatch:hover .swatch-dot {
    transform: scale(1.08);
  }

  /* La couleur choisie : un anneau vert et une coche (blanche ou noire selon le fond). */
  .swatch input:checked + .swatch-dot {
    box-shadow:
      0 0 0 2px var(--color-card),
      0 0 0 4px var(--color-accent);
    color: #ffffff;
    filter: drop-shadow(0 0 1px rgba(0, 0, 0, 0.6));
  }

  .tag-editor {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-height: var(--touch-min);
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--color-border);
    background: var(--color-card);
  }

  .tag-editor:focus-within {
    outline: 2px solid var(--color-accent);
    border-color: var(--color-accent);
  }

  .tag {
    padding-right: 2px;
  }

  .remove-tag {
    position: relative;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--color-text-muted);
  }

  /* Zone cliquable agrandie à 44 px, sans grossir le dessin. */
  .remove-tag::before {
    content: "";
    position: absolute;
    inset: -10px;
  }

  .remove-tag:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .tag-input {
    flex: 1;
    min-width: 160px;
    min-height: 32px;
    border: none;
    outline: none;
    background: transparent;
  }
</style>
