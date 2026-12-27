# Contributing to Nudge Paw

Built with [Tauri](https://tauri.app), SvelteKit and Tailwind CSS. Needs
[pnpm](https://pnpm.io), Rust and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev      # run
pnpm tauri build    # build installers for the current system
```

Checks: `pnpm lint`, `pnpm lint:css`, `pnpm lint:rust`, `pnpm check`,
`pnpm format:check`, and `cargo test` in `src-tauri`.

## Google sign-in

Releases have a Google client built in. The release workflow takes it from the
repository secrets `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET`. To build one in
locally, set both as environment variables when running or building. Without them,
the settings ask for [your own client](docs/google-calendar.md).

## Where things are

| Where                        | What                                              |
| ---------------------------- | ------------------------------------------------- |
| `src/routes/`                | The two pages: settings, and the reminder overlay |
| `src/lib/components/`        | What the pages are made of                        |
| `src/lib/pets/`              | The pets                                          |
| `src/lib/pets/cosmetics/`    | What they can wear, and when it unlocks           |
| `src/lib/api.ts`             | Typed calls to the Rust side                      |
| `src-tauri/src/commands.rs`  | What the settings page and the tray can ask for   |
| `src-tauri/src/scheduler.rs` | Reads the calendars and decides when to nudge     |
| `src-tauri/src/google/`      | Google sign-in and events                         |
| `src-tauri/src/feeds.rs`     | iCal links                                        |
| `src-tauri/src/overlay/`     | Moves the reminder window                         |
| `config.ts`, `config.rs`     | Fixed values, no logic                            |
| `utils.ts`, `utils.rs`       | Helpers that know nothing about the app           |

## Adding a cosmetic

Draw it as a bit of SVG in `src/lib/pets/cosmetics/`, and list it in `index.ts`
there with its slot (head, face or neck) and the number of walks that unlock it.
It is drawn once and fits every pet. Point at a locked one in the settings to try
it on. Test reminders do not count as walks.

## Changing a pet's looks

Every pet is one component in `src/lib/pets/`, and nothing else knows how it is
drawn. To use a GIF instead of CSS, put `cat-walk.gif` and `cat-idle.gif` in
`static/pets/` and replace `Cat.svelte` with:

```svelte
<script lang="ts">
  import type { PetProps } from ".";

  let { pose }: PetProps = $props();
</script>

<img class="w-full" src="/pets/cat-{pose}.gif" alt="" />
```

The animation should face right on a transparent background. MP4 has no
transparency; use GIF, animated WebP or WebM instead. Such a pet does not show
cosmetics unless its component draws them on top.

On Linux the app runs through XWayland, because Wayland does not let apps place
their own windows.
