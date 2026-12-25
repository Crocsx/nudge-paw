<script lang="ts">
  import type { PetProps } from ".";

  let { pose }: PetProps = $props();
</script>

<svg viewBox="0 0 140 100" class={pose} aria-hidden="true">
  <rect
    class="leg other"
    x="46"
    y="66"
    width="12"
    height="32"
    rx="6"
    fill="#8a5a34"
  />
  <rect
    class="leg"
    x="88"
    y="66"
    width="12"
    height="32"
    rx="6"
    fill="#8a5a34"
  />
  <g class="body">
    <path
      class="tail"
      d="M34 52 Q18 44 16 28"
      fill="none"
      stroke="#b87f4c"
      stroke-width="10"
      stroke-linecap="round"
    />
    <rect x="28" y="40" width="74" height="37" rx="17" fill="#b87f4c" />
    <path d="M44 41 q14 18 28 0 Z" fill="#8a5a34" />
    <rect x="82" y="12" width="40" height="42" rx="19" fill="#b87f4c" />
    <rect x="102" y="30" width="34" height="21" rx="10.5" fill="#f3dfc4" />
    <ellipse cx="132" cy="34" rx="5.5" ry="4.5" fill="#2b2118" />
    <path d="M114 51 h11 v5 a5.5 5.5 0 0 1 -11 0 Z" fill="#ee7f8d" />
    <path
      d="M110 47 q10 6 20 0"
      fill="none"
      stroke="#2b2118"
      stroke-width="1.8"
      stroke-linecap="round"
    />
    <ellipse class="eye" cx="110" cy="26" rx="3.5" ry="4.5" fill="#2b2118" />
    <path d="M90 12 C72 12 74 44 82 47 C92 46 96 28 95 14 Z" fill="#8a5a34" />
    <path
      d="M84 55 q16 8 30 -2"
      fill="none"
      stroke="#3b82f6"
      stroke-width="6"
      stroke-linecap="round"
    />
  </g>
  <rect
    class="leg"
    x="36"
    y="66"
    width="12"
    height="32"
    rx="6"
    fill="#b87f4c"
  />
  <rect
    class="leg other"
    x="80"
    y="66"
    width="12"
    height="32"
    rx="6"
    fill="#b87f4c"
  />
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    overflow: visible;
  }

  .leg {
    transform-box: fill-box;
    transform-origin: top;
  }

  .tail {
    transform-origin: 34px 52px;
    animation: tail 0.25s ease-in-out infinite alternate;
  }

  .eye {
    transform-box: fill-box;
    transform-origin: center;
    animation: blink 4s infinite;
  }

  .walk .leg {
    animation: step 0.35s ease-in-out infinite alternate;
  }

  .walk .leg.other {
    animation-direction: alternate-reverse;
  }

  .walk .body {
    animation: bob 0.35s ease-in-out infinite alternate;
  }

  @keyframes step {
    from {
      transform: rotate(-22deg);
    }

    to {
      transform: rotate(22deg);
    }
  }

  @keyframes bob {
    to {
      transform: translateY(-2px);
    }
  }

  @keyframes tail {
    from {
      transform: rotate(-10deg);
    }

    to {
      transform: rotate(16deg);
    }
  }

  @keyframes blink {
    0%,
    94%,
    100% {
      transform: scaleY(1);
    }

    97% {
      transform: scaleY(0.1);
    }
  }
</style>
