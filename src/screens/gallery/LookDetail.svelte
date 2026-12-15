<!--
  Le panneau de droite de la galerie : le look choisi, en grand, avec ses
  compteurs, ses occasions, ses pièces et ses moodboards.
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import Flatlay from "./Flatlay.svelte";
  import PieceImage from "../outfits/PieceImage.svelte";
  import type { Look, Moodboard } from "../../lib/api";
  import { capitalize, dayTitle, longDate, relativeDay } from "../../lib/format";

  let {
    look,
    occasionLabels,
    moodboards,
    slotLabel,
    exporting,
    ontogglefavorite,
    onexport,
    onopen,
    onedit,
    ondelete,
    onshowmoodboard,
  }: {
    look: Look;
    /** Les noms de ses occasions (« Bureau »…). */
    occasionLabels: string[];
    /** Les moodboards qui contiennent ce look. */
    moodboards: Moodboard[];
    /** Le nom d'un emplacement (« Veste »…). */
    slotLabel: (code: string) => string;
    /** L'export de l'image est en cours (dessin, puis fenêtre « Enregistrer sous »). */
    exporting: boolean;
    ontogglefavorite: () => void;
    onexport: () => void;
    /** « Ouvrir dans Tenues ». */
    onopen: () => void;
    onedit: () => void;
    ondelete: () => void;
    onshowmoodboard: (id: number) => void;
  } = $props();
</script>

<aside class="detail" aria-label="Détail du look">
  <Flatlay pieces={look.pieces} label="Mise à plat : {look.name}" />

  <div class="heading">
    <div class="title">
      <h2>{look.name}</h2>
      {#if look.isSample}<span class="badge">Exemple</span>{/if}
    </div>
    <button
      type="button"
      class="heart"
      class:on={look.isFavorite}
      aria-pressed={look.isFavorite}
      aria-label="Favori"
      title={look.isFavorite ? "Retirer des favoris" : "Ajouter aux favoris"}
      onclick={ontogglefavorite}
    >
      <Icon name="heart" filled={look.isFavorite} size={22} />
    </button>
  </div>

  {#if occasionLabels.length > 0}
    <ul class="tags" aria-label="Occasions">
      {#each occasionLabels as label (label)}
        <li class="tag">{label}</li>
      {/each}
    </ul>
  {:else}
    <p class="muted">Aucune occasion choisie.</p>
  {/if}

  <dl class="stats">
    <div class="stat">
      <dt><Icon name="repeat" size={16} /> Porté</dt>
      <dd class="stat-value">{look.wearCount === 0 ? "Jamais" : `${look.wearCount} fois`}</dd>
    </div>
    <div class="stat">
      <dt><Icon name="clock" size={16} /> Dernière fois</dt>
      <dd class="stat-value">
        {#if look.lastWornOn}
          {relativeDay(look.lastWornOn)}
          <span class="stat-note">{longDate(look.lastWornOn)}</span>
        {:else}
          Jamais
        {/if}
      </dd>
    </div>
    {#if look.nextPlannedOn}
      <div class="stat">
        <dt><Icon name="calendar" size={16} /> Prévu</dt>
        <dd class="stat-value">{capitalize(dayTitle(look.nextPlannedOn))}</dd>
      </div>
    {/if}
  </dl>

  {#if look.wearCount === 0}
    <p class="idea">
      <Icon name="bulb" size={18} />
      Une idée à essayer : ce look n'a encore jamais été porté.
    </p>
  {/if}

  <section aria-labelledby="look-pieces-title">
    <h3 id="look-pieces-title">Les pièces</h3>
    <ul class="pieces">
      {#each look.pieces as piece (piece.garmentId)}
        <li>
          <span class="thumb"><PieceImage path={piece.photoPath} colorHex={piece.colorHex} margin="8%" /></span>
          <span class="piece-text">
            <span class="piece-name">{piece.name}</span>
            <span class="piece-slot">{slotLabel(piece.slot)}</span>
          </span>
        </li>
      {/each}
    </ul>
    <button type="button" class="button secondary open" onclick={onopen}>
      <Icon name="outfit" />
      Ouvrir dans Tenues
    </button>
  </section>

  <section aria-labelledby="look-moodboards-title">
    <h3 id="look-moodboards-title">Moodboards</h3>
    {#if moodboards.length > 0}
      <ul class="tags">
        {#each moodboards as moodboard (moodboard.id)}
          <li>
            <button type="button" class="tag moodboard-link" onclick={() => onshowmoodboard(moodboard.id)}>
              <Icon name="moodboard" size={14} />
              {moodboard.name}
            </button>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">Dans aucun moodboard.</p>
    {/if}
  </section>

  <div class="actions">
    <button type="button" class="button primary" disabled={exporting} onclick={onexport}>
      <Icon name="download" />
      {exporting ? "Export en cours…" : "Exporter en image"}
    </button>
    <div class="row">
      <button type="button" class="button secondary edit" onclick={onedit}>
        <Icon name="edit" />
        Modifier
      </button>
      <button
        type="button"
        class="button secondary delete"
        aria-label="Retirer ce look de la galerie"
        title="Retirer ce look de la galerie"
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

  /* Si le panneau est plus haut que la fenêtre, il défile (sans rien écraser). */
  .detail > :global(*) {
    flex-shrink: 0;
  }

  .heading {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin-top: 2px;
  }

  /* Si le nom et le badge ne tiennent pas sur une ligne, c'est le badge qui passe dessous. */
  .title {
    flex: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    min-width: 0;
    padding-top: 8px;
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

  .heart {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--touch-min);
    height: var(--touch-min);
    margin-right: -8px;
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

  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: -4px 0 0;
    padding: 0;
    list-style: none;
  }

  section .tags {
    margin: 0;
  }

  .moodboard-link {
    min-height: 32px;
    cursor: pointer;
  }

  .moodboard-link:hover {
    border-color: var(--color-text-muted);
  }

  .moodboard-link :global(svg) {
    color: var(--color-text-muted);
  }

  .muted {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  /* Les compteurs, dans un encadré : libellé à gauche, valeur à droite
     (même présentation que la fiche d'un vêtement). */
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

  .stat dd {
    margin: 0;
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

  .idea {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: -4px;
    padding: 8px 12px;
    border-radius: var(--radius-sm);
    background: var(--color-accent-soft);
    font-size: 13.5px;
  }

  .idea :global(svg) {
    flex: none;
    color: var(--color-accent-text);
  }

  h3 {
    font-size: 15px;
    margin-bottom: 8px;
  }

  .pieces {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .pieces li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .thumb {
    position: relative;
    flex: none;
    width: 44px;
    height: 44px;
    border-radius: 8px;
    background: var(--color-photo-bg);
  }

  .piece-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.3;
  }

  .piece-name {
    font-weight: 600;
    font-size: 14px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .piece-slot {
    color: var(--color-text-muted);
    font-size: 12.5px;
  }

  .open {
    width: 100%;
    margin-top: 12px;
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
</style>
