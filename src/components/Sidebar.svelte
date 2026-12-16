<!--
  Le menu latéral, toujours visible à gauche :
  - en haut, le nom de l'application et les 5 écrans ;
  - en bas, le gros bouton jaune « Numériser » et la mention
    « Données stockées sur ce PC » (un clic ouvre l'écran « Tes données »).
-->
<script lang="ts">
  import Icon from "./Icon.svelte";
  import { MENU, type ScreenId } from "../lib/navigation";
  import type { Theme } from "../lib/theme";

  let {
    current,
    os,
    theme,
    onnavigate,
    ontoggletheme,
  }: {
    current: ScreenId;
    os: string;
    theme: Theme;
    onnavigate: (screen: ScreenId) => void;
    ontoggletheme: () => void;
  } = $props();

  const deviceName = $derived(os === "macos" ? "ce Mac" : "ce PC");
  const themeLabel = $derived(theme === "dark" ? "Passer au thème clair" : "Passer au thème sombre");
</script>

<nav class="sidebar" aria-label="Menu principal">
  <div class="brand">
    <span class="logo"><Icon name="hanger" size={22} /></span>
    <span class="brand-name">Penderie</span>
    <button type="button" class="theme" aria-label={themeLabel} title={themeLabel} onclick={ontoggletheme}>
      <Icon name={theme === "dark" ? "sun" : "moon"} size={18} />
    </button>
  </div>

  <ul class="menu">
    {#each MENU as screen (screen.id)}
      <li>
        <button
          type="button"
          class="menu-item"
          class:active={current === screen.id}
          aria-current={current === screen.id ? "page" : undefined}
          onclick={() => onnavigate(screen.id)}
        >
          <Icon name={screen.icon} />
          <span>{screen.label}</span>
        </button>
      </li>
    {/each}
  </ul>

  <div class="bottom">
    <button
      type="button"
      class="scan"
      class:active={current === "scan"}
      aria-current={current === "scan" ? "page" : undefined}
      onclick={() => onnavigate("scan")}
    >
      <Icon name="camera" size={22} />
      Numériser
    </button>

    <button
      type="button"
      class="data-link"
      class:active={current === "data"}
      aria-current={current === "data" ? "page" : undefined}
      onclick={() => onnavigate("data")}
    >
      <Icon name="lock" size={16} />
      <span>Données stockées sur {deviceName}</span>
    </button>
  </div>
</nav>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    height: 100%;
    padding: 20px 14px 14px;
    background: var(--color-sidebar);
    color: var(--color-sidebar-text);
    overflow-y: auto;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 0 22px 8px;
  }

  .logo {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: var(--radius-sm);
    background: var(--color-accent);
    color: #f4f2ee;
  }

  .brand-name {
    flex: 1;
    font-family: var(--font-title);
    font-size: 21px;
    font-weight: 600;
    color: #ffffff;
    letter-spacing: -0.01em;
  }

  .menu {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: var(--touch-min);
    padding: 0 12px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-sidebar-text);
    font-size: 15px;
    font-weight: 500;
    text-align: left;
  }

  .menu-item :global(svg) {
    color: var(--color-sidebar-muted);
  }

  .menu-item:hover {
    background: var(--color-sidebar-hover);
  }

  .menu-item.active {
    background: var(--color-sidebar-active);
    color: #ffffff;
  }

  .menu-item.active :global(svg) {
    color: var(--color-scan);
  }

  .bottom {
    margin-top: auto;
    padding-top: 20px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .scan {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    min-height: 56px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--color-scan);
    color: var(--color-on-scan);
    font-family: var(--font-title);
    font-size: 17px;
    font-weight: 600;
  }

  .scan:hover,
  .scan.active {
    background: var(--color-scan-hover);
  }

  .scan.active {
    box-shadow: 0 0 0 2px var(--color-sidebar), 0 0 0 4px var(--color-scan);
  }

  .data-link {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: var(--touch-min);
    padding: 0 8px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-sidebar-muted);
    font-size: 13px;
    text-align: left;
    line-height: 1.3;
  }

  .data-link:hover,
  .theme:hover {
    background: var(--color-sidebar-hover);
    color: var(--color-sidebar-text);
  }

  .data-link.active {
    background: var(--color-sidebar-active);
    color: #ffffff;
  }

  .theme {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--touch-min);
    height: var(--touch-min);
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-sidebar-muted);
  }
</style>
