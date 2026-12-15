<!--
  L'écran « Planning » : le calendrier du mois, avec les tenues portées et
  prévues, et à droite le détail du jour choisi (marquer comme portée,
  annuler, retirer, ouvrir dans Tenues).
-->
<script lang="ts">
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import Icon from "../components/Icon.svelte";
  import OutfitThumbs from "./outfits/OutfitThumbs.svelte";
  import PieceImage from "./outfits/PieceImage.svelte";
  import { api, errorMessage, type Calendar, type CalendarEntry } from "../lib/api";
  import { addDays, addMonths, mondayOf, parseDay, todayDay } from "../lib/days";
  import { capitalize, dayTitle, monthTitle, plural } from "../lib/format";
  import { showToast } from "../lib/toasts.svelte";

  let {
    onopen,
    oncompose,
  }: {
    /** « Ouvrir dans Tenues » : afficher cette tenue dans l'écran Tenues. */
    onopen: (entry: CalendarEntry) => void;
    /** « Composer une tenue » pour ce jour. */
    oncompose: (day: string) => void;
  } = $props();

  const WEEKDAYS = ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"];
  /** Dans une case du calendrier, la tenue tient en 2 × 2 photos (la 4e dit « +2 » s'il en faut plus). */
  const MINI_MAX = 4;

  /** Le premier jour du mois affiché. */
  let month = $state(addMonths(todayDay(), 0));
  let selectedDay = $state(todayDay());
  let calendar = $state<Calendar | null>(null);
  let loadError = $state<string | null>(null);
  let busy = $state(false);
  /** La tenue portée qu'on s'apprête à retirer (demande de confirmation). */
  let removing = $state<CalendarEntry | null>(null);

  const today = $derived(calendar?.today ?? todayDay());
  /** Les jours de la grille : du lundi de la première semaine au dimanche de la dernière. */
  const gridDays = $derived.by(() => {
    const nextMonth = addMonths(month, 1);
    const days: string[] = [];
    for (let day = mondayOf(month); day < nextMonth || days.length % 7 !== 0; day = addDays(day, 1)) {
      days.push(day);
    }
    return days;
  });
  const entriesByDay = $derived.by(() => {
    const result = new Map<string, CalendarEntry[]>();
    for (const entry of calendar?.entries ?? []) {
      result.set(entry.day, [...(result.get(entry.day) ?? []), entry]);
    }
    return result;
  });
  const selectedEntries = $derived(entriesByDay.get(selectedDay) ?? []);
  /** Le bilan du mois affiché. */
  const monthEntries = $derived(
    (calendar?.entries ?? []).filter((entry) => entry.day.slice(0, 7) === month.slice(0, 7)),
  );
  const wornCount = $derived(monthEntries.filter((entry) => entry.worn).length);
  const plannedCount = $derived(monthEntries.filter((entry) => !entry.worn && entry.day >= today).length);
  /** Le bilan du mois affiché (son nom est juste à côté) : « 3 tenues portées · 2 prévues ». */
  const monthSummary = $derived.by(() => {
    if (wornCount === 0 && plannedCount === 0) return "Aucune tenue notée";
    if (plannedCount === 0) return plural(wornCount, "tenue portée", "tenues portées");
    if (wornCount === 0) return plural(plannedCount, "tenue prévue", "tenues prévues");
    return `${plural(wornCount, "tenue portée", "tenues portées")} · ${plural(plannedCount, "prévue", "prévues")}`;
  });
  const showingToday = $derived(month.slice(0, 7) === today.slice(0, 7) && selectedDay === today);

  // Relit le planning quand on change de mois.
  $effect(() => {
    load(gridDays[0], gridDays[gridDays.length - 1]);
  });

  let loadNumber = 0;
  async function load(from: string, to: string) {
    const number = ++loadNumber;
    try {
      const result = await api.listCalendar(from, to);
      if (number === loadNumber) {
        calendar = result;
        loadError = null;
      }
    } catch (error) {
      if (number === loadNumber) loadError = errorMessage(error);
    }
  }

  function reload() {
    return load(gridDays[0], gridDays[gridDays.length - 1]);
  }

  function goToMonth(count: number) {
    month = addMonths(month, count);
    // Le jour choisi suit : le 1er du mois, ou aujourd'hui si c'est ce mois-ci.
    selectedDay = month.slice(0, 7) === today.slice(0, 7) ? today : month;
  }

  function goToToday() {
    month = addMonths(today, 0);
    selectedDay = today;
  }

  function selectDay(day: string) {
    selectedDay = day;
    // Un clic sur un jour du mois précédent ou suivant affiche ce mois-là.
    if (day.slice(0, 7) !== month.slice(0, 7)) month = addMonths(day, 0);
  }

  function thumbsOf(entry: CalendarEntry) {
    return entry.pieces.map((piece) => ({ ...piece, id: piece.garmentId }));
  }

  function cellLabel(day: string): string {
    const entries = entriesByDay.get(day) ?? [];
    const worn = entries.filter((entry) => entry.worn).length;
    const planned = entries.length - worn;
    const parts = [capitalize(dayTitle(day))];
    if (day === today) parts.push("aujourd'hui");
    if (worn > 0) parts.push(plural(worn, "tenue portée", "tenues portées"));
    if (planned > 0) parts.push(plural(planned, "tenue prévue", "tenues prévues"));
    return parts.join(", ");
  }

  // --- Actions sur une tenue du jour ---------------------------------------------

  async function setWorn(entry: CalendarEntry, worn: boolean) {
    busy = true;
    try {
      const change = await api.setCalendarWorn(entry.id, worn);
      // Le nombre n'est écrit que s'il y en a : une pièce déjà notée portée ce
      // jour-là (dans une autre tenue…) ne change pas de compteur.
      const count = change.countersChanged;
      if (worn) {
        showToast(
          count > 0
            ? `Tenue notée comme portée : ${plural(count, "compteur mis à jour", "compteurs mis à jour")}.`
            : "Tenue notée comme portée.",
        );
      } else {
        showToast(
          count > 0
            ? `« Portée » annulé : ${plural(count, "compteur corrigé", "compteurs corrigés")}.`
            : "« Portée » annulé.",
        );
      }
      await reload();
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      busy = false;
    }
  }

  async function remove(entry: CalendarEntry) {
    busy = true;
    try {
      const countersChanged = await api.removeFromCalendar(entry.id);
      showToast(
        countersChanged > 0
          ? `Tenue retirée du planning : ${plural(countersChanged, "compteur corrigé", "compteurs corrigés")}.`
          : "Tenue retirée du planning.",
      );
      await reload();
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      busy = false;
      removing = null;
    }
  }

  function askRemove(entry: CalendarEntry) {
    // Retirer une tenue portée change les compteurs : on demande confirmation.
    if (entry.worn) removing = entry;
    else remove(entry);
  }
