<!--
  La liste des sauvegardes (dossier « sauvegardes »), de la plus récente à la
  plus ancienne, avec « Restaurer » et, si `ondelete` est donné, « Supprimer ».
  Sert à l'écran « Tes données » et à l'écran d'erreur du démarrage.
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import type { BackupFile, BackupKind } from "../../lib/api";
  import { dateTimeLabel, dateTimePhrase, fileSize } from "../../lib/format";

  let {
    backups,
    working = null,
    disabled = false,
    onrestore,
    ondelete,
  }: {
    backups: BackupFile[];
    /** La sauvegarde en cours de préparation (son bouton affiche « Un instant… »). */
    working?: string | null;
    /** Vrai pendant une autre opération : les boutons attendent. */
    disabled?: boolean;
    onrestore: (backup: BackupFile) => void;
    ondelete?: (backup: BackupFile) => void;
  } = $props();

  const KIND_LABELS: Record<BackupKind, string> = {
    auto: "Automatique",
    manuelle: "Manuelle",
    "avant-import": "Avant un import",
  };
</script>

<ul class="backups">
  {#each backups as backup (backup.fileName)}
    <li class="backup">
      <span class="backup-icon" aria-hidden="true"><Icon name="box" size={20} /></span>
      <span class="backup-text">
        <span class="when" title={backup.fileName}>{dateTimeLabel(backup.createdAt)}</span>
        <span class="details">
          {KIND_LABELS[backup.kind]} · {fileSize(backup.size)}
        </span>
      </span>
      <button
        type="button"
        class="button secondary restore"
        disabled={disabled || working !== null}
        onclick={() => onrestore(backup)}
      >
        {working === backup.fileName ? "Un instant…" : "Restaurer"}
      </button>
      {#if ondelete}
        <button
          type="button"
          class="icon-button"
          aria-label="Supprimer la sauvegarde faite {dateTimePhrase(backup.createdAt)}"
          title="Supprimer cette sauvegarde"
          disabled={disabled || working !== null}
          onclick={() => ondelete(backup)}
        >
          <Icon name="trash" size={19} />
        </button>
      {/if}
    </li>
  {/each}
</ul>

<style>
  .backups {
    list-style: none;
    margin: 0;
    padding: 0;
    border-top: 1px solid var(--color-border);
  }

  .backup {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 0;
    border-bottom: 1px solid var(--color-border);
  }

  .backup-icon {
    display: grid;
    place-items: center;
    flex: none;
    width: 38px;
    height: 38px;
    border-radius: var(--radius-sm);
    background: var(--color-bg);
    color: var(--color-text-muted);
  }

  .backup-text {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    text-align: left;
  }

  .when {
    font-weight: 600;
    font-size: 14.5px;
  }

  .details {
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .restore {
    flex: none;
    padding: 0 14px;
    font-size: 14px;
  }

  .icon-button {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--touch-min);
    height: var(--touch-min);
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-text-muted);
  }

  .icon-button:hover:not(:disabled) {
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }

  .icon-button:disabled {
    opacity: 0.5;
  }
</style>
