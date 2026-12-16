<!--
  La photo détourée d'un vêtement, qui remplit son cadre : c'est le parent
  qui fixe la taille (et doit être en « position: relative »).
  Si la photo manque (fichier effacé à la main…), on montre la couleur du vêtement.
-->
<script lang="ts">
  import { photoUrl } from "../../lib/api";

  let {
    path,
    colorHex,
    alt = "",
    margin = "8%",
  }: {
    path: string | null;
    colorHex: string;
    /** Texte lu par les lecteurs d'écran (vide si le nom est déjà écrit à côté). */
    alt?: string;
    /** L'espace laissé autour du vêtement. */
    margin?: string;
  } = $props();

  const src = $derived(photoUrl(path));
  // Adresse de la dernière image qui n'a pas pu s'afficher.
  let failedSrc = $state<string | null>(null);
</script>

{#if src && src !== failedSrc}
  <img {src} {alt} draggable="false" style:--margin={margin} onerror={() => (failedSrc = src)} />
{:else}
  <span class="fallback" role={alt ? "img" : undefined} aria-label={alt || undefined}>
    <span class="swatch" style:background-color={colorHex}></span>
  </span>
{/if}

<style>
  img {
    position: absolute;
    top: var(--margin);
    left: var(--margin);
    width: calc(100% - 2 * var(--margin));
    height: calc(100% - 2 * var(--margin));
    object-fit: contain;
    filter: var(--photo-shadow);
  }

  .fallback {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
  }

  .swatch {
    width: 38%;
    aspect-ratio: 1;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px var(--color-dot-ring);
  }
</style>
