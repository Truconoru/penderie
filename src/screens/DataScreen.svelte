<!--
  L'écran « Tes données » (la mention « Données stockées sur ce PC », en bas du menu) :
  - où sont rangées les données ;
  - exporter toutes les données dans un fichier .zip, ou en importer un ;
  - les sauvegardes automatiques : réglages, liste, « Restaurer » ;
  - la preuve que Penderie ne peut pas aller sur internet.
  Le travail sur les fichiers est fait par Rust (backups.rs, archive.rs, restore.rs).
-->
<script lang="ts">
  import { onMount } from "svelte";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import Icon from "../components/Icon.svelte";
  import BackupList from "./data/BackupList.svelte";
  import ImportDialog from "./data/ImportDialog.svelte";
  import {
    api,
    errorMessage,
    type AppInfo,
    type BackupFile,
    type BackupOverview,
    type ImportPreview,
  } from "../lib/api";
  import { dateTimePhrase, fileSize, plural } from "../lib/format";
  import { showToast } from "../lib/toasts.svelte";

  let { info }: { info: AppInfo } = $props();

  const OS_NAMES: Record<string, string> = { windows: "Windows", macos: "macOS", linux: "Linux" };
  const deviceName = $derived(info.os === "macos" ? "ce Mac" : "ce PC");

  let overview = $state<BackupOverview | null>(null);
  let loadError = $state<string | null>(null);
  /** L'opération en cours : une seule à la fois. */
  let working = $state<"export" | "import" | "backup" | "settings" | null>(null);
  /** La sauvegarde en cours de vérification avant une restauration. */
  let restoringFile = $state<string | null>(null);
  let pendingImport = $state<{ preview: ImportPreview; restoring: boolean } | null>(null);
  let toDelete = $state<BackupFile | null>(null);
  let networkCheck = $state<{ blocked: boolean; text: string } | null>(null);

  const busy = $derived(working !== null || restoringFile !== null);
  const lastAutomatic = $derived(overview?.backups.find((backup) => backup.kind === "auto") ?? null);
  const backupsSize = $derived(overview?.backups.reduce((sum, backup) => sum + backup.size, 0) ?? 0);

  onMount(refresh);

  async function refresh() {
    try {
      overview = await api.backupOverview();
      loadError = null;
    } catch (error) {
      loadError = errorMessage(error);
    }
  }

  /** Lance une action ; une erreur s'affiche dans un message en bas de l'écran. */
  async function attempt(action: () => Promise<unknown>) {
    try {
      await action();
    } catch (error) {
      showToast(errorMessage(error), "error");
    }
  }

  // --- Exporter et importer -------------------------------------------------

  async function exportData() {
    working = "export";
    await attempt(async () => {
      const exported = await api.exportData(); // null : « Enregistrer sous » annulé
      if (!exported) return;
      showToast(`Données exportées : ${exported.fileName} (${fileSize(exported.size)}).`, "info", {
        label: "Ouvrir le dossier",
        run: () => attempt(api.openDataExportFolder),
      });
    });
    working = null;
  }

  async function chooseImport() {
    working = "import";
    await attempt(async () => {
      // Penderie décompresse et vérifie le fichier ; rien n'est encore remplacé.
      const preview = await api.chooseImportFile();
      if (preview) pendingImport = { preview, restoring: false };
    });
    working = null;
  }

  // --- Sauvegardes -----------------------------------------------------------

  async function restore(backup: BackupFile) {
    restoringFile = backup.fileName;
    await attempt(async () => {
      pendingImport = { preview: await api.prepareRestore(backup.fileName), restoring: true };
    });
    restoringFile = null;
  }

  async function backupNow() {
    working = "backup";
    await attempt(async () => {
      const backup = await api.backupNow();
      showToast(`Sauvegarde faite (${fileSize(backup.size)}).`);
    });
    await refresh();
    working = null;
  }

  async function deleteBackup() {
    const backup = toDelete;
    if (!backup) return;
    await attempt(async () => {
      await api.deleteBackup(backup.fileName);
      showToast("Sauvegarde supprimée.");
    });
    toDelete = null;
    await refresh();
  }

  async function toggleAutomatic() {
    if (!overview) return;
    const enabled = !overview.enabled;
    working = "settings";
    await attempt(async () => {
      await api.setSetting("backup_enabled", enabled ? "on" : "off");
      if (overview) overview.enabled = enabled;
    });
    working = null;
  }

  async function setKeep(keep: number) {
    if (!overview || overview.keep === keep) return;
    working = "settings";
    await attempt(async () => {
      await api.setSetting("backup_keep", String(keep));
      if (overview) overview.keep = keep;
    });
    working = null;
  }

  // --- Internet ----------------------------------------------------------------

  // On essaie volontairement de contacter internet, et on vérifie que la règle
  // de sécurité (la CSP, dans tauri.conf.json) a bien refusé.
  async function checkInternetBlocked() {
    networkCheck = null;
    // Quand la CSP bloque une demande, la WebView déclenche l'événement
    // « securitypolicyviolation ». On l'écoute pendant le test.
    let blockedBy: string | null = null;
    const onViolation = (event: SecurityPolicyViolationEvent) => {
      blockedBy = event.effectiveDirective;
    };
    document.addEventListener("securitypolicyviolation", onViolation);
    try {
      // Adresse volontairement inexistante (le domaine « .invalid » est réservé) :
      // même sans CSP, aucune donnée ne pourrait partir.
      await fetch("https://penderie-test.invalid/");
    } catch {
      // L'échec est attendu : c'est le but du test.
    }
    await new Promise((resolve) => setTimeout(resolve, 300));
    document.removeEventListener("securitypolicyviolation", onViolation);

    networkCheck = blockedBy
      ? { blocked: true, text: `Bloqué par la règle « ${blockedBy} » : rien ne peut sortir sur internet.` }
      : { blocked: false, text: "Attention : la demande n'a pas été bloquée par la règle de sécurité." };
  }
