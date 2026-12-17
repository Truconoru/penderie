<!--
  Le composant principal : le menu latéral à gauche, l'écran choisi à droite.

  Un fichier .svelte contient trois parties :
    <script>  le comportement (TypeScript)
    le HTML   la structure de l'écran
    <style>   l'apparence (CSS), qui ne s'applique qu'à ce fichier
-->
<script lang="ts">
  import { onMount } from "svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import Toasts from "./components/Toasts.svelte";
  import Icon from "./components/Icon.svelte";
  import DataScreen from "./screens/DataScreen.svelte";
  import GalleryScreen from "./screens/GalleryScreen.svelte";
  import OutfitsScreen from "./screens/OutfitsScreen.svelte";
  import PlanningScreen from "./screens/PlanningScreen.svelte";
  import ScanScreen from "./screens/ScanScreen.svelte";
  import StartupError from "./screens/StartupError.svelte";
  import StatsScreen from "./screens/StatsScreen.svelte";
  import WardrobeScreen from "./screens/WardrobeScreen.svelte";
  import { api, errorMessage, type AppInfo } from "./lib/api";
  import { composer, showWeekOf } from "./lib/composer.svelte";
  import { gallery } from "./lib/gallery.svelte";
  import type { ScreenId } from "./lib/navigation";
  import { takeNotice } from "./lib/reload";
  import { droppedFiles, isDraggingFiles } from "./lib/scan";
  import { applyTheme, onSystemThemeChange, parseThemeChoice, type ThemeChoice } from "./lib/theme";
  import { showToast } from "./lib/toasts.svelte";

  // `$state` : quand ces valeurs changent, Svelte redessine ce qui en dépend.
  let info = $state<AppInfo | null>(null);
  let bridgeError = $state<string | null>(null);
  let screen = $state<ScreenId>("wardrobe");
  /** Le vêtement à montrer en arrivant sur la garde-robe (après une numérisation, ou depuis les statistiques). */
  let focusGarmentId = $state<number | null>(null);
  /** Photos glissées sur un autre écran : elles partent vers « Numériser ». */
  let droppedPhotos: File[] = [];
  let draggingPhotos = $state(false);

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
    // Le message laissé avant un rechargement (après un import, une restauration).
    const notice = takeNotice();
    if (notice) {
      const showData = notice.showData && !info.startupError;
      showToast(notice.text, notice.kind, showData ? { label: "Voir", run: () => navigate("data") } : undefined);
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

  // Glisser-déposer des photos sur n'importe quel écran : on ouvre « Numériser »
  // avec elles. (Sur l'écran Numériser lui-même, c'est lui qui s'en occupe.)
  function onDragOver(event: DragEvent) {
    if (!isDraggingFiles(event)) return;
    // Sans cette ligne, la WebView ouvrirait le fichier déposé à la place de l'application.
    event.preventDefault();
    if (screen !== "scan" && info && !info.startupError) draggingPhotos = true;
  }

  function onDragLeave(event: DragEvent) {
    if (event.relatedTarget === null) draggingPhotos = false;
  }

  function onDrop(event: DragEvent) {
    if (!isDraggingFiles(event)) return;
    event.preventDefault();
    draggingPhotos = false;
    if (screen === "scan" || !info || info.startupError) return;
    droppedPhotos = droppedFiles(event);
    screen = "scan";
  }

  /** Donne les photos déposées à l'écran Numériser (une seule fois). */
  function takeDroppedPhotos(): File[] {
    const files = droppedPhotos;
    droppedPhotos = [];
    return files;
  }

  /** Un clic dans le menu : l'écran s'ouvre normalement, sans vêtement mis en avant. */
  function navigate(id: ScreenId) {
    focusGarmentId = null;
    screen = id;
  }

  /** Montre un vêtement dans la garde-robe (sa fiche s'ouvre). */
  function showGarment(id: number) {
    focusGarmentId = id;
    screen = "wardrobe";
  }

  /** « Créer une tenue avec » : l'écran Tenues part de ce vêtement. */
  function composeWith(garmentId: number) {
    composer.request = { kind: "start", garmentId };
    screen = "outfits";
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
      onnavigate={navigate}
      ontoggletheme={toggleTheme}
    />
    <main class="content">
      {#if screen === "wardrobe"}
        <WardrobeScreen
          focusId={focusGarmentId}
          onscan={() => (screen = "scan")}
          oncompose={(garment) => composeWith(garment.id)}
        />
      {:else if screen === "outfits"}
        <OutfitsScreen
          onscan={() => (screen = "scan")}
          onshowlook={(id) => {
            // « Voir dans la galerie » : la galerie s'ouvre sur ce look.
            gallery.focusLookId = id;
            screen = "gallery";
          }}
        />
      {:else if screen === "gallery"}
        <GalleryScreen
          onopen={(garmentIds) => {
            // « Ouvrir dans Tenues » : l'écran Tenues affiche les pièces du look.
            composer.request = { kind: "open", garmentIds };
            screen = "outfits";
          }}
          oncompose={() => {
            composer.request = null;
            screen = "outfits";
          }}
        />
      {:else if screen === "planning"}
        <PlanningScreen
          onopen={(entry) => {
            // « Ouvrir dans Tenues » : l'écran Tenues affiche cette tenue.
            composer.request = {
              kind: "open",
              garmentIds: entry.pieces.map((piece) => piece.garmentId),
              day: entry.day,
            };
            screen = "outfits";
          }}
          oncompose={(day) => {
            // « Composer une tenue pour ce jour » : Tenues, sur la bonne semaine,
            // avec ce jour mis en avant dans « Planifier ».
            composer.request = null;
            composer.targetDay = day;
            showWeekOf(day);
            screen = "outfits";
          }}
        />
      {:else if screen === "scan"}
        <ScanScreen
          os={info.os}
          takeFiles={takeDroppedPhotos}
          ondone={showGarment}
        />
      {:else if screen === "stats"}
        <StatsScreen onopen={showGarment} oncompose={composeWith} onscan={() => (screen = "scan")} />
      {:else if screen === "data"}
        <DataScreen {info} />
      {/if}
    </main>
  </div>
{/if}

{#if draggingPhotos}
  <div class="drop-overlay" aria-hidden="true">
    <Icon name="upload" size={40} />
    <p>Dépose tes photos pour les numériser</p>
  </div>
{/if}

<svelte:window ondragover={onDragOver} ondragleave={onDragLeave} ondrop={onDrop} />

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

  .drop-overlay {
    position: fixed;
    inset: 12px;
    z-index: 50;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    border: 3px dashed var(--color-accent);
    border-radius: var(--radius-lg);
    /* Presque opaque : l'écran en dessous ne doit pas brouiller le message.
       La première ligne sert aux moteurs trop anciens pour comprendre
       color-mix (Safari avant la version 16.2) : ils la gardent. */
    background: var(--color-bg);
    background: color-mix(in srgb, var(--color-bg) 96%, transparent);
    color: var(--color-accent-text);
    font-family: var(--font-title);
    font-size: 22px;
    font-weight: 600;
    pointer-events: none;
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
