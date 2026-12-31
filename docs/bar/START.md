# The Start menu

Lumbak's own, in blocks or not, its folders, and those of the other systems.

## The Start menu

**The Start menu** is a glass that grows out of its tile and goes back into it (`app/src/bar/start.rs`). On top, the
field; in the middle, with nothing typed, the pinned apps and under them all the apps by name, in one list that rolls;
with something typed, the eight best; at the foot the user's name (a click opens their page in Windows' settings), locking, and leaving (asked for twice,
as in the quick settings). Typing goes to the field from the start. The arrows, Home, End and the page keys move the light, Enter
starts what is under it; Tab goes through the foot's buttons and back to the list; Esc empties the field and then closes. A second click on the tile, a click elsewhere, the
Windows key or the keyboard going away close it too.

Which Start menu there is, the user chooses (`start_menu`), and a change is followed at once: the tile comes or goes
and the apps slide.

- *`tile`*: that one.
- *`pill`*: Start and the pill's panel are one thing, and there is no tile. The Windows key, or a click on the pill or
  the clock, grows the pill into its panel with the field and the first five pins over what it says, and the foot
  under it. The first letter typed puts what is found in the place of the panel's own things, and the glass takes the
  height of eight rows: once, not at each letter, so the field stays still while one types. Esc brings the panel back. A button in
  the foot shows all the apps in the same place. It is the same code on the pill's glass (`Open::glass` is none):
  its pieces ride with the glass's top on its swing, and the panel (home.rs) only leaves room for them.
- *`windows`*: Windows' own. The Windows key is not taken (Win and a number still is). The tile stays, and types that
  key: with Windows' taskbar hidden there would be no other way to Start with the pointer.

What our own is like is the user's too, in Islands (Windows 10's menu reads none of it). Reasoned and tested, not yet
seen on screen:

- **The tile's mark** (`start_icon`) is a few boxes (`start::mark`), the same ones on the bar and on the buttons of the
  settings. Another comes through the one there (two surfaces, `Bar::flags`). Windows' looks draw their own (`Flat::start`, and the ball of
  7 and Vista in `aero.rs`), and have an option apart (`start_icon_windows`): with another chosen theirs goes out of sight
  (`Flat::replace`) and the flags' surface has it, as big as that look's icons are with normal buttons.
- **What it shows**: the pins (`start_pins`), a line of the apps started most from this menu (`start_used`, out of
  `started.toml`, without the pins that show), the user's name (`start_user`), locking and leaving (`start_power`), and in
  the pill the panel's head (`start_greeting`). With neither name nor buttons the tile's menu has no foot and is that
  much lower; the pill's keeps its foot, for the button of all the apps.
