<svelte:options namespace="svg" />

<script lang="ts">
  import Sparkles from "./Sparkles.svelte";
</script>

<g class="float" fill="none">
  <ellipse cy="-16" rx="20" ry="6" stroke="#c98a1f" stroke-width="7.5" />
  <ellipse cy="-16" rx="20" ry="6" stroke="#ffe08a" stroke-width="4" />
</g>
<Sparkles
  at={[
    [-26, -22],
    [25, -24],
    [19, -7],
  ]}
/>

<style>
  .float {
    animation: float 1.8s ease-in-out infinite alternate;
  }

  @keyframes float {
    to {
      transform: translateY(-4px);
    }
  }
</style>
