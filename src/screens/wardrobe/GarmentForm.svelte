<!--
  Fenêtre « Modifier la fiche » : nom, catégorie, marque, couleur, saisons, étiquettes.

  Le formulaire travaille sur une COPIE de la fiche : rien n'est enregistré
  tant qu'on n'a pas cliqué sur « Enregistrer ». Les vérifications finales
  sont faites par Rust (garments.rs) : si une donnée est refusée, son message
  s'affiche en haut du formulaire. Les champs eux-mêmes sont dans GarmentFields.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import Icon from "../../components/Icon.svelte";
  import Modal from "../../components/Modal.svelte";
  import GarmentFields from "./GarmentFields.svelte";
  import {
    errorMessage,
    type Category,
    type Garment,
    type GarmentInput,
    type NamedColor,
    type Season,
  } from "../../lib/api";

  let {
    garment,
    categories,
    seasons,
    palette,
    onsave,
    onclose,
  }: {
    garment: Garment;
    categories: Category[];
    seasons: Season[];
    palette: NamedColor[];
    onsave: (id: number, input: GarmentInput) => Promise<void>;
    onclose: () => void;
  } = $props();

  const uid = $props.id();

  // La copie de travail : on photographie la fiche à l'ouverture du formulaire
  // (`untrack` : on veut sa valeur de départ, pas la suivre si elle change).
  const initial = untrack(() => $state.snapshot(garment));
  let name = $state(initial.name);
  let category = $state(initial.category);
  let brand = $state(initial.brand ?? "");
  let colorName = $state(initial.colorName);
  let colorHex = $state(initial.colorHex);
  let chosenSeasons = $state<string[]>(initial.seasons);
  let tags = $state<string[]>(initial.tags);
  let saving = $state(false);
  let error = $state<string | null>(null);
  let fields: GarmentFields;
  let nameInput = $state<HTMLInputElement>();

  onMount(() => nameInput?.focus());

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    fields.flushTag();
    saving = true;
    error = null;
    try {
      await onsave(garment.id, {
        name,
        category,
        brand: brand.trim() || null,
        colorName,
        colorHex,
        // Dans l'ordre de l'année, quel que soit l'ordre des clics.
        seasons: seasons.map((season) => season.code).filter((code) => chosenSeasons.includes(code)),
        tags,
      });
    } catch (failure) {
      error = errorMessage(failure);
    } finally {
      saving = false;
    }
  }
</script>

<Modal title="Modifier la fiche" {onclose} width={620}>
  <form id="{uid}-form" class="form" onsubmit={submit} novalidate>
    {#if error}
      <p class="form-error" role="alert"><Icon name="alert" size={18} />{error}</p>
    {/if}

    <GarmentFields
      bind:this={fields}
      bind:name
      bind:category
      bind:brand
      bind:colorName
      bind:colorHex
      bind:chosenSeasons
      bind:tags
      bind:nameInput
      {categories}
      {seasons}
      {palette}
      onerror={(message) => (error = message)}
    />
  </form>

  {#snippet footer()}
    <button type="button" class="button secondary" onclick={onclose} disabled={saving}>Annuler</button>
    <button type="submit" form="{uid}-form" class="button primary" disabled={saving || name.trim() === ""}>
      {saving ? "Enregistrement…" : "Enregistrer"}
    </button>
  {/snippet}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
</style>
