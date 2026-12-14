<!--
  Une icône en trait. Exemple : <Icon name="search" size={20} />
  Elle prend la couleur du texte qui l'entoure (currentColor).
-->
<script lang="ts">
  import { ICONS, type IconName } from "../lib/icons";

  let { name, size = 20, strokeWidth = 1.75 }: { name: IconName; size?: number; strokeWidth?: number } =
    $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={strokeWidth}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  focusable="false"
>
  <path d={ICONS[name]} />
</svg>

<style>
  svg {
    flex: none;
    display: block;
  }
</style>
