<svelte:options namespace="svg" />

{#each [-14.5, 14.5] as x (x)}
  <path
    transform="translate({x} 0)"
    d="M0 10 C-6 6 -11 1 -10 -4 C-9 -9 -3 -10 0 -5 C3 -10 9 -9 10 -4 C11 1 6 6 0 10 Z"
    fill="#f08aa0"
    fill-opacity="0.35"
    stroke="#d9536f"
  />
{/each}
<path d="M-4.5 -3 C-2 -5 2 -5 4.5 -3" fill="none" stroke="#d9536f" />
