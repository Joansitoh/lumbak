# The apps on the bar

Their windows, previews, menus, icons, folders and badges.

## Over an app's icon

**Over an app's icon** one glass says what the app is and shows its windows. The pointer resting on an icon brings the
app's name (120 ms; the name is the program's own description, read with its icon), and its windows as live pictures
330 ms later; from one app to the next it is 60 ms, and everything goes 260 ms after the pointer leaves both. It is
the same glass throughout: it goes from the name to the pictures and from app to app on its springs, what it held
fades and what it holds now comes in, and at the end it goes back into the icon and fades. A light (a plate) follows
the pointer from card to card; a click on one brings that window. Resting on a card (400 ms, then at once from card to
card) shows that window whole: the bar of the window's monitor puts a dark plate under everything and on it the
window's live picture, where the window is (or where it goes back to, minimised). Nothing is painted for any of it but
the words, once. The same glass says what the rest is when the pointer rests on it and no panel is out: a tray icon's
own words (unless the program shows them itself), the network, the volume and the battery over their glyphs, the day
over the clock.

## What a card can be asked

**What a card can be asked** (`app/src/bar/apps/peek_controls.rs` shows it, `app/src/acts/cards.rs` does it). While the pointer is on a card, a
cross at its top right closes that window (asked, as by its own: it may have something to save, and its card goes when it has
gone), and over the picture's foot a strip has the player's three buttons, if its app is who plays, and the volume of its app,
if that has a sound: the speaker mutes, the slider follows the pointer until the button comes up, and the wheel anywhere on the
card is 2 % a notch. Moving the volume unmutes. They come and go with a fade and a short slide; a drag paints nothing. When
windows close and others are left, the cards of those close in on springs, with the glass; a window that opens puts the previews
away, as before. All that has to do with the pointer is in `Cards::point`, before `Pull::point`: a press on a control is neither
a pull nor a click on the window. Resting on the cross doesn't show the window whole: the dark would cover what the app asks.
A window whose program put buttons of its own under its preview (below) has those in place of the player's three, so there is one row and
no play twice; the volume stays after them. One it hides isn't there, and one it switched off is dim and does nothing. With more than four, or on
a narrow card, they are closer together and the speaker has no slider (the wheel still moves the volume).

## Space over a card that sounds

**Space over a card that sounds** is a click on its play button, or on its speaker if it has no player (`lumbak_core::sounds::space`,
with tests). Our windows have no keyboard, so it is asked of Windows (`RegisterHotKey`), and while it is ours nobody can type a
space. So one place takes it and gives it back (`Key::be`, in `cards.rs`), told at the end of each turn of the loop how things are now
(`Cards::look`: the card the pointer is on, what it has, and where Windows says the pointer is), never by whoever changed them. While it
is ours a timer turns the loop every 100 ms, so that a leaving nobody told us of is seen too; the rest of the time there is none. It
goes back also when `Cards` is dropped, before the taskbar is given back, and Windows itself takes it from a program that ends.

Whose sound is whose is `lumbak_core::sounds`, with tests: Windows knows a sound by its process, so each is taken up to the first
process of the same program (a browser plays from a child of its own), and out of a WebView2 to the app that holds it, but not
from a game to its launcher. Windows of one process share a volume. `platform::sessions` reads the sessions of the default output
when the pictures open and follows them (Windows calls back) on a thread that ends when they go: at rest there is no
thread, nothing registered and nothing asked. A look takes 9 to 12 ms off the loop (22 to 26 the first time in the process), and `--timing` says each. `--fake-previews`
plays all of it over windows of its own, with a made-up sound and song, and made-up buttons of a program's own.

## An app's windows

