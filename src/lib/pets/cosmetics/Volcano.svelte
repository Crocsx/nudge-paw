<svelte:options namespace="svg" />

<path
  d="M-23 5 C-15 -3 -11 -12 -9 -20 H9 C11 -12 15 -3 23 5 C9 9 -9 9 -23 5 Z"
  fill="#a07a68"
/>
<path
  d="M-10 -20 C-10 -26 10 -26 10 -20 C11 -14 8 -12 7 -14 C5 -17 4 -8 1 -8 C-2 -8 -2 -15 -4 -15 C-6 -15 -6 -11 -8 -12 C-10 -13 -10 -17 -10 -20 Z"
  fill="#f2784b"
/>
<g fill="#ffd25e" stroke-width="1.6">
  <circle class="spark" cx="-5" cy="-28" r="2.6" />
  <circle class="spark late" cx="5" cy="-30" r="2.2" />
</g>

<style>
  .spark {
    animation: erupt 1.2s ease-out infinite;
  }

  .late {
    animation-delay: -0.6s;
  }

  @keyframes erupt {
    from {
      transform: translateY(6px);
      opacity: 1;
    }

    to {
      transform: translateY(-6px);
      opacity: 0;
    }
  }
</style>
