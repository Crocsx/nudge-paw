<svelte:options namespace="svg" />

<script lang="ts">
  import Sparkles from "./Sparkles.svelte";
</script>

<g class="aurora">
  <path
    d="M-13 4 C-17 11 -18 18 -17 24 C-13 26 -9 26 -6 24 C-6 17 -5 11 -2 6 Z"
  />
  <path
    d="M-25 -5 C-14 3 14 4 25 -5 C28 -1 28 4 25 7 C12 14 -13 14 -25 7 C-28 4 -28 -1 -25 -5 Z"
  />
</g>
<path
  d="M-24 1 C-12 8 12 9 25 1 M-15 17 C-12 18 -9 18 -6 17"
  fill="none"
  stroke="#fff"
  stroke-opacity="0.7"
  stroke-width="2"
/>
<Sparkles
  at={[
    [-20, 4],
    [6, 8],
    [21, 1],
  ]}
/>

<style>
  .aurora {
    animation: aurora 6s linear infinite;
  }

  @keyframes aurora {
    0%,
    100% {
      fill: #58c9a8;
    }

    33% {
      fill: #6f9ff0;
    }

    66% {
      fill: #c07be0;
    }
  }
</style>
