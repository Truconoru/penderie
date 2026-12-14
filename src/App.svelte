<!--
  Le composant principal : le menu latéral à gauche, l'écran choisi à droite.

  Un fichier .svelte contient trois parties :
    <script>  le comportement (TypeScript)
    le HTML   la structure de l'écran
    <style>   l'apparence (CSS), qui ne s'applique qu'à ce fichier
-->
<script lang="ts">
  import { onMount } from "svelte";
  import DataDialog from "./components/DataDialog.svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import Toasts from "./components/Toasts.svelte";
  import ComingSoon from "./screens/ComingSoon.svelte";
  import StartupError from "./screens/StartupError.svelte";
  import WardrobeScreen from "./screens/WardrobeScreen.svelte";
  import { api, errorMessage, type AppInfo } from "./lib/api";
  import { screenInfo, type ScreenId } from "./lib/navigation";
  import { applyTheme, onSystemThemeChange, parseThemeChoice, type ThemeChoice } from "./lib/theme";
  import { showToast } from "./lib/toasts.svelte";

  // `$state` : quand ces valeurs changent, Svelte redessine ce qui en dépend.
  let info = $state<AppInfo | null>(null);
  let bridgeError = $state<string | null>(null);
  let screen = $state<ScreenId>("wardrobe");
  let showData = $state(false);

  // Thème : on suit le système en attendant de lire le réglage enregistré.
  let themeChoice = $state<ThemeChoice>("system");
  let theme = $state(applyTheme("system"));

  onMount(() => {
    start();
    // Si le thème du système change pendant que l'application est ouverte.
    return onSystemThemeChange(() => (theme = applyTheme(themeChoice)));
  });

  async function start() {
    try {
      info = await api.appInfo();
    } catch (error) {
      // Arrive si la page est ouverte dans un navigateur au lieu de l'application.
      bridgeError = errorMessage(error);
      return;
    }
    if (info.startupError) return;
    try {
      const settings = await api.getSettings();
      themeChoice = parseThemeChoice(settings.theme);
      theme = applyTheme(themeChoice);
    } catch (error) {
      showToast(errorMessage(error), "error");
    }
  }

  async function toggleTheme() {
    themeChoice = theme === "dark" ? "light" : "dark";
    theme = applyTheme(themeChoice);
    try {
      await api.setSetting("theme", themeChoice);
    } catch (error) {
      showToast(errorMessage(error), "error");
    }
  }
</script>

{#if bridgeError}
  <main class="bridge-error">
    <h1>Penderie</h1>
    <p>
      Cette page doit être ouverte dans l'application (commande <code>npm run tauri dev</code>),
      pas dans un navigateur.
    </p>
    <p class="detail">Détail : {bridgeError}</p>
  </main>
{:else if info?.startupError}
  <StartupError {info} />
{:else if info}
  <div class="layout">
    <Sidebar
      current={screen}
      os={info.os}
      {theme}
      onnavigate={(id) => (screen = id)}
      onshowdata={() => (showData = true)}
      ontoggletheme={toggleTheme}
    />
    <main class="content">
      {#if screen === "wardrobe"}
        <WardrobeScreen onscan={() => (screen = "scan")} />
      {:else}
        <ComingSoon screen={screenInfo(screen)} />
      {/if}
    </main>
  </div>

  {#if showData}
    <DataDialog {info} onclose={() => (showData = false)} />
  {/if}
{/if}

<Toasts />

<style>
  .layout {
    display: grid;
    grid-template-columns: 224px minmax(0, 1fr);
    height: 100%;
  }

  .content {
    min-width: 0;
    height: 100%;
    overflow: hidden;
  }

  .bridge-error {
    max-width: 560px;
    margin: 80px auto;
    padding: 0 24px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .detail {
    color: var(--color-text-muted);
    font-size: 14px;
  }
</style>
