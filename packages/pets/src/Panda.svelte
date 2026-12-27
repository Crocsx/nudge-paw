<script lang="ts">
  import type { PetProps } from ".";
  import Face from "./Face.svelte";
  import Rig from "./Rig.svelte";

  let { pose, outfit }: PetProps = $props();

  const id = $props.id();
  const BODY =
    "M26 85 C24 65 40 59 58 60 L86 62 C101 64 104 77 103 88 C102 103 91 108 64 108 C36 108 27 101 26 85 Z";
  const HEAD =
    "M-35 8 C-37 -12 -21 -24 1 -24 C23 -24 37 -12 35 8 C33 21 19 26 0 26 C-19 26 -33 21 -35 8 Z";
</script>

<Rig
  {pose}
  {outfit}
  legs={{
    near: "#6a5a56",
    far: "#54464a",
    width: 9,
    length: 7,
    hind: [41, 58],
    front: [80, 96],
  }}
  headAt={{ x: 89, y: 59, scale: 1.04 }}
  tailAt={{ x: 32, y: 84 }}
  anchors={{
    head: "translate(1 -23)",
    face: "translate(5.5 5.5)",
    neck: "translate(-4 23.5)",
  }}
>
  {#snippet tail()}
    <path d="M36 74 C27 69 18 75 19 83 C20 91 29 94 37 89 Z" fill="#fffaf2" />
  {/snippet}
  {#snippet body()}
    <clipPath id="{id}-body"><path d={BODY} /></clipPath>
    <path d={BODY} fill="#fffaf2" />
    <path
      d="M66 54 C62 72 66 90 70 112 H108 V54 Z"
      clip-path="url(#{id}-body)"
      fill="#6a5a56"
      stroke="none"
    />
    <path d={BODY} fill="none" />
  {/snippet}
  {#snippet head()}
    <g fill="#6a5a56">
      <path d="M-32 -7 C-41 -14 -38 -29 -27 -30 C-19 -31 -13 -26 -11 -20 Z" />
      <path d="M32 -7 C41 -15 38 -29 28 -30 C20 -31 14 -27 12 -20 Z" />
    </g>
    <path d={HEAD} fill="#fffaf2" />
    <g fill="#6a5a56" stroke="none">
      <ellipse
        cx="-10.5"
        cy="6"
        rx="7.6"
        ry="9"
        transform="rotate(28 -10.5 6)"
      />
      <ellipse
        cx="21.5"
        cy="6"
        rx="7.2"
        ry="9"
        transform="rotate(-28 21.5 6)"
      />
    </g>
    <Face nose="#3a2b27" blush="#f9c6b8" eyes="big" />
  {/snippet}
</Rig>
