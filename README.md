<div align="center">

# lumbak

**A glass dock for Windows that replaces the taskbar.**

Live glass that bends your wallpaper, a Mac-style magnifier, widgets, and a tray that keeps
every app's icon. Native, light and idle at 0 % CPU.

[![Build installer](https://github.com/Joansitoh/lumbak/actions/workflows/build.yml/badge.svg)](https://github.com/Joansitoh/lumbak/actions/workflows/build.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)

[![Watch the promo video](docs/media/hero.jpg)](docs/media/promo.mp4)

<sub>▶ Click the image to watch the 34-second promo video.</sub>

</div>

## Features

- **Replaces the taskbar.** It hides it while lumbak runs and brings it back when lumbak quits,
  without touching system files. The Win key still opens Start. Full-screen games and videos
  hide the dock.
- **Real glass.** The bubbles refract the wallpaper behind them, with chromatic edges and an
  inner glow. Six styles and your own accent colour.
- **Magnifier**: icons grow under the pointer, as on a Mac.
- **Apps**: pinned and running apps grouped by app, window previews, peek, context menus,
  drag to reorder, pin and unpin.
- **Tray**: every notification-area icon, pin the ones you want on the bar, the rest in a
  panel. Left, right and double click reach the app.
- **Widgets**: clock, now playing (with audio waves), volume, system stats, weather and AI plan
  usage (Claude, Codex, Cursor...). Put them inside the dock, in their own bubbles or in the tray.
- **Multi-monitor**: one dock per screen.
- **Private**: everything stays on your PC. No accounts, no telemetry.

<table>
  <tr>
    <td><img src="docs/media/glass.jpg" alt="Close-up of the glass dock refracting the wallpaper"></td>
    <td><img src="docs/media/magnify.jpg" alt="Icons growing under the pointer"></td>
  </tr>
  <tr>
    <td><img src="docs/media/widgets.jpg" alt="System and clock widgets in their own glass bubbles"></td>
    <td><img src="docs/media/settings.jpg" alt="Settings: glass refraction, chromatic aberration and glow sliders"></td>
  </tr>
</table>

## Install

1. Download `lumbak_<version>_x64-setup.exe` from
   [Releases](https://github.com/Joansitoh/lumbak/releases): the official releases, or a
   nightly (marked *Pre-release*), built from every change to `main`.
2. Run it. It installs for your user only, so it needs no admin rights. The installer isn't
   code-signed yet, so SmartScreen may warn you: choose *More info → Run anyway*.
3. Open **Settings** from lumbak's tray icon, or by right-clicking the dock.
4. Settings tells you when a new version is out and installs it in one click. In
   *Settings → General* you choose whether you get nightlies too or only official releases.

If lumbak is ever killed and the taskbar stays hidden, run
`%LOCALAPPDATA%\lumbak\lumbak.exe --restore-taskbar`.

## How it's built

| Part | What it is |
| --- | --- |
| [`apps/dock`](apps/dock) | The dock: Rust + [Slint](https://slint.dev) with the software renderer, in layered Win32 windows. ~11 MB of RAM. |
| [`apps/settings`](apps/settings) | Settings: [Tauri](https://tauri.app) + SvelteKit, a separate process that only runs while open. |
| [`crates/core`](crates/core) | The backend both share: windows, taskbar, tray, media, volume, system stats, weather, AI usage, settings. |
| [`installer`](installer) | The NSIS installer. |

```sh
npm ci
npm run dock        # the dock, without touching your taskbar (--dev-overlay)
npm run settings    # Settings with hot reload
npm run installer   # target/release/bundle/nsis/lumbak_<version>_x64-setup.exe
npm run check       # type-check + tests
```

You need Rust (MSVC) and Node.js LTS. See [CONTRIBUTING.md](CONTRIBUTING.md) for the full
setup and how to send changes, and [docs/architecture.md](docs/architecture.md) for how it
all works.

## Contributing

Issues and pull requests are welcome: read [CONTRIBUTING.md](CONTRIBUTING.md) first.

## License

[MIT](LICENSE) © Joansitoh and lumbak contributors. You can use, change and share lumbak,
including in your own projects, as long as you keep the copyright notice: credit where it's due.
