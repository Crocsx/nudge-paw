<!-- A cosmetic on its own, without a pet. -->
<script lang="ts">
  import type { Cosmetic } from "./cosmetics";

  let { cosmetic }: { cosmetic: Cosmetic } = $props();

  const Drawing = $derived(cosmetic.component);
  const [x, y] = $derived(cosmetic.center);
</script>

<svg
  viewBox="{x - 32} {y - 26} 64 52"
  stroke="#54413a"
  stroke-width="2.6"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <Drawing />
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    overflow: visible;
  }
</style>
