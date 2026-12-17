<!--
  Une carte de la grille : photo, pastille de couleur, nom, catégorie et saisons.
  Un clic affiche la fiche dans le panneau de droite.
-->
<script lang="ts">
  import GarmentPhoto from "./GarmentPhoto.svelte";
  import type { Garment } from "../../lib/api";

  let {
    garment,
    categoryLabel,
    seasonText,
    selected,
    onselect,
  }: {
    garment: Garment;
    categoryLabel: string;
    seasonText: string;
    selected: boolean;
    onselect: () => void;
  } = $props();
</script>

<button
  type="button"
  class="card"
  class:selected
  aria-current={selected ? "true" : undefined}
  onclick={onselect}
>
  <GarmentPhoto {garment} />
  <span class="name-row">
    <span class="color-dot" style:background-color={garment.colorHex} title={garment.colorName}></span>
    <span class="name">{garment.name}</span>
  </span>
  <span class="meta">{categoryLabel}</span>
  <span class="meta seasons">{seasonText}</span>
</button>

<style>
  .card {
    display: flex;
    flex-direction: column;
    /* Étire le contenu sur toute la largeur. À écrire ici : le moteur de
       macOS 15 et des versions plus anciennes donne « align-items: flex-start »
       aux boutons, et la photo, qui n'a pas de contenu à elle, aurait une
       largeur nulle, donc pas de hauteur du tout (rien ne s'affichait). */
    align-items: stretch;
    gap: 4px;
    width: 100%;
    padding: 8px 8px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--color-border);
    background: var(--color-card);
    box-shadow: var(--shadow-card);
    text-align: left;
    transition:
      border-color 0.15s,
      transform 0.15s;
  }

  .card:hover {
    border-color: var(--color-text-muted);
  }

  .card.selected {
    border-color: var(--color-accent);
    box-shadow: 0 0 0 1px var(--color-accent);
  }

  .name-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
    padding: 0 4px;
    min-width: 0;
  }

  .name {
    font-weight: 600;
    font-size: 14.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    padding: 0 4px 0 26px;
    color: var(--color-text-muted);
    font-size: 13px;
    line-height: 1.35;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .seasons {
    font-size: 12.5px;
    opacity: 0.85;
  }
</style>
