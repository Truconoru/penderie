<!--
  La fenêtre « Changer » : choisir un vêtement pour un emplacement de la tenue.
  Par défaut, seuls les vêtements de la saison choisie sont montrés.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import Modal from "../../components/Modal.svelte";
  import GarmentPhoto from "../wardrobe/GarmentPhoto.svelte";
  import type { Garment } from "../../lib/api";
  import { fitsSeason } from "../../lib/composer.svelte";
  import { lastWornLabel } from "../../lib/format";

  let {
    title,
    garments,
    season,
    seasonLabel,
    currentId,
    emptyText,
    clearLabel,
    onchoose,
    onclear,
    onclose,
  }: {
    title: string;
    /** Les vêtements proposés (ceux de la bonne catégorie). */
    garments: Garment[];
    season: string;
    seasonLabel: string;
    /** Le vêtement actuellement à cet emplacement. */
    currentId: number | null;
    /** Message quand la catégorie est vide. */
    emptyText: string;
    /** Texte du bouton qui vide l'emplacement. */
    clearLabel: string;
    onchoose: (garment: Garment) => void;
    onclear: () => void;
    onclose: () => void;
  } = $props();

  const fitting = $derived(garments.filter((garment) => fitsSeason(garment, season)));
  // Au départ : seulement la saison, s'il y a de quoi choisir.
  let onlySeason = $state(untrack(() => fitting.length > 0 && fitting.length < garments.length));
  // Ceux de saison d'abord, puis par ordre alphabétique.
  const shown = $derived(
    [...(onlySeason ? fitting : garments)].sort(
      (a, b) =>
        Number(fitsSeason(b, season)) - Number(fitsSeason(a, season)) || a.name.localeCompare(b.name, "fr"),
    ),
  );
</script>

<Modal {title} {onclose} width={780}>
  {#if garments.length === 0}
    <p class="empty">{emptyText}</p>
  {:else}
    {#if fitting.length < garments.length}
      <div class="filters" role="radiogroup" aria-label="Vêtements montrés">
        <button
          type="button"
          class="chip"
          role="radio"
          aria-checked={onlySeason}
          onclick={() => (onlySeason = true)}
        >
          De saison ({seasonLabel}) <span class="count">{fitting.length}</span>
        </button>
        <button
          type="button"
          class="chip"
          role="radio"
          aria-checked={!onlySeason}
          onclick={() => (onlySeason = false)}
        >
          Toutes les saisons <span class="count">{garments.length}</span>
        </button>
      </div>
    {/if}

    {#if shown.length === 0}
      <p class="empty">Rien pour {seasonLabel.toLowerCase()} dans cette catégorie.</p>
    {:else}
      <ul class="grid">
        {#each shown as garment (garment.id)}
          {@const current = garment.id === currentId}
          <li>
            <button
              type="button"
              class="tile"
              class:current
              aria-current={current ? "true" : undefined}
              onclick={() => onchoose(garment)}
            >
              <GarmentPhoto {garment} />
              <span class="name">
                <span class="color-dot" style:background-color={garment.colorHex}></span>
                <span class="name-text">{garment.name}</span>
              </span>
              <span class="meta">
                {#if current}
                  <Icon name="check" size={14} /> Dans la tenue
                {:else if !fitsSeason(garment, season)}
                  Hors saison
                {:else}
                  {lastWornLabel(garment.lastWornOn)}
                {/if}
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}

  {#snippet footer()}
    {#if currentId !== null}
      <button type="button" class="button ghost clear" onclick={onclear}>
        <Icon name="close" />
        {clearLabel}
      </button>
    {/if}
    <button type="button" class="button secondary" onclick={onclose}>Annuler</button>
  {/snippet}
</Modal>

<style>
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 16px;
  }

  .count {
    opacity: 0.7;
    font-size: 13px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .tile {
    display: flex;
    flex-direction: column;
    /* Étire le contenu sur toute la largeur. À écrire ici : le moteur de
       macOS 15 et des versions plus anciennes donne « align-items: flex-start »
       aux boutons, et la photo, qui n'a pas de contenu à elle, aurait une
       largeur nulle, donc pas de hauteur du tout (rien ne s'affichait). */
    align-items: stretch;
    gap: 4px;
    width: 100%;
    padding: 8px 8px 10px;
    border-radius: var(--radius-md);
    border: 1px solid var(--color-border);
    background: var(--color-card);
    text-align: left;
  }

  .tile:hover {
    border-color: var(--color-text-muted);
  }

  .tile.current {
    border-color: var(--color-accent);
    box-shadow: 0 0 0 1px var(--color-accent);
  }

  .name {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 4px;
    padding: 0 2px;
    font-weight: 600;
    font-size: 14px;
  }

  .name-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 4px;
    padding-left: 24px;
    color: var(--color-text-muted);
    font-size: 12.5px;
  }

  .current .meta {
    color: var(--color-accent-text);
    font-weight: 600;
  }

  .empty {
    color: var(--color-text-muted);
    padding: 12px 0;
  }

  /* « Laisser vide » à gauche, « Annuler » à droite. */
  .clear {
    margin-right: auto;
  }
</style>
