<!-- A baby stegosaurus. -->
<script lang="ts">
  import type { PetProps } from ".";
  import Face from "./Face.svelte";
  import Rig from "./Rig.svelte";

  let { pose, outfit }: PetProps = $props();

  const id = $props.id();
  const BODY =
    "M30 86 C28 67 44 61 60 62 L86 64 C100 66 101 78 100 88 C100 102 89 107 64 107 C40 107 31 100 30 86 Z";
  const HEAD =
    "M-32 8 C-35 -10 -21 -24 1 -24 C22 -24 35 -11 35 6 C35 20 20 26 2 26 C-18 26 -31 21 -32 8 Z";
</script>

<Rig
  {pose}
  {outfit}
  legs={{
    near: "#9ed0a0",
    far: "#7bb083",
    width: 8,
    length: 8,
    hind: [43, 58],
    front: [81, 95],
  }}
  headAt={{ x: 90, y: 60, scale: 1 }}
  tailAt={{ x: 40, y: 88 }}
  anchors={{
    head: "translate(2 -23)",
    face: "translate(5.5 5.5)",
    neck: "translate(-3 23.5)",
  }}
>
  {#snippet tail()}
    <path
      d="M22 72 C20 63 22 57 25 54 C31 57 35 63 36 73 Z M8 70 C3 67 1 62 1 57 C7 58 11 61 13 66 Z M14 67 C11 62 11 56 13 52 C18 55 21 60 21 66 Z"
      fill="#f4a57c"
    />
    <path
      d="M48 74 C34 76 22 72 13 63 C8 58 4 62 5 68 C8 88 26 103 48 102 Z"
      fill="#9ed0a0"
    />
  {/snippet}
  {#snippet body()}
    <path
      d="M33 74 C30 60 33 51 38 46 C46 50 51 58 52 68 Z M48 66 C46 51 51 41 57 37 C66 42 71 52 71 64 Z"
      fill="#f4a57c"
    />
    <clipPath id="{id}-body"><path d={BODY} /></clipPath>
    <path d={BODY} fill="#9ed0a0" />
    <g clip-path="url(#{id}-body)" stroke="none">
      <path
        d="M36 110 C46 96 64 100 76 92 C86 84 92 78 106 80 V112 H36 Z"
        fill="#fbf3cf"
      />
      <g fill="#7bb083">
        <circle cx="42" cy="79" r="3" />
        <circle cx="51" cy="74" r="2" />
        <circle cx="50" cy="84" r="1.8" />
      </g>
    </g>
    <path d={BODY} fill="none" />
  {/snippet}
  {#snippet head()}
    <path
      d="M-28 0 C-37 -3 -41 -9 -40 -15 C-33 -17 -27 -14 -22 -9 Z M-26 -11 C-33 -17 -33 -26 -30 -30 C-22 -30 -14 -26 -10 -19 Z"
      fill="#f4a57c"
    />
    <clipPath id="{id}-head"><path d={HEAD} /></clipPath>
    <path d={HEAD} fill="#9ed0a0" />
    <g clip-path="url(#{id}-head)" stroke="none">
      <path
        d="M-22 30 C-22 14 -8 8 6 8 C20 8 33 13 38 24 V32 H-22 Z"
        fill="#fbf3cf"
      />
      <g fill="#7bb083">
        <circle cx="-22" cy="-5" r="2.6" />
        <circle cx="-15" cy="-11" r="1.9" />
        <circle cx="27" cy="-8" r="2.2" />
      </g>
    </g>
    <path d={HEAD} fill="none" />
    <g fill="#5f8a68" stroke="none">
      <ellipse cx="3" cy="9.6" rx="1.2" ry="0.9" />
      <ellipse cx="9" cy="9.6" rx="1.2" ry="0.9" />
    </g>
    <Face blush="#f7b7a3" eyes="big" mouth="fang" />
  {/snippet}
</Rig>
