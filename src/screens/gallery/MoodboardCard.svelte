<!--
  Une carte de la liste des moodboards : un aperçu de ses looks (les trois
  derniers ajoutés, posés en éventail comme des photos sur un tableau),
  son nom et le nombre de looks qu'il contient.
-->
<script lang="ts">
  import Icon from "../../components/Icon.svelte";
  import Flatlay from "./Flatlay.svelte";
  import type { Look, Moodboard } from "../../lib/api";
  import { plural } from "../../lib/format";

  let {
    moodboard,
    looks,
    onopen,
  }: {
    moodboard: Moodboard;
    /** Ses looks, dans l'ordre du moodboard (le dernier ajouté en premier). */
    looks: Look[];
    onopen: () => void;
  } = $props();

  /** La place de chaque photo (bord gauche en % de la largeur) et son
   *  inclinaison, selon le nombre de photos. La première (le look ajouté en
   *  dernier) est posée par-dessus les autres. */
  const FANS = [
    [],
    [{ left: 23, angle: -2 }],
    [
      { left: 36, angle: 4 },
      { left: 10, angle: -5 },
    ],
    [
      { left: 23, angle: 0 },
      { left: 3, angle: -6 },
      { left: 43, angle: 6 },
    ],
  ];

  const preview = $derived(looks.slice(0, 3));
</script>

<button type="button" class="card" onclick={onopen}>
  {#if preview.length === 0}
    <span class="cover empty">
      <Icon name="moodboard" size={36} strokeWidth={1.4} />
      <span>Aucun look pour l'instant</span>
    </span>
  {:else}
    <span class="cover">
      {#each preview as look, index (look.id)}
        {@const place = FANS[preview.length][index]}
        <span
          class="photo"
          style:left="{place.left}%"
          style:transform="rotate({place.angle}deg)"
          style:z-index={preview.length - index}
        >
          <Flatlay pieces={look.pieces} />
        </span>
      {/each}
    </span>
  {/if}
  <span class="name">{moodboard.name}</span>
  <span class="meta">{looks.length === 0 ? "Vide" : plural(looks.length, "look")}</span>
</button>

<style>
  .card {
    display: flex;
    flex-direction: column;
    /* Étire le contenu sur toute la largeur. À écrire ici : le moteur de
       macOS 15 et des versions plus anciennes donne « align-items: flex-start »
       aux boutons, et la mosaïque, qui n'a pas de contenu à elle, aurait une
       largeur nulle, donc pas de hauteur du tout (rien ne s'affichait). */
    align-items: stretch;
    gap: 2px;
    width: 100%;
    height: 100%;
    padding: 8px 8px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--color-border);
    background: var(--color-card);
    box-shadow: var(--shadow-card);
    text-align: left;
    transition: border-color 0.15s;
  }

  .card:hover {
    border-color: var(--color-text-muted);
  }

  /* L'aperçu : un carré, quel que soit le nombre de looks. */
  .cover {
    position: relative;
    display: block;
    aspect-ratio: 1;
    border-radius: var(--radius-sm);
    background: var(--color-bg);
    overflow: hidden;
  }

  /* Chaque look, comme une photo posée : un cadre blanc et une ombre.
     Largeur 54 % ; la hauteur suit la forme de la planche (4:5). */
  .photo {
    position: absolute;
    top: 15%;
    width: 54%;
    padding: 3px;
    border-radius: 8px;
    background: var(--color-card);
    box-shadow: 0 4px 14px rgba(28, 27, 25, 0.18);
  }

  .photo :global(.flatlay) {
    border-radius: 6px;
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 12px;
    border: 1px dashed var(--color-border);
    background: var(--color-bg);
    color: var(--color-text-muted);
    font-size: 13px;
    text-align: center;
  }

  .name {
    margin-top: 8px;
    padding: 0 4px;
    font-family: var(--font-title);
    font-weight: 600;
    font-size: 16px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    padding: 0 4px;
    color: var(--color-text-muted);
    font-size: 13px;
  }
</style>
