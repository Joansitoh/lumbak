# The window switcher

Alt+Tab, the carousel, Win+Tab and the charms.

## The window switcher

**The window switcher** (`app/src/switch.rs`) is what Alt+Tab brings up when the user chooses one of ours: the
windows' live pictures in rows, their icons in rows with the name of the one chosen under them, or a list with that
one's live picture beside it. Windows' own is the default. The windows go by when they were last in front, the one
before this chosen at once. Tab, Shift+Tab, the arrows, the wheel and the pointer move the mark, a plate the compositor
sends; letting go of Alt, Enter, Space or a click brings that window; Esc, F4, the Windows key or a click outside
puts it away. It comes up on the pointer's monitor (as v1's: the clicks are there, and there is always an answer), or on
the first bar's if that one has no bar. Alt must be down 60 ms first: a quick Alt+Tab goes to the last window and draws nothing.
It never takes the keyboard (but from an administrator's window: below). Rows shrink as windows come (pictures from 170 px high to 76, icons from 64 to 40, lines
from 44 to 34; small and large begin at 120 and 220, 48 and 88, 36 and 54); past what fits then, the ones used longest
ago are left out.

Its options (`alt_tab_*`; the defaults are what it always did, with the line of keys, the search and the key above Tab
added) are read when it opens. Which windows there are to choose, and the one chosen, is `lumbak_core::choose`:

- **The keys** (`alt_tab_keys`): a line along its foot, painted once; again only if fewer fit or the arrows lead
  elsewhere, one through the other. What is needed least is left out first, and it tells only of keys that are on.
- **The search** (`alt_tab_search`): letters and Backspace are the hook's while it is open, and find a window by its title
  or its app, accents or not. What is typed shows over the windows from the first letter on. The space bar goes to the
  window, but after a letter it is a space. A letter with Ctrl goes on to whoever it is for.
- **Which windows**: minimised ones or not (`alt_tab_minimized`), only the pointer's monitor's (`alt_tab_here`), one for
  each app, its last used, with how many it has (`alt_tab_apps`). With none left, Alt+Tab does nothing.
- **Behind it** (`alt_tab_behind`): a dark plate over its monitor, under the bar, that fades in and out with it.
- **Docked to the bar** (`alt_tab_docked`, off by default; `app/src/bar/row/dock.rs`), whatever its kind: one more of the
  bar's islands. Its glass is born as the apps' pill, on it, and goes on the same springs to rest beside the bar with the
  gap of the others, in the middle of the row; put away, it goes back into the pill. On a flat bar it comes up from the
  bar's edge as its panels do, and is as square. Whatever is out of that bar goes first, and gives the keyboard back; the
  bar stays while it is there, also one that hides. The side by the bar is what stays when its size changes. With the bar
  out of the way, or none on the pointer's monitor, it comes up in the middle as always. `--fake-switch-docked` plays it.

Each window is a piece of its own (`Seat`): a corner that shows nothing, with the icon and title on it and, with the pictures,
the live one. When others are the windows that show, those left out fade, the rest go to their new cells on springs, and
the glass closes in around the same middle; one is painted again only if its cell has another size. All of it hangs from the
glass's top and moves on its swing. A window's X is only seen on the one chosen, which the pointer chooses too; the line of keys stands on its foot. The panel is always an even number of px wide, so
that what is in the middle rests on whole px whatever width it came with.

## The carousel

**The carousel** (`alt_tab = "carousel"`, `app/src/switch/carousel.rs`) is the same switcher with its windows stacked in depth and no
panel: the chosen one in front, three at each side behind it, smaller, darker and fainter with distance; under them a pill
with its icon and name, and its dots (past twelve windows, "3 / 24" in `Digits`).

- *One spring.* `compose::Deck` has one number, which window is in front, and each `Leaf` its own; its place, size, dark and
  opacity are expressions of how far apart the two are, by the curves of `core::deck`. Going on is one spring for
  all, so a window made halfway is in step with the rest, and Tab held down only sends it further.
