<!--
  Fenêtre « Choisir les looks » d'un moodboard : tous les looks de la galerie,
  à cocher ou décocher. Rien n'est enregistré avant « Enregistrer ».
-->
<script lang="ts">
  import { untrack } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import Modal from "../../components/Modal.svelte";
  import Flatlay from "./Flatlay.svelte";
  import { errorMessage, type Look, type Moodboard } from "../../lib/api";
  import { plural } from "../../lib/format";

  let {
    moodboard,
    looks,
    onsave,
    onclose,
  }: {
    moodboard: Moodboard;
    /** Tous les looks de la galerie. */
    looks: Look[];
    onsave: (lookIds: number[]) => Promise<void>;
    onclose: () => void;
  } = $props();

  let chosen = $state<number[]>(untrack(() => [...moodboard.lookIds]));
  let saving = $state(false);
  let error = $state<string | null>(null);

  async function save() {
    saving = true;
    error = null;
    try {
      await onsave(chosen);
    } catch (failure) {
      error = errorMessage(failure);
    } finally {
      saving = false;
    }
  }
</script>

<Modal title="Choisir les looks de « {moodboard.name} »" {onclose} width={760}>
  {#if error}
    <p class="form-error" role="alert"><Icon name="alert" size={18} />{error}</p>
  {/if}
  <fieldset>
    <legend class="visually-hidden">Looks du moodboard</legend>
    <ul class="grid">
      {#each looks as look (look.id)}
        <li>
          <label class="choice">
            <input type="checkbox" value={look.id} bind:group={chosen} />
            <span class="card">
              <Flatlay pieces={look.pieces} />
              <span class="name">{look.name}</span>
              <span class="check" aria-hidden="true"><Icon name="check" size={16} strokeWidth={2.5} /></span>
            </span>
          </label>
        </li>
      {/each}
    </ul>
  </fieldset>

  {#snippet footer()}
    <p class="count">{plural(chosen.length, "look choisi", "looks choisis")}</p>
    <button type="button" class="button secondary" onclick={onclose} disabled={saving}>Annuler</button>
    <button type="button" class="button primary" onclick={save} disabled={saving}>
      {saving ? "Enregistrement…" : "Enregistrer"}
    </button>
  {/snippet}
</Modal>

<style>
  fieldset {
    margin: 0;
    padding: 0;
    border: none;
    min-width: 0;
  }

  .form-error {
    margin-bottom: 12px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(132px, 1fr));
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* La vraie case à cocher est cachée : toute la carte se coche. */
  .choice input {
    position: absolute;
    opacity: 0;
    width: 1px;
    height: 1px;
  }

  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px 6px 8px;
    border-radius: var(--radius-md);
    border: 1px solid var(--color-border);
    background: var(--color-card);
    cursor: pointer;
  }

  .card:hover {
    border-color: var(--color-text-muted);
  }

  .choice input:checked + .card {
    border-color: var(--color-accent);
    box-shadow: 0 0 0 1px var(--color-accent);
  }

  .choice input:focus-visible + .card {
    outline: 3px solid var(--color-scan);
    outline-offset: 2px;
  }

  .name {
    padding: 0 2px;
    font-weight: 600;
    font-size: 13.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* La coche, en haut à droite : un rond vide, vert une fois coché. */
  .check {
    position: absolute;
    top: 12px;
    right: 12px;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: 2px solid var(--color-border);
    background: var(--color-card);
    color: transparent;
  }

  .choice input:checked + .card .check {
    border-color: var(--color-accent);
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .count {
    flex: 1;
    align-self: center;
    color: var(--color-text-muted);
    font-size: 14px;
  }
</style>
