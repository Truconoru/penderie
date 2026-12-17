<!--
  Une carte de la galerie : la mise à plat du look, son nom et le nombre de
  fois où il a été porté. Le cœur, à droite du nom, met le look en favori.

  Le cœur est un bouton à part, placé par-dessus la carte : un bouton ne
  peut pas en contenir un autre.
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import Flatlay from "./Flatlay.svelte";
  import type { Look } from "../../lib/api";
  import { lookWearLabel } from "../../lib/format";

  let {
    look,
    occasionText,
    selected,
    onselect,
    ontogglefavorite,
  }: {
    look: Look;
    /** Les occasions du look, déjà écrites (« Bureau · Soirée »). */
    occasionText: string;
    selected: boolean;
    onselect: () => void;
    ontogglefavorite: () => void;
  } = $props();
</script>

<div class="card" class:selected>
  <button type="button" class="main" aria-current={selected ? "true" : undefined} onclick={onselect}>
    <Flatlay pieces={look.pieces} />
    <span class="text">
      <span class="name">{look.name}</span>
      <span class="meta">
        <span>{lookWearLabel(look.wearCount)}</span>
        {#if occasionText}<span class="occasions">&nbsp;· {occasionText}</span>{/if}
      </span>
    </span>
  </button>
  <button
    type="button"
    class="heart"
    class:on={look.isFavorite}
    aria-pressed={look.isFavorite}
    aria-label="Favori : {look.name}"
    title={look.isFavorite ? "Retirer des favoris" : "Ajouter aux favoris"}
    onclick={ontogglefavorite}
  >
    <Icon name="heart" filled={look.isFavorite} size={20} />
  </button>
</div>

<style>
  .card {
    position: relative;
    height: 100%;
  }

  .main {
    display: flex;
    flex-direction: column;
    /* Étire le contenu sur toute la largeur. À écrire ici : le moteur de
       macOS 15 et des versions plus anciennes donne « align-items: flex-start »
       aux boutons, et la planche, qui n'a pas de contenu à elle, aurait une
       largeur nulle, donc pas de hauteur du tout (rien ne s'affichait). */
    align-items: stretch;
    gap: 2px;
    width: 100%;
    height: 100%;
    padding: 8px 8px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--color-border);
    background: var(--color-card);
    box-shadow: var(--shadow-card);
    text-align: left;
    transition: border-color 0.15s;
  }

  .main:hover {
    border-color: var(--color-text-muted);
  }

  .selected .main {
    border-color: var(--color-accent);
    box-shadow: 0 0 0 1px var(--color-accent);
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    margin-top: 8px;
    padding: 0 4px;
  }

  /* Le nom laisse la place du cœur, à sa droite. */
  .name {
    padding-right: 24px;
    font-weight: 600;
    font-size: 14.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    display: flex;
    color: var(--color-text-muted);
    font-size: 13px;
    line-height: 1.35;
    white-space: nowrap;
  }

  .occasions {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Le cœur, à droite du nom (zone de clic de 44 px). */
  .heart {
    position: absolute;
    right: 0;
    bottom: 18px;
    display: grid;
    place-items: center;
    width: var(--touch-min);
    height: var(--touch-min);
    padding: 0;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--color-text-muted);
  }

  .heart:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .heart.on {
    color: var(--color-heart);
  }
</style>
