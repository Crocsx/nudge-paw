<script lang="ts">
  import * as api from "./api";

  interface Props {
    status: api.Status;
    /** Runs an action and reports whether it worked. */
    attempt: (action: () => Promise<unknown>) => Promise<boolean>;
  }

  let { status, attempt }: Props = $props();

  let link = $state("");
  let adding = $state(false);
  let clientId = $state("");
  let clientSecret = $state("");
  let connecting = $state(false);

  const google = $derived(status.google);
  const nextEvent = $derived.by(() => {
    if (!status.nextEvent) return "Nothing timed in the next 24 hours";
    const time = new Date(status.nextEvent.start).toLocaleTimeString([], {
      hour: "numeric",
      minute: "2-digit",
    });
    return `Next: ${status.nextEvent.title}, ${time}`;
  });

  async function addFeed(event: SubmitEvent) {
    event.preventDefault();
    adding = true;
    if (await attempt(() => api.addFeed(link))) link = "";
    adding = false;
  }

  async function connect(client: api.GoogleClient | null) {
    connecting = true;
    if (await attempt(() => api.connectGoogle(client))) clientSecret = "";
    connecting = false;
  }

  function connectWithClient(event: SubmitEvent) {
    event.preventDefault();
    void connect({ id: clientId, secret: clientSecret });
  }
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
        <li>
          Anyone with this link can read the calendar, so keep it private.
        </li>
      </ul>
    </details>
  </form>

  {#if !google.connected}
    {#if google.error}
      <p class="text-sm text-red-700 dark:text-red-300">{google.error}</p>
    {/if}
    {#if connecting}
      <div class="flex items-center justify-between gap-4">
        <p>Finish signing in in your browser…</p>
        <button
          class="button-secondary"
          onclick={() => attempt(api.cancelConnect)}
        >
          Cancel
        </button>
      </div>
    {:else}
      {#if google.clientId}
        <button class="button-secondary" onclick={() => connect(null)}>
          Sign in with Google again
        </button>
      {/if}
      <details>
        <summary class="cursor-pointer">
          {google.clientId
            ? "Use another Google client ID"
            : "Or sign in with Google"}
        </summary>
        <form class="mt-3 space-y-3" onsubmit={connectWithClient}>
          <p class="hint">
            Updates faster than a link, but needs your own Google client ID. The
            README explains how to create one.
          </p>
          <label class="block">
            Client ID
            <input
              class="field mt-1"
              autocomplete="off"
              required
              bind:value={clientId}
            />
          </label>
          <label class="block">
            Client secret
            <input
              class="field mt-1"
              type="password"
              autocomplete="off"
              bind:value={clientSecret}
            />
          </label>
          <button class="button-primary">Sign in with Google</button>
        </form>
      </details>
    {/if}
  {/if}
</section>
