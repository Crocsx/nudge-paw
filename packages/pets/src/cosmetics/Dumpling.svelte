<svelte:options namespace="svg" />

<path
  d="M-20 3 C-23 -9 -13 -17 -3 -19 C-3 -23 3 -23 3 -19 C13 -17 23 -9 20 3 C10 8 -10 8 -20 3 Z"
  fill="#fff6e6"
/>
<path
  d="M-1 -17 C-6 -13 -10 -9 -11 -4 M0 -17 V-6 M1 -17 C6 -13 10 -9 11 -4"
  fill="none"
  stroke="#d9bfa0"
  stroke-width="2"
/>
<path
  class="steam"
  d="M-7 -25 C-10 -28 -4 -30 -7 -34 M7 -25 C4 -28 10 -30 7 -34"
  fill="none"
  stroke="#fff"
  stroke-width="2.4"
/>

<style>
  .steam {
    animation: steam 1.4s ease-in-out infinite alternate;
  }

  @keyframes steam {
    from {
      transform: translateY(2px);
      opacity: 0.3;
    }

    to {
      transform: translateY(-2px);
      opacity: 1;
    }
  }
</style>
