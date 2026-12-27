<script lang="ts">
  import CosmeticIcon from "@nudge-paw/pets/CosmeticIcon.svelte";
  import type { Cosmetic } from "@nudge-paw/pets/cosmetics";
  import { rarity, type Rarity } from "@nudge-paw/pets/wardrobe";

  interface Props {
    cosmetic: Cosmetic;
    worn: boolean;
    locked: boolean;
    /** While it is pointed at or focused. */
    ontry: (on: boolean) => void;
    onclick: () => void;
  }

  let { cosmetic, worn, locked, ontry, onclick }: Props = $props();

  /** Tiles stay light in dark mode, for the dark outlines of the drawings. */
  const TILES: Record<Rarity, string> = {
    common: "bg-stone-200",
    rare: "bg-sky-200",
    epic: "bg-violet-200",
    legendary: "bg-amber-200",
  };
</script>

<button
  class="group cursor-pointer text-center text-xs outline-none aria-disabled:cursor-default"
  aria-pressed={worn}
  aria-disabled={locked && !worn}
  onmouseenter={() => ontry(true)}
  onmouseleave={() => ontry(false)}
  onfocus={() => ontry(true)}
  onblur={() => ontry(false)}
  {onclick}
>
  <span
    class={[
      "relative block rounded-xl border-3 border-transparent p-1.5 group-hover:border-stone-400 group-focus-visible:border-stone-500 group-aria-pressed:border-orange-600",
      TILES[rarity(cosmetic.walks)],
    ]}
  >
    <span class={["block", { "opacity-45": locked }]}>
      <CosmeticIcon {cosmetic} />
    </span>
    {#if locked}
      <span
        class="absolute right-1 bottom-1 rounded-full bg-stone-800 px-1.5 py-0.5 text-[0.65rem] leading-none font-semibold text-white"
      >
        <span class="sr-only">Unlocks at</span>
        {cosmetic.walks}
        <span class="sr-only">walks</span>
      </span>
    {/if}
  </span>
  <span class="mt-1 block leading-tight">{cosmetic.name}</span>
</button>
