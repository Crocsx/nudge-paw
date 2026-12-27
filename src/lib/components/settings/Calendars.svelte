<script lang="ts">
  import * as api from "$lib/api";
  import { formatTime } from "$lib/utils";
  import type { Attempt } from "$lib/types";
  import FeedForm from "./FeedForm.svelte";
  import GoogleSignIn from "./GoogleSignIn.svelte";

  interface Props {
    status: api.Status;
    attempt: Attempt;
  }

  let { status, attempt }: Props = $props();

  const google = $derived(status.google);
  const nextEvent = $derived.by(() => {
    if (!status.nextEvent) return "Nothing timed in the next 24 hours";
    return `Next: ${status.nextEvent.title}, ${formatTime(status.nextEvent.start)}`;
  });
</script>

{#snippet row(
  name: string,
  error: string | null,
  label: string,
  remove: () => Promise<void>,
)}
  <li class="flex items-center justify-between gap-4">
    <div class="min-w-0">
      <p class="truncate">{name}</p>
      {#if error}
        <p class="text-sm text-red-700 dark:text-red-300">{error}</p>
      {/if}
    </div>
    <button class="button-secondary" onclick={() => attempt(remove)}>
      {label}
    </button>
  </li>
{/snippet}

<section class="card space-y-4">
  <h2 class="font-semibold">Calendars</h2>

  {#if google.connected || status.feeds.length}
    <ul class="space-y-3">
      {#if google.connected}
        {@render row(
          google.account ?? "Google Calendar",
          google.error,
          "Disconnect",
          api.disconnectGoogle,
        )}
      {/if}
      {#each status.feeds as feed (feed.id)}
        {@render row(feed.name, feed.error, "Remove", () =>
          api.removeFeed(feed.id),
        )}
      {/each}
    </ul>
    <p class="hint">{nextEvent}</p>
  {:else}
    <p class="hint">No calendar yet. Add one to get reminders.</p>
  {/if}

  {#if !google.connected}
    <GoogleSignIn {google} {attempt} />
  {/if}

  <FeedForm {attempt} />
</section>
