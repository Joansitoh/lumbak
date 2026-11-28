# Contributing to lumbak

Thanks for wanting to help! lumbak is a Windows dock that can replace the taskbar: a native
dock (Rust + [Slint](https://slint.dev)) and a separate Settings app (Tauri + SvelteKit).
This guide covers how to set it up, how the code is laid out, and what a good pull request
looks like.

By contributing you agree that your work is released under the project's [MIT License](LICENSE).

## Before you start

- **Bugs**: open an issue with your Windows version, your monitor setup (count, scaling,
  refresh rate), what you did, what you expected and what happened. Screenshots or a short
  clip help a lot. If the taskbar stays hidden after a crash, run
  `%LOCALAPPDATA%\lumbak\lumbak.exe --restore-taskbar`.
- **Features or big changes**: open an issue first so we can agree on the approach before
  you spend time on it. Small fixes can go straight to a pull request.
- **Third-party apps misbehaving** (a tray icon's menu, a game, a launcher): check first
  whether the same happens with the Windows taskbar. If it does, it is not lumbak.

## Setup

You need Windows 10 or 11 (x64) and:

- [Rust](https://rustup.rs) stable with the MSVC toolchain
- [Node.js](https://nodejs.org) LTS
- The Tauri [Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows)
  (Microsoft C++ Build Tools and WebView2, already present on Windows 11)

```sh
git clone https://github.com/Joansitoh/lumbak.git
cd lumbak
npm ci
```

## Layout

```
apps/
  dock/          the dock (Rust + Slint) → lumbak.exe
    src/         main.rs, app.rs (the loop), platform/ (Win32 + rendering), bar/ (the dock
                 window, magnifier, glass), apps/ (app icons), popups/ (menus, previews),
                 tray.rs, widgets/ (one file per widget)
    ui/          the .slint files, in the same folders
  settings/      the Settings app (Tauri + SvelteKit) → lumbak-settings.exe
    src/lib/     pages/ (General, Dock, Appearance, Widgets), components/ (Switch, Slider...),
                 widgets/<type>/ (each widget's options, defaults and preview)
    src-tauri/   the Tauri window and the commands it calls in core
crates/
  core/          lumbak-core, the backend both apps share (no UI): shell/ (windows, taskbar,
                 tray, run at startup), media/ (now playing, audio levels, volume),
                 sources/ (AI usage, system stats, wallpaper, weather), bus, settings
installer/       the NSIS template, hooks and sidebar image
docs/            architecture.md (how it all works, how to add a widget), installer.md
assets/          logo, promo video sources
```

The Rust crates form one Cargo workspace (one `Cargo.lock`, one `target/`) and npm has one
workspace (`apps/settings`), so every command runs from the repository root. The deep dive,
including **how to add a widget**, is in [docs/architecture.md](docs/architecture.md) (Spanish).

## Running it

| Command | What it does |
| --- | --- |
| `npm run dock` | Builds the dock with the `quick` profile (release speed, no LTO: a small change rebuilds in seconds) and runs it with `--dev-overlay`, which leaves your taskbar alone. |
| `npm run settings` | Runs Settings with hot reload: interface changes show up instantly. |
| `npm run installer` | Builds the dock in release mode, then Settings, and writes `target/release/bundle/nsis/lumbak_<version>_x64-setup.exe`. |
| `npm run check` | Type-checks Settings and runs the core and dock tests. |

Without `--dev-overlay` (`cargo run -p lumbak-dock --profile quick`) the dock runs in shell
mode: it hides the taskbar, reserves the screen edge and hosts the tray. Close it normally
(`taskkill /IM lumbak-dock.exe`, without `/F`) so it can give the taskbar back. Only one
shell-mode dock runs at a time, so quit an installed lumbak first.

The dock and Settings talk through `%APPDATA%\lumbak\settings.json`: change an option in
Settings and the running dock picks it up. Settings only compiles once
`target/release/lumbak-dock.exe` exists (it bundles it), which `npm run installer` takes care of.

## Before opening a pull request

Run `npm run check` (what CI runs, besides building the installer).

And keep to the project's rules:

- **No polling** when the OS has an event for it. If there really is none, leave a
  `ponytail:` comment that names the limit and the way out.
- **Never block the dock's UI thread** (network, WinRT, big icon extraction). Use a worker
  thread and come back with `slint::invoke_from_event_loop` or a bus `Event`.
- **Idle means idle**: 0 % CPU when nothing moves, redraw only what changed and only while
  something animates.
- **Keep it small**: the shortest change that fixes the cause, no speculative abstractions,
  no new dependency for what a few lines do.
- **Settings and dock stay in sync**: a widget option lives in
  `apps/settings/src/lib/widgets/<type>/index.ts` (defaults + `migrate`) and is parsed again
  in `apps/dock/src/widgets/<type>.rs`. Change both, and migrate old saves instead of breaking them.
- **Both languages**: UI text has English and Spanish (the `i18n.ts` files in Settings; in the
  dock, both strings side by side, picked by the `lang` setting).
- **Test the logic you add** (parsing, layout, formatting) with a small unit test next to it.
- **Visual changes**: attach before/after screenshots to the PR.

## Commits and pull requests

- One topic per pull request. Branch from `main`.
- Commit messages: a short summary line in the imperative ("Tray: send WM_CONTEXTMENU to
  old-style icons"), a blank line, then *why*, with what you measured or tried by hand when
  it matters.
- CI builds the installer for every pull request. Download it from the run's artifacts to try
  the change on a real install.
- Be kind and assume good intent, in issues and in reviews.

## Releases

Maintainers tag `vX.Y.Z` on `main` (after bumping the version in `apps/settings/package.json`,
`apps/settings/src-tauri/tauri.conf.json` and the `Cargo.toml` files). CI then publishes a GitHub Release
with the installer attached.
