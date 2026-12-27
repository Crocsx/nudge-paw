<script lang="ts">
  import * as api from "$lib/api";
  import type { SERVICES } from "$lib/config";
  import type { Attempt } from "$lib/types";

  interface Props {
    service: (typeof SERVICES)[number];
    status: api.AccountStatus;
    attempt: Attempt;
  }

  let { service, status, attempt }: Props = $props();

  let clientId = $state("");
  let extra = $state("");
  let connecting = $state(false);

  async function connect(client: api.Client | null) {
    connecting = true;
    if (await attempt(() => api.connect(service.id, client))) extra = "";
    connecting = false;
  }

  function connectWithClient(event: SubmitEvent) {
    event.preventDefault();
    void connect({ id: clientId, [service.extra.name]: extra });
  }
</script>

<div class="space-y-2">
  {#if status.error}
    <p class="text-sm text-red-700 dark:text-red-300">{status.error}</p>
  {/if}
  {#if connecting}
    <div class="flex items-center justify-between gap-4">
      <p>Finish signing in to {service.name} in your browser…</p>
      <button
        class="button-secondary"
        onclick={() => attempt(() => api.cancelConnect(service.id))}
      >
        Cancel
      </button>
    </div>
  {:else}
    {#if status.hasClient}
      <button class="button-primary w-full" onclick={() => connect(null)}>
        Sign in with {service.name}
      </button>
    {/if}
    <details class={{ hint: status.hasClient }}>
      <summary class="cursor-pointer">
        {status.hasClient
          ? `Use your own ${service.name} client`
          : `Sign in with ${service.name}`}
      </summary>
      <form class="mt-3 space-y-3" onsubmit={connectWithClient}>
        <p class="hint">
          Needs a client ID from {service.origin}. The README explains how to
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
          {service.extra.label}
          <input
            class="field mt-1"
            type={service.extra.type}
            autocomplete="off"
            bind:value={extra}
          />
        </label>
        <button class="button-primary">Sign in with {service.name}</button>
      </form>
    </details>
  {/if}
</div>
