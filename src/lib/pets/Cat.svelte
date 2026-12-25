<script lang="ts">
  import type { PetProps } from ".";

  let { pose }: PetProps = $props();
</script>

<svg viewBox="0 0 140 100" class={pose} aria-hidden="true">
  <rect
    class="leg other"
    x="46"
    y="66"
    width="10"
    height="32"
    rx="5"
    fill="#c96a2b"
  />
  <rect
    class="leg"
    x="88"
    y="66"
    width="10"
    height="32"
    rx="5"
    fill="#c96a2b"
  />
  <g class="body">
    <path
      class="tail"
      d="M36 56 C14 54 24 28 10 20"
      fill="none"
      stroke="#f08a3c"
      stroke-width="9"
      stroke-linecap="round"
    />
    <rect x="28" y="42" width="74" height="34" rx="17" fill="#f08a3c" />
    <path
      d="M48 42 v12 M60 42 v15 M72 42 v12"
      stroke="#c96a2b"
      stroke-width="5"
      stroke-linecap="round"
    />
    <path
      d="M86 26 L88 4 L103 17 Z M126 26 L124 4 L109 17 Z"
      fill="#f08a3c"
      stroke="#f08a3c"
      stroke-width="3"
      stroke-linejoin="round"
    />
    <path d="M91 18 L92 10 L98 16 Z M121 18 L120 10 L114 16 Z" fill="#ffc9b0" />
    <ellipse cx="106" cy="35" rx="25" ry="22" fill="#f08a3c" />
    <ellipse cx="110" cy="44" rx="13" ry="9" fill="#fff1e2" />
    <ellipse class="eye" cx="99" cy="32" rx="3.5" ry="4.5" fill="#2b2118" />
    <ellipse class="eye" cx="119" cy="32" rx="3.5" ry="4.5" fill="#2b2118" />
    <path d="M107 39 h6 l-3 4 Z" fill="#d9576b" />
    <path
      d="M110 43 q-3 5 -7 2 M110 43 q3 5 7 2"
      fill="none"
      stroke="#2b2118"
      stroke-width="1.6"
      stroke-linecap="round"
    />
    <path
      d="M92 41 l-14 -2 M92 45 l-13 3 M127 41 l12 -2 M127 45 l11 3"
      stroke="#8a5a3a"
      stroke-width="1.2"
      stroke-linecap="round"
    />
  </g>
  <rect
    class="leg"
    x="36"
    y="66"
    width="10"
    height="32"
    rx="5"
    fill="#f08a3c"
  />
  <rect
    class="leg other"
    x="80"
    y="66"
    width="10"
    height="32"
    rx="5"
    fill="#f08a3c"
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
    transform-origin: 36px 56px;
    animation: tail 1.1s ease-in-out infinite alternate;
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
      transform: rotate(12deg);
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
