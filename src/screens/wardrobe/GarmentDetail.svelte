<!--
  Le panneau de droite : la fiche complète du vêtement choisi.
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import GarmentPhoto from "./GarmentPhoto.svelte";
  import type { Category, Garment, Season } from "../../lib/api";
  import { longDate, relativeDay, seasonsLabel, wearCountLabel } from "../../lib/format";

  let {
    garment,
    categories,
    seasons,
    onedit,
    ondelete,
  }: {
    garment: Garment;
    categories: Category[];
    seasons: Season[];
    onedit: () => void;
    ondelete: () => void;
  } = $props();

  const category = $derived(categories.find((item) => item.code === garment.category));
</script>

<aside class="detail" aria-label="Fiche du vêtement">
  <GarmentPhoto {garment} large />

  <div class="heading">
    <h2>{garment.name}</h2>
    {#if garment.isSample}<span class="badge">Exemple</span>{/if}
  </div>
  <p class="subtitle">
    {category?.label ?? garment.category}{#if garment.brand}&nbsp;· {garment.brand}{/if}
  </p>

  <dl class="stats">
    <div class="stat">
      <dt><Icon name="repeat" size={16} /> Porté</dt>
      <dd class="stat-value">{wearCountLabel(garment.wearCount)}</dd>
    </div>
    <div class="stat">
      <dt><Icon name="clock" size={16} /> Dernière fois</dt>
      <dd class="stat-value">
        {#if garment.lastWornOn}
          {relativeDay(garment.lastWornOn)}
          <span class="stat-note">{longDate(garment.lastWornOn)}</span>
        {:else}
          Jamais
        {/if}
      </dd>
    </div>
  </dl>

  <dl class="facts">
    <div>
      <dt>Couleur</dt>
      <dd>
        <span class="color-dot" style:background-color={garment.colorHex}></span>
        {garment.colorName}
      </dd>
    </div>
    <div>
      <dt>Saisons</dt>
      <dd>{seasonsLabel(garment.seasons, seasons)}</dd>
    </div>
  </dl>

  <section class="tags-block" aria-labelledby="tags-title">
    <h3 id="tags-title">Étiquettes</h3>
    {#if garment.tags.length > 0}
      <ul class="tags">
        {#each garment.tags as tag (tag)}
          <li class="tag"><Icon name="tag" size={14} />{tag}</li>
        {/each}
      </ul>
    {:else}
      <p class="muted">Aucune étiquette.</p>
    {/if}
  </section>

  <div class="actions">
    <button type="button" class="button primary" disabled aria-describedby="outfit-hint">
      <Icon name="plus" />
      Créer une tenue avec
    </button>
    <p id="outfit-hint" class="hint">Disponible à l'étape 4 (Tenues).</p>
    <div class="row">
      <button type="button" class="button secondary edit" onclick={onedit}>
        <Icon name="edit" />
        Modifier la fiche
      </button>
      <button
        type="button"
        class="button secondary delete"
        aria-label="Supprimer ce vêtement"
        title="Supprimer ce vêtement"
        onclick={ondelete}
      >
        <Icon name="trash" />
      </button>
    </div>
  </div>
</aside>

<style>
  .detail {
    display: flex;
    flex-direction: column;
    gap: 14px;
    height: 100%;
    padding: 20px 20px 0;
    overflow-y: auto;
    background: var(--color-card);
    border-left: 1px solid var(--color-border);
  }

  /* Si la fiche est plus haute que la fenêtre, le panneau défile
     (sans écraser la photo). */
  .detail > :global(*) {
    flex-shrink: 0;
  }

  /* Si le nom et le badge ne tiennent pas sur une ligne, c'est le badge
     qui passe à la ligne (plutôt que de couper le nom en deux). */
  .heading {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    margin-top: 4px;
  }

  h2 {
    font-size: 23px;
    overflow-wrap: anywhere;
  }

  .badge {
    flex: none;
    padding: 2px 9px;
    border-radius: 999px;
    background: rgba(232, 176, 75, 0.25); /* le jaune « Numériser », très léger */
    color: var(--color-text);
    font-size: 12px;
    font-weight: 600;
  }

  .subtitle {
    margin-top: -8px;
    color: var(--color-text-muted);
  }

  /* Les deux compteurs, dans un encadré : libellé à gauche, valeur à droite. */
  .stats {
    margin: 0;
    padding: 4px 14px;
    border-radius: var(--radius-md);
    background: var(--color-bg);
    border: 1px solid var(--color-border);
  }

  .stat {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 0;
  }

  .stat + .stat {
    border-top: 1px solid var(--color-border);
  }

  .stat dt {
    display: flex;
    align-items: center;
    gap: 6px;
    align-self: center;
    color: var(--color-text-muted);
    font-size: 14px;
    white-space: nowrap;
  }

  .stat-value {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    font-family: var(--font-title);
    font-size: 17px;
    font-weight: 600;
    line-height: 1.25;
    text-align: right;
  }

  .stat-note {
    font-family: var(--font-body);
    color: var(--color-text-muted);
    font-size: 12.5px;
    font-weight: 400;
  }

  .facts {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
  }

  .facts div {
    display: grid;
    grid-template-columns: 80px 1fr;
    align-items: center;
  }

  .facts dt {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .facts dd {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0;
    font-weight: 500;
  }

  .stats dd {
    margin: 0;
  }

  h3 {
    font-size: 15px;
    margin-bottom: 8px;
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .tag :global(svg) {
    color: var(--color-text-muted);
  }

  .muted {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  /* Les boutons restent visibles en bas du panneau, même s'il défile. */
  .actions {
    position: sticky;
    bottom: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: auto;
    padding: 12px 0 18px;
    background: var(--color-card);
  }

  .row {
    display: flex;
    gap: 8px;
  }

  .edit {
    flex: 1;
  }

  .delete {
    width: var(--touch-min);
    padding: 0;
    color: var(--color-danger);
  }

  .delete:hover:not(:disabled) {
    background: var(--color-danger-soft);
    border-color: var(--color-danger);
  }

  .hint {
    margin: -4px 0 4px;
    color: var(--color-text-muted);
    font-size: 12.5px;
    text-align: center;
  }
</style>
