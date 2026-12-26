<!--
  Eyes, cheeks and mouth, looking slightly to the right. The eyes stay in the
  same place for every pet, so that glasses fit.
-->
<svelte:options namespace="svg" />

<script lang="ts">
  interface Props {
    /** Its colour. Without one there is no nose. */
    nose?: string;
    blush: string;
    eyes?: "round" | "big" | "sleepy";
    /** `smile` and `fang` are wide; the others show something below the lip. */
    mouth?: "closed" | "tongue" | "teeth" | "fang" | "smile";
  }

  let { nose, blush, eyes = "round", mouth = "closed" }: Props = $props();

  const size = $derived(eyes === "big" ? 1.3 : 1);
</script>

<g stroke="none">
  <ellipse cx="-17" cy="13" rx="5" ry="3.2" fill={blush} />
  <ellipse cx="27" cy="13" rx="4" ry="3.2" fill={blush} />
  {#each [-9, 20] as x (x)}
    <g transform="translate({x} 5.5) scale({size})">
      <g class="eye">
        <ellipse rx="3" ry="3.7" fill="#3a2b27" />
        <circle cx="1" cy="-1.5" r="1.1" fill="#fff" />
      </g>
    </g>
  {/each}
</g>
{#if eyes === "sleepy"}
  <path
    d="M-14.5 4.5 C-12 1.5 -8 1 -5 2.5 M16 2.5 C19 1 23 1.5 25.5 4.5"
    fill="none"
    stroke-width="2.2"
  />
{/if}
{#if mouth === "fang"}
  <path d="M10.6 16.9 L12.8 20 L14.8 15.2 Z" fill="#fff" stroke-width="1.3" />
{:else if mouth === "tongue"}
  <path
    d="M2.2 14.5 V18 C2.2 23.5 9.8 23.5 9.8 18 V14.5 Z"
    fill="#f0868c"
    stroke-width="1.8"
  />
{:else if mouth === "teeth"}
  <path
    d="M3 14.5 V18.5 H9 V14.5 Z M6 15 V18.5"
    fill="#fff"
    stroke-width="1.3"
  />
{/if}
<path
  d={mouth === "smile" || mouth === "fang"
    ? "M-6 12.5 C-1 19 13 19 18 12.5"
    : "M0.8 12.5 C1.5 16 5.5 15.5 6 12.2 C6.5 15.5 10.5 16 11.2 12.5"}
  fill="none"
  stroke-width="1.9"
/>
{#if nose}
  <path
    d="M3.8 9.2 C5 8.6 7 8.6 8.2 9.2 C8.2 11 6.8 12 6 12.2 C5.2 12 3.8 11 3.8 9.2 Z"
    fill={nose}
    stroke="none"
  />
{/if}
