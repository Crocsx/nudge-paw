<script lang="ts">
  import type { Cosmetic } from "$lib/pets/cosmetics";
  import { rarity, type Rarity } from "$lib/pets/cosmetics/wardrobe";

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

  const Drawing = $derived(cosmetic.component);
  const [x, y] = $derived(cosmetic.center);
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
    <svg
      class={["w-full overflow-visible", { "opacity-45": locked }]}
      viewBox="{x - 32} {y - 26} 64 52"
      stroke="#54413a"
      stroke-width="2.6"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <Drawing />
    </svg>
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
