<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import { LEAD_MINUTES } from "$lib/config";
  import type { Attempt } from "$lib/types";

  interface Props {
    settings: api.Settings;
    onlead: (minutes: number) => void;
    attempt: Attempt;
  }

  let { settings, attempt, onlead }: Props = $props();

  let autostart = $state(false);

  async function toggleAutostart(input: HTMLInputElement) {
    await attempt(() => api.setAutostart(input.checked));
    autostart = await api.getAutostart();
    input.checked = autostart;
  }

  onMount(() => {
    void attempt(async () => {
      autostart = await api.getAutostart();
    });
  });
</script>

<section class="card space-y-4">
  <h2 class="font-semibold">Reminders</h2>
  <label class="flex items-center justify-between gap-4">
    <span class="shrink-0">Show the pet</span>
    <select
      class="field select max-w-44"
      value={settings.leadMinutes}
      onchange={(e) => onlead(Number(e.currentTarget.value))}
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
