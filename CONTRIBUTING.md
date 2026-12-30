# Contributing to lumbak

Thanks for your interest in lumbak! Bug reports, ideas, translations and code are all welcome.
This guide explains how to report problems, how to get the project running, and what we look
for in a pull request, so your time is well spent.

By contributing you agree that your work is released under the project's licence, the [GNU GPL v3](LICENSE) with
[its terms on credit](NOTICE.md). It stays yours, and you are one of the lumbak contributors.

**Contents**

1. [Reporting bugs](#reporting-bugs)
2. [Suggesting features](#suggesting-features)
3. [Setting up](#setting-up)
4. [How the code is organized](#how-the-code-is-organized)
5. [Guidelines](#guidelines)
6. [Pull requests](#pull-requests)
7. [Use of AI](#use-of-ai)
8. [Versions and releases](#versions-and-releases)

## Reporting bugs

Search the [issues](https://github.com/Joansitoh/lumbak/issues) first: someone may already have
reported it. If so, add what's different about your case instead of a "+1" (use the 👍 reaction
for that).

A good report has:

- **lumbak's version**: it's at the bottom of *Settings → General*.
- **Windows version** (e.g. Windows 11 24H2) and **your monitors**: how many, their scaling and
  refresh rate.
- **Steps to reproduce**, what you expected and what happened instead.
- **A screenshot or a short clip** for anything visual.
- If it's a regression: the last version where it worked.

Two quick checks before reporting:

- **Is it lumbak?** If a third-party app misbehaves (a tray icon's menu, a game, a launcher),
  see whether the same happens with the Windows taskbar. If it does, it's not a lumbak bug.
- **Taskbar gone after a crash?** Run `%LOCALAPPDATA%\lumbak\lumbak.exe --restore-taskbar`
  and include what happened before the crash in your report.
- **Did it fail?** Settings › System › Create a report makes a text file with the log, your PC and your
  options, and no account nor pinned app. Read it and attach it.
## Suggesting features

Open an issue that describes **the problem you want solved**, not only the solution you have
in mind. That makes it easier to find the design that fits lumbak best.

**Please discuss a feature in an issue before writing code for it.** Small fixes can go
straight to a pull request, but new features, new widgets and larger changes need agreement on
the approach first, so nobody's work gets turned down at review.

Things we'll most likely decline:

- Features that keep the CPU busy while nothing on screen changes.
- Options that only make sense for a very small number of people.
- A new dependency for something a few lines of code can do.
- Large refactors or style-only rewrites that weren't discussed first.

New to the project? Issues labeled
[`good first issue`](https://github.com/Joansitoh/lumbak/labels/good%20first%20issue) and
[`help wanted`](https://github.com/Joansitoh/lumbak/labels/help%20wanted) are good places to start.
Leave a comment saying you're on it, so two people don't fix the same thing.

## Setting up

You need Windows 10 or 11 (x64) and [Rust](https://rustup.rs) (MSVC). Nothing else.

```sh
cargo run -p lumbak -- --trial      # the bar, beside your taskbar, touching nothing
cargo test --workspace
pwsh scripts/budget.ps1             # fails if a budget of docs/ARCHITECTURE.md is passed
```

## How the code is organized

| Folder | |
| --- | --- |
| [`app`](app) | `lumbak.exe`: the bar, its panels, Start menus, Alt + Tab and Settings |
| [`crates/compose`](crates/compose) | Drawing and motion on Windows' compositor |
| [`crates/core`](crates/core) | What is decided, with no Windows in it, and its tests |
| [`crates/platform`](crates/platform) | What is asked of Windows |

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) has how it fits together and the budgets it keeps;
[docs/OPTIONS.md](docs/OPTIONS.md) the rule for an option to exist.

## Guidelines

lumbak replaces a part of Windows that is always on screen, so it has to be light and never get
in the way. These rules come from that:

- **Idle means idle.** With nothing moving, lumbak should use 0 % CPU. Redraw only what changed,
  and only while something animates.
- **React to events, don't poll.** Use the OS notification when there is one. If there truly
  isn't, poll as slowly as you can and leave a comment saying why and what would replace it.
- **Never block the loop** with network calls, WinRT calls or heavy icon work. Do it
  on a worker thread and leave word for the loop with a message.
- **Keep changes small and focused.** Fix the cause, not the symptom. Prefer what the standard
  library, Windows or an existing dependency already provides.
- **One source for each setting**: `crates/core/src/program/settings.rs`. An option has to earn its place
  ([docs/OPTIONS.md](docs/OPTIONS.md)).
  Keep it that way.
- **Every string in English and Spanish.** Both strings sit side by side and the `lang` setting
  picks one. Settings' UX rules (where
  an option goes, how to name it) are in [`.claude/skills/lumbak-ux`](.claude/skills/lumbak-ux/SKILL.md).
- **Test the logic you add** (parsing, layout, formatting) with a small unit test next to it.
- **Match the style around you**: naming, comment tone, how errors are handled.

## Pull requests

1. Branch from `main`, and keep each pull request about **one thing**.
2. Run `cargo test --workspace`, and try your change by hand: the bar with
   `--trial`, Settings with `--trial --settings 0` (see [Setting up](#setting-up)).
3. In the description, say **what** changed, **why**, and **how you tested it**. For visual
   changes, add before/after screenshots or a short clip.
4. Review your own diff before asking anyone else to.

CI builds the installer for every pull request. You can download it from the run's artifacts
and try the change on a real install.

Commit messages: a short summary line in the imperative, with the area first
(`Tray: send WM_CONTEXTMENU to old-style icons`), a blank line, then the *why*, including what
you measured or tried when it matters.

Opening a pull request doesn't guarantee it will be merged. Discussing it first in an issue
gives it the best chance.

## Use of AI

You may use AI tools to help you write code, but **you are responsible for every line you
submit** and must understand it well enough to explain it and change it during review.

- Write pull request descriptions and review replies yourself. The reviewers are people and
  want to hear from you. Using a translator is fine.
- If you share AI-generated text (an analysis, a summary), put it in a quote block and say
  that it is AI-generated.
- Pull requests opened by autonomous agents with no human behind them will be closed.

## Versions and releases

- **Versions** follow [SemVer](https://semver.org): `major.minor.patch`, and `-nightly.build` on a
  nightly. `0.5.0-nightly.356` is the 356th commit, on the way to `0.5.0`, which comes after all of
  its nightlies.
- **Nightly builds.** Every push to `main` builds the installer and publishes it as a GitHub
  pre-release.
- **Stable releases** are published by hand: *Actions → Build installer → Run workflow*, choose
  `main` or the tag of the nightly you tested, and tick *Publish a stable release*. It's built
  again with its own version, so don't untick *Set as a pre-release* on a nightly.
- **The next version** is worked out by CI: after `0.5.0` come the `0.5.1` nightlies. To jump to a
  new minor or major, change the version in `Cargo.toml`. Each version has its own section at the top of
  `CHANGELOG.md`, which the *What's new* window shows once after an update, under the highlights
  in `app/src/bar/sheet/latest.rs`: change those too. A nightly shows there what is under
  `## Unreleased`, the lines since the nightly each person had first.
- **How many are kept.** The 7 newest nightlies and the 3 newest stable releases. A new one of
  each kind deletes the oldest of its own kind, never of the other.
- **Release notes** come from [`CHANGELOG.md`](CHANGELOG.md), in English. A change people will
  notice adds its line there, in the same commit, under *Unreleased* (it takes the version when that ships) and *New*,
  *Improved* or *Fixed*: one sentence on what they can do now or what no longer goes wrong, not how it's done.
  One that answers an issue ends with its number, `(#12)`.
  Changes nobody notices (docs, refactors, tests) add none. A nightly lists the lines since the
  build before it; a stable release, all since the last stable one.
- **Updates.** Settings checks GitHub Releases when it opens and shows an *Update available*
  card in the sidebar, and installs it in one click. In *Settings → General* you choose between
  all updates (the default) and stable releases only.

## Be kind

Assume good intent, be patient with newcomers, and keep discussions about the work. Thank you
for helping make lumbak better!
