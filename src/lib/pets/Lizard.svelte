<!-- A leopard gecko. -->
<script lang="ts">
  import type { PetProps } from ".";
  import Face from "./Face.svelte";
  import Rig from "./Rig.svelte";

  let { pose, outfit }: PetProps = $props();

  const id = $props.id();
  const BODY =
    "M27 93 C26 80 42 75 58 75 L86 74 C98 75 101 85 100 94 C99 105 88 108 64 108 C40 108 29 105 27 93 Z";
  const TAIL =
    "M44 106 C22 108 7 97 8 79 C9 64 20 53 29 57 C37 61 32 68 28 73 C23 81 31 86 46 83 Z";
  const HEAD =
    "M-35 9 C-38 -3 -32 -13 -22 -17 C-14 -23 -3 -20 4 -17.5 C11 -20 23 -23 30 -15 C37 -10 39 0 36 9 C32 21 18 25 1 25 C-18 25 -32 21 -35 9 Z";
</script>

<Rig
  {pose}
  {outfit}
  legs={{
    near: "#f6d06f",
    far: "#d9ae52",
    width: 6,
    length: 4,
    hind: [37, 50],
    front: [83, 98],
  }}
  headAt={{ x: 89, y: 71, scale: 0.98 }}
  tailAt={{ x: 38, y: 96 }}
  anchors={{
    head: "translate(4 -17)",
    face: "translate(5.5 5.5)",
    neck: "translate(-4 22)",
  }}
>
  {#snippet tail()}
    <clipPath id="{id}-tail"><path d={TAIL} /></clipPath>
    <path d={TAIL} fill="#f6d06f" />
    <path
      d="M12 58 L30 74 M4 78 L24 81 M12 100 L27 86 M30 110 L36 84"
      clip-path="url(#{id}-tail)"
      fill="none"
      stroke="#a5764f"
      stroke-width="5"
    />
    <path d={TAIL} fill="none" />
  {/snippet}
  {#snippet body()}
    <clipPath id="{id}-body"><path d={BODY} /></clipPath>
    <path d={BODY} fill="#f6d06f" />
    <g clip-path="url(#{id}-body)" stroke="none">
      <path d="M30 112 C44 99 66 103 104 96 V112 Z" fill="#fff6e0" />
      <g fill="#a5764f">
        <ellipse cx="38" cy="86" rx="3.4" ry="2.8" />
        <ellipse cx="48" cy="80" rx="3" ry="2.4" />
        <ellipse cx="50" cy="90" rx="2.6" ry="2.2" />
        <ellipse cx="58" cy="83" rx="2.4" ry="2" />
      </g>
    </g>
    <path d={BODY} fill="none" />
  {/snippet}
  {#snippet head()}
    <clipPath id="{id}-head"><path d={HEAD} /></clipPath>
    <path d={HEAD} fill="#f6d06f" />
    <g clip-path="url(#{id}-head)" stroke="none">
      <path
        d="M-40 14 C-24 11 -14 13 5 12 C22 12 30 11 42 13 V30 H-40 Z"
        fill="#fff6e0"
      />
      <g fill="#a5764f">
        <ellipse cx="-26" cy="-4" rx="2.8" ry="2.3" />
        <ellipse cx="-17" cy="-12" rx="3" ry="2.3" />
        <ellipse cx="-5" cy="-9" rx="2.4" ry="2" />
        <ellipse cx="6" cy="-4" rx="2" ry="1.7" />
        <ellipse cx="14" cy="-12" rx="2.6" ry="2.1" />
        <ellipse cx="29" cy="-7" rx="2.6" ry="2.2" />
      </g>
    </g>
    <path d={HEAD} fill="none" />
    <Face nose="#a5764f" blush="#f7b08c" eyes="big" mouth="smile" />
  {/snippet}
</Rig>