- **Where** (`start_place`): over its tile, or in the middle of the screen. It comes out of the tile either way. In the main pill, where that is,
  grown in its row; or in the middle (`Bar::centred`), and then the pill stays as it is, with what it says, and the menu is a glass of
  its own (`bar/row/stem.rs`, in the place of that panel's in `Bar::boards`), under it: it begins as nothing along the pill's top, goes up ahead of
  out, and back the other way. While it is there the two are one piece (`compose::Stem`): both lend what they are made of (`Glass::lend`) to one
  glass cut to the outline of both (`core::stem`), told from where their own springs say they will be, so nothing drifts. A pill that is not
  under the menu is not joined to it: the menu comes from behind it. Nothing on the bar moves, and a click on the pill puts the menu away. The day
  (`Bar::plain`) and the big player are not the Start menu, and stay by the pill.
- **The key** (`start_key`): off, the hook lets the Windows key by, and Windows' own opens with it.

`Bar::start_frame` says where the menu and its parts go with those options, when it opens and when they change with it
open (`Bar::start_follow`): the glass takes its new height, the field and the list ride with its top, what is no longer
shown fades and the rest of the list slides.

What it finds is two lists put together off the loop (`platform::programs`): the shell's Apps folder, without the
entries that are no app (web links, manuals, uninstallers), and the pages of Windows' settings, from the list Windows
keeps for its own search, in its language and with its phrases. They are read when the menu first opens and not at the
start: on this PC that takes 230 to 310 ms and leaves 2.7 MB of the shell's in the process. Until then the pins show, and
what is typed waits (an Enter too). Each opening looks, off the loop, at the times of the Start Menu's folders, of that list and of the
packages' registry key (13 ms), and reads again only if one moved.

The search (`lumbak_core::search`, with a test for each rule) is asked at every key. Best first: the whole name, its start, a
word's start, the initials ("vsc"), the middle of a word, letters in order that each begin a word or follow the one before,
and one letter wrong. Accents and case don't count; other names people use and the program's own count as names
("calc", "cmd"); every word typed must be found; next to a real match the loose ones go. An app goes before a setting
found as well. What was started from the menu goes up, most of all if it was for the same letters (`started.toml`, at
most 400 lines, in the data folder). All names are one run of folded bytes with a mark where each word starts: 111 KB for
136 apps and 158 pages, built in 1.5 ms. A key takes 0.1 to 0.25 ms, 0.9 at worst
(`cargo run --release -p lumbak-platform --example search`). No web.

*Files, folders and what is inside a page of the settings* are not in that index: they are looked for as one types, on a thread
(`lumbak_platform::seek`) that begins with the first letter, sleeps between keys and ends with the menu, and with it all it had:
closed, nothing of it is in memory. The newest letters are what it goes for. It asks the index Windows keeps (OLE DB,
`Search.CollatorDSO`), by the start of each word of a name, or of what the file says after a `>`; and reads the rest of the list of
settings, those with their conditions met on this PC. Everything is ranked by the same rules (`search::best`), and
`search::blend` says what shows: the files after the apps and the settings, with room for three at least, and before them only when what is typed
is in those by chance. What a build leaves behind and a shortcut to an app that already shows are left out (`core::files`). In
the menu (`start/found.rs`) what was found keeps its place while the next answer comes, as far as it still is what is typed; the light stays on what the
user went to; and an Enter that has nothing yet waits. A file's path is written down nowhere, not even in `started.toml`.
Control Panel's tasks that only a command line opens (some sixty) are not there: lumbak runs none.

*The folders the user adds* (`search_folders`; a whole drive too) have a list of lumbak's own: one file, `files.list` in the data folder,
which is lines of text (`core::listing` says how). None of it is ever read in. The search maps it, looks for the letters as bytes
through all of it, sixteen at a time, reads only the lines they are in, and lets go of it a second after the last key. Who writes it is a thread
(`platform::keeper`) in Windows' background mode, whose work and disk wait for everybody else's: it lists the folders once, and then sleeps until
Windows tells of a name that came (`ReadDirectoryChangesW`), which it adds at the end, at most once every 3 s. What is gone stays in the
list, for whoever finds something looks whether it is there. All is written again, to a file that then takes its place, when a quarter more was added, when
Windows lost count, when other things are asked for, and at a start more than a day after the last time. Disks that can be taken out aren't listened
to, or Windows would say that they are in use: those are listed again when somebody searches, an hour later at least. Links and
junctions are in the list and aren't gone into; what programs and builds keep for themselves is left out always (`files::OWN`), and
`search_leave_out` besides. After a `>` the text files of those folders are read one by one, the last changed first (none over 10 MB, nor one that a
cloud would have to bring). With no folder there is neither thread nor file. With 500 000 names (a file of 16.2 MB) a key takes 1 to 9 ms, 10 the first, and
the process's own memory is the same before, during and after, 1.1 MB in all; 0.05 MB more for the thread that waits. Listing takes
11 µs a name if Windows has them at hand (`cargo run --release -p lumbak-platform --example keeper -- <an empty folder>`).

Each thing in the list is a surface painted once, when it comes; its icon comes in when it has been read. A key paints the field's
line and what it brings: what stays slides to its place, what goes fades. The list is a strip behind a window
(`compose::Roll` in a `View`) that the compositor rolls, and only what is near what shows is on it. The caret is a plate that
the compositor blinks. Closed, there is no surface and no thread: the index stays, and the pins' icons.

*Beside what is found, the one chosen* (`start/side.rs`) has its icon big, its name, what it is, the folder of a file, and what can be done with it as rows,
with the keys of the first two (Enter; Ctrl+Shift+Enter, told as Shift+Enter where there is less room: both work).
- *One list.* Those are `offers::first`: the groups of the right click's menu (below), one after another, without what is asked for the least when not all
  fit. The words, the signs and the asking are that menu's too (`told`, `asks`); what only lumbak keeps, a pin, comes to the loop as `Ask::Keep`, and
  `start_keep` does it for both.
- *Where.* `Room::beside` shares out the width: 272 to 340 px for it and at least 284 for the list, both at 100 %. The menu of the tile has just that; the main
  pill's as it comes hasn't, and is as it was; with blocks it is by their columns (twelve are enough). The menu doesn't grow for it: the buttons of the foot would go from under the
  pointer, and the row of the pills would move at the first letter.
- *When.* What is chosen is told of 60 ms after a key and 140 after the pointer came to rest (`Rest`, a timer that posts `WM_START_SIDE`), so no
  letter waits for it: telling takes some 0.5 ms in a turn of its own. The pointer in it calls that off and puts the light back on what is told, so the
  rows crossed on the way there change nothing. What both results have (a row, the same words) stays or slides; the rest fades.
- *Keys.* Tab, or the right arrow where the list has nothing more to the right, goes in; up, down and Tab go through the rows, and Tab on to the foot; the left arrow and Esc
  come back. The list's light is dimmed meanwhile. A letter is always the field's.
- Its icon is read as the others are, off the loop, and goes with the menu, a pin's too (`Start::big`). The size and the date of a file aren't told: the search doesn't
  bring them, and nothing is read of a file for it.

*A right click on one of its things*, or the menu key and Shift+F10 on the one chosen, opens the bar's own menu over the
Start menu, which stays (`menu::Of::Thing`; which thing, and what each entry says, `app/src/bar/start/item.rs`). What it
offers is `lumbak_core::offers::groups`, pure and tested, in Windows' order:

| | Open | Run as administrator | Open file location | Pin to, or unpin from, Start and the taskbar | Uninstall |
|---|---|---|---|---|---|
| An app with a shortcut or an exe | yes | if the shell says so | yes, but File Explorer | yes | yes, but what is in Windows' folder and links (`steam://`) |
| A packaged app | yes | if the shell says so | no: it has no place to show | yes | yes, but those signed as Windows' own |
| A page of Windows' settings, or something in one | yes | no | no | no | no |
| A file | yes | programs (`.exe`, `.bat`, `.cmd`, `.com`) | yes | only programs | no |
| A folder | yes | no | yes, but a drive | only Start | no |

Files and folders, found or in their blocks, also have "Open with…" (those that are no program nor shortcut), "Copy" (the file itself, as Explorer
does), "Copy as path" and "Properties": the shell's own verbs, given the item and not a command line. Copying leaves the Start menu as it is; the others
close it. Their path goes through the loop marked as one (`item::FILE`), so that nothing says it.

One of the most used has "Don't show in this list" too (`unlisted` in `started.toml`; it is found as before). "If the shell says so" is
`System.AppUserModel.RunFlags`, read with the apps: on this PC it agreed with what Windows' own menu offers in all 156. Open, run, the
file's place and Uninstall close the Start menu; pinning leaves it, and what was pinned comes in or closes in, sliding. *Uninstall* opens
Windows' own page of installed apps: lumbak runs no uninstaller. Esc, or a click elsewhere on the Start menu, puts away only the menu over it. Left out of
Windows': "App settings", "Rate and review" and "Share" (packaged apps' own, through the Store), "Move to front" and the tiles' sizes, and an app's recent files.

