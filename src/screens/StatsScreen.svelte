<!--
  L'écran « Statistiques » : ce que tu portes, et ce que tu oublies.
  - trois chiffres clés ;
  - les pièces les plus portées et les moins portées ;
  - la répartition par catégorie et par couleur ;
  - les pièces pas portées depuis 1, 3, 6 ou 12 mois, avec « Créer une tenue ».
  Tout est calculé par Rust (src-tauri/src/stats.rs) à chaque ouverture.
-->
<script module lang="ts">
  /** La durée choisie pour « pas portées depuis… », gardée tant que l'application est ouverte. */
  let rememberedMonths = 3;
</script>

<script lang="ts">
  import Icon from "../components/Icon.svelte";
  import PieceImage from "./outfits/PieceImage.svelte";
  import Bar from "./stats/Bar.svelte";
  import { api, errorMessage, type GarmentStat, type Stats } from "../lib/api";
  import { parseDay, todayDay } from "../lib/days";
  import { longDate, plural, relativeDayLower } from "../lib/format";

  let {
    onopen,
    oncompose,
    onscan,
  }: {
    /** Montrer un vêtement dans la garde-robe. */
    onopen: (garmentId: number) => void;
    /** « Créer une tenue avec » ce vêtement. */
    oncompose: (garmentId: number) => void;
    onscan: () => void;
  } = $props();

  const PERIODS = [
    { months: 1, label: "1 mois" },
    { months: 3, label: "3 mois" },
    { months: 6, label: "6 mois" },
    { months: 12, label: "1 an" },
  ];
  /** Couleurs affichées avant « Afficher les autres couleurs ». */
  const COLOR_ROWS = 8;
  /** Pièces oubliées affichées avant « Tout afficher ». */
  const DORMANT_ROWS = 12;

  let months = $state(rememberedMonths);
  let stats = $state<Stats | null>(null);
  let loadError = $state<string | null>(null);
  let loading = $state(true);
  let showAllColors = $state(false);
  let showAllDormant = $state(false);

  const monthName = $derived(new Intl.DateTimeFormat("fr-FR", { month: "long" }).format(parseDay(todayDay())));
  const maxWear = $derived(Math.max(0, ...(stats?.mostWorn ?? []).map((garment) => garment.wearCount)));
  const maxCategory = $derived(Math.max(0, ...(stats?.byCategory ?? []).map((share) => share.garmentCount)));
  /** Les couleurs affichées : les plus fréquentes d'abord. */
  const colorRows = $derived(showAllColors ? (stats?.byColor ?? []) : (stats?.byColor ?? []).slice(0, COLOR_ROWS));
  const hiddenColors = $derived((stats?.byColor.length ?? 0) - COLOR_ROWS);
  // La plus longue barre = la couleur la plus fréquente (la 1re de la liste).
  const maxColor = $derived(stats?.byColor[0]?.garmentCount ?? 0);
  const visibleDormant = $derived(
    showAllDormant ? (stats?.dormant ?? []) : (stats?.dormant ?? []).slice(0, DORMANT_ROWS),
  );

  // Recharge quand la durée change.
  $effect(() => {
    load(months);
  });

  let loadNumber = 0;
  async function load(chosenMonths: number) {
    const number = ++loadNumber;
    loading = true;
    try {
      const result = await api.getStats(chosenMonths);
      if (number !== loadNumber) return; // une demande plus récente est partie entre-temps
      stats = result;
      loadError = null;
    } catch (error) {
      if (number === loadNumber) loadError = errorMessage(error);
    } finally {
      if (number === loadNumber) loading = false;
    }
  }

  function choosePeriod(chosen: number) {
    months = chosen;
    rememberedMonths = chosen;
    showAllDormant = false;
  }

  /** « hier », « il y a 3 mois ». */
  function lastWorn(garment: GarmentStat): string {
    return garment.lastWornOn ? relativeDayLower(garment.lastWornOn) : "";
  }

  /** La ligne sous le nom d'une pièce peu portée. */
  function wearSummary(garment: GarmentStat): string {
    if (garment.wearCount === 0) return `Jamais portée · ajoutée ${relativeDayLower(garment.addedOn)}`;
    return `Portée ${garment.wearCount} fois · dernière fois ${lastWorn(garment)}`;
  }

  /** La ligne sous le nom d'une pièce oubliée. */
  function dormantSummary(garment: GarmentStat): string {
    if (garment.lastWornOn) return `Portée pour la dernière fois ${lastWorn(garment)}`;
    return `Jamais portée (ajoutée ${relativeDayLower(garment.addedOn)})`;
  }

  /** « portées 12 fois en tout » sous le nom d'une catégorie. */
  function categoryNote(garmentCount: number, wearCount: number): string {
    if (garmentCount === 0) return "";
    if (wearCount === 0) return "jamais portées";
    return `portées ${wearCount} fois en tout`;
  }
