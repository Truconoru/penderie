<!--
  Numériser, étape 1 : choisir la photo.
  Trois façons : la webcam, le choix de fichiers (plusieurs à la fois), ou le
  glisser-déposer (géré par ScanScreen, sur tout l'écran).
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import WebcamCapture from "./WebcamCapture.svelte";
  import { plural } from "../../lib/format";
  import { PHOTO_ACCEPT } from "../../lib/scan";

  let {
    os,
    queueCount,
    error,
    onfiles,
    oncapture,
    oncontinue,
    onclearqueue,
  }: {
    os: string;
    /** Nombre de photos en attente (import en lot). */
    queueCount: number;
    /** Le problème rencontré avec la photo précédente, s'il y en a un. */
    error: string | null;
    onfiles: (files: File[]) => void;
    oncapture: (bytes: Uint8Array) => void;
    oncontinue: () => void;
    onclearqueue: () => void;
  } = $props();

  let fileInput: HTMLInputElement;
  let usingWebcam = $state(false);

  function onFilesChosen() {
    const files = Array.from(fileInput.files ?? []);
    // On vide le sélecteur : choisir à nouveau le même fichier fonctionnera.
    fileInput.value = "";
    if (files.length > 0) onfiles(files);
  }
</script>

{#if error}
  <p class="form-error" role="alert"><Icon name="alert" size={18} />{error}</p>
{/if}

{#if queueCount > 0 && !usingWebcam}
  <div class="queue">
    <Icon name="image" />
    <p><strong>{plural(queueCount, "photo en attente", "photos en attente")}</strong> dans la série en cours.</p>
    <button type="button" class="button ghost" onclick={onclearqueue}>Abandonner la série</button>
    <button type="button" class="button primary" onclick={oncontinue}>
      Continuer avec la suivante
      <Icon name="arrowRight" />
    </button>
  </div>
{/if}

{#if usingWebcam}
  <WebcamCapture {os} {oncapture} onclose={() => (usingWebcam = false)} />
{:else}
  <div class="sources">
    <div class="drop-zone">
      <span class="big-icon"><Icon name="upload" size={34} /></span>
      <h2>Glisse tes photos ici</h2>
      <p>Une ou plusieurs à la fois : elles seront traitées l'une après l'autre.</p>
      <div class="actions">
        <button type="button" class="button primary" onclick={() => fileInput.click()}>
          <Icon name="image" />
          Choisir des photos
        </button>
        <button type="button" class="button secondary" onclick={() => (usingWebcam = true)}>
          <Icon name="webcam" />
          Utiliser la webcam
        </button>
      </div>
      <p class="formats">Formats acceptés : JPEG, PNG et WebP.</p>
    </div>

    <aside class="tips" aria-labelledby="tips-title">
      <h3 id="tips-title">Pour un détourage réussi</h3>
      <ul>
        <li>Pose le vêtement à plat (ou sur un cintre), bien étalé.</li>
        <li>Choisis un fond uni qui contraste avec lui : drap, mur, parquet.</li>
        <li>Photographie à la lumière du jour, sans ombre forte.</li>
        <li>Un seul vêtement par photo, sans objet autour.</li>
      </ul>
      <p class="private">
        <Icon name="lock" size={16} />
        Tout se passe sur ton ordinateur : la photo n'est envoyée nulle part.
      </p>
    </aside>
  </div>
{/if}

<input
  bind:this={fileInput}
  type="file"
  accept={PHOTO_ACCEPT}
  multiple
  hidden
  onchange={onFilesChosen}
/>

<style>
  .queue {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 14px;
    padding: 10px 14px;
    border-radius: var(--radius-md);
    background: var(--color-accent-soft);
    color: var(--color-text);
  }

  .queue p {
    flex: 1;
    min-width: 200px;
  }

  .sources {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 300px;
    gap: 20px;
    align-items: stretch;
  }

  .drop-zone {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    min-height: 340px;
    padding: 32px;
    border: 2px dashed var(--color-border);
    border-radius: var(--radius-lg);
    background: var(--color-card);
    text-align: center;
  }

  .big-icon {
    display: grid;
    place-items: center;
    width: 72px;
    height: 72px;
    border-radius: 50%;
    background: var(--color-accent-soft);
    color: var(--color-accent-text);
  }

  .drop-zone p {
    color: var(--color-text-muted);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
    margin-top: 8px;
  }

  .formats {
    font-size: 13px;
  }

  .tips {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 20px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--color-border);
    background: var(--color-card);
    font-size: 14px;
  }

  .tips h3 {
    font-size: 16px;
  }

  .tips ul {
    margin: 0;
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    color: var(--color-text-muted);
  }

  .private {
    display: flex;
    gap: 8px;
    align-items: flex-start;
    margin-top: auto;
    padding-top: 10px;
    border-top: 1px solid var(--color-border);
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .private :global(svg) {
    margin-top: 2px;
  }

  @media (max-width: 1100px) {
    .sources {
      grid-template-columns: 1fr;
    }
  }
</style>
