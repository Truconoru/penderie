<!--
  L'écran « Tenues » : composer une tenue (Veste, Haut, Bas, Chaussures et
  accessoires), se laisser surprendre, la planifier dans la semaine, la
  noter comme portée aujourd'hui, ou l'ajouter à la galerie (un « look »).
-->
<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../components/Icon.svelte";
  import GarmentPicker from "./outfits/GarmentPicker.svelte";
  import PieceImage from "./outfits/PieceImage.svelte";
  import SlotCard from "./outfits/SlotCard.svelte";
  import SuggestionList from "./outfits/SuggestionList.svelte";
  import WeekPlanner from "./outfits/WeekPlanner.svelte";
  import LookDialog from "./gallery/LookDialog.svelte";
  import {
    api,
    errorMessage,
    type CalendarEntry,
    type Category,
    type Garment,
    type Look,
    type LookInput,
    type Season,
    type Suggestion,
  } from "../lib/api";
  import {
    ACCESSORIES_MAX,
    ACCESSORY,
    MAIN_SLOTS,
    composedIds,
    composer,
    fitsSeason,
    nearestSeason,
    samePieces,
    seasonOfDay,
    setComposition,
    showWeekOf,
    slotOf,
    type Slot,
  } from "../lib/composer.svelte";
  import { mondayOf, todayDay } from "../lib/days";
  import { dayTitle, defaultLookName, plural } from "../lib/format";
  import { showToast } from "../lib/toasts.svelte";

  let {
    onscan,
    onshowlook,
  }: {
    onscan: () => void;
    /** « Voir dans la galerie » : ouvrir la galerie sur ce look. */
    onshowlook: (lookId: number) => void;
  } = $props();

  /** Les textes propres à chaque emplacement (le genre des mots change). */
  const SLOT_TEXTS: Record<Slot, { choose: string; empty: string; none: string }> = {
    outerwear: {
      choose: "Choisir une veste",
      empty: "Pas de veste",
      none: "Ta garde-robe ne contient encore aucune veste.",
    },
    top: { choose: "Choisir un haut", empty: "Pas de haut", none: "Ta garde-robe ne contient encore aucun haut." },
    bottom: { choose: "Choisir un bas", empty: "Pas de bas", none: "Ta garde-robe ne contient encore aucun bas." },
    shoes: {
      choose: "Choisir des chaussures",
      empty: "Pas de chaussures",
      none: "Ta garde-robe ne contient encore aucune paire de chaussures.",
    },
    accessory: {
      choose: "Choisir un accessoire",
      empty: "Aucun accessoire",
      none: "Ta garde-robe ne contient encore aucun accessoire.",
    },
  };

  let categories = $state<Category[]>([]);
  let seasons = $state<Season[]>([]);
  let wardrobe = $state<Garment[]>([]);
  /** Les looks de la galerie (pour savoir si la tenue affichée en est déjà un). */
  let looks = $state<Look[]>([]);
  /** La fenêtre « Ajouter à la galerie » est ouverte. */
  let addingLook = $state(false);
  let suggestions = $state<Suggestion[] | null>(null);
  let loading = $state(true);
  let loadError = $state<string | null>(null);
  /** Une action est en cours (les boutons attendent). */
  let busy = $state(false);
  /** L'emplacement dont on choisit le vêtement (fenêtre « Changer »), et le vêtement remplacé. */
  let picking = $state<{ slot: Slot; replacing: number | null } | null>(null);
  /** Explication affichée quand la saison a été changée automatiquement. */
  let seasonNote = $state<string | null>(null);
  /** Augmente après chaque modification du planning : la semaine se relit. */
  let calendarVersion = $state(0);

  const currentSeason = seasonOfDay(todayDay());
  const season = $derived(composer.season ?? currentSeason);
  const seasonLabel = $derived(seasons.find((item) => item.code === season)?.label ?? "");
  const byId = $derived(new Map(wardrobe.map((garment) => [garment.id, garment])));
  /** Les vêtements de la tenue composée. */
  const pieces = $derived(composedIds());
  const week = $derived(composer.week ?? mondayOf(todayDay()));
  /** Le look de la galerie formé exactement par ces vêtements, s'il existe. */
  const currentLook = $derived(
    pieces.length === 0
      ? null
      : (looks.find((look) =>
          samePieces(
            look.pieces.map((piece) => piece.garmentId),
            pieces,
          ),
        ) ?? null),
  );

  onMount(async () => {
    try {
      [categories, seasons, wardrobe, looks] = await Promise.all([
        api.listCategories(),
        api.listSeasons(),
        api.listGarments(),
        api.listLooks(),
      ]);
      // Un vêtement supprimé entre-temps quitte la tenue.
      setComposition(composedIds(), wardrobe);
      await handleRequest();
    } catch (error) {
      loadError = errorMessage(error);
    } finally {
      loading = false;
    }
    loadSuggestions();
  });

  /** Une demande venue d'un autre écran (garde-robe ou planning). */
  async function handleRequest() {
    const request = composer.request;
    composer.request = null;
    if (!request) return;

    if (request.kind === "open") {
      setComposition(request.garmentIds, wardrobe);
      composer.locked = [];
      composer.targetDay = null;
      if (request.day) showWeekOf(request.day);
      return;
    }

    // « Créer une tenue avec » : le vêtement est placé et gardé, le reste est tiré au hasard.
    const garment = byId.get(request.garmentId);
    if (!garment) return;
    setComposition([garment.id], wardrobe);
    composer.locked = [slotOf(garment)];
    if (!fitsSeason(garment, season)) {
      const previous = seasonLabel;
      composer.season = nearestSeason(
        garment.seasons,
        season,
        seasons.map((item) => item.code),
      );
      seasonNote = `Saison passée à « ${seasonLabel} » : « ${garment.name} » ne se porte pas en ${previous.toLowerCase()}.`;
    }
    await surprise({ quiet: true });
  }

  let suggestionNumber = 0;
  async function loadSuggestions() {
    const number = ++suggestionNumber;
    try {
      const result = await api.suggestOutfits(season);
      if (number === suggestionNumber) suggestions = result;
    } catch (error) {
      if (number === suggestionNumber) suggestions = [];
      showToast(errorMessage(error), "error");
    }
  }

  function chooseSeason(code: string) {
    if (code === season) return;
    composer.season = code;
    seasonNote = null;
    suggestions = null;
    loadSuggestions();
  }

  // --- Composer --------------------------------------------------------------

  /** « Surprends-moi » : une combinaison au hasard, de saison. */
  async function surprise({ quiet = false } = {}) {
    busy = true;
    try {
      const before = composedIds();
      const drawn = await api.surpriseOutfit({ season, current: before, locked: composer.locked });
      setComposition(drawn, wardrobe);
      if (quiet) return;
      if (drawn.length === 0) {
        showToast(
          `Aucun vêtement ne se porte en ${seasonLabel.toLowerCase()}. Choisis une autre saison, ` +
            "ou ajoute cette saison sur les fiches de tes vêtements.",
          "error",
        );
      } else if (samePieces(drawn, before)) {
        showToast(`Pas d'autre combinaison possible pour ${seasonLabel.toLowerCase()}.`);
      }
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      busy = false;
    }
  }

  function openPicker(slot: Slot, replacing: number | null = null) {
    picking = { slot, replacing };
  }

  /** Les vêtements proposés dans la fenêtre « Changer ». */
  function pickerChoices(slot: Slot, replacing: number | null): Garment[] {
    return wardrobe.filter(
      (garment) =>
        slotOf(garment) === slot &&
        // Un accessoire déjà dans la tenue n'est pas proposé une deuxième fois.
        (slot !== ACCESSORY || garment.id === replacing || !composer.accessories.includes(garment.id)),
    );
  }

  /** Met `garment` à l'emplacement choisi (ou le vide si `garment` est null). */
  function place(garment: Garment | null) {
    if (!picking) return;
    const { slot, replacing } = picking;
    picking = null;
    if (slot !== ACCESSORY) {
      composer.slots[slot] = garment?.id ?? null;
      return;
    }
    const index = replacing === null ? -1 : composer.accessories.indexOf(replacing);
    if (index === -1) {
      if (garment) composer.accessories.push(garment.id);
    } else if (garment) {
      composer.accessories[index] = garment.id;
    } else {
      composer.accessories.splice(index, 1);
    }
  }

  function removeAccessory(id: number) {
    composer.accessories = composer.accessories.filter((item) => item !== id);
  }

  function toggleLock(slot: Slot) {
    composer.locked = composer.locked.includes(slot)
      ? composer.locked.filter((item) => item !== slot)
      : [...composer.locked, slot];
  }

  function clearAll() {
    setComposition([], wardrobe);
    composer.locked = [];
  }

  function useSuggestion(garmentIds: number[]) {
    setComposition(garmentIds, wardrobe);
    composer.locked = [];
  }

  // --- Planning --------------------------------------------------------------

  /** Note la tenue comme portée aujourd'hui : les compteurs de ses pièces augmentent. */
  async function wearToday() {
    busy = true;
    try {
      const change = await api.addToCalendar(composedIds(), todayDay(), true);
      if (change.unchanged) {
        showToast("Cette tenue est déjà notée comme portée aujourd'hui.");
      } else {
        const counters = change.countersChanged;
        showToast(
          counters === 0
            ? "Tenue notée comme portée aujourd'hui."
            : `Tenue notée comme portée aujourd'hui : ${plural(counters, "compteur mis à jour", "compteurs mis à jour")}.`,
        );
      }
      await afterWear();
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      busy = false;
    }
  }

  /** Prévoit la tenue pour un jour de la semaine. */
  async function plan(day: string) {
    busy = true;
    try {
      const change = await api.addToCalendar(composedIds(), day, false);
      // Le jour demandé depuis le planning a maintenant sa tenue.
      if (composer.targetDay === day) composer.targetDay = null;
      showToast(
        change.unchanged
          ? "Cette tenue est déjà dans le planning de ce jour."
          : `Tenue prévue pour ${dayTitle(day)}.`,
      );
      calendarVersion++;
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      busy = false;
    }
  }

  /** Les compteurs ont changé : on relit la garde-robe, les looks, les suggestions et la semaine. */
  async function afterWear() {
    calendarVersion++;
    [wardrobe, looks] = await Promise.all([api.listGarments(), api.listLooks()]);
    await loadSuggestions();
  }

  // --- Galerie ---------------------------------------------------------------

  /** « Ajouter à la galerie » : la tenue devient un look (nom, occasions…). */
  async function saveLook(input: LookInput) {
    // En cas d'erreur, l'exception remonte jusqu'à la fenêtre, qui l'affiche.
    const saved = await api.saveLook(composedIds(), input);
    addingLook = false;
    looks = await api.listLooks();
    const look = saved.look;
    showToast(
      saved.created ? `« ${look.name} » a été ajouté à la galerie.` : `Cette tenue est déjà dans la galerie : « ${look.name} ».`,
      "info",
      { label: "Voir", run: () => onshowlook(look.id) },
    );
  }

  function openEntry(entry: CalendarEntry) {
    setComposition(
      entry.pieces.map((piece) => piece.garmentId),
      wardrobe,
    );
    composer.locked = [];
  }
