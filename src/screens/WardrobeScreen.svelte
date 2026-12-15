<!--
  L'écran « Garde-robe » : la grille des vêtements, les filtres par catégorie,
  la recherche, et la fiche du vêtement choisi dans le panneau de droite.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import Icon from "../components/Icon.svelte";
  import GarmentCard from "./wardrobe/GarmentCard.svelte";
  import GarmentDetail from "./wardrobe/GarmentDetail.svelte";
  import GarmentForm from "./wardrobe/GarmentForm.svelte";
  import {
    api,
    errorMessage,
    type Category,
    type Garment,
    type GarmentInput,
    type NamedColor,
    type Season,
  } from "../lib/api";
  import { plural, seasonsLabel } from "../lib/format";
  import { showToast } from "../lib/toasts.svelte";

  let {
    focusId = null,
    onscan,
    oncompose,
  }: {
    /** Le vêtement à sélectionner en arrivant (par exemple, celui qu'on vient de numériser). */
    focusId?: number | null;
    onscan: () => void;
    /** « Créer une tenue avec » ce vêtement. */
    oncompose: (garment: Garment) => void;
  } = $props();

  // --- Les données affichées ---
  let categories = $state<Category[]>([]);
  let seasons = $state<Season[]>([]);
  let palette = $state<NamedColor[]>([]);
  /** Toute la garde-robe. */
  let wardrobe = $state<Garment[]>([]);
  /** Résultat de la recherche (null = pas de recherche en cours). */
  let found = $state<Garment[] | null>(null);

  // --- Ce que l'utilisateur a choisi ---
  let query = $state("");
  let activeCategory = $state("all");
  let selectedId = $state<number | null>(untrack(() => focusId));
  let editing = $state<Garment | null>(null);
  let deleting = $state<Garment | null>(null);
  let removingSamples = $state(false);

  let loading = $state(true);
  let loadError = $state<string | null>(null);
  let searchInput: HTMLInputElement | undefined = $state();

  // --- Valeurs calculées : Svelte les recalcule quand ce dont elles dépendent change ---
  /** La garde-robe, ou le résultat de la recherche. */
  const searched = $derived(found ?? wardrobe);
  /** …puis filtrée par la catégorie choisie. */
  const visible = $derived(
    activeCategory === "all" ? searched : searched.filter((garment) => garment.category === activeCategory),
  );
  /** Le vêtement affiché à droite (par défaut, le premier de la grille). */
  const selected = $derived(visible.find((garment) => garment.id === selectedId) ?? visible[0] ?? null);
  /** Nombre de vêtements par catégorie (affiché sur les filtres). */
  const counts = $derived.by(() => {
    const result = new Map<string, number>();
    for (const garment of searched) result.set(garment.category, (result.get(garment.category) ?? 0) + 1);
    return result;
  });
  const sampleCount = $derived(wardrobe.filter((garment) => garment.isSample).length);

  onMount(async () => {
    try {
      [categories, seasons, palette] = await Promise.all([
        api.listCategories(),
        api.listSeasons(),
        api.colorPalette(),
      ]);
      await refresh();
    } catch (error) {
      loadError = errorMessage(error);
    } finally {
      loading = false;
    }
  });

  /** Relit la garde-robe (et la recherche en cours) depuis la base. */
  async function refresh() {
    wardrobe = await api.listGarments();
    const text = query.trim();
    found = text ? await api.listGarments(text) : null;
  }

  function categoryLabel(code: string): string {
    return categories.find((category) => category.code === code)?.label ?? code;
  }

  // --- Recherche ---
  // On attend que la frappe se calme (200 ms) avant d'interroger Rust,
  // pour ne pas lancer une recherche à chaque lettre.
  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  let searchNumber = 0;

  function onSearchInput() {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(runSearch, 200);
  }

  async function runSearch() {
    const text = query.trim();
    const number = ++searchNumber;
    if (!text) {
      found = null;
      return;
    }
    try {
      const result = await api.listGarments(text);
      // Si une recherche plus récente a été lancée entre-temps, on ignore celle-ci.
      if (number === searchNumber) found = result;
    } catch (error) {
      showToast(errorMessage(error), "error");
    }
  }

  function clearSearch() {
    clearTimeout(searchTimer);
    searchNumber++;
    query = "";
    found = null;
    searchInput?.focus();
  }

  function onSearchKeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && query) {
      event.preventDefault();
      clearSearch();
    }
  }

  // Ctrl+F (ou Cmd+F sur Mac) place le curseur dans la recherche.
  function onWindowKeydown(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "f") {
      event.preventDefault();
      searchInput?.focus();
      searchInput?.select();
    }
  }

  // --- Actions ---
  async function saveGarment(id: number, input: GarmentInput) {
    // En cas d'erreur, l'exception remonte jusqu'au formulaire, qui l'affiche.
    const updated = await api.updateGarment(id, input);
    editing = null;
    selectedId = updated.id;
    await refresh();
    showToast("Fiche enregistrée");
  }

  async function deleteGarment() {
    if (!deleting) return;
    const garment = deleting;
    const position = visible.findIndex((item) => item.id === garment.id);
    try {
      await api.deleteGarment(garment.id);
      await refresh();
      // On sélectionne le vêtement qui a pris sa place dans la grille.
      selectedId = visible[Math.min(position, visible.length - 1)]?.id ?? null;
      showToast(`« ${garment.name} » a été supprimé`);
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      deleting = null;
    }
  }

  async function loadSamples() {
    try {
      const added = await api.loadSamples();
      activeCategory = "all";
      await refresh();
      showToast(added > 0 ? `${added} vêtements d'exemple ajoutés` : "Les exemples sont déjà là");
    } catch (error) {
      showToast(errorMessage(error), "error");
    }
  }

  async function removeSamples() {
    try {
      const removed = await api.removeSamples();
      await refresh();
      showToast(plural(removed, "exemple retiré", "exemples retirés"));
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      removingSamples = false;
    }
  }
