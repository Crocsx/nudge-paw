<!-- A calico. -->
<script lang="ts">
  import type { PetProps } from ".";
  import Face from "./Face.svelte";
  import Rig from "./Rig.svelte";

  let { pose, outfit }: PetProps = $props();

  const id = $props.id();
  const BODY =
    "M32 80 C30 67 42 62 57 64 C68 66 76 64 84 62 C95 63 97 72 96 82 C96 93 87 96 64 95 C42 97 33 93 32 80 Z";
  const TAIL =
    "M41 86 C25 86 20 72 22 58 C24 47 15 42 13 34 C12 26 21 23 25 30 C29 38 33 46 32 57 C31 67 34 71 43 71";
  const HEAD =
    "M-33 8 C-34 -2 -32 -9 -29 -14 C-29 -21 -28 -28 -26 -33 C-25 -36 -22 -36 -19 -34 C-15 -31 -11 -27 -8 -23.5 C-3 -24.5 6 -24.5 11 -23 C14 -27 18 -31 22 -33.5 C25 -35.5 27 -35 28 -32 C30 -26 30 -20 30 -14 C33 -9 34 -2 33 8 C31 21 18 25.5 0 25.5 C-19 25.5 -31 21 -33 8 Z";
</script>

<Rig
  {pose}
  {outfit}
  legs={{
    near: "#fffaf2",
    far: "#e9dccd",
    width: 5.5,
    length: 16,
    hind: [41, 53],
    front: [81, 92],
  }}
  headAt={{ x: 88, y: 57, scale: 0.94 }}
  tailAt={{ x: 36, y: 78 }}
  anchors={{
    head: "translate(2 -23)",
    face: "translate(5.5 5.5)",
    neck: "translate(-4 23)",
  }}
>
  {#snippet tail()}
    <path d={TAIL} fill="#efa15c" />
    <path
      d="M16 40 C14 37 13 36 13 34 C12 26 21 23 25 30 L28 37 C24 41 20 42 16 40 Z"
      fill="#6f5a52"
      stroke="none"
    />
    <path d={TAIL} fill="none" />
  {/snippet}
  {#snippet body()}
    <clipPath id="{id}-body"><path d={BODY} /></clipPath>
    <path d={BODY} fill="#fffaf2" />
    <g clip-path="url(#{id}-body)" stroke="none">
      <path d="M24 60 H52 C56 74 46 88 26 88 Z" fill="#efa15c" />
      <path d="M58 60 H84 C82 76 66 80 58 70 Z" fill="#6f5a52" />
    </g>
    <path d={BODY} fill="none" />
  {/snippet}
  {#snippet head()}
    <clipPath id="{id}-head"><path d={HEAD} /></clipPath>
    <path d={HEAD} fill="#fffaf2" />
    <g clip-path="url(#{id}-head)" stroke="none">
      <path
        d="M-40 -40 H-3 C0 -26 -2 -14 -11 -7 C-20 -1 -30 -2 -40 2 Z"
        fill="#efa15c"
      />
      <path d="M9 -40 H40 V-4 C30 -3 15 -8 9 -24 Z" fill="#6f5a52" />
      <path
        d="M-23 -17 C-24 -23 -23 -28 -22 -30 C-18 -28 -15 -25 -13 -22 Z M25 -17 C26 -22 25 -27 24 -29 C20 -27 18 -24 16 -21 Z"
        fill="#f6b9ae"
      />
    </g>
    <path d={HEAD} fill="none" />
    <path
      d="M-29 9 L-39 7.5 M-28.5 14 L-38 16 M31 9 L40 7.5 M30 14 L39 16"
      stroke-width="1.5"
    />
    <Face nose="#e58c88" blush="#f9c6b8" eyes="sleepy" />
  {/snippet}
</Rig>
