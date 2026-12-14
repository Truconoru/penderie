<!--
  La photo détourée d'un vêtement, sur un fond neutre.
  Si la photo manque (fichier effacé à la main…), on affiche un cintre à la place.
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import { photoUrl, type Garment } from "../../lib/api";

  let { garment, large = false }: { garment: Garment; large?: boolean } = $props();

  const src = $derived(photoUrl(garment.photoPath));
  // Adresse de la dernière image qui n'a pas pu s'afficher.
  let failedSrc = $state<string | null>(null);
</script>

<div class="photo" class:large>
  {#if src && src !== failedSrc}
    <img
      {src}
      alt={large ? `Photo : ${garment.name}` : ""}
      draggable="false"
      loading="lazy"
      onerror={() => (failedSrc = src)}
    />
  {:else}
    <div class="placeholder">
      <Icon name="hanger" size={large ? 56 : 40} strokeWidth={1.4} />
      {#if src}<span>Photo introuvable</span>{/if}
    </div>
  {/if}
</div>

<style>
  .photo {
    position: relative;
    aspect-ratio: 1;
    border-radius: var(--radius-sm);
    background: var(--color-photo-bg);
    overflow: hidden;
  }

  /* Dans le panneau de détail, la photo est un peu plus large que haute :
     les boutons restent visibles sans faire défiler. */
  .photo.large {
    aspect-ratio: 4 / 3;
    border-radius: var(--radius-md);
  }

  .photo.large img {
    inset: 5% 0;
    width: 100%;
    height: 90%;
  }

  img {
    position: absolute;
    inset: 6%;
    width: 88%;
    height: 88%;
    object-fit: contain;
    /* Légère ombre sous le vêtement : il « flotte » au-dessus du fond. */
    filter: var(--photo-shadow);
  }

  .placeholder {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--color-text-muted);
    font-size: 13px;
  }
</style>
