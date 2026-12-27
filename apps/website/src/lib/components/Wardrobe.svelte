<!-- Dresses the pet that walks along the bottom of the page. -->
<script lang="ts">
  import { petList, pets } from "@nudge-paw/pets";
  import CosmeticIcon from "@nudge-paw/pets/CosmeticIcon.svelte";
  import { toggle, wardrobe } from "@nudge-paw/pets/wardrobe";
  import { pet } from "$lib/pet.svelte";

  const Pet = $derived(pets[pet.id].component);
  const items = $derived(wardrobe(pet.id));

  /** Some cosmetics only fit one pet. */
  function pick(id: typeof pet.id) {
    const fitting = new Set(wardrobe(id).map((item) => item.id));
    pet.id = id;
    pet.outfit = pet.outfit.filter((worn) => fitting.has(worn));
    pet.out = true;
  }
</script>

<div class="grid items-start gap-8 lg:grid-cols-[20rem_1fr]">
  <div class="lg:sticky lg:top-8">
    <div class="rounded-3xl bg-white px-10 pt-16 pb-8">
      <Pet pose="walk" outfit={pet.outfit} />
    </div>
    <fieldset class="mt-4 grid grid-cols-3 gap-2">
      <legend class="sr-only">Pet</legend>
      {#each petList as { id, name } (id)}
        <label
          class="cursor-pointer rounded-xl bg-white py-2 text-center font-bold has-checked:bg-ink has-checked:text-white has-focus-visible:outline-3 has-focus-visible:outline-offset-2 has-focus-visible:outline-ink"
        >
          <input
            class="sr-only"
            type="radio"
            name="pet"
            checked={pet.id === id}
            onchange={() => pick(id)}
          />
          {name}
        </label>
      {/each}
    </fieldset>
  </div>

  <ul class="grid grid-cols-3 gap-2 sm:grid-cols-5 xl:grid-cols-6">
    {#each items as item (item.id)}
      <li>
        <button
          class="w-full cursor-pointer rounded-2xl border-3 border-transparent bg-white/70 px-2 pt-3 pb-2 text-center leading-tight hover:bg-white aria-pressed:border-ink aria-pressed:bg-white"
          aria-pressed={pet.outfit.includes(item.id)}
          onclick={() => (pet.outfit = toggle(pet.outfit, item.id))}
        >
          <CosmeticIcon cosmetic={item} />
          <span class="mt-2 block text-sm font-bold">{item.name}</span>
          <span class="text-xs">
            {item.walks ? `${item.walks} walks` : "From the start"}
          </span>
        </button>
      </li>
    {/each}
  </ul>
</div>