- *Which is over which* can't be animated: it is changed once, halfway (75 ms after, by the timer that looks at Alt), and the
  curves have the one that comes and the one that goes not touch then, whatever their shapes (with a test). If another step comes
  first, it changes with that one.
- *Few pictures.* Only those within three places of the front are made; those left behind go once nothing moves, or eight places
  away while Tab is held. A jump past seven (round the end of a long list) renumbers what is there to be next to what comes:
  nothing is made for what is between, and the screen isn't empty on the way.
- *Sizes* are decided as it opens, for the widest three that can be side by side: a picture is made as big as it is in front,
  whole px there, and the compositor makes it smaller; none is made again for another place. The box is as high for all, and no
  window is bigger than it is. What Windows has no picture of is its icon on a plate of its proportions.
- *The pointer* over a window chooses nothing, for they would go by under it. A click goes to the one under it.
- What is typed and the keys are the switcher's own, on a stage that shows nothing, with a glass of their own behind each. Gone to, it
  goes a little into where that window is; docked, it comes out of the bar and goes back into it whole. Those small glasses are the blur's
  also where the bar is liquid: each lens is three effects more to draw at every frame, and here every frame counts.

`--fake-switch-carousel` plays it, in some 15 s.

What happens with the keys is decided on the hook's thread by `lumbak_core::switch`, a state machine tried in its tests
with every run of six keys, heard or missed. The hook takes Alt+Tab only in the copy that is the taskbar (`--take`, not a trial)
and with one of ours chosen. The cases, most of them v1's bugs:

