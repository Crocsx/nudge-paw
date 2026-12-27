<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import { countdown, formatTime } from "$lib/utils";

  interface Props {
    event: api.CalendarEvent;
    /** To know which part of the window takes the mouse. */
    element?: HTMLElement;
  }

  let { event, element = $bindable() }: Props = $props();

  let now = $state(Date.now());

  onMount(() => {
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });
</script>

<div
  bind:this={element}
  class="relative mb-3 w-72 rounded-2xl border border-stone-200 bg-white px-4 py-3 text-stone-900 shadow-md"
>
  <button
    class="absolute top-2 right-2 size-6 cursor-pointer rounded-full text-stone-500 hover:bg-stone-100 hover:text-stone-900"
    aria-label="Dismiss"
    onclick={api.dismiss}
  >
    ✕
  </button>
  <p class="line-clamp-2 pr-6 leading-snug font-semibold">
    {event.title}
  </p>
  <div class="mt-1 flex items-center justify-between gap-2">
    <p class="text-sm text-stone-600">
      {formatTime(event.start)} · {countdown(event.start, now)}
    </p>
    {#if event.joinUrl}
      <button
        class="cursor-pointer rounded-full bg-orange-700 px-3 py-1 text-sm font-medium text-white hover:bg-orange-800"
        onclick={api.join}
      >
        Join
      </button>
    {/if}
  </div>
  <span
    class="absolute -bottom-2 left-1/2 size-4 -translate-x-1/2 rotate-45 border-r border-b border-stone-200 bg-white"
  ></span>
</div>
