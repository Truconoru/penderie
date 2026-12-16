<!--
  Une fenêtre « modale » : elle passe devant l'écran, qui devient inactif
  tant qu'elle est ouverte.

  On utilise la balise <dialog> du navigateur, qui gère déjà l'essentiel :
  touche Échap pour fermer, clavier limité à la fenêtre, voile derrière.

  Exemple :
    <Modal title="Tes données" onclose={() => (open = false)}>
      contenu…
      {#snippet footer()} boutons… {/snippet}
    </Modal>

  `closable={false}` : la fenêtre ne peut pas être fermée (pendant une opération
  qu'on ne peut pas interrompre, comme le remplacement des données).
-->
<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let {
    title,
    onclose,
    children,
    footer,
    width = 520,
    closable = true,
  }: {
    title: string;
    onclose: () => void;
    children: Snippet;
    footer?: Snippet;
    width?: number;
    closable?: boolean;
  } = $props();

  const titleId = $props.id();
  let dialog: HTMLDialogElement;
  let pressedOnBackdrop = false;

  onMount(() => {
    dialog.showModal();
    // La fenêtre elle-même reçoit le « focus » (et non le bouton Fermer) ;
    // un formulaire peut ensuite placer le curseur dans son premier champ.
    dialog.focus();
  });

  // Un clic sur le voile (autour de la fenêtre) la ferme, mais seulement si
  // le clic a commencé ET fini sur le voile (pas en sélectionnant du texte).
  function onPointerDown(event: PointerEvent) {
    pressedOnBackdrop = event.target === dialog;
  }
  function onClick(event: MouseEvent) {
    if (closable && pressedOnBackdrop && event.target === dialog) dialog.close();
  }

  // La touche Échap déclenche « cancel » : on l'ignore si la fenêtre ne doit pas se fermer.
  function onCancel(event: Event) {
    if (!closable) event.preventDefault();
  }
</script>

<dialog
  bind:this={dialog}
  tabindex="-1"
  aria-labelledby={titleId}
  style:width="min({width}px, calc(100vw - 48px))"
  onclose={onclose}
  oncancel={onCancel}
  onpointerdown={onPointerDown}
  onclick={onClick}
>
  <div class="frame">
    <header>
      <h2 id={titleId}>{title}</h2>
      <button type="button" class="close" aria-label="Fermer" disabled={!closable} onclick={() => dialog.close()}>
        <Icon name="close" />
      </button>
    </header>
    <div class="body">
      {@render children()}
    </div>
    {#if footer}
      <footer>
        {@render footer()}
      </footer>
    {/if}
  </div>
</dialog>

<style>
  dialog {
    padding: 0;
    border: 1px solid var(--color-border);
    border-radius: var(--radius-lg);
    background: var(--color-card);
    color: var(--color-text);
    box-shadow: var(--shadow-pop);
    max-height: calc(100vh - 48px);
  }

  dialog:focus {
    outline: none;
  }

  dialog::backdrop {
    background: var(--color-overlay);
  }

  .frame {
    display: flex;
    flex-direction: column;
    max-height: calc(100vh - 50px);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 14px 14px 6px 24px;
  }

  h2 {
    font-size: 20px;
  }

  .close {
    display: grid;
    place-items: center;
    width: var(--touch-min);
    height: var(--touch-min);
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--color-text-muted);
  }

  .close:disabled {
    opacity: 0.4;
  }

  .close:hover:not(:disabled) {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .body {
    padding: 8px 24px 20px;
    overflow: auto;
  }

  footer {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding: 14px 24px;
    border-top: 1px solid var(--color-border);
  }
</style>
