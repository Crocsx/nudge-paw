<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import Calendars from "$lib/Calendars.svelte";
  import PetPicker from "$lib/PetPicker.svelte";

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

    <section class="card space-y-4">
      <h2 class="font-semibold">Reminders</h2>
      <label class="flex items-center justify-between gap-4">
        <span class="shrink-0">Show the pet</span>
        <select
          class="field select max-w-44"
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
          role="switch"
          class="switch"
          checked={autostart}
          onchange={(e) => toggleAutostart(e.currentTarget)}
        />
      </label>
      <button
        class="button-secondary w-full"
        onclick={() => attempt(api.testReminder)}
      >
        Show a test reminder
      </button>
    </section>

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
  {/if}
</main>
