<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import SpeechBubble from "$lib/components/overlay/SpeechBubble.svelte";
  import { MAX_PAUSE_MS, RESUME_MS, TRANSITION_MS } from "$lib/config";
  import { pets } from "@nudge-paw/pets";
  import { wait } from "$lib/utils";

  type Phase = "offstage" | "out" | "leaving";

  let reminder = $state<api.Reminder | null>(null);
  let phase = $state<Phase>("offstage");
  let hovered = $state(false);
  let bubble = $state<HTMLElement>();
  let animal = $state<HTMLElement>();
  let motion = $state<api.Motion>({ facesLeft: false, resting: false });

  const Pet = $derived(reminder && pets[reminder.pet].component);

  async function show(next: api.Reminder) {
    reminder = next;
    phase = "offstage";
    await api.setSolid([]);
    hovered = false;
    motion = { facesLeft: false, resting: false };
    pointer = null;
    clearTimeout(resumeTimer);
    await wait(50);
    phase = "out";
    await wait(TRANSITION_MS);
    await api.setSolid(
      [bubble, animal].flatMap((element) => {
        if (!element) return [];
        const { x, y, width, height } = element.getBoundingClientRect();
        return [{ x, y, width, height }];
      }),
    );
    await api.walk();
    phase = "leaving";
    await api.setSolid([]);
    await wait(TRANSITION_MS);
    reminder = null;
  }

  let running = false;
  let added = false;

  /** Shows reminders until none are left. */
  async function run() {
    added = true;
    if (running) return;
    running = true;
    try {
      while (added) {
        added = false;
        let next: api.Reminder | null;
        while ((next = await api.nextReminder())) await show(next);
      }
    } finally {
      running = false;
    }
  }

  let resumeTimer: ReturnType<typeof setTimeout> | undefined;
  let pointer: { x: number; y: number } | null = null;

  function pause(value: boolean) {
    clearTimeout(resumeTimer);
    // Leave events can get lost, and nobody may be at the computer: always
    // walk on eventually.
    if (value) resumeTimer = setTimeout(() => pause(false), MAX_PAUSE_MS);
    if (hovered === value) return;
    hovered = value;
    void api.setPaused(value);
  }

  /** Only a moving mouse pauses, not a parked one the pet walks under. */
  function pointerMoved({ screenX: x, screenY: y }: MouseEvent) {
    const moved = pointer && (pointer.x !== x || pointer.y !== y);
    pointer = { x, y };
    if (moved) pause(true);
  }

  onMount(() => {
    const listening = Promise.all([
      listen("reminder-added", run),
      listen<api.Motion>("motion", ({ payload }) => (motion = payload)),
    ]);
    void listening.then(run);
    return () =>
      void listening.then((stops) => stops.forEach((stop) => stop()));
  });
</script>

<div class="h-screen overflow-hidden select-none">
  {#if reminder}<div class="repaint"></div>{/if}
  {#if reminder && Pet}
    <!-- Hovering only pauses the walk; every action has its own button. -->
    <div
      class="stage {phase} flex h-full flex-col items-center justify-end"
      role="alert"
      onmousemove={pointerMoved}
      onmouseleave={() => {
        clearTimeout(resumeTimer);
        resumeTimer = setTimeout(() => pause(false), RESUME_MS);
      }}
    >
      <SpeechBubble event={reminder.event} bind:element={bubble} />
      <div
        bind:this={animal}
        class={[
          "w-32 transition-transform duration-200",
          { "-scale-x-100": motion.facesLeft },
        ]}
      >
        <Pet
          pose={hovered || motion.resting || phase === "leaving"
            ? "idle"
            : "walk"}
          outfit={reminder.outfit}
        />
      </div>
    </div>
  {/if}
</div>

<style>
  /*
   * Without its DMABUF renderer, WebKitGTK shows only the part of a frame that
   * changed, so the still speech bubble vanishes. A full-size layer that never
   * stops changing, too faint to see, makes it draw everything every time.
   */
  .repaint {
    position: fixed;
    inset: 0;
    pointer-events: none;
    animation: repaint 1s linear infinite alternate;
  }

  @keyframes repaint {
    from {
      background: rgb(0 0 0 / 0.4%);
    }

    to {
      background: rgb(255 255 255 / 0.8%);
    }
  }

  .stage {
    transition:
      transform 600ms cubic-bezier(0.3, 1.4, 0.6, 1),
      opacity 300ms;
  }

  /* Below the edge of the screen, to pop up from there. */
  .offstage {
    transform: translateY(100%);
    transition: none;
  }

  .leaving {
    opacity: 0;
  }
</style>
