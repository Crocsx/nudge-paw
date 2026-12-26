<svelte:options namespace="svg" />

<g transform="translate(-20 2) rotate(-12)">
  <g fill="#fffdf8" stroke-width="2">
    {#each [0, 72, 144, 216, 288] as angle (angle)}
      <ellipse cy="-7" rx="4.6" ry="5.6" transform="rotate({angle})" />
    {/each}
  </g>
  <circle r="4" fill="#f4c04f" stroke-width="2" />
</g>
