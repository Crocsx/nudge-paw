<script lang="ts">
  import * as api from "$lib/api";
  import type { Attempt } from "$lib/types";

  interface Props {
    attempt: Attempt;
  }

  let { attempt }: Props = $props();

  let link = $state("");
  let adding = $state(false);

  async function addFeed(event: SubmitEvent) {
    event.preventDefault();
    adding = true;
    if (await attempt(() => api.addFeed(link))) link = "";
    adding = false;
  }
</script>

<form class="space-y-2" onsubmit={addFeed}>
  <label class="block" for="link">Add a calendar by link</label>
  <div class="flex gap-2">
    <input
      id="link"
      class="field"
      type="password"
      autocomplete="off"
      placeholder="https://….ics"
      required
      bind:value={link}
    />
    <button class="button-primary" disabled={adding}>
      {adding ? "Adding…" : "Add"}
    </button>
  </div>
  <details class="hint">
    <summary class="cursor-pointer">Where do I find the link?</summary>
    <ul class="mt-2 list-disc space-y-1 pl-5">
      <li>
        Google Calendar (web): Settings, your calendar, Integrate calendar,
        <em>Secret address in iCal format</em>.
      </li>
      <li>
        Outlook (web): Settings, Calendar, Shared calendars,
        <em>Publish a calendar</em>, then copy the ICS link.
      </li>
      <li>Anyone with this link can read the calendar, so keep it private.</li>
    </ul>
  </details>
</form>