| Case | What happens |
|---|---|
| Alt's release never reaches the hook (the lock screen, a UAC prompt, a hook that was late) | What is down is asked of Windows at every key, and every 150 ms while it shows. With the same window in front the one chosen is brought; with another it is put away |
| A key whose press was taken | Its repeats and its release are taken too, also after it has gone: no lone Tab reaches the window brought, nor Alt+Esc Windows |
| A key it has no use for | It passes, always |
| Alt let go with nothing else heard by the window in front (it would open its menu, or change the keyboard's language) | A key that means nothing (0xE8) goes in between |
| An administrator's window in front | Windows doesn't call the hook (nor for the volume keys, whose sign is then Windows' own): the helper hears it, if it is there, or else the hot key opens it; and a window of ours has the keyboard until it goes |
| The hook was late, or Windows took it away | The hot key opens it, and the hook is put back at once |
| Another program has registered Alt+Tab before us | It is said in `last.log`, and asked for again every 30 s. The hook has it meanwhile |
| The window chosen doesn't come to the front | 300 ms later the one that had the keyboard has it back |
| Another program's hook took the Tab first (a remote desktop, a virtual machine) | It is theirs: nothing opens |
| Ctrl+Alt+Tab, AltGr+Tab, Win+Alt+Tab | They stay Windows' |
| A window closes while it shows | It leaves, and the rest close up |
| A letter typed with Shift | It is for the search all the same, and a key that means nothing goes after it: alone, Alt+Shift would change the keyboard's language |
| A letter still held when Alt goes up | Its repeats and its release are nobody's: the window brought gets no lone letter |
| A dialog in front; a window that waits for its dialog | The window counts as in front; the dialog gets the keyboard |
| The desktop in front | The first window is chosen, not the second |
| A bar out of the way | Its window is shown for the while (`Bar::lend`), its pills are not |
| The pointer rests where it comes up | It chooses nothing until it moves |

## The charms

**The charms** (`app/src/switch/charms.rs`) come with Win+C where `charms` is on: a glass at the right edge of the pointer's monitor (in the looks of an older Windows a black strip
as high as the screen, and the time at the other end), with four things in it. It takes the keyboard and the pointer as the task view does, is one glass that slides, and closed there is nothing
of it. Win+C is one more of `core::keys`, and a hot key for where the hook isn't called; the administrators' helper knows nothing of it.

## Alt+Tab is asked for twice

**Alt+Tab is asked for twice**, for the hook alone can't be relied on: Windows doesn't call the hook of a program like ours for
what is typed over an administrator's window, and takes a hook that was late away without a word. So the hook's thread has the
same keys as hot keys too (`RegisterHotKey`: Alt+Tab, Alt and the key over it, and both with Shift), only while one of our
switchers is chosen. Windows looks for those itself, after the hooks and before its own switcher, whoever is in front. A Tab
the hook took never gets that far, so it is one or the other. A hot key says nothing of Alt's release, and over an
administrator's window Windows answers "up" for every key that is asked for (`GetAsyncKeyState`). So, only then, a window of
ours that shows nothing takes the keyboard (`keys::catch`; a hot key brings the right to do it): with it in front the hook
is called again, and the switcher goes on as always. The keyboard then goes to the window chosen, or back. To everything
else that asks, the window in front is still the administrator's (`keys::front`).

If Windows refused to give the keyboard, Alt would count as let go: a quick Alt+Tab to the window before, nothing stuck.
Over an administrator's window no key can be typed by us, so Esc there may leave its menu bar lit when Alt goes up.

One doubt can't be settled: a taken key whose release was missed, pressed again within 1.5 s, looks like its repeat. That
one press is lost; nothing stays stuck. `--fake-switch` plays a made-up run of keys through the same machine
(`app/src/trial/switch.rs`): it moves over the real windows and only says which one it would bring.
`--fake-switch-options` shows the options one after another over eight windows it makes itself, under all the others.

## The task view

**The task view** (`app/src/switch/view.rs`) is what Win+Tab brings up, unless `win_tab = "windows"` leaves Windows its own. Every
window at once, each on its own monitor (those with a bar), in rows of pictures as high as each other over the desktop's own wallpaper, a little darker. It stays with the keys let go: Win+Tab
again, Esc or a click on nothing puts it away. Arrows (also from a monitor to the next), Tab, Enter, Space, letters for the
search, Delete or Ctrl+W to close; the pointer marks, a click goes, the middle button closes. It shares the switcher's list
(`core::choose`), icons and field. A window that opens or closes meanwhile comes into it or leaves, and the rest make room. On the pointer's monitor there are two glasses more, of the look the bar's have:
what is typed, on top, and the desktops, at the foot. Both have their room from the start, so nothing that moves has to make way for them when they come. The rest of it is in no glass: over a whole monitor one would cost far too much.

- *What stays travels.* A window's live picture starts right over the window and goes to its cell on four springs of its own
  visual (`compose::Flight`: left, top, and how big across and down), and home again before the window chosen is brought. Its first
  picture is as big as the window and is made small by the visual; once on its way another comes over it, made by Windows for the size it will have, whose
  letters are smooth. Those are made once the first have arrived, one at a time and 12 ms apart (`Open::finer`): Windows takes some ms for each, and all at once they cost the way its frames. At rest the first
  is hidden and not let go, for the way back needs it at once (`Flight::whole`). Each picture's corners are cut by a rectangle that never changes: it is in the
  picture's own px and shrinks with it, for a clip that changes at each frame is what DWM pays most for. One with no picture (minimised,
  or before Windows 11) is its icon on a plate, which fades in in its place, no wider than an icon needs. Under each picture there is one shadow, as wide on the screen whatever its size (`Flight::shade`).
  Its name counts from the middle of the cell's foot and goes on the same springs: it is under its picture all the way. So do the mark and the X when the places are others.
