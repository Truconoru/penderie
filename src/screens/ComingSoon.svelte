<!--
  Écran d'attente pour les parties pas encore construites :
  il explique ce que fera l'écran, et à quelle étape il arrive.
-->
<script lang="ts">
  import Icon from "../components/Icon.svelte";
  import type { ScreenInfo } from "../lib/navigation";

  let { screen }: { screen: ScreenInfo } = $props();
</script>

<section class="coming" aria-labelledby="coming-title">
  <div class="card">
    <span class="icon"><Icon name={screen.icon} size={30} /></span>
    <h1 id="coming-title">{screen.label}</h1>
    <p>{screen.description}</p>
    <p class="step">Cet écran arrive à l'étape {screen.step}.</p>
  </div>
</section>

<style>
  .coming {
    height: 100%;
    display: grid;
    place-items: center;
    padding: 32px;
  }

  .card {
    width: min(480px, 100%);
    padding: 36px 32px;
    border-radius: var(--radius-lg);
    background: var(--color-card);
    border: 1px solid var(--color-border);
    text-align: center;
  }

  .icon {
    display: inline-grid;
    place-items: center;
    width: 64px;
    height: 64px;
    margin-bottom: 14px;
    border-radius: 50%;
    background: var(--color-accent-soft);
    color: var(--color-accent-text);
  }

  h1 {
    font-size: 26px;
    margin-bottom: 10px;
  }

  p {
    color: var(--color-text-muted);
  }

  .step {
    margin-top: 16px;
    font-weight: 600;
    color: var(--color-accent-text);
  }
</style>