Start's pins are the bar's until one is changed from this menu; from then on it has a list of its own (`start_pins` in `state.toml`), and neither
changes the other.

*Windows' own pins* come after those (`start_windows`; `State::start_pins` puts them together for every look, each app once). Windows 11 keeps them in
`start2.bin`, whose form is not documented, so Windows is asked (`crates/platform/src/shell/start_pins.rs`): with the COM object behind its `Export-StartLayout`
command, `StartTileData.dll`, in our process. That object asks Windows' Start and writes the documented JSON to a file of ours in the temporary folder, read
and deleted at once: about 15 ms, and some 300 ms to find each pin among the shell's apps. It is done on the menu's worker, after the apps, the first time the
menu opens and then only if the file's date changed; what was read last is in `state.toml` (`windows_start`), so the menu opens with it, and what changed slides
in. Nothing of Windows' is written: taking one off hides it here. Not there: sites pinned from Edge (they start with arguments), and Windows 10 (its command
writes XML from another place, and there is no `start2.bin` to tell a change by).

*As administrator*: Shift+Enter or Ctrl+Shift+Enter on what is chosen, Ctrl+Shift+click, or that entry. `start_does` is the only place that asks for it,
with `programs::elevate`: the shell's `runas` on the very item the plain open opens, found by its key as a whole, so no command line is ever made. Windows
asks the user; lumbak is never elevated, and keeps nothing of it. If they say no, nothing happens. What can't be elevated just opens. An Enter given before the apps are
read waits for them, but not one as administrator. No trial and no test gets there: it is said (`would do: Elevate(…)`).

*Its button stays lit* while its menu is open, whatever opened it: in the islands the light that was under the pointer stays on the tile, and
another like it goes with the pointer from then on (`Bar::hold_start`); on the flat bar what any panel came out of is lit already (`Flat::out`), and Start's panes keep
the accent too.

