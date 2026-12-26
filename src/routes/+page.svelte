<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import Calendars from "$lib/Calendars.svelte";
  import { petList } from "$lib/pets";

  const LEAD_MINUTES = [0, 1, 2, 5, 10, 15, 30];
  const MUTE_OPTIONS = [
    { label: "30 min", minutes: 30 },
    { label: "1 hour", minutes: 60 },
    { label: "2 hours", minutes: 120 },
    { label: "Until tomorrow", minutes: null },
  ];

  let settings = $state<api.Settings | null>(null);
  let status = $state<api.Status | null>(null);
  let autostart = $state(false);
  let error = $state<string | null>(null);
  let now = $state(Date.now());

  const mutedUntil = $derived.by(() => {
    if (!settings?.mutedUntil) return null;
    const until = new Date(settings.mutedUntil);
    if (until.getTime() <= now) return null;
    return until.toLocaleString([], {
      weekday: "short",
      hour: "numeric",
      minute: "2-digit",
    });
  });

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

  async function toggleAutostart(input: HTMLInputElement) {
    await attempt(() => api.setAutostart(input.checked));
    autostart = await api.getAutostart();
    input.checked = autostart;
  }

  onMount(() => {
    void attempt(async () => {
      autostart = await api.getAutostart();
    });
    const listening = listen("status-changed", refresh);
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => {
      clearInterval(timer);
      void listening.then((stop) => stop());
    };
  });
</script>

<main
  class="min-h-screen space-y-8 bg-stone-50 p-8 text-stone-900 scheme-light-dark dark:bg-stone-900 dark:text-stone-100"
>
  <header>
    <h1 class="text-2xl font-bold">Nudge Paw</h1>
    <p class="text-stone-600 dark:text-stone-400">
      A pet walks by before your next event.
    </p>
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

    <fieldset>
      <legend class="mb-3 font-semibold">Your pet</legend>
      <div class="grid grid-cols-3 gap-3">
        {#each petList as pet (pet.id)}
          <label
            class="cursor-pointer rounded-xl border-2 border-stone-200 p-4 text-center has-checked:border-orange-600 has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-orange-600 dark:border-stone-700 dark:has-checked:border-orange-500"
          >
            <input
              class="sr-only"
              type="radio"
              name="pet"
              value={pet.id}
              checked={settings.pet === pet.id}
              onchange={() => save({ pet: pet.id })}
            />
            <pet.component
              pose={settings.pet === pet.id ? "walk" : "idle"}
              outfit={settings.outfits[pet.id] ?? []}
            />
            <span class="mt-2 block font-medium">{pet.name}</span>
          </label>
        {/each}
      </div>
    </fieldset>

    <section class="space-y-4">
      <h2 class="font-semibold">Reminders</h2>
      <label class="flex items-center justify-between gap-4">
        <span class="shrink-0">Show the pet</span>
        <select
          class="field max-w-44 appearance-none"
          value={settings.leadMinutes}
          onchange={(e) => save({ leadMinutes: Number(e.currentTarget.value) })}
        >
          {#each LEAD_MINUTES as minutes (minutes)}
            <option value={minutes}>
              {minutes ? `${minutes} min before` : "when it starts"}
            </option>
          {/each}
        </select>
      </label>
      <label class="flex items-center justify-between gap-4">
        Start when I log in
        <input
          type="checkbox"
          class="size-5 accent-orange-600"
          checked={autostart}
          onchange={(e) => toggleAutostart(e.currentTarget)}
        />
      </label>
      <button
        class="button-secondary"
        onclick={() => attempt(api.testReminder)}
      >
        Show a test reminder
      </button>
    </section>

    <section class="space-y-3">
      <h2 class="font-semibold">Mute</h2>
      {#if mutedUntil}
        <div class="flex items-center justify-between gap-4">
          <p>Muted until {mutedUntil}</p>
          <button class="button-secondary" onclick={() => attempt(api.unmute)}>
            Unmute
          </button>
        </div>
      {:else}
        <div class="flex flex-wrap gap-2">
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
  {/if}
</main>
