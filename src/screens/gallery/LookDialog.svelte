<!--
  Fenêtre « Ajouter à la galerie » (depuis Tenues) ou « Modifier le look »
  (depuis la galerie) : le nom, les occasions, le cœur et les moodboards.

  Comme pour la fiche d'un vêtement, on travaille sur une copie : rien n'est
  enregistré avant le clic sur le bouton du bas. Les vérifications finales
  sont faites par Rust (looks.rs) ; un refus s'affiche en haut de la fenêtre.
  Seule exception : un moodboard créé ici l'est tout de suite (il faut qu'il
  existe pour y ranger le look).
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import Modal from "../../components/Modal.svelte";
  import OutfitThumbs from "../outfits/OutfitThumbs.svelte";
  import { api, errorMessage, type LookInput, type Moodboard, type Occasion } from "../../lib/api";

  type ThumbPiece = { id: number; name: string; colorHex: string; photoPath: string | null };

  let {
    title,
    submitLabel,
    pieces,
    initial,
    onsave,
    onclose,
  }: {
    title: string;
    submitLabel: string;
    /** Les vêtements du look (petites photos en haut de la fenêtre). */
    pieces: ThumbPiece[];
    /** Les valeurs de départ. */
    initial: LookInput;
    onsave: (input: LookInput) => Promise<void>;
    onclose: () => void;
  } = $props();

  /** Mêmes limites que côté Rust (looks.rs et moodboards.rs). */
  const NAME_MAX = 60;
  const MOODBOARD_NAME_MAX = 40;

  const uid = $props.id();
  const start = untrack(() => $state.snapshot(initial));
  let name = $state(start.name);
  let chosenOccasions = $state<string[]>(start.occasions);
  let isFavorite = $state(start.isFavorite);
  let chosenMoodboards = $state<number[]>(start.moodboardIds);

  let occasions = $state<Occasion[]>([]);
  let moodboards = $state<Moodboard[]>([]);
  /** Le champ « Nouveau moodboard » est ouvert. */
  let addingMoodboard = $state(false);
  let moodboardDraft = $state("");
  let saving = $state(false);
  let error = $state<string | null>(null);
  let nameInput = $state<HTMLInputElement>();
  let moodboardInput = $state<HTMLInputElement>();

  onMount(async () => {
    nameInput?.focus();
    nameInput?.select();
    try {
      [occasions, moodboards] = await Promise.all([api.listOccasions(), api.listMoodboards()]);
    } catch (failure) {
      error = errorMessage(failure);
    }
  });

  async function openMoodboardField() {
    addingMoodboard = true;
    // On attend que le champ soit affiché avant d'y placer le curseur.
    await tick();
    moodboardInput?.focus();
  }

  async function createMoodboard() {
    const text = moodboardDraft.trim();
    if (!text) {
      addingMoodboard = false;
      return;
    }
    error = null;
    try {
      const created = await api.createMoodboard(text);
      moodboards = [created, ...moodboards];
      chosenMoodboards = [...chosenMoodboards, created.id];
      moodboardDraft = "";
      addingMoodboard = false;
    } catch (failure) {
      error = errorMessage(failure);
    }
  }

  function onMoodboardKeydown(event: KeyboardEvent) {
    if (event.key === "Enter") {
      // Entrée crée le moodboard (sans envoyer tout le formulaire).
      event.preventDefault();
      createMoodboard();
    } else if (event.key === "Escape") {
      // Échap ferme seulement le petit champ, pas la fenêtre.
      event.preventDefault();
      event.stopPropagation();
      moodboardDraft = "";
      addingMoodboard = false;
    }
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    saving = true;
    error = null;
    try {
      await onsave({
        name: name.trim(),
        // Dans l'ordre de la liste, quel que soit l'ordre des clics.
        occasions: occasions.map((item) => item.code).filter((code) => chosenOccasions.includes(code)),
        isFavorite,
        moodboardIds: chosenMoodboards,
      });
    } catch (failure) {
      error = errorMessage(failure);
    } finally {
      saving = false;
    }
  }
</script>

