<!--
  Les suggestions : des tenues de saison construites autour des pièces
  délaissées (jamais portées, ou portées il y a longtemps).
  Le calcul est fait côté Rust (src-tauri/src/suggestions.rs).
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import OutfitThumbs from "./OutfitThumbs.svelte";
  import type { Garment, Suggestion } from "../../lib/api";
  import { samePieces } from "../../lib/composer.svelte";
  import { lastWornLabel } from "../../lib/format";

  let {
    suggestions,
    wardrobe,
    seasonLabel,
    composition,
    busy,
    onuse,
  }: {
    suggestions: Suggestion[] | null;
    wardrobe: Garment[];
    seasonLabel: string;
    composition: number[];
    busy: boolean;
    onuse: (garmentIds: number[]) => void;
  } = $props();

  const byId = $derived(new Map(wardrobe.map((garment) => [garment.id, garment])));

  function piecesOf(suggestion: Suggestion): Garment[] {
    return suggestion.pieces.map((id) => byId.get(id)).filter((garment) => garment !== undefined);
  }
</script>

<section class="suggestions" aria-labelledby="suggestions-title">
  <header>
    <h2 id="suggestions-title"><Icon name="bulb" /> Suggestions</h2>
    <p class="hint">{seasonLabel} · des pièces à ressortir</p>
  </header>

  {#if suggestions === null}
    <p class="empty">Chargement…</p>
  {:else if suggestions.length === 0}
    <p class="empty">
      Pas de suggestion pour cette saison : il faut au moins un haut et un bas qui se portent en
      {seasonLabel.toLowerCase()}.
    </p>
  {:else}
    <ol class="list">
      {#each suggestions as suggestion (suggestion.highlight)}
        {@const highlight = byId.get(suggestion.highlight)}
        {@const shown = samePieces(suggestion.pieces, composition)}
        <li class="card">
          <OutfitThumbs pieces={piecesOf(suggestion)} size={46} max={5} />
          <div class="row">
            {#if highlight}
              <p class="text">
                <span class="kicker">À ressortir</span>
                <span class="name">{highlight.name}</span>
                <span class="meta">{lastWornLabel(highlight.lastWornOn)}</span>
              </p>
            {/if}
            <button
              type="button"
              class="button secondary use"
              disabled={busy || shown}
              onclick={() => onuse(suggestion.pieces)}
            >
              {shown ? "Affichée" : "Utiliser"}
            </button>
          </div>
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  header {
    margin-bottom: 10px;
  }

  h2 {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 19px;
  }

  h2 :global(svg) {
    color: var(--color-accent-text);
  }

  .hint {
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .empty {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 10px 10px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--color-border);
    background: var(--color-card);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.3;
  }

  .kicker {
    color: var(--color-accent-text);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .name {
    font-weight: 600;
    font-size: 14.5px;
  }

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

  .use {
    flex: none;
    padding: 0 14px;
  }
</style>