**An app's windows** (`lumbak_core::wins`, with tests; three options). *Marks*: a plate for each window up to three, in an
order that doesn't move; the last stands for any past it. One stretches into a line as its window comes to the front, and
they make room for each other. *A click* on the app in front goes to its next window: the next by its number (its
handle, v1's rule) and after the last the first. By when they were used, two windows would take turns and a third never come.
An app behind brings the window last used; one with a single window goes out of the way. The one brought counts as in front at
once, so quick clicks go on from it. *A picture dragged out*: past 5 px the press is no longer a click. The card stays empty and the
picture goes with the pointer on a glass of its own (`Glass::put`; nothing is painted), one on each monitor it touches, each
in its bar's window. Let go, the window goes there (`wins::drop_at`), back from minimised or maximised at its own size, no
bigger than what is free, looking the same size on a monitor of another scale, the point it was taken by under the pointer, but its
title never above the screen; and the picture grows into it as it fades. Esc, the right button, or letting go over the bar or the previews
puts the picture back. Our windows have no keyboard, so Esc is asked of Windows (`RegisterHotKey`) only while a picture is
in the air. All that has to do with the pointer is in one place, `Pull::point` (`app/src/acts/pull.rs`), which sees each event before the rest
of the loop. A click on a picture is still a click. `--fake-windows` runs all of it over windows it makes itself; a trial
moves or brings no other.

## Each monitor's own windows

**Each monitor's own windows** (`apps_by_monitor`, off by default; `lumbak_core::wins::there`, with tests). A pinned app is on
every bar, another only on those of the monitors its windows are on, and on each bar an app is only its windows there: the marks, the
click (which starts a pinned one that has none there), the previews with their sound, the menu and what it closes. The loop
has one list of apps, in one order, and with the option `Apps::share` takes each bar's out of it: an app dragged on one bar goes past
the same ones on the others, and what comes and goes is the row's own animation. A folder is on every bar with all it has. Win and a
number go by the bar of the pointer's monitor. A window is where `MonitorFromWindow` says: the monitor with most of it; minimised, the
one it goes back to. That one went to another monitor is told by the shell hook of `platform::fullscreen`
(`HSHELL_MONITORCHANGED`), which was there already: no hook for every px of a drag, no timer. Off, or with one bar, no
window is asked for its monitor. `--fake-monitors` plays it, on a PC with one monitor too.

## The menu

**The menu** is a glass that grows out of the point clicked and goes back into it (`app/src/bar/apps/menu.rs`). On an app, a widget or a
tray icon it holds only that thing's own actions (a tray icon's is its program's, not ours; a folder's are Rename, Customize… and Undo folder); Settings and Quit are the
bar's own menu, with putting the bar in order, on the pill or wherever there is no item. It is painted once, on opening: what the pointer moves is a
plate, the light, that glides from item to item. While it is up the pointer is for it alone, and a click elsewhere only
puts it away. A second menu is the same glass sent to the new place while its words change over. The keyboard is taken a
turn of the loop after the menu is told (asking Windows for it takes a while) and given back on leaving. `--trial` tries
it without risk on a PC in use: it takes no keyboard, and what an item would do is said, except Settings, the pins, a widget's and the
icons (with made-up pictures), written down only with a `--data` of its own.

## The packs that are ready

