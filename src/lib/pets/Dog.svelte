<!-- A shiba. -->
<script lang="ts">
  import type { PetProps } from ".";
  import Face from "./Face.svelte";
  import Rig from "./Rig.svelte";

  let { pose, outfit }: PetProps = $props();

  const id = $props.id();
  const BODY =
    "M25 85 C22 67 37 60 56 60 L86 62 C102 64 105 77 104 88 C103 103 92 107 64 107 C36 108 26 101 25 85 Z";
  const HEAD =
    "M-35 10 C-36 0 -33 -8 -29 -13 C-31 -20 -31 -26 -29 -30 C-28 -33 -25 -33 -22 -32 C-17 -30 -13 -27 -10 -23.5 C-4 -25 7 -25 13 -23 C16 -27 20 -30 25 -32 C28 -33 30 -32 31 -29 C32 -24 31 -18 30 -13 C34 -8 36 0 35 10 C33 22 19 26 0 26 C-20 26 -33 22 -35 10 Z";
</script>

<Rig
  {pose}
  {outfit}
  legs={{
    near: "#fdf0dc",
    far: "#dcc3a3",
    width: 8.5,
    length: 9,
    hind: [40, 57],
    front: [80, 97],
  }}
  headAt={{ x: 90, y: 58, scale: 1.06 }}
  tailAt={{ x: 36, y: 78 }}
  anchors={{
    head: "translate(2 -23)",
    face: "translate(5.5 5.5)",
    neck: "translate(-4 23.5)",
  }}
>
  {#snippet tail()}
    <path
      d="M44 88 C28 84 14 76 14 60 C14 47 30 42 37 50 C43 57 36 66 29 62 C30 68 36 70 46 70"
      fill="#e6a25f"
    />
    <path
      d="M16.5 59 C17 50 29 46 34.5 52 C30 52 27 57 28 61 C24 65 18 64 16.5 59 Z"
      fill="#fdf0dc"
      stroke="none"
    />
  {/snippet}
  {#snippet body()}
    <clipPath id="{id}-body"><path d={BODY} /></clipPath>
    <path d={BODY} fill="#e6a25f" />
    <path
      d="M24 110 C40 90 60 100 72 92 C82 84 90 76 104 78 V110 Z"
      clip-path="url(#{id}-body)"
      fill="#fdf0dc"
      stroke="none"
    />
    <path d={BODY} fill="none" />
  {/snippet}
  {#snippet head()}
    <clipPath id="{id}-head"><path d={HEAD} /></clipPath>
    <path d={HEAD} fill="#e6a25f" />
    <g clip-path="url(#{id}-head)" stroke="none">
      <path
        d="M-40 7 C-31 2 -21 7 -13 11 C-7 11 -3 6 0 1 C3 -3 9 -3 12 1 C15 6 18 11 24 11 C28 7 33 3 40 6 V30 H-40 Z"
        fill="#fdf0dc"
      />
      <ellipse
        cx="-10"
        cy="-4.5"
        rx="4"
        ry="2.5"
        fill="#fdf0dc"
        transform="rotate(-14 -10 -4.5)"
      />
      <ellipse
        cx="21"
        cy="-4.5"
        rx="3.8"
        ry="2.5"
        fill="#fdf0dc"
        transform="rotate(14 21 -4.5)"
      />
      <path
        d="M-24 -17 C-26 -22 -26 -26 -25 -28 C-21 -27 -18 -25 -15 -22 Z M26 -17 C28 -21 28 -25 27 -27 C23 -26 20 -24 18 -21 Z"
        fill="#fbdcc0"
      />
    </g>
    <path d={HEAD} fill="none" />
    <Face nose="#3a2b27" blush="#f5b79f" mouth="tongue" />
  {/snippet}
</Rig>
