<!--
  Écran d'accueil de l'ÉTAPE 1.
  Il ne sert qu'à vérifier trois choses :
    1. l'interface s'affiche avec les bonnes polices et les bonnes couleurs ;
    2. l'interface (TypeScript) arrive à parler au cœur de l'application (Rust) ;
    3. l'interface ne peut PAS contacter internet.
  Il sera remplacé à l'étape 2 par le vrai écran « Garde-robe ».

  Un fichier .svelte contient trois parties :
    <script>  le comportement (TypeScript)
    le HTML   la structure de l'écran
    <style>   l'apparence (CSS), qui ne s'applique qu'à ce fichier
-->
<script lang="ts">
  // `invoke` envoie une demande au cœur Rust et attend sa réponse.
  import { invoke } from "@tauri-apps/api/core";

  // Forme de la réponse : elle correspond à la structure `AppInfo` écrite en Rust
  // (src-tauri/src/lib.rs). Si l'une change, il faut changer l'autre.
  type AppInfo = {
    appName: string;
    version: string;
    os: string;
    message: string;
  };

  // Noms lisibles des systèmes d'exploitation.
  const OS_NAMES: Record<string, string> = {
    windows: "Windows",
    macos: "macOS",
    linux: "Linux",
  };

  // L'état de l'écran. `$state` indique à Svelte de redessiner l'écran
  // automatiquement quand ces valeurs changent.
  let info = $state<AppInfo | null>(null);
  let errorMessage = $state<string | null>(null);
  let waiting = $state(false);

  // Résultat du test « internet est-il bien bloqué ? ».
  let networkCheck = $state<{ blocked: boolean; text: string } | null>(null);

  // Appelée quand on clique sur « Tester le pont avec Rust ».
  async function askRust() {
    waiting = true;
    errorMessage = null;
    try {
      // Demande la commande Rust nommée « app_info ».
      info = await invoke<AppInfo>("app_info");
    } catch (error) {
      info = null;
      errorMessage =
        "Le cœur Rust n'a pas répondu. Si tu as ouvert cette page dans un " +
        "navigateur au lieu de l'application, c'est normal. Détail : " +
        String(error);
    } finally {
      waiting = false;
    }
  }

  // Appelée quand on clique sur « Vérifier le blocage d'internet ».
  // On essaie volontairement de contacter internet, et on vérifie que la
  // règle de sécurité (la CSP, voir tauri.conf.json) a bien refusé.
  async function checkInternetBlocked() {
    networkCheck = null;

    // Quand la CSP bloque quelque chose, la WebView déclenche un événement
    // « securitypolicyviolation ». On l'écoute pendant le test.
    let blockedBy: string | null = null;
    const onViolation = (event: SecurityPolicyViolationEvent) => {
      blockedBy = event.effectiveDirective;
    };
    document.addEventListener("securitypolicyviolation", onViolation);

    try {
      // Adresse volontairement inexistante (le domaine « .invalid » est
      // réservé) : même sans CSP, aucune donnée ne pourrait partir.
      await fetch("https://penderie-test.invalid/");
    } catch {
      // L'échec est attendu : c'est le but du test.
    }
    // On laisse à l'événement le temps d'arriver, puis on arrête d'écouter.
    await new Promise((resolve) => setTimeout(resolve, 300));
    document.removeEventListener("securitypolicyviolation", onViolation);

    networkCheck = blockedBy
      ? {
          blocked: true,
          text: `Bloqué par la règle « ${blockedBy} » : l'interface ne peut pas sortir sur internet.`,
        }
      : {
          blocked: false,
          text: "Attention : la demande n'a pas été bloquée par la CSP.",
        };
  }
</script>