</script>

<svelte:window onkeydown={onWindowKeydown} />

<div class="wardrobe" class:with-detail={selected !== null}>
  <section class="catalog" aria-labelledby="wardrobe-title">
    <header class="top">
      <div>
        <h1 id="wardrobe-title">Garde-robe</h1>
        <p class="count">{plural(wardrobe.length, "vêtement")}</p>
      </div>
      <div class="search">
        <Icon name="search" />
        <label for="search" class="visually-hidden">Rechercher un vêtement</label>
        <input
          id="search"
          class="input"
          type="search"
          placeholder="Nom, couleur, saison, étiquette…"
          autocomplete="off"
          spellcheck="false"
          bind:this={searchInput}
          bind:value={query}
          oninput={onSearchInput}
          onkeydown={onSearchKeydown}
        />
        {#if query}
          <button type="button" class="clear" aria-label="Effacer la recherche" onclick={clearSearch}>
            <Icon name="close" size={16} />
          </button>
        {/if}
      </div>
    </header>

    {#if wardrobe.length > 0}
    <div class="filters" role="group" aria-label="Filtrer par catégorie">
      <button type="button" class="chip" aria-pressed={activeCategory === "all"} onclick={() => (activeCategory = "all")}>
        Tout <span class="chip-count">{searched.length}</span>
      </button>
      {#each categories as category (category.code)}
        <button
          type="button"
          class="chip"
          aria-pressed={activeCategory === category.code}
          onclick={() => (activeCategory = category.code)}
        >
          {category.labelPlural}
          <span class="chip-count">{counts.get(category.code) ?? 0}</span>
        </button>
      {/each}
    </div>
    {/if}

    {#if sampleCount > 0}
      <div class="sample-banner">
        <Icon name="info" />
        {#if sampleCount === wardrobe.length}
          <p>Ces vêtements sont des <strong>exemples</strong> pour découvrir Penderie.</p>
        {:else}
          <!-- Tes propres vêtements côtoient les exemples : on dit combien il en reste. -->
          <p>
            Ta garde-robe contient encore
            <strong>{plural(sampleCount, "vêtement d'exemple", "vêtements d'exemple")}</strong>.
          </p>
        {/if}
        <button type="button" class="button secondary" onclick={() => (removingSamples = true)}>
          Retirer les exemples
        </button>
      </div>
    {/if}

    <div class="scroll">
      {#if loading}
        <p class="status">Chargement…</p>
      {:else if loadError}
        <div class="empty" role="alert">
          <span class="empty-icon error"><Icon name="alert" size={32} /></span>
          <h2>La garde-robe n'a pas pu être chargée</h2>
          <p>{loadError}</p>
        </div>
      {:else if wardrobe.length === 0}
        <div class="empty">
          <span class="empty-icon"><Icon name="hanger" size={36} /></span>
          <h2>Ta garde-robe est vide</h2>
          <p>Numérise ton premier vêtement, ou charge des exemples pour découvrir l'application.</p>
          <div class="empty-actions">
            <button type="button" class="button primary" onclick={onscan}>
              <Icon name="camera" />
              Numériser un vêtement
            </button>
            <button type="button" class="button secondary" onclick={loadSamples}>
              <Icon name="box" />
              Charger des exemples
            </button>
          </div>
        </div>
      {:else if visible.length === 0}
        <div class="empty">
          <span class="empty-icon"><Icon name="search" size={32} /></span>
          {#if found}
            <h2>Aucun vêtement ne correspond à « {query.trim()} »</h2>
            <p>Essaie un autre mot : un nom, une couleur, une saison ou une étiquette.</p>
            <div class="empty-actions">
              <button type="button" class="button secondary" onclick={clearSearch}>Effacer la recherche</button>
            </div>
          {:else}
            <h2>Rien dans cette catégorie pour l'instant</h2>
            <p>Les vêtements que tu numériseras apparaîtront ici.</p>
          {/if}
        </div>
      {:else}
        <ul class="grid" aria-label="Vêtements">
          {#each visible as garment (garment.id)}
            <li>
              <GarmentCard
                {garment}
                categoryLabel={categoryLabel(garment.category)}
                seasonText={seasonsLabel(garment.seasons, seasons)}
                selected={selected?.id === garment.id}
                onselect={() => (selectedId = garment.id)}
              />
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </section>

  {#if selected}
    <GarmentDetail
      garment={selected}
      {categories}
      {seasons}
      oncompose={() => selected && oncompose(selected)}
      onedit={() => (editing = selected)}
      ondelete={() => (deleting = selected)}
    />
  {/if}
</div>

{#if editing}
  <GarmentForm
    garment={editing}
    {categories}
    {seasons}
    {palette}
    onsave={saveGarment}
    onclose={() => (editing = null)}
  />
{/if}

{#if deleting}
  <ConfirmDialog
    title="Supprimer ce vêtement ?"
    message="« {deleting.name} » sera supprimé de ta garde-robe, avec sa photo et son historique. Il sera aussi retiré des tenues du planning et des looks de la galerie."
    detail="Cette action est définitive."
    confirmLabel="Supprimer"
    onconfirm={deleteGarment}
    oncancel={() => (deleting = null)}
  />
{/if}

{#if removingSamples}
  <ConfirmDialog
    title="Retirer les exemples ?"
    message={sampleCount === 1
      ? "Le vêtement d'exemple va être retiré. Tes propres vêtements ne seront pas touchés."
      : `Les ${sampleCount} vêtements d'exemple vont être retirés. Tes propres vêtements ne seront pas touchés.`}
    detail="Tu pourras les remettre plus tard, quand la garde-robe est vide."
    confirmLabel="Retirer les exemples"
    onconfirm={removeSamples}
    oncancel={() => (removingSamples = false)}
  />
{/if}

<style>
  .wardrobe {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    height: 100%;
  }

  .wardrobe.with-detail {
    grid-template-columns: minmax(0, 1fr) clamp(280px, 26vw, 360px);
  }

  .catalog {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 24px 0 0 28px;
  }

  .top {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 14px 24px;
    padding-right: 28px;
  }

  h1 {
    font-size: 30px;
    letter-spacing: -0.01em;
  }

  .count {
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .search {
    position: relative;
    flex: 1;
    max-width: 400px;
    min-width: 220px;
  }

  .search > :global(svg) {
    position: absolute;
    left: 14px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--color-text-muted);
    pointer-events: none;
  }

  .search .input {
    padding-left: 42px;
    padding-right: 44px;
  }

  /* On cache la petite croix ajoutée par le navigateur : on a la nôtre. */
  .search .input::-webkit-search-cancel-button {
    display: none;
  }

  .clear {
    position: absolute;
    right: 0;
    top: 0;
    display: grid;
    place-items: center;
    width: var(--touch-min);
    height: var(--touch-min);
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-text-muted);
  }

  .clear:hover {
    color: var(--color-text);
  }

  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 18px 28px 0 0;
  }

  .filters .chip {
    padding: 0 12px;
  }

  .chip-count {
    color: var(--color-text-muted);
    font-size: 13px;
    font-weight: 500;
  }

  .chip[aria-pressed="true"] .chip-count {
    color: inherit;
    opacity: 0.75;
  }

  .sample-banner {
    display: flex;
    align-items: center;
    gap: 12px;
    margin: 16px 28px 0 0;
    padding: 10px 10px 10px 16px;
    border-radius: var(--radius-md);
    background: var(--color-accent-soft);
    color: var(--color-text);
    font-size: 14px;
  }

  .sample-banner > :global(svg) {
    color: var(--color-accent-text);
  }

  .sample-banner p {
    flex: 1;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 18px 28px 28px 0;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(172px, 1fr));
    gap: 16px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .status {
    color: var(--color-text-muted);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    max-width: 540px;
    margin: 48px auto;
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

  .empty-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
    margin-top: 8px;
  }
</style>
