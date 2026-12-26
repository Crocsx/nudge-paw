<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import * as api from "$lib/api";
  import { pets } from "$lib/pets";

  /** Same length as the transitions in the styles below. */
  const TRANSITION_MS = 900;

  /** How long the pet waits for a mouse that rests on it. */
  const MAX_PAUSE_MS = 8000;

  /** Long enough to move the mouse from the pet to its speech bubble. */
  const RESUME_MS = 600;

  type Phase = "offstage" | "out" | "leaving";

  let reminder = $state<api.Reminder | null>(null);
  let phase = $state<Phase>("offstage");
  let hovered = $state(false);
  let bubble = $state<HTMLElement>();
  let animal = $state<HTMLElement>();
  let motion = $state<api.Motion>({ facesLeft: false, resting: false });
  let now = $state(Date.now());

  const Pet = $derived(reminder && pets[reminder.pet].component);
  const start = $derived(reminder ? new Date(reminder.event.start) : null);
  const clock = $derived(
    start?.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }),
  );
  const countdown = $derived.by(() => {
    const minutes = start ? Math.ceil((start.getTime() - now) / 60_000) : 0;
    return minutes > 0 ? `in ${minutes} min` : "now";
  });

  const wait = (ms: number) =>
    new Promise((resolve) => setTimeout(resolve, ms));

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
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => {
      clearInterval(timer);
      void listening.then((stops) => stops.forEach((stop) => stop()));
    };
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
      <div
        bind:this={bubble}
        class="relative mb-3 w-72 rounded-2xl border border-stone-200 bg-white px-4 py-3 text-stone-900 shadow-md"
      >
        <button
          class="absolute top-2 right-2 size-6 cursor-pointer rounded-full text-stone-500 hover:bg-stone-100 hover:text-stone-900"
          aria-label="Dismiss"
          onclick={api.dismiss}
        >
          ✕
        </button>
        <p class="line-clamp-2 pr-6 leading-snug font-semibold">
          {reminder.event.title}
        </p>
        <div class="mt-1 flex items-center justify-between gap-2">
          <p class="text-sm text-stone-600">{clock} · {countdown}</p>
          {#if reminder.event.joinUrl}
            <button
              class="cursor-pointer rounded-full bg-orange-700 px-3 py-1 text-sm font-medium text-white hover:bg-orange-800"
              onclick={api.join}
            >
              Join
            </button>
          {/if}
        </div>
        <span
          class="absolute -bottom-2 left-1/2 size-4 -translate-x-1/2 rotate-45 border-r border-b border-stone-200 bg-white"
        ></span>
      </div>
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