## Folders among its pins

**Folders among its pins** (`app/src/bar/start/folder.rs`; `start/pins.rs` for the hand), in lumbak's own menus, among Windows 10's tiles and among Windows 8.1's.
- *Whose they are*: the bar's, as the pins, until something is changed there; from then on its own, `start_folder_1`, `start_folder_2`... and `start_folders` in
  `state.toml`, written as the bar's are. The rules are the bar's too: `state::on_start` runs them on what Start has as if it were a bar.
- *Open*, it is a card over the menu, one for all four of them (`Card`): a scrim on all the menu, and beside its folder, as a menu of its own, a glass (`Glass::within`; `beside`: under it, over it or at a side, wherever there is room) with
  the name and the apps, in lines as even as there is room for; more than fit roll in it. No pin moves. It is held on the menu's stand, or on Windows 10's and
  8.1's panel, and goes with it. What its apps look like is each menu's own (`card_thing`): bigger icons in lumbak's, tiles in the other two, whose card is
  square and of their own colour.
- *All the menu is the card's meanwhile* (`hit_card`): a click out of it only closes it, and so does Esc before anything else; the wheel, the arrows and the
  light stay among its apps. What is typed closes it and goes on to the search. One is open at a time, and none when the menu opens.
- *It is one thing in two shapes*: the glass goes from the folder's face to the card and back, and each app's icon from its small place to its own, on the same
  spring (`Surface::fly_as`), so that no icon is ever out of the glass; names, tiles and scrim only fade. The face stays where it is, and a click on it closes the card.
- *By the hand*: the middle of a pin over another's waits, and held there 380 ms they are a folder, or it goes into the one there is; past it, they change
  places. An app on the card changes places there; once the pointer is clearly out of the card, that closes and the app is a pin in the hand. The menu is
  told the pins as they are in the hand, and they are kept when it lets go.
- *Its name* is written in place, by a click on it or from the folder's menu (Rename, Undo folder). It always shows the small icons: the picture or sign the
  bar's may have isn't there.
- Windows 7's list and Vista's have none: each app of a folder has its row, in its place.

`--fake-start` runs the kind chosen through all of this with this PC's real apps, a folder made, opened and closed too: it takes no keyboard, starts nothing and writes nothing but the pins, in a `--data` folder.
`--fake-start-options` changes each of its options after another in that same menu, with made-up apps as the most used.

## The Start menu in blocks

**The Start menu in blocks** (`app/src/bar/start/grid.rs`; where each goes, `lumbak_core::blocks`, with tests; what the loop does of it, `app/src/acts/blocks.rs`).
As it comes the menu has no blocks and is the one above, drawn by the same code: `start_blocks` is empty. The first use of the pencil in its foot
makes them, where what it had was (`blocks::first`), and from then on the field and the foot have a grid between them, of twelve columns (or as many as the user gives it) by rows of 50 px. It
is one arrangement for the menu's own glass and for the main pill's (`StartMenu::Pill`), opened with the Windows key or a click on the pill; Win+N and a
click on the clock open the pill's panel with the day as ever (`Bar::plain`). What is typed takes the blocks' place, and they come back when it is rubbed out.

- *The rules* are pure: no two share a cell and none hangs in the air (`settle`); the one in the hand goes before those whose middle is under its top; each kind
  has a least size, and what would need more than 42 rows isn't done. The settings have a line for each, `"pins 0 0 8 5"`: an unknown one is ignored.
- *How wide it is* is a number of columns (`blocks::Menu`; `"wide 18"` before the blocks, nothing for twelve), from what holds the widest block to what the monitor
  has room for; in the main pill, beside the other pills, unless it opens in the middle. The cells are always as big: wider is more columns. Each width that was arranged by hand
  keeps its own arrangement (`"columns 18"` before its blocks); in any other the last one flows (`Laid::flow`): with more columns each stays or rises
  into the new ones, and a list that ended at the edge goes on up to it; with fewer, what no longer fits goes down to the first place that has room. So
  narrower and back is as it was. A monitor with less room shows what fits, and what is kept doesn't change.
- *The templates* (`blocks::Style`), each as wide as it was made for (`Style::columns`, 7 to 23) and with its blocks in small, are a carousel (`bar/apps/carousel.rs`, the quick settings' themes' too) that takes the shelf's place with a button in the foot
  while the blocks are arranged: the one in the middle is the menu's at once, and "Undo" is of all the turns together. What the
  user made by hand is kept apart (`start_own`, `Settings::arrange`), to come back to as "Mine".
