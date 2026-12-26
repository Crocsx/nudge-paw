# Nudge Paw

A cat, dog, bunny, panda, dino or lizard wanders across your screens shortly
before every timed event in your calendar. Runs in the system tray on Linux and
Windows. Built with [Tauri](https://tauri.app), SvelteKit and Tailwind CSS.

- The settings open on first launch, and later from the tray icon.
- All-day, cancelled and declined events are ignored.
- The pet stays until you dismiss it, join, or the event starts. Several events
  at once take turns.
- Point at the pet to make it wait. Its speech bubble has a button to join the
  meeting, when the event has a link, and one to dismiss it.
- Dress your pet up. Every reminder counts as a walk, and walks unlock more
  cosmetics.
- Mute it for a while from the tray or the settings.

## Adding calendars

**By link** (Google, Outlook and most others): paste the calendar's private iCal
link in the settings. The app rereads it every 5 minutes, but the calendar
service decides how soon a change shows up in it.

- Google Calendar on the web: _Settings_ → your calendar → _Integrate calendar_ →
  _Secret address in iCal format_. Work accounts may not offer it.
- Outlook on the web: _Settings_ → _Calendar_ → _Shared calendars_ → _Publish a
  calendar_ → ICS link.

**By signing in with Google**: covers all calendars ticked in Google Calendar and
is checked every 2 minutes. It needs your own OAuth client:

1. Create a project in the [Google Cloud console](https://console.cloud.google.com)
   and enable the **Google Calendar API**.
2. Set up the OAuth consent screen. While it is in _Testing_, add yourself as a
   test user. Google then ends the sign-in every 7 days; publish the app to avoid
   that.
3. Create an OAuth client ID of type **Desktop app**, and enter its ID and secret
   in the settings.

TimeTree closed its API in December 2023, so it cannot be added.

Links and sign-ins are kept in the system keyring (GNOME Keyring or KWallet on
Linux, Credential Manager on Windows). Events are only held in memory.

## Development

Needs [pnpm](https://pnpm.io), Rust and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev      # run
pnpm tauri build    # build installers for the current system
```

Checks: `pnpm lint`, `pnpm lint:css`, `pnpm lint:rust`, `pnpm check`,
`pnpm format:check`, and `cargo test` in `src-tauri`.

| Where                        | What                                          |
| ---------------------------- | --------------------------------------------- |
| `src/routes/+page.svelte`    | Settings                                      |
| `src/routes/overlay/`        | The reminder: speech bubble and pet           |
| `src/lib/pets/`              | The pets                                      |
| `src/lib/pets/cosmetics/`    | What they can wear, and when it unlocks       |
| `src-tauri/src/scheduler.rs` | Reads the calendars and decides when to nudge |
| `src-tauri/src/google.rs`    | Google sign-in and events                     |
| `src-tauri/src/feeds.rs`     | iCal links                                    |
| `src-tauri/src/overlay.rs`   | Moves the reminder window                     |

### Adding a cosmetic

Draw it as a bit of SVG in `src/lib/pets/cosmetics/`, and list it in `index.ts`
there with its slot (head, face or neck) and the number of walks that unlock it.
It is drawn once and fits every pet. Point at a locked one in the settings to try
it on. Test reminders do not count as walks.

### Changing a pet's looks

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
