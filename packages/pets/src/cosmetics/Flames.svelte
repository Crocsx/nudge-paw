<svelte:options namespace="svg" />

<g class="flame">
  <path
    d="M-22 5 C-28 -6 -21 -12 -22 -20 C-16 -18 -13 -14 -12 -10 C-11 -20 -5 -26 0 -35 C3 -27 11 -21 11 -11 C13 -15 17 -19 21 -21 C20 -12 28 -6 22 5 C8 10 -8 10 -22 5 Z"
    fill="#f2784b"
  />
</g>
<g class="flame inner">
  <path
    d="M-15 5 C-19 -2 -14 -5 -14 -9 C-10 -8 -8 -5 -7 -3 C-6 -11 -2 -15 0 -21 C3 -14 8 -10 7 -3 C9 -6 11 -8 14 -9 C13 -4 19 -2 15 5 C5 8 -5 8 -15 5 Z"
    fill="#ffd25e"
    stroke="none"
  />
</g>

<style>
  .flame {
    transform-origin: 0 6px;
    animation: flicker 0.45s ease-in-out infinite alternate;
  }

  .inner {
    animation-duration: 0.3s;
  }

  @keyframes flicker {
    from {
      transform: scale(1.03, 0.92) skewX(3deg);
    }

    to {
      transform: scale(0.97, 1.06) skewX(-4deg);
    }
  }
</style>
