<!--
  La fenêtre de confirmation d'un import (ou de la restauration d'une sauvegarde).

  À ce moment, le zip est déjà décompressé et vérifié dans un dossier à part
  (« import-en-cours ») : la fenêtre montre ce qu'il contient, à côté de ce
  que contiennent tes données actuelles. Rien n'est remplacé avant le clic
  sur « Remplacer mes données ».
-->
<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import Modal from "../../components/Modal.svelte";
  import { api, errorMessage, type DataCounts, type ImportDone, type ImportPreview } from "../../lib/api";
  import { dateTimePhrase, plural } from "../../lib/format";
  import { reloadWithNotice } from "../../lib/reload";

  let {
    preview,
    restoring = false,
    onclose,
  }: {
    preview: ImportPreview;
    /** Vrai pour une sauvegarde de la liste, faux pour un fichier choisi. */
    restoring?: boolean;
    onclose: () => void;
  } = $props();

  type Row = { label: string; count: (counts: DataCounts) => number };
  const ROWS: Row[] = [
    { label: "Vêtements", count: (counts) => counts.garments },
    { label: "Photos", count: (counts) => counts.photos },
    { label: "Looks de la galerie", count: (counts) => counts.looks },
    { label: "Moodboards", count: (counts) => counts.moodboards },
    { label: "Jours du planning", count: (counts) => counts.plannedDays },
  ];

  let busy = $state(false);
  let failure = $state<string | null>(null);
  let cancelButton = $state<HTMLButtonElement>();

  // Le curseur est placé sur « Annuler » : le choix sans danger.
  onMount(() => cancelButton?.focus());

  async function confirm() {
    busy = true;
    failure = null;
    try {
      const done = await api.confirmImport();
      // Tout l'affichage repart des nouvelles données.
      reloadWithNotice({ text: doneMessage(done), kind: "info", showData: true });
    } catch (error) {
      failure = errorMessage(error);
      busy = false;
    }
  }

  function doneMessage(done: ImportDone): string {
    const first = restoring ? "Sauvegarde restaurée." : "Données importées.";
    if (done.safetyBackup) {
      return `${first} Tes données d'avant sont gardées dans une sauvegarde « Avant un import ».`;
    }
    if (done.setAside) {
      return `${first} Tes données d'avant ont été rangées dans le dossier « ${done.setAside} », à côté du dossier des données.`;
    }
    return first;
  }

  // Fermer sans confirmer : le dossier « import-en-cours » est effacé.
  // Après un échec, on recharge l'affichage : les données ont pu changer d'état.
  async function close() {
    if (busy) return;
    if (failure) {
      location.reload();
      return;
    }
    try {
      await api.cancelImport();
    } catch {
      // Le dossier sera de toute façon effacé au prochain import.
    }
    onclose();
  }
</script>

<Modal
  title={restoring ? "Restaurer cette sauvegarde ?" : "Importer ces données ?"}
  onclose={close}
  width={600}
  closable={!busy}