- *What hides the windows* is a live picture of the desktop's own window (`compose::Wall`: Progman, as in the liquid glass's scene) with a plate over it dark enough for the windows to stand out, and
  under both an opaque floor, for where Windows gives no such picture. Names are on something dark of their own, to be read over a white wallpaper too. The part of the desktop is told, this monitor's (`thumbs::wall`): with none told, Windows gives the first monitor's made
  as wide as all of them. The bar's liquid glass sees no window meanwhile, only the desktop (`Screen::hides`). The real windows are never touched: they are under it all along. Dialogs, which have no place in it, fade where they are.
- *In turns.* The turn it opens in only makes the pictures and sends them; 100 ms later come the titles and the icons; once the pictures are seen to have landed (`LANDED`, 200 ms) what is searched and the desktops, which are glass: a blur with windows flying behind it is the dearest thing there is here (92 frames a second against 143, measured); and with all still (`FLIES`, 280 ms) the finer pictures and the windows in small, one thing each 12 ms; and 480 ms after the last what
  isn't needed any more goes and no timer is left. Our own part of the opening is some 5 ms with 12 windows. Closed there is nothing of it. A window is 4 visuals of ours, and two of Windows' own for its picture.
- *The desktops* (`switch/view/strip.rs`) are at the foot of what the bar leaves, whatever edge it is at, as in Windows 11, and only on the pointer's monitor: a desktop is of all of them at once. They are there with one only too, and with a card
  that makes another. A card is the monitor in small (`compose::Mini`): the wallpaper, a live picture of the desktop's window or, of a desktop with one of its own, that file read small; and on it live pictures of the
  windows in their places, the first eight of each desktop. Those of the other desktops have one too, for a window that Windows cloaks "is still composed" (`DWMWA_CLOAK`); where there were none their
  apps' icons are under them. Which window is of which desktop is asked of `IVirtualDesktopManager::GetWindowDesktopId` for those cloaked, on a thread of its own that ends with that (`desks::look`).
- *Where they go* is `core::task_view::lay`: the highest rows with which all fit, none bigger than its window, then as even as they go. Where that leaves them tiny (many, on a small monitor) the names give way first: the cells are narrower and nearer.
- *The key* is one more of `core::keys`, taken only while the option is ours: its repeats are swallowed, and Win let go after it opens no Start. It is asked for as a hot key
  too, which Windows may refuse. Then over an administrator's window it is Windows' own that comes, unless the helper is there.
- *The keyboard* is its own while it is open, as the Start menu's is: the input window of the pointer's monitor has it, so there is no release to
  miss. Losing it (the lock screen, a UAC prompt, another program) puts it away. 340 ms after it goes, if nobody took it, it goes back to who had it.
- *Virtual desktops* (`platform::desks`): their order, names, wallpapers and which is in use are read from the registry, bounded and checked, and never written.
  To go to one, make one or close one, Windows' own keys are typed (Win+Ctrl and an arrow, D or F4), only from a click. That key closes only the one in use: to close another it is gone to, closed, and
  one goes back (`core::task_view::next`), each key typed once the registry says that the last one did its part, and 1.5 s at the most. All that under the view, which stays; a new one is seen come and then gone to.
  A desktop is neither renamed nor moved: there is no documented door to either.
- *A window to another desktop.* Dragged by its picture, which goes on springs after the pointer, over everything, and over a card is as small as it will be in it. Let go there it goes into it; anywhere else, or with Esc, back
  to its place. `MoveWindowToDesktop` only takes the windows of the program that asks, but a window that is shown is of the desktop in use, whatever it was of before it was hidden: `desks::carry` hides it, types Windows' keys to go
  there (or to make one more), shows it and goes back, some 0.9 s on a thread of its own and all of it under the view. It never becomes ours: should lumbak end halfway the program goes on. An administrator's window can't be hidden so, and the
  shell doesn't forget the frame of a Store app of the old kind (Calculator): nobody goes anywhere then, and the picture comes back to its place.
- `--fake-task-view` plays it over windows it makes itself, and `--timing` says how long it took to open and how many pictures, never whose.
