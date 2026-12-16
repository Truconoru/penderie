<!--
  Une barre horizontale de graphique, avec sa valeur écrite au bout.
  Toutes les barres d'une liste partent du même bord gauche, et leur
  longueur est proportionnelle à la valeur (`value` sur `max`).
  La place de la valeur (`--value-room`) est réservée à droite : même la
  plus longue barre laisse son nombre lisible, sans le couper.
-->
<script lang="ts">
  let {
    value,
    max,
    text,
  }: {
    value: number;
    /** La plus grande valeur de la liste : elle fait la barre la plus longue. */
    max: number;
    /** La valeur écrite au bout de la barre, ex. « 12 fois ». */
    text: string;
  } = $props();

  const ratio = $derived(max > 0 ? Math.min(1, value / max) : 0);
</script>

<span class="bar-line" style:--ratio={ratio}>
  <!-- Une valeur nulle ne dessine rien : seul le nombre reste. -->
  {#if value > 0}<span class="bar" aria-hidden="true"></span>{/if}
  <span class="value">{text}</span>
</span>

<style>
  .bar-line {
    --value-room: 76px;
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  /* Barre fine, carrée au départ et arrondie au bout (là où est la valeur). */
  .bar {
    flex: none;
    width: max(3px, calc((100% - var(--value-room)) * var(--ratio)));
    height: 10px;
    border-radius: 0 4px 4px 0;
    background: var(--color-chart);
    transition: width 0.25s ease;
  }

  .value {
    flex: none;
    color: var(--color-text);
    font-size: 13.5px;
    font-weight: 600;
    white-space: nowrap;
  }
</style>