</script>

<div class="planning">
  <section class="month" aria-labelledby="planning-title">
    <header class="top">
      <div>
        <h1 id="planning-title">Planning</h1>
        <p class="subtitle" title={monthSummary}>{monthSummary}</p>
      </div>
      <div class="nav">
        <button type="button" class="tool" aria-label="Mois précédent" onclick={() => goToMonth(-1)}>
          <Icon name="chevronLeft" />
        </button>
        <h2 class="month-title" aria-live="polite">{monthTitle(month)}</h2>
        <button type="button" class="tool" aria-label="Mois suivant" onclick={() => goToMonth(1)}>
          <Icon name="chevronRight" />
        </button>
      </div>
    </header>

    <!-- Toujours affiché (grisé quand on y est déjà) : rien ne bouge quand on change de jour. -->
    <div class="toolbar">
      <ul class="legend" aria-label="Légende">
        <li><span class="mark worn"></span> Portée</li>
        <li><span class="mark planned"></span> Prévue</li>
      </ul>
      <button type="button" class="button secondary" disabled={showingToday} onclick={goToToday}>
        Aujourd'hui
      </button>
    </div>

    {#if loadError}
      <p class="form-error" role="alert"><Icon name="alert" size={18} /> {loadError}</p>
    {/if}

    <div class="grid" role="grid" aria-label="Calendrier de {monthTitle(month)}">
      <div class="weekdays" role="row">
        {#each WEEKDAYS as weekday (weekday)}
          <span role="columnheader">{weekday}</span>
        {/each}
      </div>
      <div class="cells">
        {#each gridDays as day (day)}
          {@const entries = entriesByDay.get(day) ?? []}
          <button
            type="button"
            role="gridcell"
            class="cell"
            class:other-month={day.slice(0, 7) !== month.slice(0, 7)}
            class:today={day === today}
            class:selected={day === selectedDay}
            aria-selected={day === selectedDay}
            aria-label={cellLabel(day)}
            onclick={() => selectDay(day)}
          >
            <span class="cell-head">
              <span class="number">{parseDay(day).getDate()}</span>
              {#if entries.length > 1}
                <span class="more" title="{entries.length} tenues ce jour-là">+{entries.length - 1}</span>
              {/if}
            </span>
            {#if entries.length > 0}
              <!-- La première tenue du jour (une tenue portée passe avant une tenue prévue). -->
              {@const first = entries[0]}
              {@const shown = first.pieces.length > MINI_MAX ? first.pieces.slice(0, MINI_MAX - 1) : first.pieces}
              <span class="mini" class:worn={first.worn}>
                {#each shown as piece (piece.garmentId)}
                  <span class="mini-piece">
                    <PieceImage path={piece.photoPath} colorHex={piece.colorHex} margin="6%" />
                  </span>
                {/each}
                {#if first.pieces.length > shown.length}
                  <span class="mini-piece mini-more">+{first.pieces.length - shown.length}</span>
                {/if}
              </span>
            {/if}
          </button>
        {/each}
      </div>
    </div>
  </section>

  <aside class="day" aria-labelledby="day-title">
    <h2 id="day-title">{capitalize(dayTitle(selectedDay))}</h2>
    <p class="day-note">
      {#if selectedDay === today}
        Aujourd'hui
      {:else if selectedDay < today}
        Jour passé
      {:else}
        À venir
      {/if}
    </p>

    {#if selectedEntries.length === 0}
      <p class="nothing">
        {selectedDay < today ? "Aucune tenue notée ce jour-là." : "Rien de prévu pour l'instant."}
      </p>
    {:else}
      <ul class="entries">
        {#each selectedEntries as entry (entry.id)}
          <li class="entry">
            <div class="entry-head">
              <span class="badge" class:worn={entry.worn}>
                {#if entry.worn}<Icon name="check" size={14} strokeWidth={2.2} />{/if}
                {entry.worn ? "Portée" : "Prévue"}
              </span>
              <button
                type="button"
                class="button ghost danger-text remove"
                disabled={busy}
                onclick={() => askRemove(entry)}
              >
                <Icon name="trash" size={18} />
                Retirer
              </button>
            </div>
            <OutfitThumbs pieces={thumbsOf(entry)} size={48} max={5} />
            <p class="names">{entry.pieces.map((piece) => piece.name).join(" · ")}</p>
            <div class="entry-actions">
              {#if entry.worn}
                <button type="button" class="button secondary" disabled={busy} onclick={() => setWorn(entry, false)}>
                  Annuler « portée »
                </button>
              {:else if entry.day <= today}
                <button type="button" class="button primary" disabled={busy} onclick={() => setWorn(entry, true)}>
                  <Icon name="check" />
                  Marquer portée
                </button>
              {/if}
              <button type="button" class="button secondary" disabled={busy} onclick={() => onopen(entry)}>
                <Icon name="outfit" />
                Ouvrir dans Tenues
              </button>
            </div>
          </li>
        {/each}
      </ul>
    {/if}

    {#if selectedDay >= today}
      <button type="button" class="button secondary compose" onclick={() => oncompose(selectedDay)}>
        <Icon name="plus" />
        Composer une tenue pour ce jour
      </button>
    {/if}
  </aside>
</div>

{#if removing}
  <ConfirmDialog
    title="Retirer cette tenue du planning ?"
    message="Elle a été notée comme portée le {dayTitle(removing.day)}. La retirer enlève aussi ce jour du compteur « porté » de ses pièces."
    confirmLabel="Retirer"
    onconfirm={() => remove(removing!)}
    oncancel={() => (removing = null)}
  />
{/if}

<style>
  .planning {
    /* La taille d'une photo dans les cases du calendrier. */
    --mini-size: 24px;
    display: grid;
    grid-template-columns: minmax(0, 1fr) clamp(300px, 30vw, 380px);
    height: 100%;
  }

  .month {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 24px 28px 20px;
    overflow-y: auto;
  }

  /* L'en-tête reste sur une ligne (rien ne bouge quand le bilan change) :
     s'il manque de place, le bilan est coupé par « … ». */
  .top {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 20px;
  }

  .top > div:first-child {
    min-width: 0;
  }

  h1 {
    font-size: 30px;
    letter-spacing: -0.01em;
  }

  .subtitle {
    overflow: hidden;
    color: var(--color-text-muted);
    font-size: 14px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nav {
    flex: none;
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .month-title {
    min-width: 150px;
    font-size: 19px;
    text-align: center;
  }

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

  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin: 8px 0 6px;
  }

  .legend {
    display: flex;
    gap: 16px;
    margin: 0;
    padding: 0;
    list-style: none;
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .legend li {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  /* Le repère d'une tenue : cadre vert plein si portée, pointillés si prévue. */
  .mark {
    width: 14px;
    height: 14px;
    border-radius: 4px;
  }

  .mark.worn {
    border: 2px solid var(--color-accent);
    background: var(--color-accent-soft);
  }

  .mark.planned {
    border: 2px dashed var(--color-text-muted);
  }

  .form-error {
    margin-bottom: 10px;
  }

  .grid {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .weekdays,
  .cells {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 6px;
  }

  .weekdays {
    margin-bottom: 6px;
    color: var(--color-text-muted);
    font-size: 12.5px;
    font-weight: 600;
    text-align: center;
  }

  .cells {
    flex: 1;
    grid-auto-rows: minmax(96px, 1fr);
  }

  .cell {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 3px;
    min-width: 0;
    padding: 6px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--color-border);
    background: var(--color-card);
    overflow: hidden;
    text-align: left;
  }

  .cell:hover {
    border-color: var(--color-text-muted);
  }

  .cell.other-month {
    background: transparent;
  }

  .cell.other-month .number {
    color: var(--color-text-muted);
    opacity: 0.7;
  }

  .cell.selected {
    border-color: var(--color-accent);
    box-shadow: 0 0 0 1px var(--color-accent);
  }

  .number {
    font-family: var(--font-title);
    font-size: 14px;
    font-weight: 600;
    line-height: 1.2;
  }

  /* Aujourd'hui : le numéro dans une pastille verte. */
  .today .number {
    display: grid;
    place-items: center;
    min-width: 24px;
    height: 24px;
    margin: -2px 0 0 -2px;
    padding: 0 4px;
    border-radius: 999px;
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .cell-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
  }

  .more {
    color: var(--color-text-muted);
    font-size: 12px;
    font-weight: 600;
  }

  /* La tenue du jour en tout petit (2 × 2 photos), dans le même cadre que la légende. */
  .mini {
    display: grid;
    grid-template-columns: repeat(2, var(--mini-size));
    grid-auto-rows: var(--mini-size);
    gap: 2px;
    align-self: center;
    padding: 2px;
    border-radius: 8px;
    border: 2px dashed var(--color-text-muted);
  }

  .mini.worn {
    border-style: solid;
    border-color: var(--color-accent);
    background: var(--color-accent-soft);
  }

  .mini-piece {
    position: relative;
    border-radius: 5px;
    background: var(--color-photo-bg);
  }

  .mini-more {
    display: grid;
    place-items: center;
    color: var(--color-text-muted);
    font-size: 11px;
    font-weight: 700;
  }

  .day {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    padding: 24px 20px 20px;
    overflow-y: auto;
    border-left: 1px solid var(--color-border);
    background: var(--color-card);
  }

  .day h2 {
    font-size: 21px;
  }

  .day-note {
    margin-top: -8px;
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .nothing {
    color: var(--color-text-muted);
  }

  .entries {
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .entry {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--color-border);
    background: var(--color-bg);
  }

  .badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 10px;
    border-radius: 999px;
    border: 1px dashed var(--color-text-muted);
    color: var(--color-text-muted);
    font-size: 12.5px;
    font-weight: 600;
  }

  .badge.worn {
    border: 1px solid var(--color-accent);
    background: var(--color-accent-soft);
    color: var(--color-accent-text);
  }

  .names {
    font-size: 14px;
  }

  .entry-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: -6px -6px -4px 0;
  }

  .remove {
    gap: 6px;
    padding: 0 10px;
    font-size: 14px;
  }

  .entry-actions {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .entry-actions .button {
    padding: 0 12px;
    font-size: 14px;
  }

  /* Le texte passe sur deux lignes si le panneau est trop étroit. */
  .compose {
    padding: 6px 14px;
    white-space: normal;
    line-height: 1.25;
  }

  /* Grande fenêtre : des photos un peu plus grandes dans les cases. */
  @media (min-width: 1440px) and (min-height: 900px) {
    .planning {
      --mini-size: 32px;
    }
  }

  /* Fenêtre étroite : le détail du jour passe sous le calendrier, et tout l'écran défile. */
  @media (max-width: 1080px) {
    .planning {
      display: block;
      overflow-y: auto;
    }

    .month {
      overflow: visible;
    }

    .day {
      overflow: visible;
      border-left: none;
      border-top: 1px solid var(--color-border);
      padding: 22px 28px 28px;
    }
  }
</style>
