<svelte:options namespace="svg" />

<!-- Twinkles around the rarest cosmetics. -->
<script lang="ts">
  let { at }: { at: [x: number, y: number][] } = $props();
</script>

{#each at as [x, y], i (i)}
  <g transform="translate({x} {y})">
    <path
      style:animation-delay="{i * -0.7}s"
      d="M0 -5 C0.6 -1.4 1.4 -0.6 5 0 C1.4 0.6 0.6 1.4 0 5 C-0.6 1.4 -1.4 0.6 -5 0 C-1.4 -0.6 -0.6 -1.4 0 -5 Z"
      fill="#ffd95e"
      stroke="#c98a1f"
      stroke-width="0.9"
    />
  </g>
{/each}

<style>
  path {
    animation: twinkle 2.1s ease-in-out infinite;
  }

  @keyframes twinkle {
    0%,
    100% {
      transform: scale(0.2);
      opacity: 0;
    }

    50% {
      transform: scale(1);
      opacity: 1;
    }
  }
</style>
