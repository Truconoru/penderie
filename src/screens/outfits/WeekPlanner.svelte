<!--
  « Planifier » : la semaine (du lundi au vendredi, ou jusqu'au dimanche),
  avec les tenues prévues ou portées chaque jour, et un bouton « Planifier »
  pour mettre la tenue composée sur un jour.
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import OutfitThumbs from "./OutfitThumbs.svelte";
  import { api, errorMessage, type Calendar, type CalendarEntry } from "../../lib/api";
  import { samePieces } from "../../lib/composer.svelte";
  import { addDays, mondayOf, parseDay, todayDay } from "../../lib/days";
  import { dayRange, dayTitle, weekdayShort } from "../../lib/format";

  let {
    week,
    showWeekend,
    targetDay,
    version,
    composition,
    busy,
    onweek,
    ontoggleweekend,
    onplan,
    onopen,
  }: {
    /** Le lundi de la semaine affichée. */
    week: string;
    showWeekend: boolean;
    /** Le jour choisi dans le planning : mis en avant (null = aucun). */
    targetDay: string | null;
    /** Change après chaque modification du planning : la semaine est relue. */
    version: number;
    /** Les vêtements de la tenue composée. */
    composition: number[];
    busy: boolean;
    onweek: (monday: string) => void;
    ontoggleweekend: () => void;
    onplan: (day: string) => void;
    onopen: (entry: CalendarEntry) => void;
  } = $props();

  let calendar = $state<Calendar | null>(null);
  let loadError = $state<string | null>(null);

  const days = $derived(Array.from({ length: showWeekend ? 7 : 5 }, (_, index) => addDays(week, index)));
  const today = $derived(calendar?.today ?? todayDay());

  // Relit la semaine quand on en change, ou quand le planning a été modifié.
  $effect(() => {
    load(week, version);
  });

  let loadNumber = 0;
  async function load(monday: string, _version: number) {
    const number = ++loadNumber;
    try {
      const result = await api.listCalendar(monday, addDays(monday, 6));
      // Si une lecture plus récente a été lancée entre-temps, on ignore celle-ci.
      if (number === loadNumber) {
        calendar = result;
        loadError = null;
      }
    } catch (error) {
      if (number === loadNumber) loadError = errorMessage(error);
    }
  }

  function entriesOf(day: string): CalendarEntry[] {
    return calendar?.entries.filter((entry) => entry.day === day) ?? [];
  }

  function idsOf(entry: CalendarEntry): number[] {
    return entry.pieces.map((piece) => piece.garmentId);
  }

  function thumbsOf(entry: CalendarEntry) {
    return entry.pieces.map((piece) => ({ ...piece, id: piece.garmentId }));
  }
</script>

<section class="week" aria-labelledby="week-title">
  <header>
    <h2 id="week-title">Planifier</h2>
    <div class="nav">
      <button type="button" class="tool" aria-label="Semaine précédente" onclick={() => onweek(addDays(week, -7))}>
        <Icon name="chevronLeft" />
      </button>
      <span class="range">{dayRange(days[0], days[days.length - 1])}</span>
      <button type="button" class="tool" aria-label="Semaine suivante" onclick={() => onweek(addDays(week, 7))}>
        <Icon name="chevronRight" />
      </button>
    </div>
  </header>

  <div class="options">
    {#if week !== mondayOf(today)}
      <button type="button" class="button ghost small" onclick={() => onweek(mondayOf(today))}>
        Cette semaine
      </button>
    {/if}
    <button type="button" class="chip small" aria-pressed={showWeekend} onclick={ontoggleweekend}>
      Week-end
    </button>
  </div>

  {#if loadError}
    <p class="form-error" role="alert"><Icon name="alert" size={18} /> {loadError}</p>
  {/if}

  <ol class="days">
    {#each days as day (day)}
      {@const entries = entriesOf(day)}
      {@const past = day < today}
      {@const alreadyThere = entries.some((entry) => samePieces(idsOf(entry), composition))}
      {@const target = day === targetDay && !past}
      <li class="day" class:today={day === today} class:past class:target>
        <div class="date" aria-label={dayTitle(day)}>
          <span class="weekday">{weekdayShort(day)}</span>
          <span class="number">{parseDay(day).getDate()}</span>
        </div>

        <div class="plans">
          {#each entries as entry (entry.id)}
            <button
              type="button"
              class="entry"
              title="Afficher cette tenue"
              aria-label="Afficher la tenue {entry.worn ? 'portée' : 'prévue'} : {entry.pieces
                .map((piece) => piece.name)
                .join(', ')}"
              onclick={() => onopen(entry)}
            >
              <OutfitThumbs pieces={thumbsOf(entry)} size={28} max={3} />
              <span class="status" class:worn={entry.worn}>
                {#if entry.worn}<Icon name="check" size={13} strokeWidth={2.2} />{/if}
                {entry.worn ? "Portée" : "Prévue"}
              </span>
            </button>
          {:else}
            <span class="nothing">{day === today ? "Aujourd'hui" : past ? "—" : ""}</span>
          {/each}
        </div>

        {#if !past}
          {#if alreadyThere}
            <!-- La tenue composée est déjà sur ce jour (prévue ou portée). -->
            <button
              type="button"
              class="button secondary plan"
              disabled
              aria-label="Cette tenue est déjà dans le planning du {dayTitle(day)}"
              title="Cette tenue est déjà dans le planning de ce jour."
            >
              <Icon name="check" size={16} strokeWidth={2.2} />
              Ajoutée
            </button>
          {:else}
            <button
              type="button"
              class="button plan {target ? 'primary' : 'secondary'}"
              disabled={busy || composition.length === 0}
              aria-label="Planifier la tenue pour {dayTitle(day)}"
              title={composition.length === 0 ? "Compose d'abord une tenue" : undefined}
              onclick={() => onplan(day)}
            >
              Planifier
            </button>
          {/if}
        {/if}
      </li>
    {/each}
  </ol>
</section>

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  h2 {
    font-size: 19px;
  }

  .nav {
    display: flex;
    align-items: center;
    margin-right: -10px;
  }

  .range {
    min-width: 104px;
    font-weight: 600;
    font-size: 14px;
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

  .options {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
    margin: 2px 0 8px;
  }

  .small {
    min-height: 36px;
    padding: 0 12px;
    font-size: 13.5px;
  }

  .form-error {
    margin-bottom: 8px;
  }

  .days {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .day {
    display: grid;
    grid-template-columns: 42px minmax(0, 1fr) auto;
    align-items: center;
    gap: 8px;
    min-height: 56px;
    padding: 6px 8px 6px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--color-border);
    background: var(--color-card);
  }

  .day.today {
    border-color: var(--color-accent);
    box-shadow: inset 3px 0 0 var(--color-accent);
  }

  .day.past {
    background: transparent;
  }

  /* Le jour choisi dans le planning (« Composer une tenue pour ce jour »). */
  .day.target {
    border-color: var(--color-accent);
    background: var(--color-accent-soft);
  }

  .date {
    display: flex;
    flex-direction: column;
    align-items: center;
    line-height: 1.1;
  }

  .weekday {
    color: var(--color-text-muted);
    font-size: 12px;
    text-transform: capitalize;
  }

  .number {
    font-family: var(--font-title);
    font-size: 19px;
    font-weight: 600;
  }

  .today .weekday,
  .today .number {
    color: var(--color-accent-text);
  }

  .past .number {
    color: var(--color-text-muted);
  }

  .plans {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .entry {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: var(--touch-min);
    padding: 4px 6px;
    margin-left: -6px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    text-align: left;
  }

  .entry:hover {
    background: var(--color-hover);
  }

  .status {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    color: var(--color-text-muted);
    font-size: 12.5px;
    font-weight: 600;
    white-space: nowrap;
  }

  .status.worn {
    color: var(--color-accent-text);
  }

  .nothing {
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .today .nothing {
    color: var(--color-accent-text);
    font-weight: 600;
  }

  .plan {
    gap: 5px;
    padding: 0 12px;
    font-size: 13.5px;
  }
</style>
