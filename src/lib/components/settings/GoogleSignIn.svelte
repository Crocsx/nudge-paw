<script lang="ts">
  import * as api from "$lib/api";
  import type { Attempt } from "$lib/types";

  interface Props {
    google: api.Status["google"];
    attempt: Attempt;
  }

  let { google, attempt }: Props = $props();

  let clientId = $state("");
  let clientSecret = $state("");
  let connecting = $state(false);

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

{#if google.error}
  <p class="text-sm text-red-700 dark:text-red-300">{google.error}</p>
{/if}
{#if connecting}
  <div class="flex items-center justify-between gap-4">
    <p>Finish signing in in your browser…</p>
    <button class="button-secondary" onclick={() => attempt(api.cancelConnect)}>
      Cancel
    </button>
  </div>
{:else}
  {#if google.hasClient}
    <button class="button-primary w-full" onclick={() => connect(null)}>
      Sign in with Google
    </button>
  {/if}
  <details class={{ hint: google.hasClient }}>
    <summary class="cursor-pointer">
      {google.hasClient ? "Use your own Google client" : "Sign in with Google"}
    </summary>
    <form class="mt-3 space-y-3" onsubmit={connectWithClient}>
      <p class="hint">
        Needs a client ID from your own Google Cloud project. The README
        explains how to create one.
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