<Modal {title} {onclose} width={560}>
  <form id="{uid}-form" class="form" onsubmit={submit} novalidate>
    <OutfitThumbs {pieces} size={56} max={7} />

    {#if error}
      <p class="form-error" role="alert"><Icon name="alert" size={18} />{error}</p>
    {/if}

    <div class="field">
      <label for="{uid}-name">Nom du look</label>
      <div class="name-row">
        <input
          id="{uid}-name"
          class="input"
          bind:this={nameInput}
          bind:value={name}
          maxlength={NAME_MAX}
          autocomplete="off"
          required
        />
        <!-- Le cœur : une case à cocher déguisée. -->
        <label class="heart" class:on={isFavorite} title={isFavorite ? "Retirer des favoris" : "Ajouter aux favoris"}>
          <input type="checkbox" bind:checked={isFavorite} />
          <Icon name="heart" filled={isFavorite} size={22} />
          <span class="visually-hidden">Favori</span>
        </label>
      </div>
    </div>

    <fieldset class="field">
      <legend>Occasions <span class="optional">(facultatif)</span></legend>
      <div class="choices">
        {#each occasions as occasion (occasion.code)}
          <label class="choice">
            <input type="checkbox" value={occasion.code} bind:group={chosenOccasions} />
            <span class="chip">{occasion.label}</span>
          </label>
        {/each}
      </div>
      <p class="hint">
        Un look sans occasion reste dans « Tout ». Tant qu'il n'a pas été porté, il apparaît aussi dans « Idées ».
      </p>
    </fieldset>

    <fieldset class="field">
      <legend>Moodboards <span class="optional">(facultatif)</span></legend>
      <div class="choices">
        {#each moodboards as moodboard (moodboard.id)}
          <label class="choice">
            <input type="checkbox" value={moodboard.id} bind:group={chosenMoodboards} />
            <span class="chip">{moodboard.name}</span>
          </label>
        {/each}
        {#if addingMoodboard}
          <span class="new-moodboard">
            <label for="{uid}-moodboard" class="visually-hidden">Nom du nouveau moodboard</label>
            <input
              id="{uid}-moodboard"
              class="input"
              bind:this={moodboardInput}
              bind:value={moodboardDraft}
              maxlength={MOODBOARD_NAME_MAX}
              placeholder="Ex. Automne 2026"
              autocomplete="off"
              onkeydown={onMoodboardKeydown}
            />
            <button type="button" class="button secondary" onclick={createMoodboard}>Créer</button>
          </span>
        {:else}
          <button type="button" class="chip more" onclick={openMoodboardField}>
            <Icon name="plus" size={16} />
            Nouveau moodboard
          </button>
        {/if}
      </div>
    </fieldset>
  </form>

  {#snippet footer()}
    <button type="button" class="button secondary" onclick={onclose} disabled={saving}>Annuler</button>
    <button type="submit" form="{uid}-form" class="button primary" disabled={saving || name.trim() === ""}>
      {saving ? "Enregistrement…" : submitLabel}
    </button>
  {/snippet}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 18px;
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

  .field > label,
  legend {
    padding: 0;
    font-weight: 600;
    font-size: 14px;
  }

  legend {
    margin-bottom: 8px;
  }

  .optional {
    font-weight: 400;
    color: var(--color-text-muted);
  }

  .hint {
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .name-row {
    display: flex;
    gap: 8px;
  }

  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  /* Les vraies cases à cocher sont cachées : on affiche des pastilles (ou le
     cœur) à la place, mais le clavier fonctionne comme d'habitude. */
  .choice input,
  .heart input {
    position: absolute;
    opacity: 0;
    width: 1px;
    height: 1px;
  }

  .choice .chip {
    cursor: pointer;
  }

  .choice input:checked + .chip {
    background: var(--color-accent);
    border-color: var(--color-accent);
    color: var(--color-on-accent);
  }

  .choice input:focus-visible + .chip,
  .heart:has(input:focus-visible) {
    outline: 3px solid var(--color-scan);
    outline-offset: 2px;
  }

  .heart {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
    width: var(--touch-min);
    height: var(--touch-min);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-card);
    color: var(--color-text-muted);
    cursor: pointer;
  }

  .heart:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .heart.on {
    color: var(--color-heart);
  }

  .more {
    color: var(--color-text-muted);
    background: transparent;
    border-style: dashed;
  }

  .new-moodboard {
    display: flex;
    gap: 6px;
    width: min(100%, 340px);
  }

  .new-moodboard .input {
    flex: 1;
    min-width: 0;
  }
</style>
