<!--
  Affiche les messages temporaires (voir src/lib/toasts.svelte.ts).
  « aria-live » : les lecteurs d'écran les annoncent aussi.
  Tant que la souris est sur un message (ou qu'un de ses boutons est choisi
  au clavier), il ne disparaît pas.
-->
<script lang="ts">
  import Icon from "./Icon.svelte";
  import { dismissToast, pauseToast, resumeToast, toasts } from "../lib/toasts.svelte";
</script>

<div class="toasts" role="status" aria-live="polite">
  {#each toasts as toast (toast.id)}
    <div
      class="toast"
      class:error={toast.kind === "error"}
      role="group"
      onmouseenter={() => pauseToast(toast.id)}
      onmouseleave={() => resumeToast(toast.id)}
      onfocusin={() => pauseToast(toast.id)}
      onfocusout={() => resumeToast(toast.id)}
    >
      <Icon name={toast.kind === "error" ? "alert" : "check"} size={18} />
      <span class="text">{toast.text}</span>
      {#if toast.action}
        {@const action = toast.action}
        <button
          type="button"
          class="action"
          onclick={() => {
            dismissToast(toast.id);
            action.run();
          }}
        >
          {action.label}
        </button>
      {/if}
      <button type="button" class="close" aria-label="Masquer ce message" onclick={() => dismissToast(toast.id)}>
        <Icon name="close" size={16} />
      </button>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    left: 50%;
    bottom: 24px;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    z-index: 10;
    pointer-events: none;
  }

  .toast {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 0 0 16px;
    border-radius: 999px;
    background: #1c1b19;
    color: #f4f2ee;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);
    font-size: 14px;
    font-weight: 500;
    pointer-events: auto;
  }

  .toast :global(svg:first-child) {
    color: #8fc9b3;
  }

  .toast.error {
    background: #7d2a1f;
  }

  .toast.error :global(svg:first-child) {
    color: #ffd2c9;
  }

  .text {
    max-width: min(560px, 70vw);
  }

  .close {
    display: grid;
    place-items: center;
    width: var(--touch-min);
    height: var(--touch-min);
    border: none;
    border-radius: 50%;
    background: transparent;
    color: inherit;
    opacity: 0.7;
  }

  .close:hover {
    opacity: 1;
    background: rgba(255, 255, 255, 0.1);
  }

  /* Le bouton d'action (« Ouvrir le dossier »…), en vert clair. */
  .action {
    min-height: var(--touch-min);
    margin-right: -6px;
    padding: 0 12px;
    border: none;
    border-radius: 999px;
    background: transparent;
    color: #8fc9b3;
    font-weight: 600;
    white-space: nowrap;
  }

  .action:hover {
    background: rgba(255, 255, 255, 0.1);
  }
</style>
