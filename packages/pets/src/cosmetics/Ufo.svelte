<svelte:options namespace="svg" />

<script lang="ts">
  import Sparkles from "./Sparkles.svelte";
</script>

<g class="hover">
  <path
    class="beam"
    d="M-9 -12 L-19 7 C-8 11 8 11 19 7 L9 -12 Z"
    fill="#b9f5c9"
    stroke="none"
  />
  <path d="M-11 -19 C-11 -36 11 -36 11 -19 Z" fill="#cdeef2" />
  <path d="M-4 -20 C-6 -29 6 -29 4 -20 Z" fill="#8fcf7a" stroke-width="1.6" />
  <path d="M-1.5 -23.5 h0.1 M1.5 -23.5 h0.1" stroke-width="2" />
  <path
    d="M-26 -14 C-22 -23 22 -23 26 -14 C20 -6 -20 -6 -26 -14 Z"
    fill="#a9a5d6"
  />
  <path
    class="lights"
    d="M-15 -13.5 h0.1 M-5 -12 h0.1 M5 -12 h0.1 M15 -13.5 h0.1"
    stroke="#ffe27a"
    stroke-width="4.5"
  />
</g>
<Sparkles
  at={[
    [-28, -27],
    [27, -28],
  ]}
/>

<style>
  .hover {
    animation: hover 1.4s ease-in-out infinite alternate;
  }

  .beam {
    animation: glow 0.9s ease-in-out infinite alternate;
  }

  .lights {
    animation: glow 0.4s steps(2) infinite alternate;
  }

  @keyframes hover {
    from {
      transform: translate(-3px, 0) rotate(-3deg);
    }

    to {
      transform: translate(3px, -3px) rotate(3deg);
    }
  }

  @keyframes glow {
    from {
      opacity: 0.45;
    }

    to {
      opacity: 0.9;
    }
  }
</style>