</script>

<div class="stats-screen">
  <header class="top">
    <h1>Statistiques</h1>
    <p class="subtitle">Ce que tu portes, et ce que tu oublies.</p>
  </header>

  {#if loadError && !stats}
    <p class="form-error" role="alert"><Icon name="alert" size={18} /> {loadError}</p>
  {:else if stats && stats.garmentCount === 0}
    <div class="empty">
      <span class="empty-icon"><Icon name="chart" size={30} /></span>
      <h2>Pas encore de statistiques</h2>
      <p>Numérise tes vêtements, puis note ce que tu portes : les chiffres apparaîtront ici.</p>
      <button type="button" class="button primary" onclick={onscan}>
        <Icon name="camera" /> Numériser un vêtement
      </button>
    </div>
  {:else if stats}
    <!-- Pendant un rechargement, l'écran garde ses chiffres (un peu pâlis), sans sauter. -->
    <div class="content" class:refreshing={loading} aria-busy={loading}>
      <section class="kpis" aria-label="Chiffres clés">
        <div class="kpi">
          <p class="kpi-label">Pièces</p>
          <p class="kpi-value">{stats.garmentCount}</p>
        </div>
        <div class="kpi">
          <p class="kpi-label">Jamais portées</p>
          <p class="kpi-value">{stats.neverWornCount}</p>
        </div>
        <div class="kpi">
          <p class="kpi-label">Portées en {monthName}</p>
          <p class="kpi-value">{stats.wornThisMonthCount}</p>
        </div>
      </section>

      <div class="grid">
        <section class="card" aria-labelledby="most-worn-title">
          <h2 id="most-worn-title">Les plus portées</h2>
          <p class="card-subtitle">Le nombre de jours où chaque pièce a été portée.</p>
          {#if stats.mostWorn.length === 0}
            <p class="note">
              Aucune pièce portée pour l'instant. Note ce que tu portes avec « Portée aujourd'hui »
              (écran Tenues) ou dans le Planning.
            </p>
          {:else}
            <ol class="rows">
              {#each stats.mostWorn as garment (garment.id)}
                <li>
                  <button
                    type="button"
                    class="row"
                    title="Voir « {garment.name} » dans la garde-robe"
                    onclick={() => onopen(garment.id)}
                  >
                    <span class="thumb">
                      <PieceImage path={garment.photoPath} colorHex={garment.colorHex} margin="10%" />
                    </span>
                    <span class="row-text">
                      <span class="row-title">
                        <span class="name">{garment.name}</span>
                        <span class="muted">· {lastWorn(garment)}</span>
                      </span>
                      <Bar value={garment.wearCount} max={maxWear} text="{garment.wearCount} fois" />
                    </span>
                  </button>
                </li>
              {/each}
            </ol>
          {/if}
        </section>

        <section class="card" aria-labelledby="least-worn-title">
          <h2 id="least-worn-title">Les moins portées</h2>
          <p class="card-subtitle">Celles que tu as mises le moins souvent.</p>
          {#if stats.leastWorn.length === 0}
            <p class="note">Toutes tes pièces sont déjà dans « Les plus portées ».</p>
          {:else}
            <ol class="rows">
              {#each stats.leastWorn as garment (garment.id)}
                <li>
                  <button
                    type="button"
                    class="row"
                    title="Voir « {garment.name} » dans la garde-robe"
                    onclick={() => onopen(garment.id)}
                  >
                    <span class="thumb">
                      <PieceImage path={garment.photoPath} colorHex={garment.colorHex} margin="10%" />
                    </span>
                    <span class="row-text">
                      <span class="name">{garment.name}</span>
                      <span class="muted small">{wearSummary(garment)}</span>
                    </span>
                  </button>
                </li>
              {/each}
            </ol>
          {/if}
        </section>

        <section class="card" aria-labelledby="category-title">
          <h2 id="category-title">Par catégorie</h2>
          <p class="card-subtitle">Le nombre de pièces de chaque catégorie.</p>
          <ul class="bars">
            {#each stats.byCategory as share (share.code)}
              <li
                class="bar-row"
                title="{share.label} : {plural(share.garmentCount, 'pièce')}{share.garmentCount > 0
                  ? `, ${categoryNote(share.garmentCount, share.wearCount)}`
                  : ''}"
              >
                <span class="bar-label">
                  <span class="name">{share.label}</span>
                  <span class="muted small">{categoryNote(share.garmentCount, share.wearCount)}</span>
                </span>
                <Bar value={share.garmentCount} max={maxCategory} text={plural(share.garmentCount, "pièce")} />
              </li>
            {/each}
          </ul>
        </section>

        <section class="card" aria-labelledby="color-title">
          <h2 id="color-title">Par couleur</h2>
          <p class="card-subtitle">Le nombre de pièces de chaque couleur, de la plus fréquente à la plus rare.</p>
          <ul class="bars">
            {#each colorRows as color (color.name)}
              <li class="bar-row" title="{color.name} : {plural(color.garmentCount, 'pièce')}">
                <span class="bar-label color-label">
                  <span class="color-dot" style:background-color={color.hex} aria-hidden="true"></span>
                  <span class="name">{color.name}</span>
                </span>
                <Bar value={color.garmentCount} max={maxColor} text={plural(color.garmentCount, "pièce")} />
              </li>
            {/each}
          </ul>
          {#if hiddenColors > 0}
            <button type="button" class="button ghost more" onclick={() => (showAllColors = !showAllColors)}>
              {showAllColors
                ? "Afficher moins de couleurs"
                : `Afficher ${hiddenColors > 1 ? `les ${hiddenColors} autres couleurs` : "l'autre couleur"}`}
            </button>
          {/if}
        </section>
      </div>

      <section class="card dormant-card" aria-labelledby="dormant-title">
        <div class="dormant-head">
          <div>
            <h2 id="dormant-title">Pas portées depuis…</h2>
            <p class="card-subtitle">
              Les pièces que tu n'as pas mises depuis le {longDate(stats.dormantSince)}, la plus
              oubliée d'abord.
            </p>
          </div>
          <div class="periods" role="group" aria-label="Depuis combien de temps">
            {#each PERIODS as period (period.months)}
              <button
                type="button"
                class="chip"
                aria-pressed={months === period.months}
                onclick={() => choosePeriod(period.months)}
              >
                {period.label}
              </button>
            {/each}
          </div>
        </div>

        {#if stats.dormant.length === 0}
          <p class="note">
            <Icon name="check" size={18} />
            Aucune pièce oubliée : tout ce que tu avais le {longDate(stats.dormantSince)} a été porté depuis.
          </p>
        {:else}
          <ul class="pieces">
            {#each visibleDormant as garment (garment.id)}
              <li class="piece">
                <button
                  type="button"
                  class="piece-photo"
                  aria-label="Voir « {garment.name} » dans la garde-robe"
                  onclick={() => onopen(garment.id)}
                >
                  <PieceImage path={garment.photoPath} colorHex={garment.colorHex} />
                </button>
                <p class="name" title={garment.name}>{garment.name}</p>
                <p class="muted small">{dormantSummary(garment)}</p>
                <button type="button" class="button secondary compose" onclick={() => oncompose(garment.id)}>
                  <Icon name="outfit" size={18} /> Créer une tenue
                </button>
              </li>
            {/each}
          </ul>
          {#if stats.dormant.length > DORMANT_ROWS}
            <button type="button" class="button ghost more" onclick={() => (showAllDormant = !showAllDormant)}>
              {showAllDormant ? "Afficher moins" : `Afficher les ${stats.dormant.length} pièces`}
            </button>
          {/if}
        {/if}
        {#if stats.recentUnwornCount > 0}
          <p class="muted small footnote">
            {plural(stats.recentUnwornCount, "pièce ajoutée", "pièces ajoutées")} depuis le
            {longDate(stats.dormantSince)} et jamais {stats.recentUnwornCount > 1 ? "portées" : "portée"}
            : trop {stats.recentUnwornCount > 1 ? "récentes" : "récente"} pour être {stats.recentUnwornCount > 1
              ? "comptées"
              : "comptée"} ici.
          </p>
        {/if}
      </section>
      {#if loadError}
        <p class="form-error" role="alert"><Icon name="alert" size={18} /> {loadError}</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .stats-screen {
    height: 100%;
    overflow-y: auto;
    padding: 24px 28px 32px;
  }

  .top {
    margin-bottom: 20px;
  }

  h1 {
    font-size: 30px;
    letter-spacing: -0.01em;
  }

  .subtitle {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .content {
    display: flex;
    flex-direction: column;
    gap: 16px;
    max-width: 1180px;
    transition: opacity 0.2s;
  }

  .content.refreshing {
    opacity: 0.6;
  }

  /* --- Chiffres clés --- */

  .kpis {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 16px;
  }

  .kpi {
    padding: 16px 20px;
    border-radius: var(--radius-md);
    background: var(--color-card);
    border: 1px solid var(--color-border);
    box-shadow: var(--shadow-card);
  }

  .kpi-label {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .kpi-value {
    font-size: 34px;
    font-weight: 600;
    line-height: 1.15;
    letter-spacing: -0.01em;
  }

  /* --- Cartes --- */

  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px;
  }

  @media (max-width: 1100px) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 18px 20px;
    border-radius: var(--radius-md);
    background: var(--color-card);
    border: 1px solid var(--color-border);
    box-shadow: var(--shadow-card);
  }

  .card h2 {
    font-size: 18px;
  }

  .card-subtitle {
    margin-bottom: 10px;
    color: var(--color-text-muted);
    font-size: 13.5px;
  }

  .note {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 0 4px;
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .name {
    overflow: hidden;
    font-weight: 600;
    font-size: 14.5px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .muted {
    color: var(--color-text-muted);
  }

  .small {
    font-size: 13px;
  }

  /* --- Listes de pièces (plus / moins portées) --- */

  .rows {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 56px;
    padding: 4px 8px 4px 4px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    text-align: left;
  }

  .row:hover {
    background: var(--color-hover);
  }

  .thumb {
    position: relative;
    flex: none;
    width: 48px;
    height: 48px;
    border-radius: 10px;
    background: var(--color-photo-bg);
  }

  .row-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
    min-width: 0;
  }

  .row-title {
    display: flex;
    align-items: baseline;
    gap: 6px;
    min-width: 0;
  }

  .row-title .muted {
    flex: none;
    font-size: 13px;
  }

  /* --- Graphiques en barres (catégories, couleurs) --- */

  .bars {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .bar-row {
    display: grid;
    grid-template-columns: minmax(120px, 40%) minmax(0, 1fr);
    align-items: center;
    gap: 12px;
    min-height: 40px;
  }

  .bar-label {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .bar-label .muted {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .color-label {
    flex-direction: row;
    align-items: center;
    gap: 8px;
  }

  .more {
    align-self: flex-start;
    margin-top: 6px;
    padding: 0 12px;
    font-size: 13.5px;
  }

  /* --- Pièces oubliées --- */

  .dormant-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .periods {
    display: flex;
    gap: 6px;
  }


  .pieces {
    list-style: none;
    margin: 6px 0 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(156px, 1fr));
    gap: 16px;
  }

  .piece {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .piece-photo {
    position: relative;
    width: 100%;
    aspect-ratio: 1;
    margin-bottom: 6px;
    border: none;
    border-radius: var(--radius-sm);
    background: var(--color-photo-bg);
  }

  .piece-photo:hover {
    filter: brightness(0.97);
  }

  .compose {
    margin-top: 8px;
    padding: 0 12px;
    font-size: 13.5px;
  }

  .footnote {
    margin-top: 12px;
  }

  /* --- Garde-robe vide --- */

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    max-width: 460px;
    margin: 60px auto;
    text-align: center;
  }

  .empty p {
    color: var(--color-text-muted);
  }

  .empty-icon {
    display: grid;
    place-items: center;
    width: 64px;
    height: 64px;
    border-radius: 50%;
    background: var(--color-accent-soft);
    color: var(--color-accent-text);
  }
</style>
