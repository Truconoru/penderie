<!--
  Affiché à la place de l'application si les données n'ont pas pu être
  ouvertes au démarrage (disque plein, base abîmée, version trop ancienne…).
  Mieux vaut un message clair qu'une application qui se ferme sans rien dire.

  Si la base est abîmée (`info.canRestore`), l'écran propose de restaurer une
  sauvegarde, ou d'importer un fichier .zip exporté avant.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../components/Icon.svelte";
  import BackupList from "./data/BackupList.svelte";
  import ImportDialog from "./data/ImportDialog.svelte";
  import { api, errorMessage, type AppInfo, type BackupFile, type BackupOverview, type ImportPreview } from "../lib/api";

  let { info }: { info: AppInfo } = $props();
  let actionError = $state<string | null>(null);
  let overview = $state<BackupOverview | null>(null);
  let restoringFile = $state<string | null>(null);
  let choosing = $state(false);
  let pendingImport = $state<{ preview: ImportPreview; restoring: boolean } | null>(null);

  onMount(async () => {
    if (!info.canRestore) return;
    try {
      overview = await api.backupOverview();
    } catch (error) {
      actionError = errorMessage(error);
    }
  });

  async function openFolder() {
    try {
      await api.openDataFolder();
    } catch (error) {
      actionError = errorMessage(error);
    }
  }

  async function restore(backup: BackupFile) {
    restoringFile = backup.fileName;
    actionError = null;
    try {
      pendingImport = { preview: await api.prepareRestore(backup.fileName), restoring: true };
    } catch (error) {
      actionError = errorMessage(error);
    } finally {
      restoringFile = null;
    }
  }

  async function chooseImport() {
    choosing = true;
    actionError = null;
    try {
      const preview = await api.chooseImportFile();
      if (preview) pendingImport = { preview, restoring: false };
    } catch (error) {
      actionError = errorMessage(error);
    } finally {
      choosing = false;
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
    {/if}
    {#if !info.canRestore}
      <p class="muted">
        Tes données n'ont pas été modifiées. Ferme Penderie, corrige le problème, puis relance
        l'application.
      </p>
    {/if}
    {#if actionError}<p class="form-error">{actionError}</p>{/if}
  </div>

  {#if info.canRestore}
    <section class="card restore" aria-labelledby="restore-title">
      <h2 id="restore-title">Restaurer tes données</h2>
      <p class="muted">
        Tes données n'ont pas été modifiées. Pour repartir d'une sauvegarde, choisis-la ci-dessous : les
        données abîmées seront mises de côté dans un dossier à part (rien n'est effacé).
      </p>
      {#if overview && overview.backups.length > 0}
        <BackupList
          backups={overview.backups}
          working={restoringFile}
          disabled={choosing}
          onrestore={restore}
        />
      {:else if overview}
        <p class="muted">Aucune sauvegarde trouvée dans <code>{overview.folder}</code>.</p>
      {/if}
      <p class="muted">Tu as exporté tes données dans un fichier .zip ? Tu peux aussi l'importer.</p>
      <button
        type="button"
        class="button secondary"
        disabled={choosing || restoringFile !== null}
        onclick={chooseImport}
      >
        <Icon name="upload" />
        {choosing ? "Vérification du fichier…" : "Importer un fichier zip…"}
      </button>
    </section>
  {/if}
</main>

{#if pendingImport}
  <ImportDialog
    preview={pendingImport.preview}
    restoring={pendingImport.restoring}
    onclose={() => (pendingImport = null)}
  />
{/if}

<style>
  .startup-error {
    height: 100%;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 16px;
    padding: 32px;
  }

  /* Centré verticalement quand il y a de la place, sans jamais couper le haut. */
  .startup-error > :first-child {
    margin-top: auto;
  }

  .startup-error > :last-child {
    margin-bottom: auto;
  }

  .card {
    width: min(600px, 100%);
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

  .restore {
    align-items: stretch;
    padding: 24px 28px;
    text-align: left;
  }

  .restore > .button {
    align-self: flex-start;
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

  h2 {
    font-size: 19px;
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

  .muted code {
    padding: 1px 6px;
  }
</style>