**The packs that are ready** (`lumbak_core::icon_packs`: which there are, whose, and where each app's picture is; `app/src/bar/apps/packs.rs` fetches them).
None comes with lumbak. A click on one in Settings > Icons fetches its pictures, from jsDelivr and as they were at one commit, into `icon packs` in
lumbak's folder, with whose they are and their licence beside them; and that folder is then the `icon_pack`, as the user's own would be. It comes to
a folder on the side and gets its name whole, so half a pack is never one. Only sets with an open licence are offered: a system's own icons are its
maker's. macOS' and Windows 10's are sets as they come; Windows 8.1's and 7's are plain marks that are put on a tile here, flat or under a glass.
A look that is as a system's was can bring its pack (`look_icons`, one switch for all of them under the looks in Settings > Style; `icon_packs::of_look`): while that look is on, that
folder is the one in use, over the `icon_pack`, which is there again with another look (`own_icons::in_use`). Choosing a pack by hand turns the switch off.
They are SVG, which Direct2D draws at the size asked (`lumbak_compose::drawing`), so a pack or an icon of the user's may be too.

## The user's own icons

**The user's own icons** (`app/src/bar/apps/own_icons.rs`; whose each file is, `lumbak_core::own_icons`, with tests). An app shows
the picture chosen for it (in the settings' Icons page, where "Customize icon…" in its menu goes; `app_icons` in `state.toml`, a line `app|file` for each), else its file in
the pack (a folder chosen in the settings; `icon_pack` in `settings.toml`), else its own icon. A file that is gone, or that can't be read,
is passed over without a word. It is the file's path that is kept, not a copy.

- *A file of the pack is an app's* by the first of these names it has: the app's whole id; its program without ".exe", or its
  package without the publisher's number; the last word of an id with dots (`Microsoft.WindowsTerminal`: `WindowsTerminal`);
  and the name people know it by. Capitals, spaces, dots, dashes and underscores don't count. Of two files with the same
  name an .ico goes first, then a .png. Folders inside it aren't looked in.
- *They are read* where all icons are, on a worker and through WIC, so they reach whatever asks `Icons` for one: the bar, the
  windows' previews in Windows 10's look, our Alt+Tab, our Start menu, the notifications and the player. Not what Windows itself draws.
  A picture smaller than its place is not scaled up, as with any other icon.
- *The look of them all* (`icon_tint`, `icon_tint_strength`, `icon_plate`, `icon_plate_corners`, `icon_border`, `icon_border_width`,
  `icon_glow`, `icon_scale`; the pixels, `lumbak_core::icon_look`, with tests) is only the bar's: its apps and those in its folders, asked for with `Icons::dressed`. All the rest asks with `Icons::get` and has
  them as they are, with the picture chosen for each. An app can be left out of it (`plain_icons` in `state.toml`), and has then the look it was given (`icon_looks`) or none; one
  put back among the others keeps its own for the next time. The look is given on the
  worker, once for each reading: a colour keeps the icon's own light and shade, and a smaller icon, or one on a plate, is read at that size
  and not scaled. With none of it the pixels aren't touched. *A glow* goes outside the plate, in a picture a quarter of the icon's size
  bigger at each side (`IconLook::whole`), which hangs out of the icon's place: the bar has that much free around an icon, and giving up
  room instead would shrink a 22 px plate to 16 when it is lit. So an icon as read is no bigger than its place, unless it glows, and
  whoever shows a dressed one draws it at its own size, middle on middle. The accent changing reads again only what has it.
- *A change* goes through the loop (`Change`, `apply`): written down, and what it touches read again. What there is stays until all
  the new ones have been read; then each tile whose picture is another crosses with the old one, all at once.
- *Nothing is watched.* The pack's folder is listed when the first icon needs it after the start, and again when a pack is
  chosen: choosing the same folder reads it anew.

Windows' own dialog asks for the file or the folder (`platform::pick`), on a thread of its own that ends with it; one at a time.
`--fake-icons` plays it with pictures it draws in its `--data` folder, and then the look, in some 36 s; with `--settings 2` the page is open
meanwhile and a made-up hand picks a colour on it and drags an app's glow (`own_icons::Hand`, messages to the window itself). In a trial no dialog opens.

## What is dropped on the bar

**What is dropped on the bar** from another program is pinned where it is let go, on every look and at every edge
(`platform::drops`, the OLE side; `app/src/acts/drops.rs`, the loop's; `state::land`, where the pins go; all with tests): a program,
a shortcut, a document, a folder or an app dragged from Start, up to 16 at once. Anything else (text, a picture of a page) gets Windows' "no drop" pointer.

- *Making room* is the arranging above: an empty place (`state::COMING`) is among the apps while the drag is over the bar,
  and it is what is in the hand. The drag goes, and so does the place. One that was pinned already moves; one in a folder comes out of it.
- *Held over an open app* for half a second, anything at all brings its window, to be let go in it; or, of an app with several, their previews, and
  held over one of those as long, that window. (Over nothing, on its way to them, they wait 400 ms.) From then on the bar takes
  nothing there ("no drop") until the pointer goes on. What could be pinned is over an app only in its middle (0.28 of a slot around it, as for
  a folder), which then doesn't give way: beside it, it is on its way to a place. Not over a folder, nor with Windows' Start in front, which would
  have to be closed by an Escape that ends the drag too.
- *Files over the Dock's recycle bin* are for it: the place closes, a label says so and the pointer is Windows' for moving. Let go there, and if they are
  still over it when the loop hears, the shell takes them to the bin on a thread of their own (`platform::bin::put`), however many they are. The source is told that
  nothing moved, or it would delete them itself. A drive, and what is in a bin already, are refused. A trial only says how many.
- *OLE's calls only leave a word* (`WM_DROP`): the other program waits in them. What was let go is looked at on a worker (is it there,
  what does the shortcut say), and the place stays until that answers.
- *What is dropped is data.* A path is never opened nor started, a shortcut is only read, and the source is never told that its file was
  moved. A shortcut is pinned as the program it goes to, so that its windows are that pin's; one with arguments is pinned itself.
- *The thread*: OLE asks for a single-threaded apartment. `Engine::new` asks for one and doesn't get it: Windows heeds that only on a thread it
  makes itself. The first list of the apps is what makes the main thread one (`wins::com`), and `OleInitialize` comes with the first bar. Nothing on
  that thread may ask for the multithreaded one.
- `--fake-drop` plays all of it, by the same words, with a window and a program of its own, in some 14 s.

## Folders

**Folders** keep pinned apps together in one place among the apps (`app/src/bar/apps/folders.rs`; the loop's side,
`app/src/acts/folders.rs`; what decides, `lumbak_core::folders`, with tests). `pins` in `state.toml` is still every pin, in order, and
`folder_1`, `folder_2`... say which go together. The Start menu has them too, and in time its own (below). A folder
stands where the first of its apps would, and has two at least: left with one, it is that app again. They are the same in every
look: another one is another way to paint them.

- *What it is remembered by* is a number of its own, which nothing that happens to it changes: `folders` in `state.toml` has a line
  `number|sign|name` for each `folder_N`, in their order, and what its icon has is kept under `folder:<number>` where an app's is
  under the app (`folders::own`). The key of its button is that number and then what it holds (`Folder::key`): the bar sees that a
  folder has changed, and whoever keeps something of it asks by the number. A file from before has no such list: its folders are
  numbered in order, without a name, and are saved so the next time; an older lumbak passes over the list. A folder that
  goes takes what was kept of it along (`folders::tidy`), and a number is not given again while another folder has it.
- *On the bar* its face is a picture as any app's, in the same `Icons`, with the same look (`own_icons`): the small icons of its first four
  apps on a plate, one of twelve signs of Windows' own icon font (`folders::SIGNS`), or a file. The icons and the signs are read on the
  worker; the four are put together from what is read already (`lumbak_core::folder_face`, with tests). When it is another the tile
  crosses to it. An open app that is in a folder shows only there, and one mark under the folder says that some app of it is open;
  it is amber, as an app's own, while a window of one of them asks for the user, and in the open folder that app's is. Badges the same.
- *Its name* (60 bytes at most, one line) is what the bar says of it, and the head of the open folder; with none those say its apps, and
  "Folder", dim. A click on the head, or Rename in its menu, makes a field of it (`core::field`, the Start menu's) in place: Enter keeps
  it, and so does a press elsewhere or the keyboard's going; Esc leaves it as it was.
- *Made by dragging*: an app over the middle of another (0.28 of a slot around it) stops making it give way. Held there 380 ms a plate
  comes up under it, and let go it goes in, last; an app that wasn't pinned is by that. The plate is a fade that the compositor
  delays, and the time is looked at when the button comes up: there is no timer.
- *Open*, it is a glass that grows out of its place and goes back into it: `Panel::Folder`, with the keyboard, as the drawer. A click
  on an app does what it does on the bar and closes it; the right button gives that app's own menu. Closed, it has no surface.
- *The pointer on one of its apps* does what it does on one of the bar, by the same code: `Apps::under` says whose windows they are, for the
  bar's places and for the folder's cells, and the bar where they grow from (`Bar::middle`, `peek_over`, `peek_from`). The rest, the name, the
  live pictures with their controls, one dragged out, a window seen whole, doesn't know the difference. They go beside the folder,
  away from the bar; with no room there, at its side (`folders::aside`, with tests). There is one more rule: with pictures out, an app the pointer
  only crosses on its way to them doesn't take them (180 ms). A click on a picture goes to the window and closes the folder.
- *An app dragged out of it* is a copy on a plate, painted once. When it comes to the apps' pill the glass goes and the app is on the bar,
  in the hand as any other; let go elsewhere it goes back. "Undo folder", in the folder's menu, leaves all its apps there.
- *In the Windows looks* it is one of the look's boxes: its colours, its corners, on the bar as its other panels (in Windows 7, white in a
  frame of glass, the name in blue over a line). It has a mark for each of its windows, as an app has there, and so do its apps in it: a line, or a
  frame. The button is lit while it is open, and closes it. The plate its icons are on is as round as the look (`folder_face::round`), and is
  put together again when the look changes. In the hand an app has no plate, and it is out of the folder over any of the bar.

When the apps change, a tile whose app stays is kept and goes to its new place on springs; one that goes into a folder shrinks into it.
`--fake-folders` plays all of it with made-up pins and windows it makes itself, in some 42 s, and starts nothing.

## A window that asks for the user

**A window that asks for the user** (Windows' taskbar flashes it) is told by the shell hook of `platform::fullscreen` (`HSHELL_FLASH`),
which was there already. It is remembered until it has been in front or is gone (`wins::asking`, `lumbak_core::wins::still_asking`, with
tests), and read when the marks are laid. Windows doesn't say when an app takes it back. On the pills its marks are amber and an orange light
comes under its icon, on a flat bar its button is orange: three pulses, key frames that end, and then it stays as it is until the window is looked at.

## What an app says on its button

**What an app says on its button** (`ITaskbarList3`): a badge, and how far something is. `core::calls` decides, with tests (a value
alone is a normal one, paused and failed stay; an app has the first badge and the first progress of its windows; a folder has its apps'
numbers together, or a dot); `platform::calls` hears; `bar/apps/calls.rs` draws.
- *How it comes.* Windows' code for it runs in the program and sends messages to the window that the property `TaskbandHWND` of the first
  `Shell_TrayWnd` names. The first one is our tray's, so it names a window of ours, on the tray's thread. We keep what we draw and every
  message goes on to Explorer's own window, whose answer the program gets. Nothing of ours is in another program.
- *Who had asked before.* A program looks for that window once, and again when it is gone. So Explorer's tray names ours too, again when
  Explorer starts again, and all windows are told `TaskbarButtonCreated` once. `taskbar::restore`, which quitting, the guard, `--restore` and removing
  lumbak all go through, has Explorer's name its own again and tells them once more. If nobody could, the name is of a window that is no more, and programs look again.
- *The buttons under a preview* (`ThumbBarAddButtons`) come the same way: `core::buttons` reads them, with tests, `platform::buttons` keeps them by window.
  `WM_USER + 76` adds, `+ 77` changes and `+ 78` is their pictures as one list; the first is the window and the second a block of `SHAllocShared`: how many, and
  0x21C bytes for each, the same from a 32-bit program. Its number is an atom, which any process may open, so we read it, the message goes on, Explorer
  reads the very same one, and the program frees it when it has its answer: we never do, and make no other. Windows takes any number that isn't an atom for
  an address in the reader's own memory, so those are refused before it is asked, and the block is copied by `ReadProcessMemory`, which says no where
  another way would end us. Seven at most; the icons are the program's until it is answered, so their pixels are copied at once. A window that is no
  more is dropped. There is no thread nor timer. A press is `WM_COMMAND` with `THBN_CLICKED`, posted to that window alone, only from a click of the user's.
  Those who put theirs before lumbak started put them again when they hear of the taskbar (the two messages above; programs made with Electron, at
  `TaskbarCreated`, which the tray says for its icons). One that goes on using what it had asked Windows for keeps talking to Explorer's window, and its
  buttons aren't seen until it starts again. The numbers are of no document: `windows_sends_what_is_read` (`--ignored`) has Windows' own code send them
  between processes of the test, to be run again when Windows changes.
- *What doesn't come.* Store apps, also pinned ones that don't run, give their number to Windows. Explorer's hidden taskbar has them in
  words for whoever reads the screen to somebody, and the thread `badges` asks for those by UI Automation: when Windows says the words of a
  button changed, when an app sets a picture (its number is in the words), when a notification comes or another window is in front, and every 30 s,
  as nobody promises the first. Once a second at most. Not on Windows 10, whose taskbar is another.
- *Who says nothing* to anybody, or not always (Discord, whose program was seen to set no badge with messages waiting): the notifications of
  the app that came since it was last in front, and are still there, are its number (`core::calls::Waits`, with tests). One badge of its own and that is over: its
  word is enough. Discord's picture in the tray also says whether anything waits, out of a call: with it its icon has at least a dot, and without it nothing.
- *Untrusted.* A message is a number: windows are checked, 256 are kept at most, a picture is read while its program waits, up to 1024 px, and
  kept at 48. What they say is only in memory: never on stderr nor in a file.
- *On the pills* the badge is at the icon's corner away from the marks: a red pill with the number, or the app's picture, or a dot. It is
  painted when it changes, and hangs from the app's tile as its child: whatever moves the tile moves it. How far something is takes the
  place of the marks, which go into their middle and come back. What is under the icon follows the tile by an expression (`compose::Under`).
  At rest nothing runs; only what nobody knows when it ends goes on, in the compositor.
- *On a flat bar* it is as each Windows had it: how far something is fills the button from the left, and one that asks has it orange, both
  behind the icon and inside what is drawn of the button (`Bar::line_at`); the badge is at the icon's bottom right, the app's picture before a number.
- *In a trial* nothing is heard, named, told or asked. `--fake-calls` plays all of it with made-up apps, in some 20 s.
