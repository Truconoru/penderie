<!--
  Fenêtre « Tes données » : où sont rangées les données, comment les ouvrir,
  et la preuve que l'application ne peut pas aller sur internet.
-->
<script lang="ts">
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";
  import { api, errorMessage, type AppInfo } from "../lib/api";
  import { showToast } from "../lib/toasts.svelte";

  let { info, onclose }: { info: AppInfo; onclose: () => void } = $props();

  const OS_NAMES: Record<string, string> = { windows: "Windows", macos: "macOS", linux: "Linux" };
  const deviceName = $derived(info.os === "macos" ? "ce Mac" : "ce PC");

  let networkCheck = $state<{ blocked: boolean; text: string } | null>(null);

  async function openFolder() {
    try {
      await api.openDataFolder();
    } catch (error) {
      showToast(errorMessage(error), "error");
    }
  }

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

<Modal title="Tes données" {onclose} width={580}>
  <section class="block">
    <p>Tout est enregistré sur {deviceName}, dans ce dossier :</p>
    <code class="path">{info.dataDir ?? "Dossier inconnu"}</code>
    <button type="button" class="button secondary" onclick={openFolder}>
      <Icon name="folder" />
      Ouvrir le dossier des données
    </button>
    <p class="muted">
      Il contient la base de données (<code>penderie.db</code>) et les photos (dossier
      <code>photos</code>). Mettre l'application à jour ne touche jamais à ce dossier.
    </p>
  </section>

  <section class="block">
    <h3><Icon name="shield" size={20} /> Aucune connexion internet</h3>
    <p class="muted">
      Penderie ne se connecte jamais à internet : pas de compte, pas de serveur, pas de mise à
      jour automatique. Pour partager, on exporte un fichier, que tu envoies toi-même.
    </p>
    <button type="button" class="button secondary" onclick={checkInternetBlocked}>
      Vérifier le blocage d'internet
    </button>
    {#if networkCheck}
      <p class="check" class:ok={networkCheck.blocked} role="status">
        <Icon name={networkCheck.blocked ? "check" : "alert"} size={18} />
        {networkCheck.text}
      </p>
    {/if}
  </section>

  <p class="version">{info.appName} {info.version} · {OS_NAMES[info.os] ?? info.os}</p>
</Modal>

<style>
  .block {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 0 18px;
  }

  .block + .block {
    border-top: 1px solid var(--color-border);
    padding-top: 18px;
  }

  h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 16px;
    color: var(--color-accent-text);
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

  .muted {
    color: var(--color-text-muted);
    font-size: 14px;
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
    padding-top: 6px;
    color: var(--color-text-muted);
    font-size: 13px;
  }
</style>
