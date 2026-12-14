<!--
  Demande de confirmation avant une action importante (suppression…).
-->
<script lang="ts">
  import { onMount } from "svelte";
  import Modal from "./Modal.svelte";

  let {
    title,
    message,
    detail = "",
    confirmLabel,
    onconfirm,
    oncancel,
  }: {
    title: string;
    message: string;
    detail?: string;
    confirmLabel: string;
    onconfirm: () => Promise<void>;
    oncancel: () => void;
  } = $props();

  let busy = $state(false);
  let cancelButton: HTMLButtonElement;

  // Le curseur est placé sur « Annuler » : le choix sans danger.
  onMount(() => cancelButton.focus());

  async function confirm() {
    busy = true;
    try {
      await onconfirm();
    } finally {
      busy = false;
    }
  }
</script>

<Modal {title} onclose={oncancel} width={460}>
  <p class="message">{message}</p>
  {#if detail}
    <p class="detail">{detail}</p>
  {/if}

  {#snippet footer()}
    <button type="button" class="button secondary" bind:this={cancelButton} onclick={oncancel} disabled={busy}>
      Annuler
    </button>
    <button type="button" class="button danger" onclick={confirm} disabled={busy}>
      {busy ? "Un instant…" : confirmLabel}
    </button>
  {/snippet}
</Modal>

<style>
  .message {
    font-size: 15.5px;
  }

  .detail {
    margin-top: 8px;
    color: var(--color-text-muted);
    font-size: 14px;
  }
</style>
