# Installing and removing

There is no installer: the program puts itself in its place. One file is downloaded and opened. All of it is for the user
who opens it, never as administrator, and with no network. The names (folder, file, what Windows shows) are in
`crates/core/src/program/names.rs`; what is done and in which order, in `crates/core/src/program/install.rs`; who does it,
`crates/platform/src/program/install.rs`; what is asked, `app/src/program/install.rs`.

| Start | What it does |
|---|---|
| Opened with no flag, from outside its place | Asks: install, update, go back to an older one, or install again, with a box to start with Windows |
| `--install` | The same |
| `--uninstall` | Asks, with a box to delete the settings too, off to begin with. It is what Windows' "Uninstall" runs |
| Either with `--quiet` | Without asking: starting with Windows stays as it was, and the settings stay. It leaves with 0 if all was done |
| Either with `--trial` | Only says on stderr what it would do |
| `/S`, with any of `/UPDATE`, `/R`, `/ARGS --updated` | The same as `--install --quiet`: it is what the old lumbak (v1) starts its updates with. With `--trial`, only says it |
| Either with any other flag | Nothing (it leaves with 2) |
| Any other start | The program, as always. Also with no flag from its place |

## Where each thing is

| What | Where |
|---|---|
| The program | `%LOCALAPPDATA%\Programs\lumbak\lumbak.exe`; for a moment, `.new` and `.old` beside it |
| Shortcut | `lumbak.lnk` in the user's Start menu: the program with `--take` |
| Entry in Installed apps | `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\lumbak` |
| Starting with Windows | The task `lumbak (<user>)`, made by the copy that starts, as its option says |
| Settings | `%LOCALAPPDATA%\lumbak` |
| The helper for administrators' windows, only if it was turned on | `C:\Program Files\lumbak\<the user's SID>\lumbak-admin.exe`, and the task `lumbak helper (<SID>)`. Both are the administrators' to change |

The old lumbak (v1) has some of these names too, and this one takes its place: installing has it uninstalled first, by its own uninstaller. How, which
names are the same, and what becomes of its settings is in `docs/MIGRATE.md`.

The copy that `scripts/live.ps1` puts on the owner's PC is not this one: `%LOCALAPPDATA%\Programs\lumbak2\lumbak2.exe`, with
`--take --data %LOCALAPPDATA%\lumbak2`. Out of the place above, and with data of its own, it neither updates itself, nor makes or deletes a task (the script
mends the one there is), nor offers anything about the old lumbak. While it runs nothing can be installed: "another copy of lumbak is running".

## Installing, and updating by hand

1. The file is written beside the one there is, as `.new`. If it can't be, it is said and nothing has changed.
2. The copy that runs is asked to end, as Quit does, and it (8 s) and its guard (10 s) are waited for. Nobody is killed: if
   one doesn't end, it is said, and the files are as they were.
3. The old lumbak, if it is installed, is uninstalled and waited for.
4. The option to start with Windows is saved, if it was asked; or as off, if the old lumbak didn't.
5. The one there is takes the name `.old`, `.new` takes its place, is started and is watched for 6 s. If it ends, the old one takes its
   name again and is started. (The updater's own way: `platform::update::swap`.) A first one that ends is deleted.
6. The shortcut (not again if the user deleted it), the entry, and `.old` goes.

## Removing

1. The copy that runs ends, as above. If `taskbar.txt` says Windows' taskbar was left hidden, it is given back, and its banners.
   If either can't be, it stops there with nothing deleted.
2. The task and the shortcut.
3. With the box ticked, the files lumbak writes among its settings, each by its name, the sign-ins to Claude that were made from it, what was downloaded for Lumbi to hear, and the folder if nothing else is in it (the old
   lumbak's `lyrics` may be).
4. The entry, and the program and its folder if nothing else is in it.

5. The helper for administrators' windows, if it is there: Windows asks for consent to take it away. If the user says no, and always with `--quiet`,
   it stays and that is said, with its folder. It does nothing without the bar.

If the old lumbak was installed again over this one, the shortcut, the task and the entry are its own, and stay.

A program can't delete its own file while it runs. So the last thing it does is start a copy of itself among Windows'
temporary files, which waits for it and deletes the file and the folder. That copy goes too: Windows deletes it once nobody has it
open, and the last to have it is a `ping` to this same PC that it starts as it ends, three seconds long. (Without it the
copy stays: a program closes its files before Windows lets go of its own.) If anything of that fails, the copy stays there.

What couldn't be done is said, and the rest goes on. A folder that is a link to another place is neither written in nor
emptied. An entry with something under it is not deleted.

## The helper by hand

What it is: `ARCHITECTURE.md`, "Administrators' windows". Started for these, the program must have been given an administrator's rights, or it leaves with 2
having done nothing:

| Start | What it does |
|---|---|
| `--admin-on <SID>` | Takes away what there is, copies itself to the place above and makes the task. What went wrong is its exit code: 10 and 11, it doesn't know where it is; 12, the file; 13 and 14, the task; 20 and 21, taking away what there was. Whatever it had done is undone |
| `--admin-off <SID>` | Takes both away |
| `--admin-helper <SID>` | It is the helper. Only from its place |

To remove it with no lumbak: in Windows' Task Scheduler, end and delete the task `lumbak helper (…)`; and delete the folder `lumbak` in `C:\Program Files`. Nothing else is
written anywhere.

## Never tried for real

The tests do all of it in a temporary folder and a key of their own, with Windows' `ping` in the program's place. Not
tried on a PC: the dialogs (nobody has seen them), the running taskbar asked to end and started again, the entry as Windows' settings show
it, the task, the old lumbak's uninstaller, the copy that deletes the program, and SmartScreen's warning for a file with no signature.

Known and left: the entry keeps the version it was installed with when the updater changes it. The keys the user
pasted for the AI providers stay in Windows' vault, also with the box ticked: v1 keeps its own under the same names.

What the compiler needs of the C runtime is inside the program (the rest is Windows' own), and what it needs from Windows is loaded from System32 only (`.cargo/config.toml`): it starts on a
Windows with nothing added, and a file left beside it among the downloads isn't loaded.