- *What a block says* is painted by who paints it elsewhere, on pieces of the block's own: the main pill's panel's (`Bar::home_block`), the widgets'
  panels' (`Bar::in_block` lends them the block's lines while they are told), the mixer's (`Bar::mix_block`), and the menu's own lists. It is made
  again only when its block has another size; the rest are neither painted nor moved. One longer than its block rolls in it, the grid too if the screen is low.
- *Of their own* there are the week in a line, the timer's ring (with room for it; lower, it is the panel's row), what there is to do
  (`lumbak_core::todo`, in `todo.toml`; the box is the one that answers a notification, asked for with an id of its own, `TODO`), and the small rings
  (`start/grid/rings.rs`) of the memory, the disk and the peripherals' batteries: a `Level` each, so a new number paints two words and moves a ring.
  The ground of what is playing has the light of its cover, as the panel's card, and goes from one source to another as that does.
- *Folders and Recent files* (`start/grid/near.rs`, `platform::recent`) are lists of the menu's own. A worker reads them each time a menu with them
  opens; what was read before shows until then, and only what is other is painted. A server is never asked: of a file there only its path is known, and every
  file's icon is its kind's (`*.docx`). Their names are never written nor said, and a trial has made-up ones.
- *Every move is the compositor's*: a block is a holder that slides, its ground a `Plate` that grows on springs, and what it says fades from one size to the other.
- *Arranging.* Each has a cross and a grip; it goes by its middle, a plate says where to. The field gives its place to a head that says what is
  being done and goes back. Those not there are boxes under "Add", over the foot, as the quick settings' tiles are; with nothing left to add they aren't there, and
  their place is also the ready-made arrangements', with "As it comes", which empties the setting. How it is done
  is said in the foot, where the user's name was, if it fits. All is kept as it is done; "Undo" goes back to how it was when the pencil
  was used, "Done" or Esc ends it and leaves the menu open. By the keyboard: the arrows go from one to another, with Ctrl they move it, with Shift they size it, with both to the sides they make the menu
  narrower or wider, Del takes it out.
- *Its sides.* Those that go out as it widens where it is (`Bar::sides`) have a grip while it is arranged. In the hand (`Bar::drag_side`), the glass is as wide as the
  pointer says at once (`Glass::follow`, `Stand::widen`), and all the rest is springs: the blocks go to their places as another column fits, and let go
  the glass closes in on whole columns. Only a list that has another width is painted.
- *The pinned ones* are put in order with the mouse, out of the edit mode too (`start/pins.rs`): the one in the hand goes with the pointer and the others make
  room on springs. Those that would be there anyway, as Windows' own pins, keep following Windows unless they were moved or put in a folder (`state::on_start`). Windows 10's tiles and Windows 8.1's too; not Windows 7's list.
- *Rows side by side.* The apps, the files and what is found go in more than one column where a row would be longer than some 800 px (`Room::abreast`).
- *It costs nothing closed.* The blocks go with the menu. While one is on a screen the reader of its widget runs as if the bar had it
  (`blocks::look`, at the end of each turn of the loop) and the sounds are watched as for the quick settings' mixer; not a moment more.
- *Not there*: a block dragged to the end of a grid that rolls doesn't roll it.

`--fake-blocks` does all of it by itself with made-up things, in the menu the settings have. (Not with Ctrl nor Shift: a posted key can't hold them.)
With `--wide` it only drags the menu's sides, and ends by itself.

## Windows 10's Start

**Windows 10's Start** (`app/src/bar/start/ten.rs`) is what opens with `look = "windows10"`, whatever `start_menu` says: the look has no options of its own.
It is another layout over the same `Start`: the same apps, search, icons, `started.toml` and keys. A rail at the left (user,
documents, pictures, settings, power; their names as tips), all the apps under their letters, and the pins as square tiles, which roll when
they don't fit. The field shows only once something is typed. The user's button and power's open a small box of choices,
and choosing there is the second press that v2's own menu asks for. The left and right arrows go from the rail to the list
to the tiles. It stands in the corner where the bar begins, on the bar: `Bar::ten_foot` says how deep that is, and nothing else does.
It is no glass out of a tile but a `compose::Rise`: a box with a blur behind, cut at its foot, whose inside comes up 40 px
in 250 ms while it fades in, all by the compositor; it fades out in 120 ms and is dropped. With 11 pins it opens in
3.5 to 5 ms once the bar has their names (150 to 230 ms in its first second); a pin whose app is gone is asked of the shell
each time, which with nine of them makes 55 ms, in v2's own menu too.
