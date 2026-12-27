# Contributing to Nudge Paw

Built with [Tauri](https://tauri.app), SvelteKit and Tailwind CSS. Needs
[pnpm](https://pnpm.io), Rust and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm dev            # run the app
pnpm build          # build installers for the current system
pnpm dev:website    # run the website on port 1430
```

Checks: `pnpm lint`, `pnpm lint:css`, `pnpm lint:rust`, `pnpm check`,
`pnpm format:check` and `pnpm test`.

With [mise](https://mise.jdx.dev), `mise run check` runs all of them, and
`mise tasks` lists the rest.

## Google sign-in

Releases have a Google client built in. The release workflow takes it from the
repository secrets `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET`. To build one in
locally, set both as environment variables when running or building. Without them,
the settings ask for [your own client](docs/google-calendar.md).

## Microsoft sign-in

Works the same way, with only `MICROSOFT_CLIENT_ID`. To create that client, follow
[the guide](docs/microsoft-calendar.md) and open it to every account, personal ones
included.

## Where things are

| Where                                     | What                                              |
| ----------------------------------------- | ------------------------------------------------- |
| `apps/desktop/src/routes/`                | The two pages: settings, and the reminder overlay |
| `apps/desktop/src/lib/components/`        | What the pages are made of                        |
| `packages/pets/src/`                      | The pets                                          |
| `packages/pets/src/cosmetics/`            | What they can wear, and when it unlocks           |
| `apps/desktop/src/lib/api.ts`             | Typed calls to the Rust side                      |
| `apps/desktop/src-tauri/src/commands.rs`  | What the settings page and the tray can ask for   |
| `apps/desktop/src-tauri/src/scheduler.rs` | Reads the calendars and decides when to nudge     |
| `apps/desktop/src-tauri/src/oauth/`       | Signing in, and staying signed in                 |
| `apps/desktop/src-tauri/src/google/`      | Google calendars and events                       |
| `apps/desktop/src-tauri/src/microsoft/`   | Outlook and Teams calendars and events            |
| `apps/desktop/src-tauri/src/feeds.rs`     | iCal links                                        |
| `apps/desktop/src-tauri/src/overlay/`     | Moves the reminder window                         |
| `apps/website/`                           | The website: home page and privacy policy         |
| `config.ts`, `config.rs`                  | Fixed values, no logic                            |
| `utils.ts`, `utils.rs`                    | Helpers that know nothing about the app           |

Pets are in a package because the app and the website both draw them.

A push to `main` releases the app when `apps/desktop` or `packages` changed, and
publishes the website when `apps/website` or `packages` changed.

## Adding a cosmetic

Draw it as a bit of SVG in `packages/pets/src/cosmetics/`, and list it in `index.ts`
there with its slot (head, face or neck) and the number of walks that unlock it.
It is drawn once and fits every pet. Point at a locked one in the settings to try
it on. Test reminders do not count as walks.

## Changing a pet's looks

Every pet is one component in `packages/pets/src/`, and nothing else knows how it is
drawn. To use a GIF instead of CSS, put `cat-walk.gif` and `cat-idle.gif` in
`apps/desktop/static/pets/` and replace `Cat.svelte` with:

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