</script>

<div class="outfits">
  <section class="composer" aria-labelledby="outfits-title">
    <header class="top">
      <div>
        <h1 id="outfits-title">Tenues</h1>
        <p class="subtitle">
          {#if pieces.length === 0}
            Compose ta tenue, ou laisse-toi surprendre.
          {:else}
            {plural(pieces.length, "pièce")} dans la tenue
          {/if}
        </p>
      </div>
      <button
        type="button"
        class="button primary surprise"
        disabled={busy || loading || wardrobe.length === 0}
        onclick={() => surprise()}
      >
        <Icon name="shuffle" />
        Surprends-moi
      </button>
    </header>

    <div class="seasons" role="radiogroup" aria-label="Saison">
      {#each seasons as item (item.code)}
        <button
          type="button"
          class="chip"
          role="radio"
          aria-checked={item.code === season}
          title={item.code === currentSeason ? "Saison actuelle" : undefined}
          onclick={() => chooseSeason(item.code)}
        >
          {item.label}
          {#if item.code === currentSeason}<span class="now" aria-label="(saison actuelle)"></span>{/if}
        </button>
      {/each}
    </div>
    {#if seasonNote}
      <p class="note">
        <Icon name="info" size={18} />
        <span class="note-text">{seasonNote}</span>
        <button
          type="button"
          class="tool note-close"
          aria-label="Fermer ce message"
          title="Fermer"
          onclick={() => (seasonNote = null)}
        >
          <Icon name="close" size={16} />
        </button>
      </p>
    {/if}

    {#if loading}
      <p class="status">Chargement…</p>
    {:else if loadError}
      <div class="empty" role="alert">
        <span class="empty-icon error"><Icon name="alert" size={32} /></span>
        <h2>Les tenues n'ont pas pu être chargées</h2>
        <p>{loadError}</p>
      </div>
    {:else if wardrobe.length === 0}
      <div class="empty">
        <span class="empty-icon"><Icon name="outfit" size={34} /></span>
        <h2>Ta garde-robe est vide</h2>
        <p>Numérise quelques vêtements : tu pourras ensuite les assembler en tenues.</p>
        <button type="button" class="button primary" onclick={onscan}>
          <Icon name="camera" />
          Numériser un vêtement
        </button>
      </div>
    {:else}
      <div class="board">
        <div class="slots">
          {#each MAIN_SLOTS as slot (slot)}
            {@const id = composer.slots[slot]}
            {@const garment = id === null ? null : (byId.get(id) ?? null)}
            <SlotCard
              label={categories.find((category) => category.code === slot)?.label ?? slot}
              emptyText={SLOT_TEXTS[slot].empty}
              {garment}
              locked={composer.locked.includes(slot)}
              outOfSeason={garment !== null && !fitsSeason(garment, season)}
              onchange={() => openPicker(slot, id)}
              onremove={() => (composer.slots[slot] = null)}
              ontogglelock={() => toggleLock(slot)}
            />
          {/each}
        </div>

        <section class="accessories" class:locked={composer.locked.includes(ACCESSORY)} aria-labelledby="accessories-title">
          <header>
            <h3 id="accessories-title">Accessoires</h3>
            <span class="optional">facultatifs</span>
            <button
              type="button"
              class="tool"
              class:active={composer.locked.includes(ACCESSORY)}
              aria-pressed={composer.locked.includes(ACCESSORY)}
              aria-label="Garder les accessoires"
              title={composer.locked.includes(ACCESSORY)
                ? "Gardés : « Surprends-moi » n'y touchera pas. Clique pour libérer."
                : "Garder les accessoires quand tu cliques sur « Surprends-moi »"}
              onclick={() => toggleLock(ACCESSORY)}
            >
              <Icon name={composer.locked.includes(ACCESSORY) ? "lock" : "unlock"} size={18} />
            </button>
          </header>
          <ul class="accessory-list">
            {#each composer.accessories as id (id)}
              {@const garment = byId.get(id)}
              {#if garment}
                <li class="accessory">
                  <button
                    type="button"
                    class="accessory-main"
                    aria-label="Changer : {garment.name}"
                    onclick={() => openPicker(ACCESSORY, id)}
                  >
                    <span class="accessory-photo">
                      <PieceImage path={garment.photoPath} colorHex={garment.colorHex} margin="6%" />
                    </span>
                    <span class="accessory-text">
                      <span class="accessory-name">{garment.name}</span>
                      <span class="change-link">Changer</span>
                    </span>
                  </button>
                  <button
                    type="button"
                    class="tool"
                    aria-label="Retirer {garment.name}"
                    title="Retirer de la tenue"
                    onclick={() => removeAccessory(id)}
                  >
                    <Icon name="close" size={18} />
                  </button>
                </li>
              {/if}
            {/each}
            {#if composer.accessories.length < ACCESSORIES_MAX}
              <li>
                <button type="button" class="button ghost add" onclick={() => openPicker(ACCESSORY)}>
                  <Icon name="plus" />
                  Ajouter un accessoire
                </button>
              </li>
            {/if}
          </ul>
        </section>
      </div>

      <footer class="actions">
        <div class="action-row">
          <button type="button" class="button primary" disabled={busy || pieces.length === 0} onclick={wearToday}>
            <Icon name="check" />
            Portée aujourd'hui
          </button>
          {#if currentLook}
            {@const look = currentLook}
            <button type="button" class="button secondary" onclick={() => onshowlook(look.id)}>
              <Icon name="gallery" />
              Voir dans la galerie
            </button>
          {:else}
            <button
              type="button"
              class="button secondary"
              disabled={busy || pieces.length === 0}
              onclick={() => (addingLook = true)}
            >
              <Icon name="gallery" />
              Ajouter à la galerie
            </button>
          {/if}
          <button type="button" class="button ghost clear" disabled={busy || pieces.length === 0} onclick={clearAll}>
            Tout retirer
          </button>
        </div>
        <p class="hint">
          {#if currentLook}
            Cette tenue est dans ta galerie : « {currentLook.name} ».
          {:else}
            « Portée aujourd'hui » ajoute un « porté » au compteur de chaque pièce.
          {/if}
        </p>
      </footer>
    {/if}
  </section>

  {#if !loading && !loadError && wardrobe.length > 0}
    <aside class="side" aria-label="Planifier et suggestions">
      <WeekPlanner
        {week}
        showWeekend={composer.showWeekend}
        targetDay={composer.targetDay}
        version={calendarVersion}
        composition={pieces}
        {busy}
        onweek={(monday) => (composer.week = monday)}
        ontoggleweekend={() => (composer.showWeekend = !composer.showWeekend)}
        onplan={plan}
        onopen={openEntry}
      />
      <SuggestionList
        {suggestions}
        {wardrobe}
        {seasonLabel}
        composition={pieces}
        {busy}
        onuse={useSuggestion}
      />
    </aside>
  {/if}
</div>

{#if addingLook}
  <LookDialog
    title="Ajouter à la galerie"
    submitLabel="Ajouter à la galerie"
    pieces={pieces.map((id) => byId.get(id)).filter((garment) => garment !== undefined)}
    initial={{ name: defaultLookName(todayDay()), occasions: [], isFavorite: false, moodboardIds: [] }}
    onsave={saveLook}
    onclose={() => (addingLook = false)}
  />
{/if}

{#if picking}
  {@const slot = picking.slot}
  <GarmentPicker
    title={SLOT_TEXTS[slot].choose}
    garments={pickerChoices(slot, picking.replacing)}
    {season}
    {seasonLabel}
    currentId={picking.replacing}
    emptyText={SLOT_TEXTS[slot].none}
    clearLabel="Retirer de la tenue"
    onchoose={place}
    onclear={() => place(null)}
    onclose={() => (picking = null)}
  />
{/if}

<style>
  .outfits {
    display: grid;
    grid-template-columns: minmax(0, 1fr) clamp(300px, 30vw, 380px);
    height: 100%;
  }

  .composer {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 24px 28px 16px;
    overflow-y: auto;
  }

  .top {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
  }

  h1 {
    font-size: 30px;
    letter-spacing: -0.01em;
  }

  .subtitle {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .surprise {
    flex: none;
  }

  .seasons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 16px;
  }

  /* Petit point sous le nom de la saison actuelle. */
  .now {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
    opacity: 0.6;
  }

  .note {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 10px;
    padding: 8px 12px;
    border-radius: var(--radius-sm);
    background: var(--color-accent-soft);
    font-size: 14px;
  }

  .note > :global(svg) {
    flex: none;
    color: var(--color-accent-text);
  }

  .note-text {
    flex: 1;
  }

  /* La croix garde sa zone de clic de 44 px sans agrandir la note. */
  .note-close {
    margin: -8px -10px -8px 0;
  }

  /* Le plateau ne descend jamais sous la taille de son contenu : si la place
     manque (note de saison affichée, fenêtre basse), c'est l'écran qui défile
     au lieu que la barre du bas passe par-dessus les accessoires. */
  .board {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin-top: 16px;
  }

  /* Les 4 emplacements, en 2 × 2. Chaque rangée fait au moins 190 px : si la
     fenêtre est trop basse, c'est l'écran qui défile. */
  .slots {
    flex: 1;
    display: grid;
    /* minmax(0, 1fr) : deux colonnes égales, même si un nom est très long. */
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-rows: repeat(2, minmax(190px, 1fr));
    gap: 12px;
  }

  .accessories {
    flex: none;
    padding: 4px 10px 10px 14px;
    border-radius: var(--radius-md);
    border: 1px solid var(--color-border);
    background: var(--color-card);
  }

  .accessories.locked {
    border-color: var(--color-accent);
  }

  .accessories header {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .accessories h3 {
    font-family: var(--font-body);
    font-size: 12.5px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--color-text-muted);
  }

  .optional {
    flex: 1;
    color: var(--color-text-muted);
    font-size: 12.5px;
  }

  .tool {
    display: grid;
    place-items: center;
    flex: none;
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

  .accessories header .tool {
    margin-right: -6px;
  }

  .accessory-list {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .accessory {
    display: flex;
    align-items: center;
    padding-right: 2px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--color-border);
    background: var(--color-card);
  }

  .accessory-main {
    display: flex;
    align-items: center;
    gap: 10px;
    max-width: 210px;
    padding: 4px 4px 4px 4px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    text-align: left;
  }

  .accessory-main:hover {
    background: var(--color-hover);
  }

  .accessory-photo {
    position: relative;
    flex: none;
    width: 52px;
    height: 52px;
    border-radius: 8px;
    background: var(--color-photo-bg);
  }

  .accessory-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.3;
  }

  .accessory-name {
    font-weight: 600;
    font-size: 14px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .change-link {
    color: var(--color-accent-text);
    font-size: 13px;
    font-weight: 600;
  }

  .add {
    padding: 0 14px;
  }

  .actions {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 14px;
  }

  /* Les boutons passent à la ligne si la place manque ; « Tout retirer » reste à droite. */
  .action-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }

  .clear {
    margin-left: auto;
  }

  .hint {
    color: var(--color-text-muted);
    font-size: 13px;
  }

  .side {
    display: flex;
    flex-direction: column;
    gap: 22px;
    min-height: 0;
    padding: 22px 20px 20px;
    overflow-y: auto;
    border-left: 1px solid var(--color-border);
    background: var(--color-bg);
  }

  .status {
    margin-top: 24px;
    color: var(--color-text-muted);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    max-width: 480px;
    margin: 56px auto;
    text-align: center;
  }

  .empty h2 {
    font-size: 21px;
  }

  .empty p {
    color: var(--color-text-muted);
  }

  .empty-icon {
    display: grid;
    place-items: center;
    width: 72px;
    height: 72px;
    margin-bottom: 4px;
    border-radius: 50%;
    background: var(--color-accent-soft);
    color: var(--color-accent-text);
  }

  .empty-icon.error {
    background: var(--color-danger-soft);
    color: var(--color-danger);
  }

  /* Fenêtre étroite : la semaine et les suggestions passent sous la tenue,
     et tout l'écran défile. */
  @media (max-width: 1080px) {
    .outfits {
      display: block;
      overflow-y: auto;
    }

    .composer {
      overflow: visible;
    }

    .side {
      border-left: none;
      border-top: 1px solid var(--color-border);
      padding: 22px 28px 28px;
    }
  }
</style>
