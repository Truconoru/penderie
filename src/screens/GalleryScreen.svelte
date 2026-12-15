<!--
  L'écran « Galerie » : les looks enregistrés, présentés en « mise à plat »
  (les vêtements posés côte à côte, comme vus d'en haut), avec leurs filtres
  (favoris, occasions, idées), et les moodboards qui les regroupent par thème.
  Un look s'exporte en image PNG, pour l'envoyer avec l'application de ton choix.
-->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import Icon from "../components/Icon.svelte";
  import LookCard from "./gallery/LookCard.svelte";
  import LookDetail from "./gallery/LookDetail.svelte";
  import LookDialog from "./gallery/LookDialog.svelte";
  import MoodboardCard from "./gallery/MoodboardCard.svelte";
  import MoodboardLooksDialog from "./gallery/MoodboardLooksDialog.svelte";
  import MoodboardNameDialog from "./gallery/MoodboardNameDialog.svelte";
  import {
    api,
    errorMessage,
    type Category,
    type Look,
    type LookInput,
    type Moodboard,
    type Occasion,
  } from "../lib/api";
  import { plural } from "../lib/format";
  import { gallery, matchesFilter, type GalleryView } from "../lib/gallery.svelte";
  import type { IconName } from "../lib/icons";
  import { drawLookImage } from "../lib/lookImage";
  import { showToast } from "../lib/toasts.svelte";

  let {
    onopen,
    oncompose,
  }: {
    /** « Ouvrir dans Tenues » : afficher ces vêtements dans l'écran Tenues. */
    onopen: (garmentIds: number[]) => void;
    /** « Composer une tenue » : aller sur l'écran Tenues. */
    oncompose: () => void;
  } = $props();

  let occasions = $state<Occasion[]>([]);
  let categories = $state<Category[]>([]);
  let looks = $state<Look[]>([]);
  let moodboards = $state<Moodboard[]>([]);
  let loading = $state(true);
  let loadError = $state<string | null>(null);

  // --- Les fenêtres ouvertes ---
  let editingLook = $state<Look | null>(null);
  let deletingLook = $state<Look | null>(null);
  /** Nommer un moodboard : un nouveau (moodboard = null) ou un existant (le renommer). */
  let naming = $state<{ moodboard: Moodboard | null } | null>(null);
  let deletingMoodboard = $state<Moodboard | null>(null);
  let choosingLooks = $state<Moodboard | null>(null);
  /** Le look dont l'image est en cours d'export. */
  let exportingId = $state<number | null>(null);

  /** Les filtres, dans l'ordre du cahier des charges : Tout, Favoris, les occasions, Idées. */
  const filters = $derived([
    { code: "all", label: "Tout" },
    { code: "favorites", label: "Favoris" },
    ...occasions,
    { code: "ideas", label: "Idées" },
  ]);
  /** Le nombre de looks de chaque filtre (affiché sur les pastilles). */
  const counts = $derived(
    new Map(filters.map((filter) => [filter.code, looks.filter((look) => matchesFilter(look, filter.code)).length])),
  );
  const looksById = $derived(new Map(looks.map((look) => [look.id, look])));
  /** Le moodboard ouvert (null = la liste des moodboards, ou la vue des looks). */
  const openMoodboard = $derived(
    gallery.view === "moodboards" && gallery.moodboardId !== null
      ? (moodboards.find((moodboard) => moodboard.id === gallery.moodboardId) ?? null)
      : null,
  );
  /** Les looks affichés dans la grille. */
  const visibleLooks = $derived.by(() => {
    if (gallery.view === "looks") return looks.filter((look) => matchesFilter(look, gallery.filter));
    return openMoodboard ? looksOf(openMoodboard) : [];
  });
  /** Le look du panneau de droite (par défaut, le premier de la grille). */
  const selected = $derived(
    visibleLooks.find((look) => look.id === gallery.selectedLookId) ?? visibleLooks[0] ?? null,
  );

  onMount(async () => {
    let focus: number | null = null;
    try {
      [occasions, categories] = await Promise.all([api.listOccasions(), api.listCategories()]);
      await refresh();
      focus = takeFocusedLook();
    } catch (error) {
      loadError = errorMessage(error);
    } finally {
      loading = false;
    }
    if (focus !== null) {
      // On attend que la grille soit dessinée, puis on fait défiler jusqu'au look.
      await tick();
      document.getElementById(`gallery-look-${focus}`)?.scrollIntoView({ block: "nearest" });
    }
  });

  /** Relit les looks et les moodboards depuis la base. */
  async function refresh() {
    [looks, moodboards] = await Promise.all([api.listLooks(), api.listMoodboards()]);
  }

  /** Le look à montrer en arrivant (ajouté depuis Tenues) : on l'affiche, filtre « Tout ». */
  function takeFocusedLook(): number | null {
    const id = gallery.focusLookId;
    gallery.focusLookId = null;
    if (id === null || !looksById.has(id)) return null;
    gallery.view = "looks";
    gallery.filter = "all";
    gallery.selectedLookId = id;
    return id;
  }

  function looksOf(moodboard: Moodboard): Look[] {
    return moodboard.lookIds.map((id) => looksById.get(id)).filter((look) => look !== undefined);
  }

  function occasionLabels(look: Look): string[] {
    return look.occasions.map((code) => occasions.find((occasion) => occasion.code === code)?.label ?? code);
  }

  function slotLabel(code: string): string {
    return categories.find((category) => category.code === code)?.label ?? code;
  }

  function showView(view: GalleryView) {
    gallery.view = view;
    gallery.moodboardId = null;
  }

  function openMoodboardPage(id: number) {
    gallery.view = "moodboards";
    gallery.moodboardId = id;
  }

  // --- Les looks ---------------------------------------------------------------

  /** Remplace un look de la liste par sa nouvelle version. */
  function replaceLook(updated: Look) {
    const index = looks.findIndex((look) => look.id === updated.id);
    if (index !== -1) looks[index] = updated;
  }

  async function toggleFavorite(look: Look) {
    try {
      replaceLook(await api.setLookFavorite(look.id, !look.isFavorite));
    } catch (error) {
      showToast(errorMessage(error), "error");
    }
  }

  /** Dessine l'image du look, puis demande à Rust où l'enregistrer. */
  async function exportLook(look: Look) {
    exportingId = look.id;
    try {
      const png = await drawLookImage(look, occasionLabels(look));
      const fileName = await api.exportLookImage(look.id, png);
      if (fileName) {
        showToast(`Image enregistrée : ${fileName}`, "info", {
          label: "Ouvrir le dossier",
          run: openExportFolder,
        });
      }
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      exportingId = null;
    }
  }

  async function openExportFolder() {
    try {
      await api.openExportFolder();
    } catch (error) {
      showToast(errorMessage(error), "error");
    }
  }

  async function saveLook(input: LookInput) {
    if (!editingLook) return;
    // En cas d'erreur, l'exception remonte jusqu'à la fenêtre, qui l'affiche.
    const updated = await api.updateLook(editingLook.id, input);
    editingLook = null;
    await refresh();
    gallery.selectedLookId = updated.id;
    showToast("Look enregistré");
  }

  async function deleteLook() {
    if (!deletingLook) return;
    const look = deletingLook;
    const position = visibleLooks.findIndex((item) => item.id === look.id);
    try {
      await api.deleteLook(look.id);
      await refresh();
      // On sélectionne le look qui a pris sa place dans la grille.
      gallery.selectedLookId = visibleLooks[Math.min(position, visibleLooks.length - 1)]?.id ?? null;
      showToast(`« ${look.name} » a été retiré de la galerie`);
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      deletingLook = null;
    }
  }

  // --- Les moodboards ----------------------------------------------------------

  async function saveMoodboardName(name: string) {
    if (!naming) return;
    const renamed = naming.moodboard;
    if (renamed) {
      await api.renameMoodboard(renamed.id, name);
      naming = null;
      await refresh();
      showToast("Moodboard renommé");
    } else {
      const created = await api.createMoodboard(name);
      naming = null;
      await refresh();
      openMoodboardPage(created.id);
      showToast(`Moodboard « ${created.name} » créé`);
    }
  }

  async function deleteMoodboard() {
    if (!deletingMoodboard) return;
    const moodboard = deletingMoodboard;
    try {
      await api.deleteMoodboard(moodboard.id);
      gallery.moodboardId = null;
      await refresh();
      showToast(`Moodboard « ${moodboard.name} » supprimé`);
    } catch (error) {
      showToast(errorMessage(error), "error");
    } finally {
      deletingMoodboard = null;
    }
  }

  async function saveMoodboardLooks(lookIds: number[]) {
    if (!choosingLooks) return;
    await api.setMoodboardLooks(choosingLooks.id, lookIds);
    choosingLooks = null;
    await refresh();
    showToast("Moodboard mis à jour");
  }

  /** Les textes affichés quand un filtre ne donne aucun look. */
  function emptyFilterText(filter: string): { icon: IconName; title: string; text: string } {
    if (filter === "favorites") {
      return {
        icon: "heart",
        title: "Aucun favori pour l'instant",
        text: "Clique sur le cœur d'un look pour le retrouver ici.",
      };
    }
    if (filter === "ideas") {
      return {
        icon: "bulb",
        title: "Aucune idée en attente",
        text: "Tous tes looks ont déjà été portés. Un look ajouté à la galerie avant d'être porté apparaît ici.",
      };
    }
    const label = occasions.find((occasion) => occasion.code === filter)?.label ?? filter;
    return {
      icon: "tag",
      title: `Aucun look pour « ${label} »`,
      text: "Choisis les occasions d'un look avec le bouton « Modifier », dans le panneau de droite.",
    };
  }
</script>

<div class="gallery" class:with-detail={selected !== null}>
  <section class="catalog" aria-labelledby="gallery-title">
    <header class="top">
      <div>
        <h1 id="gallery-title">Galerie</h1>
        <p class="count">{plural(looks.length, "look")} · {plural(moodboards.length, "moodboard")}</p>
      </div>
      <div class="views" role="group" aria-label="Affichage">
        <button
          type="button"
          aria-pressed={gallery.view === "looks"}
          onclick={() => showView("looks")}
        >
          <Icon name="gallery" size={18} />
          Looks
        </button>
        <button
          type="button"
          aria-pressed={gallery.view === "moodboards"}
          onclick={() => showView("moodboards")}
        >
          <Icon name="moodboard" size={18} />
          Moodboards
        </button>
      </div>
    </header>

    {#if gallery.view === "looks" && looks.length > 0}
      <div class="filters" role="group" aria-label="Filtrer les looks">
        {#each filters as filter (filter.code)}
          <button
            type="button"
            class="chip"
            aria-pressed={gallery.filter === filter.code}
            onclick={() => (gallery.filter = filter.code)}
          >
            {filter.label}
            <span class="chip-count">{counts.get(filter.code) ?? 0}</span>
          </button>
        {/each}
      </div>
      {#if gallery.filter === "ideas"}
        <p class="filter-note">Les looks imaginés mais jamais portés : des idées à essayer.</p>
      {/if}
    {:else if gallery.view === "moodboards" && openMoodboard}
      <button type="button" class="button ghost back" onclick={() => (gallery.moodboardId = null)}>
        <Icon name="arrowLeft" />
        Tous les moodboards
      </button>
      <div class="board-header">
        <div class="board-title">
          <h2>{openMoodboard.name}</h2>
          {#if openMoodboard.isSample}<span class="badge">Exemple</span>{/if}
          <span class="count">{plural(visibleLooks.length, "look")}</span>
        </div>
        <div class="board-actions">
          <button
            type="button"
            class="button secondary"
            disabled={looks.length === 0}
            onclick={() => (choosingLooks = openMoodboard)}
          >
            <Icon name="plus" />
            Choisir les looks
          </button>
          <button
            type="button"
            class="button secondary icon"
            aria-label="Renommer le moodboard"
            title="Renommer le moodboard"
            onclick={() => (naming = { moodboard: openMoodboard })}
          >
            <Icon name="edit" />
          </button>
          <button
            type="button"
            class="button secondary icon delete"
            aria-label="Supprimer le moodboard"
            title="Supprimer le moodboard"
            onclick={() => (deletingMoodboard = openMoodboard)}
          >
            <Icon name="trash" />
          </button>
        </div>
      </div>
    {:else if gallery.view === "moodboards" && moodboards.length > 0}
      <div class="board-header">
        <p class="board-intro">Regroupe tes looks par thème : une saison, un voyage, une envie…</p>
        <button type="button" class="button secondary" onclick={() => (naming = { moodboard: null })}>
          <Icon name="plus" />
          Nouveau moodboard
        </button>
      </div>
    {/if}

    <div class="scroll">
      {#if loading}
        <p class="status">Chargement…</p>
      {:else if loadError}
        <div class="empty" role="alert">
          <span class="empty-icon error"><Icon name="alert" size={32} /></span>
          <h2>La galerie n'a pas pu être chargée</h2>
          <p>{loadError}</p>
        </div>
      {:else if gallery.view === "looks"}
        {#if looks.length === 0}
          <div class="empty">
            <span class="empty-icon"><Icon name="gallery" size={34} /></span>
            <h2>Ta galerie est vide</h2>
            <p>
              Compose une tenue dans l'écran Tenues, puis clique sur « Ajouter à la galerie » : elle
              apparaîtra ici, en mise à plat.
            </p>
            <div class="empty-actions">
              <button type="button" class="button primary" onclick={oncompose}>
                <Icon name="outfit" />
                Composer une tenue
              </button>
            </div>
          </div>
        {:else if visibleLooks.length === 0}
          {@const empty = emptyFilterText(gallery.filter)}
          <div class="empty">
            <span class="empty-icon"><Icon name={empty.icon} size={32} /></span>
            <h2>{empty.title}</h2>
            <p>{empty.text}</p>
            <div class="empty-actions">
              <button type="button" class="button secondary" onclick={() => (gallery.filter = "all")}>
                Voir tous les looks
              </button>
            </div>
          </div>
        {:else}
          {@render lookGrid(visibleLooks)}
        {/if}
      {:else if openMoodboard}
        {#if visibleLooks.length === 0}
          <div class="empty">
            <span class="empty-icon"><Icon name="moodboard" size={32} /></span>
            <h2>Ce moodboard est vide</h2>
            {#if looks.length === 0}
              <p>Ta galerie n'a pas encore de look : ajoute-en depuis l'écran Tenues, puis reviens ici.</p>
            {:else}
              <p>Choisis les looks qui vont avec ce thème.</p>
              <div class="empty-actions">
                <button type="button" class="button primary" onclick={() => (choosingLooks = openMoodboard)}>
                  <Icon name="plus" />
                  Choisir les looks
                </button>
              </div>
            {/if}
          </div>
        {:else}
          {@render lookGrid(visibleLooks)}
        {/if}
      {:else if moodboards.length === 0}
        <div class="empty">
          <span class="empty-icon"><Icon name="moodboard" size={34} /></span>
          <h2>Aucun moodboard pour l'instant</h2>
          <p>Un moodboard regroupe des looks autour d'un thème, par exemple « Automne 2026 » ou « Vacances ».</p>
          <div class="empty-actions">
            <button type="button" class="button primary" onclick={() => (naming = { moodboard: null })}>
              <Icon name="plus" />
              Créer un moodboard
            </button>
          </div>
        </div>
      {:else}
        <ul class="grid moodboards" aria-label="Moodboards">
          {#each moodboards as moodboard (moodboard.id)}
            <li>
              <MoodboardCard {moodboard} looks={looksOf(moodboard)} onopen={() => openMoodboardPage(moodboard.id)} />
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </section>

  {#if selected}
    <LookDetail
      look={selected}
      occasionLabels={occasionLabels(selected)}
      moodboards={moodboards.filter((moodboard) => selected.moodboardIds.includes(moodboard.id))}
      {slotLabel}
      exporting={exportingId !== null}
      ontogglefavorite={() => selected && toggleFavorite(selected)}
      onexport={() => selected && exportLook(selected)}
      onopen={() => selected && onopen(selected.pieces.map((piece) => piece.garmentId))}
      onedit={() => (editingLook = selected)}
      ondelete={() => (deletingLook = selected)}
      onshowmoodboard={openMoodboardPage}
    />
  {/if}
</div>

{#snippet lookGrid(items: Look[])}
  <ul class="grid" aria-label="Looks">
    {#each items as look (look.id)}
      <li id="gallery-look-{look.id}">
        <LookCard
          {look}
          occasionText={occasionLabels(look).join(" · ")}
          selected={selected?.id === look.id}
          onselect={() => (gallery.selectedLookId = look.id)}
          ontogglefavorite={() => toggleFavorite(look)}
        />
      </li>
    {/each}
  </ul>
{/snippet}

{#if editingLook}
  <LookDialog
    title="Modifier le look"
    submitLabel="Enregistrer"
    pieces={editingLook.pieces.map((piece) => ({ ...piece, id: piece.garmentId }))}
    initial={{
      name: editingLook.name,
      occasions: editingLook.occasions,
      isFavorite: editingLook.isFavorite,
      moodboardIds: editingLook.moodboardIds,
    }}
    onsave={saveLook}
    onclose={() => (editingLook = null)}
  />
{/if}

{#if deletingLook}
  <ConfirmDialog
    title="Retirer ce look de la galerie ?"
    message="« {deletingLook.name} » ne sera plus dans la galerie ni dans ses moodboards."
    detail="Les vêtements et le planning ne changent pas : les jours où ce look a été porté restent comptés."
    confirmLabel="Retirer de la galerie"
    onconfirm={deleteLook}
    oncancel={() => (deletingLook = null)}
  />
{/if}

{#if naming}
  <MoodboardNameDialog
    title={naming.moodboard ? "Renommer le moodboard" : "Nouveau moodboard"}
    submitLabel={naming.moodboard ? "Renommer" : "Créer"}
    initialName={naming.moodboard?.name ?? ""}
    onsave={saveMoodboardName}
    onclose={() => (naming = null)}
  />
{/if}

{#if deletingMoodboard}
  <ConfirmDialog
    title="Supprimer ce moodboard ?"
    message="Le moodboard « {deletingMoodboard.name} » sera supprimé."
    detail="Ses looks restent dans la galerie."
    confirmLabel="Supprimer"
    onconfirm={deleteMoodboard}
    oncancel={() => (deletingMoodboard = null)}
  />
{/if}

{#if choosingLooks}
  <MoodboardLooksDialog
    moodboard={choosingLooks}
    {looks}
    onsave={saveMoodboardLooks}
    onclose={() => (choosingLooks = null)}
  />
{/if}

<style>
  .gallery {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    height: 100%;
  }

  .gallery.with-detail {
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

  /* Le choix Looks / Moodboards : deux boutons collés, celui affiché en vert. */
  .views {
    display: flex;
    padding: 3px;
    border-radius: 999px;
    border: 1px solid var(--color-border);
    background: var(--color-card);
  }

  .views button {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 38px;
    padding: 0 16px;
    border: none;
    border-radius: 999px;
    background: transparent;
    color: var(--color-text-muted);
    font-weight: 600;
    font-size: 14px;
  }

  .views button:hover {
    color: var(--color-text);
  }

  .views button[aria-pressed="true"] {
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  /* Un peu plus serrées que dans la garde-robe : les 7 filtres tiennent sur
     une ligne dans la fenêtre de départ. */
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    padding: 18px 28px 0 0;
  }

  .filters .chip {
    padding: 0 9px;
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

  .filter-note {
    margin-top: 10px;
    color: var(--color-text-muted);
    font-size: 14px;
  }

  /* L'en-tête d'un moodboard ouvert, ou de la liste des moodboards. */
  .board-header {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 12px;
    padding: 16px 28px 0 0;
  }

  .back {
    align-self: flex-start;
    margin: 10px 0 -8px -12px;
    padding: 0 12px;
  }

  .board-title {
    flex: 1;
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 4px 10px;
    min-width: 0;
  }

  .board-title h2 {
    font-size: 22px;
    overflow-wrap: anywhere;
  }

  .board-intro {
    flex: 1;
    color: var(--color-text-muted);
    font-size: 14px;
  }

  .badge {
    flex: none;
    align-self: center;
    padding: 2px 9px;
    border-radius: 999px;
    background: rgba(232, 176, 75, 0.25); /* le jaune « Numériser », très léger */
    color: var(--color-text);
    font-size: 12px;
    font-weight: 600;
  }

  .board-actions {
    display: flex;
    gap: 8px;
  }

  .icon {
    width: var(--touch-min);
    padding: 0;
  }

  .delete {
    color: var(--color-danger);
  }

  .delete:hover:not(:disabled) {
    background: var(--color-danger-soft);
    border-color: var(--color-danger);
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 18px 28px 28px 0;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(176px, 1fr));
    gap: 16px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .grid.moodboards {
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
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
