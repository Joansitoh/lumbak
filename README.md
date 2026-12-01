<div align="center">

<img src="docs/media/banner.svg" alt="lumbak: the Windows taskbar, your way" width="100%">

**Replace the Windows taskbar with one you design:** a floating glass dock, a full-width bar or a
Windows 7 style taskbar, with its own Start menus, tray and widgets. Native, and idle at 0 % CPU.

[![Build installer](https://github.com/Joansitoh/lumbak/actions/workflows/build.yml/badge.svg)](https://github.com/Joansitoh/lumbak/actions/workflows/build.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Windows 10 / 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)

**[Download](https://github.com/Joansitoh/lumbak/releases)** ·
[What you can do](#what-you-can-do) ·
[FAQ](#faq) ·
[Build from source](#build-from-source)

<!-- SHOT hero.png (1920×1080): whole desktop. "Dock" design, Liquid Glass, magnifier on with the
     pointer over an app, now playing and weather in their own bubbles, clock in the tray. -->
<img src="docs/media/shots/hero.png" alt="A floating glass dock with magnified icons and widget bubbles on a Windows desktop" width="100%">

</div>

## What you can do

### Shape and designs

One click applies a **design** (shape, icons, Start and clock together). Then change any piece.

| Design | What you get |
| --- | --- |
| **Windows 7** | Left-aligned Aero style bar, taskbar buttons, classic Start menu, show desktop |
| **Windows 10** / **Windows 11** | Flat edge bar (left or centred) with that look; opens Windows' own Start |
| **Dock** | Centred floating dock with a magnifier |
| **Bar** / **Grid** | Full-width bar with the classic or the grid Start menu |
| **Minimal** | A small floating dock with just the time |

- **Shapes**: centred, full width, or edge to edge like a taskbar; at the bottom or the top.
- **Bubbles** (centred dock): give Start, the tray or widgets their own bubble, or push the bubbles
  to the screen edges.
- Icon size, corner radius, dots or buttons for open apps, show desktop strip.
- **Apps**: pinned and running apps grouped by app, drag to reorder, context menus, window
  thumbnails and **peek**. Magnifier, sliding highlight or Windows 7 glow on hover.

<!-- SHOT templates.png (1600 wide): the bar only, cropped from one screenshot per design (Windows 7,
     Windows 10, Windows 11, Dock, Bar, Grid, Minimal), stacked and labelled. Same wallpaper. -->
<img src="docs/media/shots/templates.png" alt="The seven designs: Windows 7, 10, 11, Dock, Bar, Grid and Minimal" width="100%">

<!-- SHOT previews.png (1280×720): pointer on a thumbnail of an app with 2-3 windows, peek active. -->
<img src="docs/media/shots/previews.png" alt="Window thumbnails over the bar, with one window shown through peek" width="100%">

### Look

- Six styles: **Liquid Glass, Clear, Frosted, Midnight, Black, White**. The glass blurs and tints
  your wallpaper behind the bar.
- Your own **accent colour**, plus tint, opacity, blur, vividness, highlight and edge line.

<!-- SHOT styles.png (1600 wide): the "Dock" design cropped to the bar in the six styles, stacked and
     labelled, over a colourful wallpaper. -->
<img src="docs/media/shots/styles.png" alt="The same dock in the six styles" width="100%">

### Start menu

lumbak draws its own menus. The Start button and the **Win key** open the one you pick, on the
screen with the mouse; Win+E, Win+R and other shortcuts keep working.

- **Windows 7**: pinned and frequent apps, All programs, search, your folders, power options.
- **Grid**: a centred panel with search over every app.
- **Full screen**: a large searchable grid.
- Or keep **Windows' own** Start. Windows 8.1 and 10 menus are coming.
- Choose the Start button's icon and colour, or use your own image.

<table>
  <tr>
    <!-- SHOT start-classic.png / start-grid.png / start-full.png: each menu open, cropped to the menu
         plus the bar (full screen: whole monitor). English, no private app names or user picture. -->
    <td width="33%"><img src="docs/media/shots/start-classic.png" alt="Windows 7 style Start menu"></td>
    <td width="33%"><img src="docs/media/shots/start-grid.png" alt="Grid Start menu"></td>
    <td width="33%"><img src="docs/media/shots/start-full.png" alt="Full screen Start menu"></td>
  </tr>
</table>

### Tray

- Every notification area icon. Drag the ones you want onto the bar; the rest stay in a panel.
- Clicks reach the app as usual, tooltips show on hover, and the mouse wheel over the volume icon changes the volume.
- Windows' own icons are yours to set up: on hover, the volume icon shows the Sound panel, the network icon the Network panel (the Wi-Fi and its signal, the address, live speeds, Wi-Fi buttons) and the battery its own (charge, time left, power mode, what drains it), or just a tooltip (the network's names the Wi-Fi and its signal); a click can mute, open Windows' Wi-Fi list, switch Wi-Fi, change the power mode or run anything. The battery shows a bolt while it charges.
- Status icons that only show while they matter: a muted microphone (click to unmute) and **Keep awake** (a cup; click to turn it off).
- Right-click the bar for **Dark mode**, **Show desktop icons** and **Keep awake** (the PC and the screen stay on until you turn it off; the battery icon's click can do it too).
- Two styles: **lumbak** or **Windows 7**.

<!-- SHOT tray.png (800×600): "Windows 7" design, hidden-icons panel open, a few icons pinned, clock
     with date and show desktop strip visible. -->
<img src="docs/media/shots/tray.png" alt="Windows 7 style tray with the hidden icons panel open" width="60%">

### Widgets

| Widget | Shows |
| --- | --- |
| **Clock** | Time and date, calendar, extra time zones |
| **Now playing** | Cover, title, playback buttons and audio waves |
| **Sound** | Volume, microphone, output device and per-app mixer |
| **System** | CPU, GPU, temperatures, memory, disk, network, battery |
| **Battery** | Charge with a bolt while charging, time left or to full, power draw, energy saver, uptime, the programs using the most and Windows' power mode, one click away |
| **Network** | The connection with its Wi-Fi signal, its name or the download speed; on hover the address, live speeds and buttons for Wi-Fi on / off and Windows' Wi-Fi list |
| **Weather** | Current conditions and the next hours |
| **AI usage** | Plan usage or spend: Claude, Codex, Cursor, Antigravity, Anthropic and OpenAI APIs |
| **Display** | Brightness of every screen; contrast, speakers, input, refresh rate and HDR where the monitor supports them |
| **Meetings** | The next meeting with a countdown, today's and tomorrow's agenda, one-click Join (Teams, Meet, Zoom); from Outlook on this PC (classic or new, no sign-in), a calendar link (Microsoft 365, Google, iCloud) or Microsoft 365 |

Put each one on the bar, next to the tray or, on a centred dock, in its own or a shared bubble.
Every widget has its own options and hover panel.

<!-- SHOT widgets.png (1600×700): several widgets in bubbles with one hover panel open (sound mixer or
     system graphs). No real account data in the AI widget. -->
<img src="docs/media/shots/widgets.png" alt="Widgets in glass bubbles with a hover panel open" width="100%">

### Multi-monitor

A bar on every screen or only the main one. Each can list just its own screen's windows (pinned
apps show on all).

### Saved setups

Save your whole configuration (look, shape, Start, tray, widgets, pins) and switch between setups.
Export it to a `.lumbak` file to back it up or share it, and import other people's. The setup you
replace is kept, so you can go back. API keys are never included.

<!-- SHOT settings.png (1280×800): Settings window, Taskbar page with the design cards, English. -->
<img src="docs/media/shots/settings.png" alt="lumbak Settings showing the design cards" width="100%">

Settings are in **English and Spanish**.

## Light on your PC

The dock is native Rust + [Slint](https://slint.dev): no web view, no polling where Windows can
send an event.

| | |
| --- | --- |
| Private memory | ~11 MB |
| CPU, nothing moving | 0 % |
| CPU, all widgets live | ~0.2 % |

<sub>Measured on the maintainer's PC; yours will vary with monitors and widgets. The Settings app
(Tauri) is a separate process that only runs while its window is open.</sub>

## Install

1. Download `lumbak_<version>_x64-setup.exe` from
   [Releases](https://github.com/Joansitoh/lumbak/releases): a stable release, or a nightly
   (marked *Pre-release*) built from every change to `main`.
2. Run it. It installs for your user only, so it needs no admin rights. It isn't code-signed yet:
   see [Windows warns me or Defender removes it](#windows-warns-me-or-defender-removes-it).
3. Open **Settings** from lumbak's tray icon, or by right-clicking the bar, and pick a design.

Settings tells you when a new version is out and installs it in one click. In *Settings → General*
choose stable releases only, or nightlies too.

## FAQ

### Windows warns me, or Defender removes it

The binaries are **not code-signed yet** (signing is pending), so Windows doesn't know the
publisher.

- **SmartScreen** on the installer: *More info → Run anyway*.
- **Microsoft Defender** may quarantine `lumbak.exe` as `Trojan:Win32/Bearfoos.A!ml`. We consider
  this a false positive: `!ml` marks a machine-learning guess, and an unsigned program that starts
  with Windows, hides the taskbar and listens for the Win key looks suspicious to it.

If you downloaded it from [this repo's Releases](https://github.com/Joansitoh/lumbak/releases) and
want to keep it, restore it in *Windows Security → Virus & threat protection → Protection history*.
You can also [report the false positive to Microsoft](https://www.microsoft.com/en-us/wdsi/filesubmission),
or read the code and [build it yourself](#build-from-source).

### Does it modify Windows?

No system files are touched. lumbak hides the taskbar while it runs and brings it back when it
quits. Full-screen games and videos hide the bar.

### My taskbar didn't come back

If lumbak was killed, run:

```
%LOCALAPPDATA%\lumbak\lumbak.exe --restore-taskbar
```

### What goes online?

There are no lumbak accounts and no telemetry. It connects to GitHub to check for updates, to
[Open-Meteo](https://open-meteo.com) for the weather widget, to your AI providers for the AI
usage widget, using the sign-ins already on your PC or API keys kept in Windows' Credential Manager,
and, for the meetings widget, to the calendar links you save (kept in Credential Manager too) or to
Microsoft 365 once you sign in. Its Outlook source reads the Outlook already running on your PC.

## Build from source

You need Windows 10 or 11 (x64), [Rust](https://rustup.rs) (MSVC), [Node.js](https://nodejs.org)
LTS and Tauri's [Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows).

```sh
git clone https://github.com/Joansitoh/lumbak.git
cd lumbak
npm ci
npm run dock        # the dock, without touching your taskbar (--dev-overlay)
npm run settings    # Settings with hot reload
npm run installer   # target/release/bundle/nsis/lumbak_<version>_x64-setup.exe
npm run check       # type-check + tests
npm run new-widget -- <type> "Name" "Nombre"   # scaffold a new widget (see CONTRIBUTING.md)
```

| Folder | What it is |
| --- | --- |
| [`apps/dock`](apps/dock) | The bar, Start menus, tray and widgets: Rust + Slint, software renderer, Win32 windows |
| [`apps/settings`](apps/settings) | Settings: [Tauri](https://tauri.app) + SvelteKit |
| [`crates/core`](crates/core) | Shared backend: windows, taskbar, tray, media, system, weather, AI usage, settings |
| [`installer`](installer) | The NSIS installer |

[docs/architecture.md](docs/architecture.md) (in Spanish) explains how it all works.

## Contributing

Issues and pull requests are welcome: read [CONTRIBUTING.md](CONTRIBUTING.md) first.

## License

[MIT](LICENSE) © Joansitoh and lumbak contributors. You can use, change and share lumbak,
including in your own projects, as long as you keep the copyright notice: credit where it's due.