>
  <div class="source">
    <span class="file-icon"><Icon name="box" size={22} /></span>
    <div class="source-text">
      <p class="file-name" title={preview.fileName}>{preview.fileName}</p>
      <p class="muted small">
        {#if preview.createdAt}
          Créé {dateTimePhrase(preview.createdAt)}{preview.appVersion ? ` avec Penderie ${preview.appVersion}` : ""}.
        {:else}
          Date inconnue : ce zip n'a pas été fait par Penderie (ou il a été refait à la main).
        {/if}
      </p>
    </div>
  </div>

  <table class="compare">
    <thead>
      <tr>
        <th scope="col"><span class="visually-hidden">Contenu</span></th>
        <th scope="col">Dans ce fichier</th>
        <th scope="col">Tes données actuelles</th>
      </tr>
    </thead>
    <tbody>
      {#each ROWS as row (row.label)}
        <tr>
          <th scope="row">{row.label}</th>
          <td>{row.count(preview.incoming)}</td>
          <td class="current">{preview.current ? row.count(preview.current) : "—"}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#if preview.incoming.sampleGarments > 0}
    <p class="muted small">
      Dont {plural(preview.incoming.sampleGarments, "vêtement d'exemple", "vêtements d'exemple")} dans ce fichier.
    </p>
  {/if}
  {#if preview.missingPhotos > 0}
    <p class="note">
      <Icon name="info" size={18} />
      {plural(preview.missingPhotos, "vêtement n'a pas sa photo", "vêtements n'ont pas leur photo")} dans
      ce fichier : {preview.missingPhotos > 1 ? "ils s'afficheront avec leur couleur" : "il s'affichera avec sa couleur"}
      à la place.
    </p>
  {/if}

  <div class="warning">
    <Icon name="alert" size={20} />
    <div>
      {#if preview.current}
        <p>
          Tes données actuelles seront <strong>remplacées</strong> par celles de ce fichier (elles ne sont
          pas mélangées).
        </p>
        <p class="muted small">
          Juste avant, Penderie en fait une copie dans le dossier des sauvegardes : tu pourras revenir en
          arrière avec « Restaurer ». Le thème et les réglages des sauvegardes de cet ordinateur sont gardés.
        </p>
      {:else}
        <p>Tes données actuelles, illisibles, seront <strong>mises de côté</strong> dans un dossier à part.</p>
        <p class="muted small">Rien n'est effacé : ce dossier reste à côté du dossier des données.</p>
      {/if}
    </div>
  </div>

  {#if failure}
    <p class="form-error" role="alert"><Icon name="alert" size={18} /> {failure}</p>
  {/if}

  {#snippet footer()}
    {#if failure}
      <button type="button" class="button secondary" onclick={close}>Fermer</button>
    {:else}
      <button type="button" class="button secondary" bind:this={cancelButton} onclick={close} disabled={busy}>
        Annuler
      </button>
      <button type="button" class="button danger" onclick={confirm} disabled={busy}>
        {busy ? "Remplacement en cours…" : "Remplacer mes données"}
      </button>
    {/if}
  {/snippet}
</Modal>

<style>
  .source {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 14px;
  }

  .file-icon {
    display: grid;
    place-items: center;
    flex: none;
    width: 44px;
    height: 44px;
    border-radius: var(--radius-sm);
    background: var(--color-accent-soft);
    color: var(--color-accent-text);
  }

  .source-text {
    min-width: 0;
  }

  .file-name {
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .muted {
    color: var(--color-text-muted);
  }

  .small {
    font-size: 13.5px;
  }

  .compare {
    width: 100%;
    border-collapse: collapse;
    font-size: 14.5px;
  }

  .compare th,
  .compare td {
    padding: 7px 10px;
    border-bottom: 1px solid var(--color-border);
    text-align: right;
  }

  .compare th[scope="row"],
  .compare thead th:first-child {
    padding-left: 0;
    text-align: left;
    font-weight: 500;
  }

  .compare thead th {
    color: var(--color-text-muted);
    font-size: 13px;
    font-weight: 500;
  }

  .compare td {
    font-weight: 600;
  }

  .compare td.current {
    color: var(--color-text-muted);
    font-weight: 500;
  }

  .compare + .muted {
    margin-top: 6px;
  }

  .note {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin-top: 10px;
    font-size: 14px;
  }

  .note :global(svg) {
    margin-top: 2px;
    color: var(--color-text-muted);
  }

  .warning {
    display: flex;
    gap: 12px;
    margin: 16px 0 4px;
    padding: 12px 14px;
    border-radius: var(--radius-sm);
    background: var(--color-danger-soft);
  }

  .warning > :global(svg) {
    margin-top: 1px;
    color: var(--color-danger);
  }

  .warning p + p {
    margin-top: 4px;
  }

  .form-error {
    margin-top: 12px;
  }
</style>
