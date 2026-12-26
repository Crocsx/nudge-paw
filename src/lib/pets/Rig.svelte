<!--
  What all drawn pets share: the legs, the way they move, and where cosmetics
  go. A pet passes in its own body, tail and head.

  The head is drawn around its own centre, so (0, 0) is the middle of the face.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { cosmetics, type CosmeticId, type Slot } from "./cosmetics";
  import type { PetPose } from ".";

  interface Props {
    pose: PetPose;
    /** Ones this version does not know are left out. */
    outfit: CosmeticId[];
    /** Trotting moves the legs in diagonal pairs, hopping lifts all of it. */
    gait?: "trot" | "hop";
    legs: {
      /** Colours of the near and the far ones. */
      near: string;
      far: string;
      width: number;
      length: number;
      /** Where the hind and the front ones are. */
      hind: [near: number, far: number];
      front: [near: number, far: number];
    };
    /** Where the head and the root of the tail are. */
    headAt: { x: number; y: number; scale: number };
    tailAt: { x: number; y: number };
    /** SVG transforms, within the head, that put cosmetics in their place. */
    anchors: Record<Slot, string>;
    tail: Snippet;
    body: Snippet;
    head: Snippet;
  }

  let {
    pose,
    outfit,
    gait = "trot",
    legs,
    headAt,
    tailAt,
    anchors,
    tail,
    body,
    head,
  }: Props = $props();

  const w = $derived(legs.width);
  const l = $derived(legs.length);
  const items = $derived(
    outfit.filter((id) => id in cosmetics).map((id) => cosmetics[id]),
  );

  /** From inside the body down to the foot. */
  const legShape = (w: number, l: number) =>
    `M${-w} 0 C${-w} -5 ${w} -5 ${w} 0 V${l} C${w} ${l + 8.5} ${-w} ${l + 8.5} ${-w} ${l} Z`;
</script>

{#snippet leg(x: number, fill: string, other: boolean)}
  <g transform="translate({x} {108 - l})">
    <path class={["leg", { other }]} d={legShape(w, l)} {fill} />
  </g>
{/snippet}

<!--
  Goes over the body to hide its outline where the leg starts, so that the two
  outlines always meet, however far the leg swings.
-->
{#snippet joint(x: number, other: boolean)}
  <g transform="translate({x} {108 - l})">
    <path
      class={["leg", { other }]}
      d={legShape(w - 1.3, l - 1.3)}
      fill={legs.near}
      stroke="none"
    />
  </g>
{/snippet}

{#snippet worn(slot: Slot)}
  {#each items.filter((item) => item.slot === slot) as { component: Cosmetic } (Cosmetic)}
    <g transform={anchors[slot]}><Cosmetic /></g>
  {/each}
{/snippet}

<svg viewBox="0 0 140 120" class={[pose, gait]} aria-hidden="true">
  <g class="figure">
    <g class="tail" style:transform-origin="{tailAt.x}px {tailAt.y}px">
      {@render tail()}
    </g>
    {@render leg(legs.hind[1], legs.far, true)}
    {@render leg(legs.front[1], legs.far, false)}
    {@render leg(legs.hind[0], legs.near, false)}
    {@render leg(legs.front[0], legs.near, true)}
    <g class="body">{@render body()}</g>
    {@render joint(legs.hind[0], false)}
    {@render joint(legs.front[0], true)}
    <g class="head">
      <g transform="translate({headAt.x} {headAt.y}) scale({headAt.scale})">
        {@render worn("neck")}
        {@render head()}
        {@render worn("face")}
        {@render worn("head")}
      </g>
    </g>
  </g>
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    overflow: visible;
    stroke: #54413a;
    stroke-width: 2.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .tail {
    animation: tail 0.9s ease-in-out infinite alternate;
  }

  .body {
    transform-origin: 62px 104px;
    animation: breathe 1.6s ease-in-out infinite alternate;
  }

  .head {
    transform-origin: 84px 84px;
    animation: nod 1.6s ease-in-out infinite alternate;
  }

  svg :global(.eye) {
    transform-box: fill-box;
    transform-origin: center;
    animation: blink 4.2s infinite;
  }

  .walk .leg {
    animation: step 0.6s linear infinite;
  }

  .walk .leg.other {
    animation-delay: -0.3s;
  }

  .walk .tail {
    animation-duration: 0.3s;
  }

  .walk .body {
    animation: bob 0.3s ease-in-out infinite alternate;
  }

  .walk.hop .figure {
    transform-origin: 66px 114px;
    animation: hop 0.6s infinite;
  }

  .walk.hop .leg {
    animation: tuck 0.6s ease-in-out infinite;
  }

  .walk.hop .body {
    animation: none;
  }

  /* A little behind the body, which makes the head feel heavy. */
  .walk .head {
    animation: waddle 0.6s ease-in-out -0.1s infinite alternate;
  }

  /* The foot pushes back along the ground, then lifts and swings forward. */
  @keyframes step {
    0%,
    100% {
      transform: translate(2.5px, 0) rotate(-14deg);
    }

    50% {
      transform: translate(-2.5px, 0) rotate(14deg);
    }

    75% {
      transform: translate(0, -4px) rotate(4deg);
    }
  }

  @keyframes hop {
    0%,
    100% {
      transform: scale(1.04, 0.94);
      animation-timing-function: ease-out;
    }

    45% {
      transform: translateY(-9px) scale(0.98, 1.03);
      animation-timing-function: ease-in;
    }

    85% {
      transform: none;
    }
  }

  @keyframes tuck {
    45% {
      transform: rotate(24deg);
    }
  }

  @keyframes bob {
    to {
      transform: translateY(-2px);
    }
  }

  @keyframes waddle {
    0% {
      transform: rotate(-2.5deg);
    }

    50% {
      transform: translateY(-2.5px);
    }

    100% {
      transform: rotate(2.5deg);
    }
  }

  @keyframes breathe {
    to {
      transform: scaleY(1.03);
    }
  }

  @keyframes nod {
    to {
      transform: translateY(-1.2px);
    }
  }

  @keyframes tail {
    from {
      transform: rotate(-7deg);
    }

    to {
      transform: rotate(9deg);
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
