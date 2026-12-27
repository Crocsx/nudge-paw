<!-- Strolls and rests above the taskbar, like the app does on a real desktop. -->
<script lang="ts">
  import { pets } from "@nudge-paw/pets";
  import { onMount } from "svelte";
  import { prefersReducedMotion } from "svelte/motion";
  import { REST_MS, STROLL, WALK_SPEED } from "$lib/config";
  import { pet } from "$lib/pet.svelte";
  import { between, clamp } from "$lib/utils";

  let walker = $state<HTMLElement>();
  let x = $state(0);
  let facesLeft = $state(false);
  let resting = $state(true);
  let hovered = $state(false);
  let ready = $state(false);

  const Pet = $derived(pets[pet.id].component);
  const still = $derived(resting || hovered || prefersReducedMotion.current);

  onMount(() => {
    const room = () => window.innerWidth - (walker?.offsetWidth ?? 0);
    let target = 0;
    let restUntil = performance.now() + 2500;
    let last = performance.now();
    let frame = 0;

    function step(now: number) {
      frame = requestAnimationFrame(step);
      const seconds = Math.min((now - last) / 1000, 0.1);
      last = now;
      x = clamp(x, 0, room());
      if (hovered || !pet.out || prefersReducedMotion.current) return;
      if (resting) {
        if (now < restUntil) return;
        const distance = between(STROLL);
        const left =
          x + distance > room() || (x > distance && Math.random() < 0.5);
        target = clamp(x + (left ? -distance : distance), 0, room());
        facesLeft = target < x;
        resting = false;
      }
      const left = target - x;
      x += clamp(left, -WALK_SPEED * seconds, WALK_SPEED * seconds);
      if (Math.abs(left) < 1) {
        resting = true;
        restUntil = now + between(REST_MS);
      }
    }

    x = room() * 0.62;
    ready = true;
    frame = requestAnimationFrame(step);
    return () => cancelAnimationFrame(frame);
  });
</script>

<div
  class={["walker", { away: !pet.out || !ready }]}
  style:transform="translateX({x}px)"
  bind:this={walker}
  inert={!pet.out}
>
  <div
    class="peek"
    role="group"
    aria-label="Example reminder"
    onmouseenter={() => (hovered = true)}
    onmouseleave={() => (hovered = false)}
  >
    <div class="bubble">
      <button
        class="dismiss"
        aria-label="Dismiss the pet"
        onclick={() => {
          hovered = false;
          pet.out = false;
        }}
      >
        ✕
      </button>
      <p class="font-bold">Weekly sync</p>
      <p class="text-sm">in 5 min</p>
    </div>
    <div class={["pet", { "-scale-x-100": facesLeft }]}>
      <Pet pose={still ? "idle" : "walk"} outfit={pet.outfit} />
    </div>
  </div>
</div>

<style>
  .walker {
    position: fixed;
    bottom: var(--taskbar);
    left: 0;
    z-index: 10;
    width: 9.5rem;
    pointer-events: none;
  }

  .peek {
    display: flex;
    flex-direction: column;
    align-items: center;
    transition: transform 600ms cubic-bezier(0.3, 1.4, 0.6, 1);
  }

  .away {
    clip-path: inset(-20rem -20rem 0);
  }

  .away .peek {
    transform: translateY(110%);
  }

  .bubble {
    position: relative;
    width: 100%;
    margin-bottom: 0.6rem;
    padding: 0.5rem 0.8rem;
    border: 2.5px solid var(--color-ink);
    border-radius: 1rem;
    background: white;
    line-height: 1.3;
    pointer-events: auto;
  }

  .bubble::after {
    content: "";
    position: absolute;
    bottom: -0.5rem;
    left: calc(50% - 0.4rem);
    width: 0.8rem;
    height: 0.8rem;
    border: solid var(--color-ink);
    border-width: 0 2.5px 2.5px 0;
    background: white;
    transform: rotate(45deg);
  }

  .dismiss {
    position: absolute;
    top: 0.15rem;
    right: 0.15rem;
    width: 1.75rem;
    height: 1.75rem;
    border-radius: 999px;
    cursor: pointer;
  }

  .dismiss:hover {
    background: var(--color-sky);
  }

  .pet {
    width: 8rem;
    pointer-events: auto;
    transition: scale 200ms;
  }

  @media (width < 40rem) {
    .walker {
      width: 7.5rem;
    }

    .bubble {
      padding: 0.35rem 0.6rem;
      font-size: 0.85rem;
    }

    .pet {
      width: 5.5rem;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .peek {
      transition: none;
    }
  }
</style>
