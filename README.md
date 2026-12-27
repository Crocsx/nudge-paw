<div align="center">

<img src="apps/desktop/src-tauri/icons/128x128@2x.png" width="128" alt="" />

# Nudge Paw

**A little pet that walks across your screen before your next meeting.**

[Download](https://github.com/Crocsx/nudge-paw/releases/latest) ·
[Connect a calendar](#connect-your-calendar) ·
[Contribute](CONTRIBUTING.md)

Windows · Linux

<img src="docs/reminder.png" width="340" alt="A panda in a wizard hat under a speech bubble with the next meeting and a Join button" />

</div>

Notifications are easy to miss. A panda in a wizard hat is not. Nudge Paw sits in
your system tray, watches your calendar, and sends a pet strolling across your
screens shortly before each event.

## Features

- **Hard to miss, easy to dismiss.** The pet stays until you dismiss it, join, or
  the event starts. Point at it and it waits for you.
- **Join in one click.** When the event has a meeting link, the speech bubble has
  a button for it.
- **Only what matters.** All-day, cancelled and declined events are ignored.
- **Six pets.** Cat, dog, bunny, panda, dino and lizard.
- **Outfits to earn.** Every reminder counts as a walk, and walks unlock hats,
  glasses, scarves and stranger things.
- **Quiet when you need it.** Mute it from the tray or the settings.

## Install

Get the [latest release](https://github.com/Crocsx/nudge-paw/releases/latest):

| System        | File                                      |
| ------------- | ----------------------------------------- |
| Windows       | `nudge-paw-windows-setup.exe` (or `.msi`) |
| Debian/Ubuntu | `.deb`                                    |
| Fedora        | `.rpm`                                    |
| Other Linux   | `.AppImage`                               |

The Windows installer is not signed yet, so SmartScreen may warn about it. If you
downloaded it from the page above, choose _More info_ → _Run anyway_.

The settings open on first launch, and later from the tray icon.

## Connect your calendar

**Google Calendar:** choose _Sign in with Google_ in the settings. It covers every
calendar ticked in Google Calendar, private ones included, and is checked every 2
minutes.

- Google may say it has not verified the app. To go on, choose _Advanced_ → _Go to
  Nudge Paw_.
- If your company blocks the app, ask your administrator to allow it, or
  [use your own Google client](docs/google-calendar.md).

**Outlook and Teams:** choose _Sign in with Microsoft_ in the settings. It works
with company and personal accounts, and covers your own calendars but not those
shared with you. It is checked every 2 minutes.

- If your company asks for approval, ask your administrator to allow the app, or
  [use your own Microsoft client](docs/microsoft-calendar.md).

**Most others:** paste the calendar's private iCal link in the
settings. It is checked every 5 minutes, but the calendar service decides how soon
a change shows up in it.

- Outlook (web), if you prefer a link: _Settings_ → _Calendar_ → _Shared calendars_ → _Publish a
  calendar_ → ICS link.
- Google Calendar (web), if you prefer a link: _Settings_ → your calendar →
  _Integrate calendar_ → _Secret address in iCal format_.

TimeTree is not supported, because it closed its API.

## Privacy

- Nudge Paw has no server. It talks only to your calendar services.
- Google and Microsoft access is read-only.
- Links and sign-ins are kept in your system's keyring: Credential Manager on
  Windows, GNOME Keyring or KWallet on Linux.
- Events are only held in memory.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) to run Nudge Paw from source, add a
cosmetic or draw a pet.

## License

[MIT](LICENSE)
