<div align="center">

<img src="docs/media/banner.gif" alt="The lumbak mark, a white bar with two eyes, melts into a taskbar of glass pills; a message opens from one of them to be answered, and everything runs back together into the mark" width="100%">

**Your taskbar, Start menu, tray and notifications, rebuilt: small, fast and yours to change.**

lumbak replaces Windows' taskbar, Start menu, tray and notification banners with its own, and
every piece of them is yours to change: how it looks, what's on the bar, what Start finds.

<a href="https://github.com/Joansitoh/lumbak/releases/latest"><img src="docs/media/button-download.svg" alt="Download for Windows" height="48"></a>&nbsp;&nbsp;
<a href="https://buymeacoffee.com/joancabrera"><img src="docs/media/button-coffee.svg" alt="Buy me a coffee" height="48"></a>

[![Latest release](https://img.shields.io/github/v/release/Joansitoh/lumbak?include_prereleases&label=release&color=0078D4)](https://github.com/Joansitoh/lumbak/releases)
[![Build](https://github.com/Joansitoh/lumbak/actions/workflows/build.yml/badge.svg)](https://github.com/Joansitoh/lumbak/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/Joansitoh/lumbak/total?color=2ea44f)](https://github.com/Joansitoh/lumbak/releases)
![Windows 10 | 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/lumbak/)

[**Install**](#install) · [What's in it](#whats-in-it) · [FAQ](#faq) · [Security and privacy](#security-and-privacy) · [Build from source](#build-from-source) · [Roadmap](ROADMAP.md)

</div>

## Install

Open **PowerShell** and paste:

```powershell
irm https://raw.githubusercontent.com/Joansitoh/lumbak/main/install.ps1 | iex
```

That's it: lumbak installs for your user (no admin rights), starts, and opens with Windows. Run
the same command again to update, repair or uninstall it.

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

Then right-click the bar → **Settings** to make it yours. When there is a new version lumbak tells you, and installs it
if you say so.

## What's in it

lumbak 2 is a rewrite from scratch: one file of 6 MB, drawn by Windows' own compositor, with
no UI toolkit and nothing to install beside it.

- **Looks**: Islands (floating pills), Base (one bar against the edge), and Windows 10, 8.1 and 7,
  each with its own Start menu, tray and panels. Your color, your accent, your corners.
- **Liquid glass**: its edges bend the windows behind, split their colors and glow with them.
- **The main pill**: what's playing, with its cover and waves; your notifications, with replies;
  the calendar. Win + N opens it.
- **Quick settings**: sound, network, Bluetooth, power, brightness and the switches you choose,
  in the order you choose, with notes, a calendar, your mail and a calculator inside. Ten themes.
  Win + A opens them.
- **Alt + Tab**: live pictures, a carousel, icons or a list. Type to find a window; Delete or its X closes it.
- **Start**: lumbak's own, which you can build with blocks, or the one of each Windows look. It finds
  your apps, settings, files and folders.
- **Lumbi** (alpha): tell your PC what to do, in writing or out loud. Off until you turn it on.
- **Apps**: pins, folders, live previews with each window's volume, your own icons and colors,
  drag something onto the bar to pin it.
- **Widgets**: system load, AI usage, calls, and your peripherals' battery.
- English and Spanish built in; [more languages](docs/LANGUAGES.md) are a text file.

Some designs, widgets and options of lumbak 0.5 are not in this version yet.

## Light on your PC

| The program | Private memory | Processor, nothing moving |
| :---: | :---: | :---: |
| 6 MB | ~30 MB | ~0 % |

<sub>Measured on the maintainer's PC, one monitor. [`scripts/budget.ps1`](scripts/budget.ps1) checks these on every change.</sub>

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

- **No accounts, no telemetry.** lumbak connects to GitHub (updates), to your AI providers (AI
  usage widget, with the sign-ins their apps keep on your PC, or keys kept in Windows' Credential
  Manager), to your mail server if you add a mailbox (it only reads, and the password stays in the
  Credential Manager), to the AI you choose for Lumbi, if you choose one, and, only while you look at a song's lyrics, to [LRCLIB](https://lrclib.net), which is sent
  its title, artist and length. Logitech G HUB and your devices are read on your own PC, never online.
- **Built in the open.** Every release is built from this repository by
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

[MIT](LICENSE) © Joansitoh and lumbak contributors. [Third-party notices](THIRD-PARTY.md).

