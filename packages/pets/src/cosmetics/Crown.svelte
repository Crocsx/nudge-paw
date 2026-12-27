<svelte:options namespace="svg" />

<script lang="ts">
  import Sparkles from "./Sparkles.svelte";
</script>

<path
  d="M-18 4 C-20 -4 -21 -11 -22 -18 C-17 -15 -13 -12 -10 -9 C-7 -14 -3 -20 0 -25 C3 -20 7 -14 10 -9 C13 -12 17 -15 22 -18 C21 -11 20 -4 18 4 C7 8 -7 8 -18 4 Z"
  fill="#f4c95d"
/>
<g stroke-width="1.8">
  <circle cy="-1" r="3.5" fill="#dc6a60" />
  <circle cx="-11" cy="-2" r="2.5" fill="#7cc0b5" />
  <circle cx="11" cy="-2" r="2.5" fill="#7cc0b5" />
</g>
<Sparkles
  at={[
    [-25, -24],
    [13, -24],
    [26, -8],
    [-9, -14],
  ]}
/>
