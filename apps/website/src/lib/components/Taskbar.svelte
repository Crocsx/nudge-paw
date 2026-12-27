<script lang="ts">
  import { onMount } from "svelte";
  import { asset, resolve } from "$app/paths";
  import { pet } from "$lib/pet.svelte";

  let time = $state("");

  onMount(() => {
    const tick = () =>
      (time = new Date().toLocaleTimeString([], {
        hour: "numeric",
        minute: "2-digit",
      }));
    tick();
    const timer = setInterval(tick, 1000);
    return () => clearInterval(timer);
  });
</script>

<nav
  class="fixed inset-x-0 bottom-0 z-20 flex h-(--taskbar) items-center gap-1 bg-ink px-2 text-white sm:px-4"
  aria-label="Main"
>
  <a class="task flex items-center gap-2 font-bold" href={resolve("/")}>
    <img class="size-7" src={asset("/favicon.png")} alt="" />
    <span class="max-sm:sr-only">Nudge Paw</span>
  </a>
  <a class="task max-sm:hidden" href="{resolve('/')}#reminder">How it works</a>
  <a class="task max-sm:hidden" href="{resolve('/')}#wardrobe">Dress up</a>
  <a class="task" href="{resolve('/')}#calendars">Calendars</a>
  <a class="task" href="{resolve('/')}#download">Download</a>
  <button
    class="task ml-auto cursor-pointer"
    aria-pressed={pet.out}
    onclick={() => (pet.out = !pet.out)}
  >
    {pet.out ? "Hide pet" : "Call pet"}
  </button>
  <span class="min-w-18 text-right tabular-nums max-sm:hidden">{time}</span>
</nav>

<style>
  .task {
    border-radius: 0.6rem;
    padding: 0.4rem 0.7rem;
    white-space: nowrap;
  }

  .task:hover {
    background: rgb(255 255 255 / 14%);
  }
</style>
