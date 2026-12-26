<!-- A bunny with one floppy ear. -->
<script lang="ts">
  import type { PetProps } from ".";
  import Face from "./Face.svelte";
  import Rig from "./Rig.svelte";

  let { pose, outfit }: PetProps = $props();

  const id = $props.id();
  const BODY =
    "M33 90 C31 69 46 60 61 63 C76 66 96 72 95 91 C95 104 85 108 64 108 C42 108 34 104 33 90 Z";
  const HEAD =
    "M-32 9 C-34 -10 -20 -23 1 -23 C21 -23 34 -10 32 9 C30 21 18 25.5 0 25.5 C-18 25.5 -30 21 -32 9 Z";
</script>

<Rig
  {pose}
  {outfit}
  gait="hop"
  legs={{
    near: "#d9c5bb",
    far: "#b9a196",
    width: 6.5,
    length: 5,
    hind: [50, 60],
    front: [82, 92],
  }}
  headAt={{ x: 85, y: 68, scale: 0.95 }}
  tailAt={{ x: 36, y: 90 }}
  anchors={{
    head: "translate(3 -21)",
    face: "translate(5.5 5.5)",
    neck: "translate(-5 22)",
  }}
>
  {#snippet tail()}
    <path
      transform="translate(5 8)"
      d="M34 76 C31 70 23 70 22 76 C15 76 14 84 19 87 C18 94 27 97 31 92 C38 94 42 80 34 76 Z"
      fill="#fff8f1"
    />
  {/snippet}
  {#snippet body()}
    <clipPath id="{id}-body"><path d={BODY} /></clipPath>
    <path d={BODY} fill="#d9c5bb" />
    <path
      d="M40 110 C46 94 66 102 76 92 C84 84 92 78 104 80 V110 Z"
      clip-path="url(#{id}-body)"
      fill="#fff8f1"
      stroke="none"
    />
    <path d={BODY} fill="none" />
    <path d="M59 88 C57 78 45 77 40 85" fill="none" stroke-width="2" />
  {/snippet}
  {#snippet head()}
    <path
      d="M-23 -12 C-31 -28 -31 -47 -23 -51 C-14 -54 -8 -38 -7 -19 Z"
      fill="#d9c5bb"
    />
    <path
      d="M-20 -19 C-25 -31 -25 -42 -21 -44 C-16 -45 -13 -34 -12 -22 Z"
      fill="#f3b8b3"
      stroke="none"
    />
    <path
      d="M11 -19 C13 -36 22 -45 32 -41 C43 -37 47 -23 42 -15 C39 -11 34 -14 33 -20 C32 -26 29 -27 27 -23 L24 -12 Z"
      fill="#d9c5bb"
    />
    <path
      d="M17 -20 C19 -30 24 -36 30 -34 C25 -32 23 -27 21 -18 Z"
      fill="#f3b8b3"
      stroke="none"
    />
    <clipPath id="{id}-head"><path d={HEAD} /></clipPath>
    <path d={HEAD} fill="#d9c5bb" />
    <path
      d="M2 -30 H9 C8 -14 8 -4 13 3 C22 8 20 22 12 30 H-2 C-10 22 -9 8 -1 3 C4 -4 4 -14 2 -30 Z"
      clip-path="url(#{id}-head)"
      fill="#fff8f1"
      stroke="none"
    />
    <path d={HEAD} fill="none" />
    <Face nose="#e58c88" blush="#f0b3aa" eyes="big" mouth="teeth" />
  {/snippet}
</Rig>
