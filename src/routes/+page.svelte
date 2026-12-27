<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import Calendars from "$lib/components/settings/Calendars.svelte";
  import Mute from "$lib/components/settings/Mute.svelte";
  import PetPicker from "$lib/components/settings/PetPicker.svelte";
  import Reminders from "$lib/components/settings/Reminders.svelte";

  let settings = $state<api.Settings | null>(null);
  let status = $state<api.Status | null>(null);
  let error = $state<string | null>(null);

  async function refresh() {
    [settings, status] = await Promise.all([
      api.getSettings(),
      api.getStatus(),
    ]);
  }

  /** Runs an action and shows what went wrong, if anything. */
  async function attempt(action: () => Promise<unknown>) {
    error = null;
    try {
      await action();
      return true;
    } catch (e) {
      error = String(e);
      return false;
    } finally {
      await refresh();
    }
  }

  const save = (change: Partial<api.Settings>) =>
    attempt(async () => {
      if (!settings) return;
      const { pet, leadMinutes } = { ...settings, ...change };
      await api.savePreferences(pet, leadMinutes);
    });

  onMount(() => {
    void refresh();
    const listening = listen("status-changed", refresh);
    return () => void listening.then((stop) => stop());
  });
</script>

<main
  class="min-h-screen space-y-4 bg-stone-100 p-5 text-stone-900 scheme-light-dark select-none dark:bg-stone-900 dark:text-stone-100"
>
  <header class="flex items-center gap-3 px-1">
    <img class="size-11" src="/favicon.png" alt="" />
    <div>
      <h1 class="text-xl leading-tight font-bold">Nudge Paw</h1>
      <p class="hint">A pet comes by before your next event.</p>
    </div>
  </header>

  {#if error}
    <p
      role="alert"
      class="rounded-lg bg-red-100 p-3 text-sm text-red-900 dark:bg-red-950 dark:text-red-200"
    >
      {error}
    </p>
  {/if}

  {#if settings && status}
    <Calendars {status} {attempt} />

    <PetPicker {settings} {attempt} onpick={(pet) => save({ pet })} />

    <Reminders
      {settings}
      {attempt}
      onlead={(leadMinutes) => save({ leadMinutes })}
    />

    <Mute {settings} {attempt} />
  {/if}
</main>
