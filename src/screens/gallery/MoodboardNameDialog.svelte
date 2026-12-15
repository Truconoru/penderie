<!--
  Fenêtre « Nouveau moodboard » ou « Renommer le moodboard » : un seul champ,
  le nom. Rust vérifie qu'il n'est pas vide et qu'aucun autre moodboard ne
  porte déjà ce nom (sans tenir compte des accents ni des majuscules).
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import Modal from "../../components/Modal.svelte";
  import { errorMessage } from "../../lib/api";

  let {
    title,
    submitLabel,
    initialName = "",
    onsave,
    onclose,
  }: {
    title: string;
    submitLabel: string;
    initialName?: string;
    onsave: (name: string) => Promise<void>;
    onclose: () => void;
  } = $props();

  /** Même limite que côté Rust (moodboards.rs). */
  const NAME_MAX = 40;

  const uid = $props.id();
  let name = $state(untrack(() => initialName));
  let saving = $state(false);
  let error = $state<string | null>(null);
  let input = $state<HTMLInputElement>();

  onMount(() => {
    input?.focus();
    input?.select();
  });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    saving = true;
    error = null;
    try {
      await onsave(name.trim());
    } catch (failure) {
      error = errorMessage(failure);
    } finally {
      saving = false;
    }
  }
</script>

<Modal {title} {onclose} width={440}>
  <form id="{uid}-form" class="form" onsubmit={submit} novalidate>
    {#if error}
      <p class="form-error" role="alert"><Icon name="alert" size={18} />{error}</p>
    {/if}
    <label for="{uid}-name">Nom du moodboard</label>
    <input
      id="{uid}-name"
      class="input"
      bind:this={input}
      bind:value={name}
      maxlength={NAME_MAX}
      placeholder="Ex. Automne 2026"
      autocomplete="off"
      required
    />
    <p class="hint">Un moodboard regroupe des looks autour d'un thème : une saison, un voyage, une envie…</p>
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
    gap: 8px;
  }

  label {
    font-weight: 600;
    font-size: 14px;
  }

  .form-error {
    margin-bottom: 8px;
  }

  .hint {
    color: var(--color-text-muted);
    font-size: 13px;
  }
</style>
