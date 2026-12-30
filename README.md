<div align="center">

<img src="docs/media/banner.gif" alt="The lumbak mark, a white bar with two eyes, melts into a taskbar of glass pills; a message opens from one of them to be answered, and everything runs back together into the mark" width="100%">

**Your taskbar, Start menu, tray and notifications, rebuilt: small, fast and yours to change.**

<a href="https://github.com/Joansitoh/lumbak/releases/latest"><img src="docs/media/button-download.svg" alt="Download for Windows" height="48"></a>&nbsp;&nbsp;
<a href="https://buymeacoffee.com/joancabrera"><img src="docs/media/button-coffee.svg" alt="Buy me a coffee" height="48"></a>

[![Latest release](https://img.shields.io/github/v/release/Joansitoh/lumbak?include_prereleases&label=release&color=0078D4)](https://github.com/Joansitoh/lumbak/releases)
[![Build](https://github.com/Joansitoh/lumbak/actions/workflows/build.yml/badge.svg)](https://github.com/Joansitoh/lumbak/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/Joansitoh/lumbak/total?color=2ea44f)](https://github.com/Joansitoh/lumbak/releases)
![Windows 10 | 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)
[![License: GPL v3](https://img.shields.io/badge/license-GPLv3-blue.svg)](LICENSE)
[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/lumbak/)

[**Install**](#install) · [New in 2.3](#new-in-23) · [What it does](#what-it-does) · [FAQ](#faq) · [Security and privacy](#security-and-privacy) · [Build from source](#build-from-source) · [Roadmap](ROADMAP.md)

</div>

## Install

Open **PowerShell** and paste:

```powershell
irm https://raw.githubusercontent.com/Joansitoh/lumbak/main/install.ps1 | iex
```

lumbak installs for your user, with no admin rights, starts, and opens with Windows. Right-click the
bar → **Settings** to make it yours. When there is a new version it tells you, and installs it if you
say so. The same command updates, repairs or uninstalls it.

<details>
<summary>What the command does, and its options</summary>

<br>

It downloads the newest release from this repository's
[Releases](https://github.com/Joansitoh/lumbak/releases) only, checks the installer against the
SHA-256 GitHub lists for it, and runs it silently. If lumbak is already installed it offers to
update, reinstall or uninstall it instead. Read it first if you like: [`install.ps1`](install.ps1).

| Before running it | |
| --- | --- |
| `$env:LUMBAK_STABLE = 1` | The newest stable release instead of the newest nightly |
| `$env:LUMBAK_YES = 1` | No questions: install or update with the defaults |

Every change to `main` is published as a nightly (a *Pre-release*, like `2.1.0-nightly.520`); stable
releases (`2.1.0`) are the tested ones.

</details>

<details>
<summary>Install by hand</summary>

<br>

1. Download `lumbak_<version>_x64-setup.exe` from [Releases](https://github.com/Joansitoh/lumbak/releases).
2. Run it: the file is lumbak itself, and it offers to install. It isn't code-signed yet: on the SmartScreen warning, *More info → Run anyway*
   ([why](#windows-warns-me-or-defender-removes-it)).

</details>

## New in 2.3

<a href="https://www.tiktok.com/@lumbakapp/video/7724792167444516098"><img src="docs/media/film.webp" alt="Moving: the start of the film of lumbak 2.3. The taskbar bends as a band of glass and turns round while the names of what is new go by" width="100%"></a>

<div align="center"><sub><a href="https://www.tiktok.com/@lumbakapp/video/7724792167444516098">Watch the whole film, with sound</a> (one minute)</sub></div>

The Windows Vista look, your passwords edited where you see them, folders in Start that open as a card,
your mail marked, archived or deleted from the taskbar, and seventeen languages. Windows' own Start and search can
rest while you use lumbak's, and give back some 200 MB. All of it is in the [changelog](CHANGELOG.md).

What says *nightly* below came after 2.3.0: the command above installs it already, and the next release will have it.

## What it does

### A taskbar you arrange

Give your icons one color, or each its own. Drop one app on another to make a folder, drag the apps and
the pills to where you want them, and pull a window out of its preview. Calls are there too, to answer and mute.

<img src="docs/media/taskbar.webp" alt="Moving: the taskbar's icons turn to one color and then each to its own, an app is dropped on another and becomes a folder, icons and the clock are dragged to new places, a window is pulled out of its preview, and a call is answered" width="100%">

### One pill for what matters now

What's playing, big when you want it, with the lyrics line by line. Pin the player to the screen and
it stays wherever you put it.

<img src="docs/media/pill.webp" alt="The player open from the taskbar's main pill, with the cover of a song, and beside it the same player with the lyrics, the line being sung in white" width="100%">

Your notifications come out of it too. Answer right there, and it is a pill again. **Win + N** opens it.

<img src="docs/media/notification.webp" alt="A message grown out of the main pill as a card, with a box to type a reply, beside the rest of the taskbar" width="100%">

### Quick settings with room for your day

Sound, network, Bluetooth, power, brightness and the switches you choose, in the order you choose.
**Win + A** opens them; the pencil adds, removes and moves the buttons, and ten themes change how they look.

<img src="docs/media/quick-settings.webp" alt="Moving: the quick settings being edited, with a calculator, notes and a calendar added, and then their themes, one after another" width="100%">

Inside there are notes, a calculator and a calendar. Write “Dentist tomorrow 15:00” and it
goes to its day, with a reminder if you want one.

<img src="docs/media/calendar.webp" alt="The calendar in the quick settings: the month, what there is tomorrow and a to-do list, with a line to write in" width="100%">

### Your mail, in the taskbar

Gmail, iCloud, Yahoo, Fastmail and others, or your own domain. Read a message right there, mark it, archive it or
delete it. A new one tells you, and if it brings a code, you copy it from the notification. Outlook.com and
Microsoft 365 can't be added yet. Windows Hello can lock it all (*nightly*).

<img src="docs/media/mail.webp" alt="Moving: the mail in the quick settings. A message is opened and read, marked as read and deleted, and a new one comes as a notification with its buttons" width="100%">

### Your passwords too

Connect your Bitwarden, or your own Vaultwarden. Search, copy a user, a password or a code, see it all bigger, make a strong
password, and edit or add entries. lumbak is not affiliated with Bitwarden.

<img src="docs/media/passwords.webp" alt="Moving: a password is found by typing part of its name and copied, the panel gets bigger, with folders and the whole entry, and a new password is made" width="100%">

### A Start menu you build

It finds your apps, settings, files and folders as you type. Build it with blocks: your pins, music, the
calendar, a to-do list and more. Drop one app on another for a folder. Or use the one of each Windows look.

<img src="docs/media/start.webp" alt="Moving: a search in the Start menu, with what can be done with the result beside it, and then the menu being built, with the player dragged to the top and a to-do list added" width="100%">

Or begin with a template: each one fills the menu its own way, and you can make it any size.

<img src="docs/media/start-templates.webp" alt="Moving: the Start menu goes from one template to another, a column, one for music, one for work, a launcher and a dashboard, and changes its size with each" width="100%">

### Four kinds of Alt + Tab

A carousel, live pictures, icons or a list. Type to find a window; Delete or its X closes it.

<img src="docs/media/alt-tab.webp" alt="Moving: the four kinds of Alt + Tab, a carousel in depth, rows of windows, icons and a list, and a window found by typing its name" width="100%">

### The look you like

Islands and Base are lumbak's own. Windows 10, 8.1, 7 and Vista come with their own Start menu, tray and panels.
macOS is a Dock at the bottom and a menu bar at the top (*nightly*). There are icon packs to go with them (*nightly*).
Your color, your accent, your corners, and glass or **liquid glass**: its edges bend what is behind,
split its colors and glow with them.

<img src="docs/media/looks.webp" alt="Six looks of the taskbar, one under another: Islands, Base, Windows 10, Windows 8.1, Windows 7 and Windows Vista" width="100%">

### And the rest

- **Apps**: live previews with each window's volume, and your own icons. Drag something onto the bar to
  pin it.
- **Widgets**: system load, AI usage, calls, and your peripherals' battery.
- **Task view**: Win + Tab shows every window and all your desktops, and finds a window by its name.
- **Any edge** (*nightly*): take the clock, the tray or a widget to another edge of the screen, or make a second bar there.
- **Performance mode** (*nightly*): short and simple animations, and memory given back at rest.
- **Lumbi** (alpha): tell your PC what to do, in writing or out loud. Off until you turn it on.
- **Languages**: seventeen. English, Spanish, Catalan, French, German, Italian, Portuguese, Dutch, Polish, Czech,
  Russian, Ukrainian, Turkish, Japanese, Korean and Chinese, simplified and traditional. Most are a first
  translation: [tell us what sounds wrong](https://github.com/Joansitoh/lumbak/issues), or [add yours](docs/LANGUAGES.md).

Some designs, widgets and options of lumbak 0.5 are not in this version yet.

## Light on your PC

One file, drawn by Windows' own compositor, with no UI toolkit and nothing to install beside it.

| The program | Private memory | Processor, nothing moving |
| :---: | :---: | :---: |
| 8 MB | ~14 to 50 MB | ~0 % |

<sub>Measured on the maintainer's PC: the least with one monitor, the most with two and in daily use. [`scripts/budget.ps1`](scripts/budget.ps1) checks that they stay low.</sub>

## FAQ

<details>
<summary><b>Does it change Windows?</b></summary>

<br>

No system files are touched. lumbak hides the taskbar while it runs and brings it back when it
quits; full-screen games and videos hide the bar. With lumbak's banners on, it turns off Windows'
own banners per app (notifications still reach the notification center) and turns them back on
when you go back. Starting with Windows adds a scheduled task for your user; uninstalling
removes it.

</details>

<details>
<summary><b>My taskbar didn't come back</b></summary>

<br>

If lumbak was killed, run:

```
%LOCALAPPDATA%\Programs\lumbak\lumbak.exe --restore
```

</details>

<details id="windows-warns-me-or-defender-removes-it">
<summary><b>Windows warns me, or Defender removes it</b></summary>

<br>

lumbak isn't code-signed yet (see [Code signing](#code-signing)), so Windows doesn't know the
publisher. SmartScreen: *More info → Run anyway*. Microsoft Defender may quarantine `lumbak.exe`
as `Trojan:Win32/Bearfoos.A!ml`: a false positive (`!ml` is a machine-learning guess about an
unsigned program that starts with Windows and listens for the Win key). Restore it in *Windows
Security → Virus & threat protection → Protection history*,
[report it to Microsoft](https://www.microsoft.com/en-us/wdsi/filesubmission), or
[build it yourself](#build-from-source).

</details>

<details>
<summary><b>How do I uninstall it?</b></summary>

<br>

*Settings → Apps → Installed apps → lumbak → Uninstall*, or run the install command again and
choose *Uninstall*. Your taskbar comes back; your settings stay in `%LOCALAPPDATA%\lumbak` in case
you return, unless you tick the box to delete them.

</details>

## Security and privacy

**No accounts, no telemetry.** This is everything lumbak connects to:

| | When, and what for |
| --- | --- |
| **GitHub** | Updates. And, if you ask for it in the settings, the file that lets Lumbi hear you on your own PC |
| **Your AI providers** | The AI usage widget, with the sign-ins their apps keep on your PC, or keys kept in Windows' Credential Manager. Claude's usage is asked of Claude Code itself: lumbak never reads its sign-in |
| **Your mail server** | If you add a mailbox. It reads, and marks, archives or bins only the message you say; and the password stays in the Credential Manager |
| **Your Bitwarden server** | If you connect your vault. It is opened on your PC, and changed only when you press Save or move something yourself; your master password is kept nowhere |
| **The AI you choose for Lumbi** | If you choose one |
| **[jsDelivr](https://www.jsdelivr.com)**, or GitHub | Only when you choose an icon pack in the settings, once for each. It is asked for the pictures and sent nothing |
| **[LRCLIB](https://lrclib.net)** | Only while you look at a song's lyrics. It is sent the song's title, artist and length |

Logitech G HUB and your devices are read on your own PC, never online.

**Built in the open.** Every release is built from this repository by
[GitHub Actions](.github/workflows/build.yml), never on a personal machine.

### Code signing

Free code signing provided by [SignPath.io](https://signpath.io), certificate by
[SignPath Foundation](https://signpath.org), once the project is approved; until then releases
are unsigned. Author, reviewer and approver: [Joansitoh](https://github.com/Joansitoh).

## Build from source

You need Windows 10 or 11 (x64) and [Rust](https://rustup.rs) (MSVC). Nothing else.

```sh
git clone https://github.com/Joansitoh/lumbak.git
cd lumbak
cargo run -p lumbak -- --trial      # the bar, beside your taskbar, touching nothing
cargo test --workspace              # tests
cargo build --release -p lumbak     # target/release/lumbak.exe: the program and its own installer
```

| Folder | |
| --- | --- |
| [`app`](app) | `lumbak.exe`: the bar, its panels, Start menus, Alt + Tab and Settings |
| [`crates/compose`](crates/compose) | Drawing and motion on Windows' compositor |
| [`crates/core`](crates/core) | What is decided, with no Windows in it: settings, layout, keys, updates |
| [`crates/platform`](crates/platform) | What is asked of Windows: windows, tray, notifications, sound, devices |

How it fits together: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). How it installs and updates:
[docs/INSTALL.md](docs/INSTALL.md), [docs/UPDATES.md](docs/UPDATES.md). What's next:
[ROADMAP.md](ROADMAP.md). Want to help? Read [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[GNU GPL v3](LICENSE) © Joansitoh and lumbak contributors. You can use it, change it and share it, giving credit and with your
source code under the same licence: [how](NOTICE.md). [Third-party notices](THIRD-PARTY.md).
