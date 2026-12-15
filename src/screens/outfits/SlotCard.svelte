<!--
  Un emplacement de la tenue (Veste, Haut, Bas ou Chaussures) : la photo du
  vêtement choisi, son nom, et les boutons « Changer », verrouiller et retirer.
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import PieceImage from "./PieceImage.svelte";
  import type { Garment } from "../../lib/api";
  import { lastWornLabel } from "../../lib/format";

  let {
    label,
    emptyText,
    garment,
    locked,
    outOfSeason,
    onchange,
    onremove,
    ontogglelock,
  }: {
    /** « Veste », « Haut »… */
    label: string;
    /** « Aucune veste »… */
    emptyText: string;
    garment: Garment | null;
    locked: boolean;
    /** Vrai si le vêtement ne se porte pas pendant la saison choisie. */
    outOfSeason: boolean;
    onchange: () => void;
    onremove: () => void;
    ontogglelock: () => void;
  } = $props();
</script>

<article class="slot" class:empty={!garment} class:locked aria-label={label}>
  <div class="photo">
    {#if garment}
      <PieceImage path={garment.photoPath} colorHex={garment.colorHex} alt="Photo : {garment.name}" />
    {:else}
      <p class="empty-text">{emptyText}</p>
    {/if}
    <!-- En bas de la photo : en haut, la place manque à côté de « Chaussures ». -->
    {#if outOfSeason}<span class="warning">Hors saison</span>{/if}
  </div>

  <!-- Le nom de l'emplacement et les petits boutons, posés sur le haut de la photo. -->
  <header>
    <h3>{label}</h3>
    <button
      type="button"
      class="tool"
      class:active={locked}
      aria-pressed={locked}
      aria-label="Garder cet emplacement ({label})"
      title={locked
        ? "Gardé : « Surprends-moi » n'y touchera pas. Clique pour libérer."
        : "Garder cet emplacement quand tu cliques sur « Surprends-moi »"}
      onclick={ontogglelock}
    >
      <Icon name={locked ? "lock" : "unlock"} size={18} />
    </button>
    {#if garment}
      <button
        type="button"
        class="tool"
        aria-label="Retirer {garment.name}"
        title="Retirer de la tenue"
        onclick={onremove}
      >
        <Icon name="close" size={18} />
      </button>
    {/if}
  </header>

  <footer>
    {#if garment}
      <div class="info">
        <span class="name" title={garment.name}>{garment.name}</span>
        <span class="meta">{lastWornLabel(garment.lastWornOn)}</span>
      </div>
    {/if}
    <button type="button" class="button secondary change" onclick={onchange}>
      {garment ? "Changer" : "Choisir"}
    </button>
  </footer>
</article>

<style>
  .slot {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    padding: 8px 8px 10px;
    border-radius: var(--radius-md);
    border: 1px solid var(--color-border);
    background: var(--color-card);
  }

  .slot.empty {
    border-style: dashed;
    background: transparent;
  }

  .slot.locked {
    border-color: var(--color-accent);
  }

  header {
    position: absolute;
    top: 8px;
    left: 8px;
    right: 8px;
    display: flex;
    align-items: center;
    gap: 2px;
    padding-left: 2px;
  }

  h3 {
    min-width: 0;
    margin-right: auto;
    padding: 3px 10px;
    font-family: var(--font-body);
    font-size: 12.5px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--color-text-muted);
  }

  .warning {
    position: absolute;
    left: 8px;
    bottom: 8px;
    padding: 3px 8px;
    border-radius: 999px;
    /* Jaune léger posé sur un fond opaque : lisible même sur la photo. */
    background-color: var(--color-label-bg);
    background-image: linear-gradient(rgba(232, 176, 75, 0.3), rgba(232, 176, 75, 0.3));
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
  }

  /* Petits boutons à icône (44 px de côté : assez grands pour le doigt). */
  .tool {
    display: grid;
    place-items: center;
    width: var(--touch-min);
    height: var(--touch-min);
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-text-muted);
  }

  .tool:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .tool.active {
    color: var(--color-accent-text);
  }

  /*
    Une vraie photo peut remplir tout le cadre : le nom de l'emplacement et les
    boutons reçoivent alors un petit fond (clair ou sombre selon le thème) pour
    rester lisibles par-dessus le vêtement. Les emplacements vides n'en ont pas besoin.
    Les boutons gardent leur zone de clic de 44 px : seul le disque dessiné est plus petit.
  */
  .slot:not(.empty) h3 {
    border-radius: 999px;
    background: var(--color-label-bg);
  }

  .slot:not(.empty) .tool {
    background: radial-gradient(circle, var(--color-label-bg) 15px, transparent 16px);
  }

  .slot:not(.empty) .tool:hover {
    background: radial-gradient(circle, var(--color-card) 17px, transparent 18px);
  }

  /* La photo prend toute la hauteur disponible (elle rétrécit si la fenêtre est basse). */
  .photo {
    position: relative;
    flex: 1;
    min-height: 110px;
    border-radius: var(--radius-sm);
    background: var(--color-photo-bg);
  }

  .empty .photo {
    display: grid;
    place-items: center;
    background: transparent;
  }

  .empty-text {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  footer {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 10px;
    padding-left: 6px;
  }

  .info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .name {
    font-weight: 600;
    font-size: 14.5px;
  }

  /* Un nom trop long pour la place est coupé par « … » (le nom entier s'affiche au survol). */
  .name,
  .meta {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    color: var(--color-text-muted);
    font-size: 12.5px;
  }

  .change {
    flex: none;
    padding: 0 14px;
  }

  .empty .change {
    margin: 0 auto;
  }
</style>
