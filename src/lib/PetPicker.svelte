<!-- Pick a pet and dress it up, with a stage to see the result. -->
<script lang="ts">
  import * as api from "./api";
  import { petList, pets, type PetId } from "./pets";
  import {
    cosmetics,
    rarity,
    toggle,
    wardrobe,
    type CosmeticId,
    type Rarity,
    type Slot,
  } from "./pets/cosmetics";

  interface Props {
    settings: api.Settings;
    /** Runs an action and shows what went wrong, if anything. */
    attempt: (action: () => Promise<unknown>) => Promise<boolean>;
    onpick: (pet: PetId) => void;
  }

  let { settings, attempt, onpick }: Props = $props();

  const SLOTS: { id: Slot; name: string }[] = [
    { id: "head", name: "Head" },
    { id: "face", name: "Face" },
    { id: "neck", name: "Neck" },
  ];

  /** Tiles stay light in dark mode, for the dark outlines of the drawings. */
  const TILES: Record<Rarity, string> = {
    common: "bg-stone-200",
    rare: "bg-sky-200",
    epic: "bg-violet-200",
    legendary: "bg-amber-200",
  };

  let slot = $state<Slot>("head");
  /** Shown on the stage while it is pointed at, even when still locked. */
  let trying = $state<CosmeticId | null>(null);

  const Pet = $derived(pets[settings.pet].component);
  const outfit = $derived(settings.outfits[settings.pet] ?? []);
  const items = $derived(wardrobe(settings.pet));
  const next = $derived(items.find((item) => item.walks > settings.walks));
  const shown = $derived(
    trying && !outfit.includes(trying) ? toggle(outfit, trying) : outfit,
  );
  const tried = $derived(trying && cosmetics[trying]);

  const count = (walks: number) => `${walks} ${walks === 1 ? "walk" : "walks"}`;

  function pick(pet: PetId) {
    trying = null;
    onpick(pet);
  }

  function wear(id: CosmeticId) {
    const worn = outfit.includes(id);
    // What is worn can always come off.
    if (!worn && cosmetics[id].walks > settings.walks) return;
    if (worn) trying = null;
    void attempt(() => api.setOutfit(settings.pet, toggle(outfit, id)));
  }
</script>

<section class="card space-y-4">
  <h2 class="font-semibold">Your pet</h2>

  <div
    class="stage sticky top-2 z-10 overflow-hidden rounded-2xl text-stone-900"
  >
    <p class="absolute top-3 left-4 w-28 text-sm" aria-live="polite">
      {#if tried}
        <span class="block font-semibold">{tried.name}</span>
        <span class="block capitalize">{rarity(tried.walks)}</span>
        {#if tried.walks > settings.walks}
          At {count(tried.walks)}
        {/if}
      {/if}
    </p>
    <div class="mx-auto w-48 pt-12 pb-5">
      <Pet pose="walk" outfit={shown} />
    </div>
  </div>

  <fieldset class="grid grid-cols-3 gap-2">
    <legend class="sr-only">Pet</legend>
    {#each petList as pet (pet.id)}
      <label
        class="flex cursor-pointer items-center justify-center gap-2 rounded-xl border-2 border-stone-200 px-2 py-1.5 has-checked:border-orange-600 has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-orange-600 dark:border-stone-700 dark:has-checked:border-orange-500"
      >
        <input
          class="sr-only"
          type="radio"
          name="pet"
          value={pet.id}
          checked={settings.pet === pet.id}
          onchange={() => pick(pet.id)}
        />
        <span class="w-12"><pet.component pose="idle" outfit={[]} /></span>
        <span class="text-sm font-medium">{pet.name}</span>
      </label>
    {/each}
  </fieldset>

  <div class="space-y-1.5">
    <div class="flex justify-between gap-4 text-sm">
      <span>{count(settings.walks)} so far</span>
      <span class="hint">
        {#if next}
          {next.name} at {next.walks}
        {:else}
          Everything is unlocked
        {/if}
      </span>
    </div>
    <progress
      class="block h-2 w-full"
      aria-label="Walks until the next cosmetic"
      max={next?.walks ?? 1}
      value={next ? settings.walks : 1}
    ></progress>
  </div>

  <fieldset
    class="grid grid-cols-3 rounded-xl bg-stone-200 p-1 dark:bg-stone-900"
  >
    <legend class="sr-only">Kind of cosmetic</legend>
    {#each SLOTS as { id, name } (id)}
      <label
        class="cursor-pointer rounded-lg py-1.5 text-center text-sm font-medium has-checked:bg-white has-checked:shadow-sm has-focus-visible:outline-2 has-focus-visible:outline-orange-600 dark:has-checked:bg-stone-600"
      >
        <input
          class="sr-only"
          type="radio"
          name="slot"
          value={id}
          bind:group={slot}
        />
        {name}
      </label>
    {/each}
  </fieldset>

  <div class="grid grid-cols-4 gap-2">
    {#each items.filter((item) => item.slot === slot) as { id, name, walks, center: [x, y], component: Cosmetic } (id)}
      {@render tile(id, name, walks, x, y, Cosmetic)}
    {/each}
  </div>
</section>

{#snippet tile(
  id: CosmeticId,
  name: string,
  walks: number,
  x: number,
  y: number,
  Cosmetic: (typeof cosmetics)[CosmeticId]["component"],
)}
  <button
    class="group cursor-pointer text-center text-xs outline-none aria-disabled:cursor-default"
    aria-pressed={outfit.includes(id)}
    aria-disabled={walks > settings.walks && !outfit.includes(id)}
    onmouseenter={() => (trying = id)}
    onmouseleave={() => (trying = null)}
    onfocus={() => (trying = id)}
    onblur={() => (trying = null)}
    onclick={() => wear(id)}
  >
    <span
      class={[
        "relative block rounded-xl border-3 border-transparent p-1.5 group-hover:border-stone-400 group-focus-visible:border-stone-500 group-aria-pressed:border-orange-600",
        TILES[rarity(walks)],
      ]}
    >
      <svg
        class={[
          "w-full overflow-visible",
          { "opacity-45": walks > settings.walks },
        ]}
        viewBox="{x - 32} {y - 26} 64 52"
        stroke="#54413a"
        stroke-width="2.6"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
      >
        <Cosmetic />
      </svg>
      {#if walks > settings.walks}
        <span
          class="absolute right-1 bottom-1 rounded-full bg-stone-800 px-1.5 py-0.5 text-[0.65rem] leading-none font-semibold text-white"
        >
          <span class="sr-only">Unlocks at</span>
          {walks}
          <span class="sr-only">walks</span>
        </span>
      {/if}
    </span>
    <span class="mt-1 block leading-tight">{name}</span>
  </button>
{/snippet}

<style>
  /* A wall and a floor. */
  .stage {
    background: linear-gradient(#f6e3c5 78%, #dcb98c 78%);
  }

  progress {
    appearance: none;
    overflow: hidden;
    border: 0;
    border-radius: 999px;
    background: rgb(120 113 108 / 25%);
  }

  progress::-webkit-progress-bar {
    background: transparent;
  }

  progress::-webkit-progress-value {
    border-radius: 999px;
    background: #ea580c;
  }
</style>
