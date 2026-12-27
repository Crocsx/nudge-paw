<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import { MUTE_OPTIONS } from "$lib/config";
  import { formatDayTime } from "$lib/utils";
  import type { Attempt } from "$lib/types";

  interface Props {
    settings: api.Settings;
    attempt: Attempt;
  }

  let { settings, attempt }: Props = $props();

  let now = $state(Date.now());

  const mutedUntil = $derived(
    settings.mutedUntil && Date.parse(settings.mutedUntil) > now
      ? formatDayTime(settings.mutedUntil)
      : null,
  );

  onMount(() => {
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });
</script>

<section class="card space-y-3">
  <h2 class="font-semibold">Mute</h2>
  {#if mutedUntil}
    <div class="flex items-center justify-between gap-4">
      <p>Muted until {mutedUntil}</p>
      <button class="button-secondary" onclick={() => attempt(api.unmute)}>
        Unmute
      </button>
    </div>
  {:else}
    <div class="grid grid-cols-2 gap-2">
      {#each MUTE_OPTIONS as { label, minutes } (label)}
        <button
          class="button-secondary"
          onclick={() => attempt(() => api.mute(minutes))}
        >
          {label}
        </button>
      {/each}
    </div>
  {/if}
</section>