</script>

<div class="data-screen">
  <header class="top">
    <h1>Tes données</h1>
    <p class="subtitle">
      Tout reste sur {deviceName}. Pour sauvegarder ou partager, Penderie crée des fichiers : c'est toi qui
      les copies ou les envoies.
    </p>
  </header>

  <div class="sections">
    <section class="card" aria-labelledby="where-title">
      <h2 id="where-title">Où sont tes données</h2>
      <p>Tout est enregistré sur {deviceName}, dans ce dossier :</p>
      <code class="path">{info.dataDir ?? "Dossier inconnu"}</code>
      <p class="muted small">
        Il contient la base de données (<code>penderie.db</code>) et les photos (dossier <code>photos</code>){overview
          ? `, ${fileSize(overview.dataSize)} en tout`
          : ""}. Mettre l'application à jour ne touche jamais à ce dossier.
      </p>
      <div class="actions">
        <button type="button" class="button secondary" onclick={() => attempt(api.openDataFolder)}>
          <Icon name="folder" /> Ouvrir le dossier des données
        </button>
      </div>
    </section>

    <section class="card" aria-labelledby="share-title">
      <h2 id="share-title">Exporter ou importer</h2>
      <div class="halves">
        <div class="half">
          <h3>Exporter toutes tes données</h3>
          <p class="muted small">
            Un fichier .zip avec tes vêtements et leurs photos, tes tenues, ton planning, tes looks et tes
            moodboards. Range-le sur une clé USB, ou envoie-le avec l'application de ton choix.
          </p>
          <button type="button" class="button primary" disabled={busy} onclick={exportData}>
            <Icon name="download" />
            {working === "export" ? "Export en cours…" : "Exporter mes données…"}
          </button>
        </div>
        <div class="half">
          <h3>Importer des données</h3>
          <p class="muted small">
            Remplace toutes tes données par celles d'un fichier .zip exporté par Penderie (le tien, ou celui
            de quelqu'un d'autre). Tu vois ce qu'il contient avant de confirmer.
          </p>
          <button type="button" class="button secondary" disabled={busy} onclick={chooseImport}>
            <Icon name="upload" />
            {working === "import" ? "Vérification du fichier…" : "Importer un fichier zip…"}
          </button>
        </div>
      </div>
    </section>

    <section class="card" aria-labelledby="backups-title">
      <h2 id="backups-title">Sauvegardes</h2>
      {#if loadError}
        <p class="form-error" role="alert"><Icon name="alert" size={18} /> {loadError}</p>
      {:else if overview}
        <button
          type="button"
          class="switch-row"
          role="switch"
          aria-checked={overview.enabled}
          disabled={busy}
          onclick={toggleAutomatic}
        >
          <span class="switch-text">
            <span class="switch-title">Sauvegarde automatique</span>
            <span class="muted small">
              Une fois par jour, au démarrage de Penderie, une copie de tes données est rangée dans le dossier
              des sauvegardes.
            </span>
          </span>
          <span class="switch" aria-hidden="true"><span class="knob"></span></span>
        </button>

        {#if overview.enabled}
          <div class="keep">
            <span class="keep-label" id="keep-label">Sauvegardes automatiques gardées</span>
            <div class="keep-choices" role="radiogroup" aria-labelledby="keep-label">
              {#each overview.keepChoices as choice (choice)}
                <button
                  type="button"
                  class="chip"
                  role="radio"
                  aria-checked={overview.keep === choice}
                  disabled={busy}
                  onclick={() => setKeep(choice)}
                >
                  {choice}
                </button>
              {/each}
            </div>
          </div>
          <p class="muted small">
            Après chaque nouvelle sauvegarde automatique, les plus anciennes au-delà de ce nombre sont effacées.
            Les sauvegardes manuelles et celles faites avant un import ne sont jamais effacées par Penderie.
          </p>
          <p class="last small">
            <Icon name="clock" size={16} />
            {#if lastAutomatic}
              Dernière sauvegarde automatique : {dateTimePhrase(lastAutomatic.createdAt)}.
            {:else}
              Pas encore de sauvegarde automatique : la première sera faite au prochain démarrage.
            {/if}
          </p>
        {/if}
        {#if overview.lastError}
          <p class="form-error" role="alert">
            <Icon name="alert" size={18} />
            La dernière sauvegarde automatique n'a pas pu être faite : {overview.lastError}
          </p>
        {/if}

        <div class="actions">
          <button type="button" class="button secondary" disabled={busy} onclick={backupNow}>
            <Icon name="box" />
            {working === "backup" ? "Sauvegarde en cours…" : "Sauvegarder maintenant"}
          </button>
          <button type="button" class="button ghost" onclick={() => attempt(api.openBackupsFolder)}>
            <Icon name="folder" /> Ouvrir le dossier des sauvegardes
          </button>
        </div>

        <h3 class="list-title">
          {#if overview.backups.length === 0}
            Aucune sauvegarde pour l'instant
          {:else}
            {plural(overview.backups.length, "sauvegarde")}
            <span class="muted">· {fileSize(backupsSize)} en tout</span>
          {/if}
        </h3>
        {#if overview.backups.length > 0}
          <BackupList
            backups={overview.backups}
            working={restoringFile}
            disabled={busy}
            onrestore={restore}
            ondelete={(backup) => (toDelete = backup)}
          />
        {/if}
        <p class="muted small">
          Ces sauvegardes sont sur le même disque que tes données : elles ne te protègent pas si l'ordinateur
          tombe en panne ou est perdu. Pour ça, exporte tes données de temps en temps sur une clé USB.
        </p>
      {/if}
    </section>

    <section class="card" aria-labelledby="network-title">
      <h2 id="network-title" class="with-icon"><Icon name="shield" size={20} /> Aucune connexion internet</h2>
      <p class="muted small">
        Penderie ne se connecte jamais à internet : pas de compte, pas de serveur, pas de mise à jour
        automatique. Pour partager, on exporte un fichier, que tu envoies toi-même.
      </p>
      <div class="actions">
        <button type="button" class="button secondary" onclick={checkInternetBlocked}>
          Vérifier le blocage d'internet
        </button>
      </div>
      {#if networkCheck}
        <p class="check" class:ok={networkCheck.blocked} role="status">
          <Icon name={networkCheck.blocked ? "check" : "alert"} size={18} />
          {networkCheck.text}
        </p>
      {/if}
    </section>

    <p class="version">{info.appName} {info.version} · {OS_NAMES[info.os] ?? info.os}</p>
  </div>
</div>

{#if pendingImport}
  <ImportDialog
    preview={pendingImport.preview}
    restoring={pendingImport.restoring}
    onclose={() => (pendingImport = null)}
  />
{/if}

{#if toDelete}
  <ConfirmDialog
    title="Supprimer cette sauvegarde ?"
    message="La sauvegarde faite {dateTimePhrase(toDelete.createdAt)} sera effacée définitivement."
    detail="Tes données actuelles ne changent pas."
    confirmLabel="Supprimer"
    onconfirm={deleteBackup}
    oncancel={() => (toDelete = null)}
  />
{/if}

<style>
  .data-screen {
    height: 100%;
    overflow-y: auto;
    padding: 24px 28px 32px;
  }

  .top {
    margin-bottom: 20px;
  }

  h1 {
    font-size: 30px;
    letter-spacing: -0.01em;
  }

  .subtitle {
    max-width: 760px;
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .sections {
    display: flex;
    flex-direction: column;
    gap: 16px;
    max-width: 880px;
  }

  .card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
    padding: 18px 20px 20px;
    border-radius: var(--radius-md);
    background: var(--color-card);
    border: 1px solid var(--color-border);
    box-shadow: var(--shadow-card);
  }

  .card > * {
    max-width: 100%;
  }

  .card h2 {
    font-size: 18px;
  }

  .with-icon {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .with-icon :global(svg) {
    color: var(--color-accent-text);
  }

  h3 {
    font-size: 15.5px;
  }

  .muted {
    color: var(--color-text-muted);
  }

  .small {
    font-size: 13.5px;
  }

  .path {
    display: block;
    width: 100%;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    background: var(--color-bg);
    border: 1px solid var(--color-border);
    font-size: 13px;
    word-break: break-all;
    user-select: all;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 2px;
  }

  /* --- Exporter / importer : deux colonnes, l'une sous l'autre si l'écran est étroit --- */

  .halves {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 24px;
    width: 100%;
  }

  @media (max-width: 1000px) {
    .halves {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  .half {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
  }

  .half .button {
    margin-top: auto;
  }

  /* --- Interrupteur « Sauvegarde automatique » --- */

  .switch-row {
    display: flex;
    align-items: center;
    gap: 16px;
    width: 100%;
    min-height: var(--touch-min);
    padding: 8px 12px;
    margin: 0 -12px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    text-align: left;
    box-sizing: content-box;
  }

  .switch-row:hover:not(:disabled) {
    background: var(--color-hover);
  }

  .switch-text {
    display: flex;
    flex-direction: column;
    flex: 1;
  }

  .switch-title {
    font-weight: 600;
  }

  .switch {
    position: relative;
    flex: none;
    width: 46px;
    height: 28px;
    border-radius: 14px;
    background: var(--color-border);
    transition: background 0.2s;
  }

  .knob {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: #ffffff;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.25);
    transition: transform 0.2s;
  }

  .switch-row[aria-checked="true"] .switch {
    background: var(--color-accent);
  }

  .switch-row[aria-checked="true"] .knob {
    transform: translateX(18px);
  }

  /* --- Nombre de sauvegardes gardées --- */

  .keep {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 16px;
  }

  .keep-label {
    font-weight: 500;
  }

  .keep-choices {
    display: flex;
    gap: 6px;
  }

  .keep-choices .chip {
    min-width: 52px;
    justify-content: center;
  }

  .last {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--color-text-muted);
  }

  .list-title {
    margin-top: 8px;
  }

  .list-title .muted {
    font-family: var(--font-body);
    font-size: 14px;
    font-weight: 400;
  }

  .card :global(.backups) {
    width: 100%;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    font-weight: 500;
    color: var(--color-danger);
  }

  .check.ok {
    color: var(--color-accent-text);
  }

  .version {
    color: var(--color-text-muted);
    font-size: 13px;
  }
</style>
