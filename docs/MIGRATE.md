# From the old lumbak to this one

Two things: what the old one (v1, 0.5.0) had, brought here; and how the old one takes this one as an update of itself. Both are
built and neither was ever tried for real.

What goes over is decided in `crates/core/src/program/migrate.rs` (only text in, nothing opened); the files are read and written by
`crates/platform/src/program/migrate.rs`; `app/src/program/migrate.rs` is the flag:

| Start | What it does |
|---|---|
| `--migrate` | Brings it, says what went over and what didn't, and ends. With 1 if it was not done: there is no old one, there are settings here already, or the bar is running (it has all of it in its memory, and would save over it) |
| `--trial` with it | Only says what it would bring. It writes nothing, and may be asked with the bar running |
| `--over` with it | Also over settings that are here already |
| `--from <folder>`, `--data <folder>` with it | Other folders than `%APPDATA%\lumbak` and `%LOCALAPPDATA%\lumbak` |

What is said is kinds and how many: never a pin's name, a path or a text of the user's.

**The old folder is only read, until the offer is answered.** Of it, `settings.json` and `state.json`, 16 MB each at most, and the shortcuts
that the pins name (1 MB each, below). Nothing in it is opened, started or followed. A file that is broken or cut short gives what comes before the break; one of an older v1 is read as v1 read it. What
can't be read stays as in a new lumbak.

**What was arranged here already stays**, after what comes: pins and folders are added, not replaced. So do the options the old one has nothing
like, or had as it came.

What the offer calls, all in `platform::migrate`:

- `old_folder()`, and `found(&old, &here)`: whether there is an old lumbak, with its `glimpse` (enough to draw its bar) and its `report`: what is
  other than `here`, the settings there are.
- `bring_onto(&old, &new, &settings, &state)`: writes it over what the bar has in memory, and answers what it has from then on. If it fails
  nothing has changed. (`--migrate` has `bring`, for when no bar runs.)

## When it is asked, and what is deleted

It is asked **at every start until it is answered** (`moved` in `state.toml`), whatever was changed here meanwhile, if there is something to be read in the
old folder. Only the installed copy asks (`placed` in `app/src/run/args.rs`): not one that runs from elsewhere or with `--data`, as the owner's.

| Answer | What happens |
|---|---|
| Bring | It is written here, and **then** the old folder is deleted |
| Start fresh | The old folder is deleted, and nothing comes. The offer says so |
| Closed, or nothing | Nothing is written nor deleted. It is asked at the next start |
| Bring, and it fails | Nothing is deleted, all is as it was, and it is asked at the next start |

**What is deleted** (`platform::migrate::forget`): `%APPDATA%\lumbak` with all that is in it, and nothing else, ever. Any other folder is refused. A link or a
junction goes itself and what it leads to isn't looked at, also if it is that very folder. One that can't be deleted (in use, for more than a second)
stays, the rest goes, and how many stay is said. Not in the recycle bin: there is no way back. What the old one had that isn't brought is lost
with it, also what couldn't be read of a broken file.

