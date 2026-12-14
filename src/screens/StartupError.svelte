<!--
  Affiché à la place de l'application si les données n'ont pas pu être
  ouvertes au démarrage (disque plein, base abîmée, version trop ancienne…).
  Mieux vaut un message clair qu'une application qui se ferme sans rien dire.
-->
<script lang="ts">
  import Icon from "../components/Icon.svelte";
  import { api, errorMessage, type AppInfo } from "../lib/api";

  let { info }: { info: AppInfo } = $props();
  let openError = $state<string | null>(null);

  async function openFolder() {
    try {
      await api.openDataFolder();
    } catch (error) {
      openError = errorMessage(error);
    }
  }
</script>

<main class="startup-error">
  <div class="card" role="alert">
    <span class="icon"><Icon name="alert" size={30} /></span>
    <h1>Penderie n'a pas pu ouvrir tes données</h1>
    <p class="message">{info.startupError}</p>
    {#if info.dataDir}
      <p class="muted">Dossier des données :</p>
      <code>{info.dataDir}</code>
      <button type="button" class="button secondary" onclick={openFolder}>
        <Icon name="folder" />
        Ouvrir le dossier des données
      </button>
      {#if openError}<p class="muted">{openError}</p>{/if}
    {/if}
    <p class="muted">
      Tes données n'ont pas été modifiées. Ferme Penderie, corrige le problème, puis relance
      l'application.
    </p>
  </div>
</main>

<style>
  .startup-error {
    min-height: 100%;
    display: grid;
    place-items: center;
    padding: 32px;
  }

  .card {
    width: min(560px, 100%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 36px 32px;
    border-radius: var(--radius-lg);
    background: var(--color-card);
    border: 1px solid var(--color-border);
    text-align: center;
  }

  .icon {
    display: grid;
    place-items: center;
    width: 64px;
    height: 64px;
    border-radius: 50%;
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }

  h1 {
    font-size: 24px;
  }

  .message {
    font-weight: 500;
  }

  .muted {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  code {
    padding: 8px 12px;
    border-radius: var(--radius-sm);
    background: var(--color-bg);
    border: 1px solid var(--color-border);
    font-size: 13px;
    word-break: break-all;
  }
</style>
