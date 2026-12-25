<script lang="ts">
  import * as api from "./api";

  interface Props {
    status: api.Status;
    /** Runs an action and reports whether it worked. */
    attempt: (action: () => Promise<unknown>) => Promise<boolean>;
  }

  let { status, attempt }: Props = $props();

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

<section class="space-y-4">
  <h2 class="font-semibold">Calendars</h2>

  {#if google.connected}
    <ul class="space-y-3">
      {#if google.connected}
        {@render row(
          google.account ?? "Google Calendar",
          google.error,
          "Disconnect",
          api.disconnectGoogle,
        )}
      {/if}
    </ul>
    <p class="hint">{nextEvent}</p>
  {:else}
    <p class="hint">No calendar yet. Add one to get reminders.</p>
  {/if}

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
            : "Sign in with Google"}
        </summary>
        <form class="mt-3 space-y-3" onsubmit={connectWithClient}>
          <p class="hint">
            This needs your own Google client ID. The README explains how to
            create one.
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