**A pin may name a shortcut that v1 made** in `links\` there (a browser's profile). It is copied to `%LOCALAPPDATA%\lumbak\links` before, and the pin names
that one; and so in Start, the folders and the icons' own looks. A pin to anything else of the old folder, or to a shortcut that isn't there any more, doesn't come.

**Never touched**: the keys in Windows' vault, which are the same for both.

With `--fake-moved` it only says how many files and folders would go. `--migrate` deletes nothing; after it nothing is asked, so the old folder stays.

## What goes over

The rule: only what means the same in both.

| The old one's | Here |
|---|---|
| Pins and the order of the bar's icons | `pins`, in that order. Only an app of Windows' list, a file on a drive, or a thing of Windows' own (the bin). One on another PC (`\\...`) is left: drawing its icon would already go and ask there |
| Folders | `folders`, with their names and in their places. One with a single app is that app |
| Start's pins | `start_pins`. With none of its own, Start follows the bar's |
| The tray's icons, on the bar and hidden, in order | `tray_shown`, `tray_hidden`: both name an icon the same way |
| The edge | `position` |
| Floating · floating from side to side, or against the edge | `look`: Islands · Base |
| A Windows 10, 8.1 or 7 bar (against the edge, with that Windows' marks and its tray) | `look`: that one. The Windows 11 one is Base: that look is not offered here yet |
| Hiding by itself; one screen or all; each screen's own windows | `hide_automatically`, `screens`, `apps_by_monitor` |
| A glass that bends what is behind | `islands_glass = "liquid"` |
| The corners, if it floats | `corners`, up to a whole pill (20) |
| The accent, if it was changed | `accent` |
| All the icons' colour and size in their place; one app's own | `icon_*`; `plain_icons` and `icon_looks` |
| Widgets: the PC's load, the AI plans, the peripherals' batteries | `widgets`, with what each tells and how. **With no load widget there, there is none here**, though a new lumbak has it |
| The clock's date and seconds | `clock_date`, `clock_seconds` |
| The order of the bubbles | `order`, with the main pill before the apps |
| Start: Windows' own, or one of lumbak's | `start_menu`: Windows' own · from its tile. With it, its mark, whether it opens in the middle, and the most used. **v1 began with Windows' own**, so who never chose keeps that |
| Its own Alt+Tab, if it was on | `alt_tab` and the rest of its options |
| Windows' banners kept quiet | `quiet_banners` |
| The language, if we speak it; stable versions or all | `language`, `update_channel` |
| The keys for the AI providers | **Nothing to move**: both keep them in Windows' vault under the same names. They are never read here |

## What doesn't

`--migrate` says those that the user had, and why.

- **Here the look decides it**: the icons' size, the bar's thickness, the glass's own colour, the apps to one end, which of
  lumbak's Start menus it was, a Windows look at a side.
- **There is nothing like it here**: the magnifier; the other widgets (weather, agenda, screens, clipboard, commands...); an icon's
  outline, glow, shadow or background of a free colour; the user's own pictures and names for apps; a folder's colour and
  picture; the picture on the Start button; folders to search in; the sizes of Start's tiles; an order for each
  monitor; panels floating on the desktop; lyrics; the notifications' sound; no previews; coming over full-screen apps; leaving
  Win and a number to Windows; the other languages.
- **Not looked at**, so not said either: saved setups (`profiles`), what was started most (`launches.json`), what was picked in the
  search (`search.json`), and what v1 switched off in Windows (its "Debloat", which it gives back itself when it ends).

## How the old one takes an update

### Certain: it is in its source

1. **It asks** GitHub for the 30 newest releases of its repository. A draft doesn't count, nor a pre-release for who has only stable
   ones. It takes the highest `v1.2.3` or `v1.2.3-nightly.45` above its own, **with a file whose name ends in `-setup.exe`**.
   Builds up to 0.4.355 don't understand `-nightly`: they wait for a release.
2. **It downloads** that file, only from that repository's releases, to `%TEMP%\lumbak-update-setup.exe`. It checks the length and the
   SHA-256 that GitHub lists, if it lists one. It checks no signature and nothing inside.
3. **It starts it** as `lumbak-update-setup.exe /S /UPDATE /R /ARGS --updated` and waits. From there on all is that file's doing. If
   it ends with anything but 0 while v1 is still open, v1 says it failed.
4. **Its own installer** (NSIS, for the user, no administrator) then:
   - asks every `lumbak.exe` to close (the bar and its settings), waits 5 s and then kills it; and runs the installed
     `lumbak.exe --restore-taskbar`, which gives back Windows' taskbar, its banners and what "Debloat" switched off;
   - writes `lumbak.exe` and `uninstall.exe` in the folder `HKCU\Software\lumbak\lumbak` says, or `%LOCALAPPDATA%\lumbak`;
   - writes `HKCU\...\Uninstall\lumbak`, and mends the shortcuts there are (`lumbak.lnk` in the Start menu and the desktop);
   - leaves starting with Windows as it was, and starts `lumbak.exe --updated`.
5. **Starting with Windows** is the value `lumbak` under `HKCU\...\Run` (`"<exe>" --autostart`), which is the switch, and a task
   `lumbak (<user>)` that starts it sooner. The task takes itself away if it finds the value gone.
6. **The one-line install** (`install.ps1`) takes the same file with `/S /UPDATE /R`, and then wants `DisplayVersion` in
   `Uninstall\lumbak` to be the new version: if not, it says that it failed, though it hadn't.
7. **Its uninstaller** with `/S` closes every `lumbak.exe`, gives everything back, and deletes its files, shortcuts, entry, value and
   task. The settings stay (nobody ticked the box), and so do the vault's keys. With `/UPDATE` too, the shortcuts and the start
   with Windows stay.

### What this one does then

Its file has to be published as a release's file ending in `-setup.exe`, with a higher version (2.0.0 is). Any name does but
`lumbak.exe`: the old uninstaller ends every process called so, and this one says it and stops. Then, with `/S /UPDATE /R /ARGS --updated`
(`core::install::asked`), it is `--install --quiet`. Opened by hand with the old one installed it does the same, and asks first. In order:

1. As administrator it stops, and if another copy of the new one runs. So it does if the old one's bar runs and can't be uninstalled.
2. It writes itself in `%LOCALAPPDATA%\Programs\lumbak\lumbak.exe.new`. If there is no room, the old one is as it was.
3. A new one that ran there ends.
4. **It runs the old one's `uninstall.exe /S`** and waits, 120 s at most, for **its entry to be gone** and its bar not to run. That uninstaller
   closes the old one, gives back Windows' taskbar, and deletes its files, the shortcuts, the Run value, the task and, the very last, the entry. To
   wait for its exe is not enough: a shortcut, a task or an entry of ours written before that end would go with its own.
5. If the old one didn't start with Windows (no value, or turned off in Windows' Startup apps), this one doesn't either.
6. `.new` becomes `lumbak.exe`, is started with `--take` and is watched for 6 s.
7. The shortcut and the entry are written, with the names the old ones had. It leaves with 0. The task is made by the bar that started.
8. That bar, at its first start, asks about the old settings, which are deleted with the answer (above).

If it fails at 4 nothing of ours stays; at 6 neither, and **the old one is already gone**: Windows' taskbar is what there is.

**What is run.** The path is not taken from the entry: it is `uninstall.exe` in the folder where the old installer puts it (`%LOCALAPPDATA%\lumbak`, or the
one its installer wrote down in `HKCU\Software\lumbak\lumbak`), on a drive, a file and no link; and only if the entry names that same one. It is started
directly, with `/S` and nothing else, not as administrator. If any of that isn't so, nothing is run: the old one's files are left, which is
said (and it leaves with 1), and it no longer starts with Windows (`platform::old::stop_starting`). **That is the only caller of
`stop_starting`**: the old uninstaller does the same by itself (`installer.nsi`, `Section Uninstall`: `DeleteRegValue` of Run and
`schtasks /delete`).

### The names both have

| Name | The old one's | Ours | How they are told apart |
|---|---|---|---|
| `lumbak.exe` | `%LOCALAPPDATA%\lumbak\lumbak.exe` | `%LOCALAPPDATA%\Programs\lumbak\lumbak.exe` | By its path, always. The old uninstaller goes by the name: it runs before ours is in place |
| `%LOCALAPPDATA%\lumbak` | The program; and `lyrics\`, which its uninstaller leaves | The settings (`settings.toml`, `state.toml`...) | No file is called the same. The old uninstaller deletes only its own files, and the folder if it is empty. The lyrics stay |
| `HKCU\...\Uninstall\lumbak` | `"...\uninstall.exe"` | `"...\lumbak.exe" --uninstall` | By that value, `UninstallString` |
| `lumbak.lnk` in the Start menu | Yes, with an id for its notifications | Yes | By the entry: if that is the old one's, so is the shortcut |
| The task `lumbak (<user>)` | Yes, with `--autostart --logon` | Yes, with `--take` | The same |
| `%APPDATA%\lumbak` | Its settings, until the offer is answered | Nothing | |
| Run value `lumbak`, `HKCU\Software\lumbak`, `HKCU\Software\Classes\lumbak` | Yes | Nothing | |
| What lets only one run | `Local\lumbak-dock` | `Local\lumbak` | |
| Windows' classes and messages | `lumbak-...`, `lumbak.tray...` | `lumbak2-...`, `lumbak2.tray...` | Not renamed, for this |
| The vault's keys | `lumbak:<id>` | The same, on purpose | Nobody moves nor deletes them |

What the old one leaves that nobody deletes: the lyrics, the key `HKCU\Software\lumbak\lumbak` with the folder it was in, and Windows' own mark in `StartupApproved`.

### The one-line install has to change with the release

`install.ps1`, which is in the old repository, takes this file as it is (`/S /UPDATE /R`, or `/S /R` on a PC with none), and finds the entry and the version
it looks for. But on a PC with none it then writes the Run value `lumbak` with `--autostart`, which is nothing to us: at the next sign-in it would start a second copy, which
ends if the task's runs, and shows a bar beside Windows' taskbar if the user has turned off starting with Windows. Those lines have to go from it.

### Guessed: to be tried on a PC that isn't the owner's

- That the file, started by v1 and not by the user, brings no SmartScreen warning: v1 doesn't mark what it downloads.
- That an antivirus lets an unsigned exe from the temporary folder start the old uninstaller.
- That the old uninstaller, started by us, is as its script says: that it answers at once with 0, that the entry is the last thing to go, and
  how long it takes (more, if "Debloat" has much to put back).
- That this process goes on when v1, which started it, is closed.
- That Windows keeps showing our notifications as ours: v1's shortcut carries an id of its own (`xyz.lumbak.app`).

## Never tried for real

All of it is tests, with made-up files written from what v1's source says. Not tried: v1's real files, `--migrate` run once,
v1's Run value and its task, and nothing of the update: in the tests Windows' `cmd` is the old uninstaller, and a thread deletes what the real one would.

To try it safely: in Windows Sandbox or a virtual machine, never on a PC whose old lumbak matters. There: install v1 0.5.0, pin something, copy this exe
as `lumbak_2.0.0_x64-setup.exe`, run it first with `--install --trial`, which only says its steps, and then with `/S /UPDATE /R /ARGS --updated`.
