# Architecture

How it works, in short; each part of the bar is told in [a page of its own](#where-each-part-is-told). What is marked "to prove" has to be
shown on screen before anything is built on it. The figures come from the old lumbak (v1), measured on real PCs, and from what others
who build bars this way have published.

## The bar today

One row on each monitor, centred as a whole: when one island changes width, its neighbours give way on springs.
Their order is the user's; this one is what it starts as. Its edge is the bottom one, or any of the others.

| Island | Shows | Click | Other |
|---|---|---|---|
| Load | Processor, memory, graphics card and its memory, disk (each of 100, with a ring if asked), network down and up (a rate): those chosen | Grows into its history, or Task Manager | A widget: it can be turned off. Right click: its menu. Read every 2 s on its own thread, and not while every bar is out of the way or nobody is at the screen. A change paints nothing |
| AI usage | For up to four of the providers the user added, by its logo, the limit most used or the money left, as a number or with a ring | Grows into its panel: all of them, whose each is, and all its limits, in pages | A widget, off to begin with. Asked every 5 min, one short thread for all |
| Peripherals | The device with least battery, or up to four, by what it is and its number; red when it is low, a bolt while it charges | Grows into its panel: all of them by their names, each with its bar, and a button for Windows' settings | A widget, off to begin with. Asked every 2 min while a bar is seen |
| Calls | Only during a call: its app, a key for the microphone and one for the sound, red when they are muted; with the pointer on it, how long it has lasted; and a green line around the icon, of its shape, while the user is heard in Discord. While somebody calls: their app, their name and the toast's own answers | A key: mutes, or answers. All the rest: brings the app's window. It has no panel | A widget, off to begin with. Heard from Windows; only Discord is asked, for its own two keys; that the user is heard, or in no call any more, is known by its picture in the tray (`core::talk::says`) |
| The pill | One thing at a time, the most pressing, and at its end the notifications there are | Grows into its panel | Wheel: volume. A notification that comes makes it grow into a card |
| Start | Windows' mark, first in the apps' island (none with Start in the pill) | The Start menu grows out of it, or goes back; or Windows' own opens | The Windows key, while we are the taskbar. Lit as under the pointer while its menu is open |
| Apps | Pins, and the open apps, the new ones last; a dot for each window up to three, a line for the one in front. A badge with how much waits to be read, how far something is, and a light while one asks for the user. Dragged to another place, or together into a folder | Starts, brings, goes to its next window, or minimises; a folder opens | Right click: the app's own menu. Resting on one: its name, then live pictures of its windows; resting on a picture: that window whole; a picture dragged out: that window goes there. Win+number. Wheel: how loud the app is, on the pill |
| Status | An arrow while the tray has any icon, the icons that show (while we are the taskbar), network, sound, battery | The arrow: the drawer. An icon: passed to its program. The rest: grows into the quick settings | Wheel: volume. Icons are dragged in and out of the drawer |
| Clock | The time. At the end of the status pill, if the user joins them | The pill's panel; or grows into the month, if that is its. Joined, the quick settings with the month under them; and from the notifications by the time, if they are there, those alone | Joined, wheel: volume, or turns the month over it |

*Its files.* `app/src/bar.rs` has what a bar is made of, and beside it are how it is made (`made`), where all goes (`places`), what is under the pointer (`pointer`) and the apps' icons
(`icons`). A big part is cut the same way in the folder of its name: what is laid out (`quick/lay.rs`, `main_pill/home/pieces.rs`), how it comes and goes (`quick/settle.rs`), what is
done in it (`hand`, `does`), its trial (`pretend`) and its tests (`tests`). Each file says in its first line what it is about.

## Where each part is told

| | |
|---|---|
| [The row of pills](bar/ROW.md) | Where each part goes, how the user moves them, the bar at other edges and out of the way. |
| [The main pill](bar/PILL.md) | What it says, the panel it grows into, what is playing, and the notifications. |
| [The quick settings](bar/QUICK.md) | The status pill's panel: its tiles, its subviews, the tray's drawer. |
| [The widgets](bar/WIDGETS.md) | The load, the AI plans, the peripherals, the calls. |
| [Lumbi](bar/LUMBI.md) | The mascot that does what it is told on this PC, and how it is kept safe. |
| [The mailboxes and the passwords](bar/ACCOUNTS.md) | The engines behind both. [PASSWORDS.md](PASSWORDS.md) has the rules of the second. |
| [The settings and the other windows](bar/SETTINGS.md) | The settings' pages, the welcome tour, what is new, and coming from the old lumbak. |
| [The apps on the bar](bar/APPS.md) | Their windows, previews, menus, icons, folders and badges. |
| [The window switcher](bar/SWITCHER.md) | Alt+Tab, the carousel, Win+Tab and the charms. |
| [The Start menu](bar/START.md) | Lumbak's own, in blocks or not, its folders, and those of the other systems. |
| [The looks](bar/LOOKS.md) | Base, Windows', macOS', and the colours, plates and waves they are made of. |
| [The liquid look](LIQUID.md) | What it is made of, what it costs to move, and what was tried and left. |
| [Administrators' windows](ADMIN.md) | The helper that lets the bar work with them, and what is said to it. |
| [Proven, and open](PROVEN.md) | What was measured or seen on screen before the rest was built on it, and what is still open. |

## Rules

1. **The Windows taskbar can always come back.** Whatever touches it is written as if the program died on the next line.
2. **Nothing runs when nothing happens.** The program sleeps in `GetMessageW`. No frame loop, no polling where Windows
   has an event; what must be polled is polled only while it is on screen.
3. **What moves is moved by the compositor.** We say where things end up; Windows gets them there, on its own thread, at
   each screen's refresh rate. A busy lumbak cannot make a movement stutter.
4. **We paint only when content changes**, and only the surface that changed.
5. **What can be decided without Windows lives in `core`** and has tests.
6. **Nothing of ours inside other programs**: no injection, no patched system files.

## Crates

| Crate | Holds | Depends on |
|---|---|---|
| `lumbak-core` | Settings, the looks as data, layout arithmetic, spring models, parsers, which button belongs to which window | nothing with Windows in it |
| `lumbak-platform` | What Windows knows and does: taskbar, open windows, tray, notifications, media, sound, keys. Draws nothing | `windows`, `core` |
| `lumbak-compose` | The compositor: windows per monitor, an app's window, glass, surfaces, text, icons, animations. Knows nothing about taskbars | `windows`, `core` |
| `lumbak` (`app/`, builds `lumbak.exe`) | State, views, input, the loop | all three |

Four: springs and shapes are small enough to live in `core`. The split is there for two reasons only:
`core` tests run without Windows, and a change in a view doesn't rebuild the platform code. The binary is
`lumbak.exe`, as the old lumbak's is: nothing is ever aimed at it by its name.

### Where the program's code is

A folder has a file of its name beside it, which says what the folder is about and holds what its files share.

| In `app/src` | |
|---|---|
| `run` | The loop: the messages, the clicks and the keys, the timers, and what each asks for. `run/begin.rs` is the start, `run/messages.rs` the messages |
| `acts` | What a press, a drag or the wheel does |
| `feeds` | What the bar tells of: asked or heard on other threads |
| `bar` | What is seen: `row`, `main_pill`, `quick` (the quick settings), `start`, `apps`, `widget`, `looks`, `flyout` and `sheet` (the settings' window) |
| `switch`, `lumbi` | The window switcher, and Lumbi's tasks |
| `program` | Installing, updating, and coming from the old lumbak |
| `trial` | What is made up to try the program (`--fake-…`). It isn't in what ships |

## Windows per monitor

One pair per monitor, each covering the whole monitor, whatever the number of bars, islands or panels on it:

- **Showing window**: `WS_EX_NOREDIRECTIONBITMAP`, holds the visual tree, lets every click through. Carries the
  `NonRudeHWND` property so Windows doesn't take it for a full-screen app and turn Do not disturb on.
- **Input window**: invisible, with a region cut to the bar and the open panels. Clicks elsewhere fall to what is below.

Why whole-monitor: a pill can grow into a panel, and a panel can open, without any window being created, moved or
resized. That removes v1's "windows land in different refreshes" for good: everything on a monitor is one tree and one
commit. Neither window appears in Alt+Tab, Win+Tab or "show desktop". When a monitor has nothing to show (the bar is
out of the way), its showing window is hidden so Windows can hand the screen straight to the game or video.

To prove: the pair costs nothing at rest, games keep their direct presentation, the region can follow a panel without a
visible lag.

## The visual tree

`Windows.UI.Composition` (the same compositor as DirectComposition, with expressions and springs built in), one
compositor for the process, one tree per monitor:

```
root (monitor)
├─ bar                      in Islands, the box that slides when the row is wider than the monitor
│   └─ glass × N            one for a full-width bar, one per island in Islands
│       ├─ backdrop         blur of what is behind (CreateBackdropBrush), or wallpaper, or solid
│       ├─ tint, rim, shadow    (the tint's brush is shared: ["The dye"](bar/LOOKS.md#the-dye))
│       └─ content          app icons (two visuals each), painted strips (clock, tray, labels)
├─ panels                   Start, hidden icons, previews, menus: each a glass
└─ overlay                  what is dragged, banners, the volume indicator
```

A **glass** is the unit: backdrop, tint, rim, shadow and content, all tied by expressions to five numbers in one property
set (x, y, width, height, corner radius). Springs run on those five numbers, so the parts cannot drift apart while the
shape changes. A pill pouring into a panel is the same glass with five new targets.

Not in the tree: a visual surface with a brush for each of many visuals (v1 measured the whole desktop dropping from 240 to ~56 fps). The liquid
look has one brush for all.

## Who paints, who moves

| | Who | When |
|---|---|---|
| Text, glyphs, icons, panel contents | Us: Direct2D and DirectWrite into composition surfaces | Only when that content changes |
| Position, size, corners, opacity, scale, clip | The compositor: springs and expressions | Every refresh, with no code of ours running |
| Blur, tint, shadow, blending | The compositor, on the graphics card | Always |
| Icons growing under the pointer | An expression on one "pointer x" value we set per mouse move | No painting |
| Live window pictures (previews) | The window manager (DWM thumbnails) | Proven |

The Direct2D device is **WARP**, Windows' software rasteriser: our pictures are small and rarely change, and a hardware
device loads the card's driver into the process (tens of MB, a dozen threads: measured in v1).
The device can be lost at any time, so everything on it can be rebuilt.

A view is a function that paints and, in the same pass, records what it painted: clickable spots with their action and
accessible name. Hit testing, keyboard focus and screen readers read that record. There is no widget tree to disagree
with the picture.

Movement keeps an exact model of each running spring in `core`. An interrupted movement starts the next spring from the
model's position and velocity, not from the compositor's answer, which is a frame old. With Windows' "Animation effects"
off, values jump.

## Input

- Pointer: the input window's procedure writes down the event; the loop hit-tests it against the painted record.
- Focus: the input window never takes it, except while Start or a menu is open and needs the keyboard.
- Keys (Win key, Win+number, Alt+Tab): a low-level hook on its own thread that only runs small tested state machines. If the hook
  is slow Windows removes it silently, so nothing else may run there, and the thread goes before the others when the processor is full.
  Alt+Tab is a hot key of the same thread as well, for when the hook isn't called.
- Win and a letter at once (`core::rolled`): who types fast presses the letter before letting Win go, and to Windows that is a shortcut.
  A letter within 150 ms of Win waits: Win let go within 60 ms of it and it was typing, so Start opens and the letter is typed into it;
  held for longer it was the shortcut, and it goes to Windows as such. L never waits. What is typed while Start is painted waits for
  the window, which has the keyboard before it is painted.
- What is dragged onto the bar: an OLE drop target on the input window (`platform::drops`), which only leaves word.

## The loop

```
wait in GetMessageW → window procedures and other threads write events into a queue →
the events change the one App and mark topics → the surfaces that care repaint → one commit → wait
```

- A window procedure only writes down what happened. Nothing re-enters the program mid-change, so one mutable `App`
  needs no locks.
- Everything that can change has a topic (a bit). A surface repaints only if one of its topics is set.
- Timed things (the clock's next minute) are timers on the same wait. There is no "frame".
- Do not touch the compositor in a turn that changes nothing: every touch makes it draw a frame.
- Six seconds after the last thing left the bars (`RESTS`, once), and after the start, what it needed goes back to Windows if nothing is
  open: the painter's device drops what it kept at hand (`Painter::rest`) and the heaps what is free (`platform::memory`), some 3 ms.
  Without it a menu full of icons, long closed, is still counted as ours. The heap is Windows' newer one (`app/lumbak.manifest`), which
  keeps less for itself. Never empty the working set instead: it makes the figure of Task Manager small and the next click slow.

## Threads

| Thread | Why it exists |
|---|---|
| Main | The loop, the state, every compositor and Direct2D call |
| Keys | The low-level hook must answer at once. In the helper for administrators' windows too, only while one is in front |
| Taskbar | Whoever asks Explorer something waits for its answer; Explorer may never give it |
| Tray | Programs wait for the answer to what they say of their icons and of their buttons: it does nothing else |
| Badges | Only with the taskbar taken: asks Explorer what badges it has, which can take 2 s of an Explorer that hangs. It sleeps between |
| Behind | Only once the liquid look is chosen: hears of windows that move behind it and asks where they are |
| Waves | Only while music plays with its face in sight: hears what sounds, fifteen times a second |
| Calls | Only while the calls' widget is on, or an app is still to be given back what was muted of it: the same service, which calls back; and in a call of Discord's, its two keys. It sleeps between |
| Sessions | Only while the windows of an app are out as pictures, or the volume mixer or the big player is open: Windows' audio service takes its time, and calls back |
| Ear | Only while Lumbi waits for its name or takes short orders: the recogniser and the microphone are its own, and go with it |
| Live | Only in a conversation by voice: the microphone, the connection and what sounds, every 10 ms or so. Connecting, writing down and reading aloud are workers of its own |
| Brain | Only while an AI thinks for Lumbi: it waits for the provider or for its program. Another has the pipe its tools go by |
| Hands, and who watches the person's | Only in a task of an AI's that is about a window: another program may take its time to say what is in it, and a stop doesn't wait for it |
| Workers, on demand | Icons, files, how hot the disks are, network, media, the AI programs' providers, the lyrics while they show: slow work answers with a message and ends |

A **guard process** (the same exe, `--guard`, our child, so that Task Manager shows one program with another inside) waits for the main one to end for any reason and
puts the Windows taskbar back, and Windows' notification banners. v1 did this with a panic hook; a hook does not run when the process is killed.
Whoever ends the whole program in Task Manager ends both: Windows' taskbar is then left hiding itself (it comes at the edge, or with the Windows key), until
lumbak is opened again and closed.
If it *fell* (it ended with an error, a panic or a crash: `taskbar::fell`, by the exit code), the guard starts another, up to four in a row
that didn't last a minute. Not if it was quit or ended from outside. Why it fell is the end of `before.log`, beside `last.log`.

**What fails doesn't end it.** Each message of the main loop is handled in a closure (`turn`): an error out of it is said in the log and
everything is made again in a moment, as when the monitors change, with a new painting device. While Windows changes the mode for a game
it refuses for a while what it always does. It fails ten times in a minute, later each time (`patience`), before it gives up and falls.
`--fake-fail 3` plays it.

**A helper** (the same exe again, `--admin-helper`, as administrator) is there only if the user turned it on: [ADMIN.md](ADMIN.md).

**The updater** (`docs/UPDATES.md`; asleep until there is somewhere to ask) has no thread nor timer at rest: it hangs from the
clock's minute, and a worker asks. What it decides is `core::update`, what it trusts and how the files change `platform::update`,
when and what it says `app/src/program/update.rs`. The new version takes its place through a third process of the same exe
(`--update-swap`), which runs before the main one ends, waits for it, and puts the old file back if the new one ends at
once. It is not the guard that does it: whoever ends itself has to know first that somebody is there to start it again, and
the guard may have been killed. What it says in the settings is a card of its own on the page (`sheet/updates.rs`), always as
high: a change paints its words and its button, and the compositor crosses and moves them. That one waits is asked of `update::waits` by whoever
has a sign of it: the dots, the row of the quick settings, the bar's menu.

**Installing and removing** (`docs/INSTALL.md`): the exe does it itself, before anything of the bar. `core::install` plans, `platform::install` does it
in the places it is given, `app/src/program/install.rs` asks. A bare start from outside its place is the only one that asks.

## Budgets

Proposed figures. `scripts/budget.ps1` checks them and fails when one is passed; a budget is raised only by editing this
table with the reason. Measured on the release build, on the owner's PC (240 Hz, RX 6600).

| | Budget | v1 today | A bar built this way | Checked |
|---|---|---|---|---|
| Program file | ≤ 9 MB, 0.35 of them the typeface | 45 MB | 3.3 MB | now |
| Crates in `Cargo.lock` | ≤ 40 | 538 | 44 | now |
| Build after a one-line change (dev) | ≤ 10 s | 4-14 min (25 s live) | "seconds" | now |
| Clean build (dev) | ≤ 90 s | — | — | by hand |
| Memory, private, one monitor | ≤ 20 MB (14 measured) | — | 25 MB | with the first window |
| Memory, private, three monitors | ≤ 35 MB (26 measured, in daily use) | ~141 MB working set | 37 MB | with the first window |
| Start to bar on screen | ≤ 200 ms | not measured | not measured | with the first window |
| Processor at rest, 60 s, whole process | ≤ 2 Mcycles/s (0.05 % of a core) | ~19 Mcycles/s (0.5 %) | — | with the first window |
| Processor per panel opened or closed | ≤ 50 Mcycles | 370-1470 Mcycles (Alt+Tab) | — | with the first panel |
| Processor with the waves moving, over rest | ≤ 12 Mcycles/s (0.3 % of a core) | part of its 30 drawings a second | — | by hand, with music (below) |
| Memory with the waves moving, over rest | ≤ 2 MB | — | — | by hand, with music |
| Graphics driver in our process | never loaded | loaded (lens) | never | with the first window |
| Threads of ours at rest | ≤ 6 | — | — | now |
| Threads at rest, Windows' pool included | ≤ 30 | — | — | now |

The waves' ceilings: v1 spends 19 Mcycles/s at rest, and something that runs for hours beside the music has to stay well
under that. Its known parts, timed alone on this PC in a release build: hearing a second of sound 0.26 ms and telling the
compositor its fifteen changes 0.21 ms, some 2 Mcycles/s together. The rest is Windows' (handing the sound over, waking two threads
fifteen times a second). **Measured on a bar** with real sound: 11 Mcycles/s over rest, some 7 on the loop's thread (most of it the fifteen commits a second,
which cost the same whatever they carry) and 3.6 on the hearing one. The made-up sound of `--fake-songs` costs 15 more by itself, making its song. Also to look at: the compositor's own process, which draws at the display's rate
while the bars move. To check: `--timing` says when the waves start and stop, how many times they were told and how many
paints there have been; the cycles of the process with a song playing, against the same with `--still`.

Threads: only those that start in our own file are ours to budget (main, taskbar, tray, keys, badges). The rest are Windows'
pool, which grows with what we ask of it (COM, sound and network notices: 10 at rest with all of it wired) and shrinks
by itself; its ceiling is there to catch a leak.

How to measure: processor by cycles (`QueryProcessCycleTime`; on this PC 38 Mcycles/s is 1 % of a core), never by
percentages; builds, agents and music running on the PC fake a regression. Dropped frames are seen only by filming the
screen at its refresh rate (`ffmpeg ddagrab`), not in screenshots. The start figure has no baseline: the first
measurement sets it.

## Starting with Windows
`crates/platform/src/program/autostart.rs`: a task "at log on" for this user (`lumbak (<user>)`), which starts the file with
`--take`. Not a value under Run: Explorer starts those ten to thirty seconds after the desktop, with Windows' taskbar
there meanwhile. Made through the Task Scheduler's interface (never schtasks.exe, which antivirus flags), on a thread
that ends at once, at start and when the option changes, and only by the copy in place as the taskbar (`placed` in
`app/src/run/args.rs`: `--take` from the place it is installed in, no `--trial`, no `--data`, a release build): a trial never touches it. With no Explorer yet at
sign-in nothing is taken, and it is tried again when Explorer says its taskbar is there.
