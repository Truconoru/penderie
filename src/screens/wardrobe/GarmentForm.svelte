<!--
  Fenêtre « Modifier la fiche » : nom, catégorie, marque, couleur, saisons, étiquettes.

  Le formulaire travaille sur une COPIE de la fiche : rien n'est enregistré
  tant qu'on n'a pas cliqué sur « Enregistrer ». Les vérifications finales
  sont faites par Rust (garments.rs) : si une donnée est refusée, son message
  s'affiche en haut du formulaire.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import Modal from "../../components/Modal.svelte";
  import {
    errorMessage,
    type Category,
    type Garment,
    type GarmentInput,
    type NamedColor,
    type Season,
  } from "../../lib/api";

  let {
    garment,
    categories,
    seasons,
    palette,
    onsave,
    onclose,
  }: {
    garment: Garment;
    categories: Category[];
    seasons: Season[];
    palette: NamedColor[];
    onsave: (id: number, input: GarmentInput) => Promise<void>;
    onclose: () => void;
  } = $props();

  const TAGS_MAX = 20;
  const TAG_LENGTH_MAX = 30;
  const uid = $props.id();

  // La copie de travail : on photographie la fiche à l'ouverture du formulaire
  // (`untrack` : on veut sa valeur de départ, pas la suivre si elle change).
  const initial = untrack(() => $state.snapshot(garment));
  let name = $state(initial.name);
  let category = $state(initial.category);
  let brand = $state(initial.brand ?? "");
  let colorName = $state(initial.colorName);
  let chosenSeasons = $state<string[]>(initial.seasons);
  let tags = $state<string[]>(initial.tags);
  let tagDraft = $state("");
  let saving = $state(false);
  let error = $state<string | null>(null);
  let nameInput: HTMLInputElement;

  // Si la couleur actuelle n'est pas dans la palette, on l'ajoute à la fin.
  const swatches = $derived(
    palette.some((color) => color.name === initial.colorName)
      ? palette
      : [...palette, { name: initial.colorName, hex: initial.colorHex }],
  );
  const colorHex = $derived(swatches.find((color) => color.name === colorName)?.hex ?? initial.colorHex);

  onMount(() => nameInput.focus());

  function addTag(raw: string) {
    const tag = raw.trim().slice(0, TAG_LENGTH_MAX);
    tagDraft = "";
    if (!tag) return;
    const exists = tags.some((existing) => existing.toLocaleLowerCase("fr") === tag.toLocaleLowerCase("fr"));
    if (exists) return;
    if (tags.length >= TAGS_MAX) {
      error = `${TAGS_MAX} étiquettes au maximum par vêtement.`;
      return;
    }
    tags.push(tag);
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

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (tagDraft.trim()) addTag(tagDraft);
    saving = true;
    error = null;
    try {
      await onsave(garment.id, {
        name,
        category,
        brand: brand.trim() || null,
        colorName,
        colorHex,
        // Dans l'ordre de l'année, quel que soit l'ordre des clics.
        seasons: seasons.map((season) => season.code).filter((code) => chosenSeasons.includes(code)),
        tags,
      });
    } catch (failure) {
      error = errorMessage(failure);
    } finally {
      saving = false;
    }
  }
</script>

<Modal title="Modifier la fiche" {onclose} width={620}>
  <form id="{uid}-form" class="form" onsubmit={submit} novalidate>
    {#if error}
      <p class="form-error" role="alert"><Icon name="alert" size={18} />{error}</p>
    {/if}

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
      <legend>Couleur : <strong>{colorName}</strong></legend>
      <div class="swatches">
        {#each swatches as color (color.name)}
          <label class="swatch" title={color.name}>
            <input type="radio" name="{uid}-color" value={color.name} bind:group={colorName} />
            <span class="swatch-dot" style:background-color={color.hex}>
              <Icon name="check" size={18} strokeWidth={2.5} />
            </span>
            <span class="visually-hidden">{color.name}</span>
          </label>
        {/each}
      </div>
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
  </form>

  {#snippet footer()}
    <button type="button" class="button secondary" onclick={onclose} disabled={saving}>Annuler</button>
    <button type="submit" form="{uid}-form" class="button primary" disabled={saving || name.trim() === ""}>
      {saving ? "Enregistrement…" : "Enregistrer"}
    </button>
  {/snippet}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .form-error {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 14px;
    border-radius: var(--radius-sm);
    background: var(--color-danger-soft);
    color: var(--color-danger);
    font-weight: 500;
    font-size: 14px;
  }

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
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.18);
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