<main class="welcome">
  <section class="card" aria-labelledby="welcome-title">
    <!-- Icône de cintre dessinée en trait (SVG = dessin décrit par du texte). -->
    <svg
      class="logo"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path d="M12 9V7.5A2 2 0 1 0 10 5.5" />
      <path d="M12 9 3.4 15.2C2.6 15.8 3 17 4 17h16c1 0 1.4-1.2.6-1.8Z" />
    </svg>

    <h1 id="welcome-title">Penderie</h1>
    <p class="step">Étape 1 · le squelette de l'application est en place</p>
    <p class="intro">
      L'interface (Svelte) et le cœur (Rust) sont prêts. Les deux boutons
      vérifient qu'ils se parlent, et que rien ne peut sortir sur internet.
    </p>

    <div class="actions">
      <button class="primary" onclick={askRust} disabled={waiting}>
        {waiting ? "Rust réfléchit…" : "Tester le pont avec Rust"}
      </button>
      <button class="secondary" onclick={checkInternetBlocked}>
        Vérifier le blocage d'internet
      </button>
    </div>

    {#if info}
      <div class="answer" role="status">
        <p class="answer-title">Réponse du cœur Rust</p>
        <dl>
          <dt>Message</dt>
          <dd>{info.message}</dd>
          <dt>Application</dt>
          <dd>{info.appName} {info.version}</dd>
          <dt>Système</dt>
          <dd>{OS_NAMES[info.os] ?? info.os}</dd>
        </dl>
      </div>
    {/if}

    {#if networkCheck}
      <p class="network-check" class:ok={networkCheck.blocked} role="status">
        {networkCheck.text}
      </p>
    {/if}

    {#if errorMessage}
      <p class="error" role="alert">{errorMessage}</p>
    {/if}
  </section>

  <p class="local-note">
    <!-- Icône de cadenas. -->
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="1.6"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <rect x="5" y="11" width="14" height="10" rx="2" />
      <path d="M8 11V8a4 4 0 0 1 8 0v3" />
    </svg>
    Données stockées sur cet ordinateur · aucune connexion internet
  </p>
</main>

<style>
  .welcome {
    min-height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 20px;
    padding: 32px;
  }

  .card {
    width: min(600px, 100%);
    background: var(--color-card);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-lg);
    padding: 40px 36px 32px;
    text-align: center;
  }

  .logo {
    width: 56px;
    height: 56px;
    color: var(--color-accent);
    margin-bottom: 12px;
  }

  h1 {
    font-size: 40px;
    letter-spacing: -0.02em;
  }

  .step {
    margin: 8px 0 0;
    color: var(--color-accent);
    font-weight: 600;
    font-size: 14px;
  }

  .intro {
    margin: 12px 0 24px;
    color: var(--color-text-muted);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 12px;
  }

  .primary,
  .secondary {
    min-height: var(--touch-min);
    padding: 0 20px;
    border-radius: var(--radius-sm);
    font-weight: 600;
  }

  .primary {
    border: none;
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .primary:hover {
    filter: brightness(1.1);
  }

  .secondary {
    border: 1px solid var(--color-border);
    background: var(--color-card);
    color: var(--color-text);
  }

  .secondary:hover {
    border-color: var(--color-accent);
  }

  .network-check {
    margin: 16px 0 0;
    padding: 12px 16px;
    border-radius: var(--radius-sm);
    background: #fbeaea;
    color: #9b2c2c;
    text-align: left;
  }

  .network-check.ok {
    background: #e6efec;
    color: var(--color-accent);
  }

  .primary:disabled {
    opacity: 0.6;
    cursor: wait;
  }

  .answer {
    margin-top: 24px;
    padding: 16px 20px;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-bg);
    text-align: left;
  }

  .answer-title {
    margin: 0 0 8px;
    font-family: var(--font-title);
    font-weight: 600;
  }

  /* Liste « terme : valeur » présentée sur deux colonnes. */
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 16px;
    margin: 0;
  }

  dt {
    color: var(--color-text-muted);
  }

  dd {
    margin: 0;
    font-weight: 500;
  }

  .error {
    margin: 24px 0 0;
    color: #9b2c2c;
    text-align: left;
  }

  .local-note {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0;
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .local-note svg {
    width: 16px;
    height: 16px;
  }
</style>
