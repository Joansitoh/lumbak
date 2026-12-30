# The Windows 8.1 look

What to build for `look = "windows81"` (`lumbak_core::settings::Look::Windows81`): Windows 8.1's desktop shell, whole, as
[WINDOWS10.md](WINDOWS10.md) is for Windows 10. One choice, no options of its own. It is the flat bar of the Windows 10 look
with another skin, and parts of its own where 8.1's are not the same thing in other colours.

Sizes are px at 100 %; colours are `#rrggbb`, with alpha apart. Where a number comes from:

| Mark | Meaning |
|---|---|
| **M** | Measured pixel by pixel in a picture of a real one. "M~": the picture is scaled, ± 5 % |
| **D** | Microsoft's own documentation says it |
| **R** | A page about 8.1 says it, with no number of ours to check it by |
| **G** | A guess: nobody was found who says it. Change it without asking |
| **Ours** | 8.1 has no such thing, or we do it differently, and why |

There was no 8.1 machine to look at. Every "K" of the Windows 10 paper (known, not measured) is a **G** here.

## Sources

| What | Where | Used for |
|---|---|---|
| `Windows 8.1 taskbar.PNG`, 1024 x 40 | Wikipedia | The bar at 100 %: M |
| `Supermium on Windows 8.1 screenshot.png`, 125 % | Wikimedia Commons | The front button's edge and the edge of several windows: only the bar's first 2 px show there |
| `Windows 8.1 Pro Default Start Screen.png` (0.55 of its size) | Wikipedia | Start's colours: M~ |
| `Start81.png`, 1366 x 768 | Wikimedia Commons | Start's layout. It is a drawing of it: M~ |
| "Change the notifications timeout" | winaero.com | The toast: M. How long it stays |
| "Enable the old volume control in Windows 10" | winaero.com | The volume: M. It is 8.1's own applet, still inside Windows 10 |
| "Windows 8: Networking" | Microsoft's archived blogs | The Networks pane and a white menu: M~ |
| "View and manage all programs", "Find apps by first name" | groovypost.com | The Apps view and the search pane: M~ |
| "Windows 8.1 Start screen improvements" | pureinfotech.com | The Apps view: M~ |
| Toast overview (hh779727) and templates (hh761494), tile overview (hh779724) and sizes (hh781198), desktop apps' tiles (dn393983, dn449733) | learn.microsoft.com | Tiles and toasts: D |
| `DwmGetColorizationColor`; what changed in 8.1's shell (askperf 375418) | learn.microsoft.com, techcommunity | The window's colour: D |
| Quiet hours | ghacks.net, laptopmag.com, microcenter.com | "Hide for 1, 3, 8 hours": R |
| *Windows 8.1: The Missing Manual*, extracts | O'Reilly | "Show desktop" is a blank space at the bar's end: R |

**Not found, so guesses**: the charms' bar, the pane with the six tiles, the clock's flyout, the previews, the box of hidden
icons, what a button does under the pointer, the colour of one that wants attention, and how long anything takes.

## 1. The bar

| | Windows 8.1 | Build |
|---|---|---|
| Height | 40 (M), edge to edge, square | 40 |
| Colour | The window's colour, see-through and **not blurred**. The first row of px is a line about 10 % darker, the rest 2 to 3 % lighter (M) | The accent at α 0.85 (G), no blur, a first line of black 10 % |
| | | **Ours**: an accent too light for white words is darkened until they read (4.5 to 1). 8.1 left them hard to read |
| Transparency off | solid | α 1 |
| Words and signs | White, with a thin dark outline (M) | White, no outline (the colour is already dark enough) |

Along it, left to right: Start · apps · (free) · load and plans, if on · arrow · tray · flag · signs · clock · desktop. No
search box, no Task View. In 8.1 the flag is the Action Center's (safety and upkeep); **ours** is where lumbak's
notifications are.

### Start

A button of 50, the first app at 51 (M). Windows' logo in white, **in slight perspective**: x 12 to 38, y 8 to 31, the left
panes 10 wide, 1 px between, the right ones 14, and the left side 3 px shorter at the top and at the foot (M). It takes the accent
under the pointer (R); **ours** is its light shade, or on a bar of the accent it would not be seen. It is drawn
as four shapes: no Microsoft file is in here.

### An app

A button is 60 x 40, one every 62; the icon is 32, in the middle (M).

| State | Windows 8.1 | Build |
|---|---|---|
| Pinned, not open | nothing under it (M) | the same |
| Open | A plate: outer line of 1 px, black 20 %; inner one, white 43 %; inside, white 18 % (M) | the same |
| In front | Outer line black 33 %, inner one white 88 % (M, at 125 %); inside unknown | inside white 45 % (G) |
| Several windows | The plate ends 4 px sooner and the end of another one shows past it (M, at 125 %) | the same |
| Under the pointer | unknown | white 20 % more (G) |
| Pressed | unknown | white 10 % more (G) |
| Wants attention | orange, blinking (R) | what is inside the plate, orange: three pulses, and it stays until it is looked at |
| Progress | unknown | inside the plate, green from the left; yellow if it is paused, red if it failed (G: as 7 and 10) |
| Badge | the app's own small picture at the icon's bottom right (G: as 7 and 10) | the same; with none the number on a red square, as nothing here is round, or a small one with nothing |

### The right end

| | Windows 8.1 | Build |
|---|---|---|
| Icons | 16, one every 24 (M) | the same |
| Arrow | a small white triangle, 8 x 4 (M) | drawn so |
| Clock | time over date, Segoe UI 12, each in the middle of the other; the figures at y 8 and 25; ends 14 px before the screen does (M) | the same |
| Desktop | blank, with no line; at most 14 wide (M) | 8 wide, lit under the pointer |
| Language | its three letters, with more than one keyboard (R) | **not built**, as in the Windows 10 look |

## 2. What comes out of it

**The volume** (M). A white box 69 x 297, 8 px from the bar, with a line of the accent around. Down from the top: the output's
icon, 32, its middle 36 down; the track, from 76 to 191, with marks; the speaker, its middle 220 down (a click mutes); a
grey foot of 42 with "Mixer" in the accent. The knob is 20 x 12, in the accent, pointed. Build: the same, with the
number of the volume, which 8.1 only told in a tip, under the icon (**ours**), and "Mixer" opens Windows' own. The other outputs are
in the device's icon in 8.1 (a click opens the sound's settings): the same here.

**The clock** (R, sizes G). A white box: the day in words, the month with today marked, a clock with hands and the time
under it, and at the foot "Change date and time settings...". Build: 336 wide.

**Networks** (M~). A pane from the right edge, dark, "Networks" in light letters of 26, the connected one in the accent. Not
built: v2 doesn't list networks in any look. Windows' own opens from the pane below.

**Hidden icons** (G). A white box over the arrow, icons one every 32, "Customize..." at the foot. Build: the box, in the
bar's colour (**ours**: today's icons are white, and wouldn't show on white); **no foot**: an icon is dragged out of it here.

**Menus** (M~). White, black words, flat, rows of about 32 for what is touched and 22 for the mouse, a thin dark line around. Build: the same, rows of 24 (**G**), and in Start too, with every
look's items and signs. **Previews** (G). Cards of 229 x 158 on a sheet of the bar's colour, 8 around them, title of 30 over the picture; the one
under the pointer on a plate as those under the apps, with a square red cross of 24 (`#C75050`, and `#E04343` with the pointer on it, as a window's own). **Names** (G). White, a grey line, black words.

## 3. The charms, the pane and the notifications

8.1's charms bar (Search, Share, Start, Devices, Settings, from the right corners or with Win + C, with a big clock at the
lower left) comes with Win + C, in every look, if the user turns it on (`charms`, [app/src/switch/charms.rs](../app/src/switch/charms.rs)). Here it is a strip of 86 (G),
`#111111`, all the height, with the time and the day at the lower left; in our own looks, a glass beside the edge. No Share: Windows 11 has none for
the whole desktop. Search and Start open Start, Devices and Settings Windows' own pages. No hot corners: the pointer would have to be watched all the time.

**The pane** is the Settings charm's: 345 wide (G), all the height, sliding from the right edge, in Start's colour with white words. At its foot six tiles, three a row,
a sign over its name (R):

| Tile | 8.1 | Build |
|---|---|---|
| Network | its name; opens Networks | its name; opens Windows' networks |
| Volume | the number; a slider over it | the same |
| Brightness | a slider over it | the same; asleep with no screen that takes it |
| Notifications | "Hide for 1, 3 or 8 hours"; again to show them (R) | on and off: do not disturb. **Ours**: no hours, which would need a timer of our own and Windows' own setting has none |
| Power | sleep, shut down, restart | opens the choices over it: the same, and lock |
| Keyboard | the languages | opens Windows' language settings: v2 doesn't list them |

And under them "Change PC settings".

**Where notifications are read: ours.** 8.1 had nowhere: a toast that went was gone. Lumbak holds them in
every look, so they are the list over the tiles in that same pane, where 8.1 had the desktop's own links
(Control Panel, Personalization...): the same flat colour, each app's under its name, a cross to put one away.
The flag, and the network's and the battery's signs, open it.

**The toast** (M, and D): `TOAST81` in `app/src/bar/main_pill/notice.rs`, taller when it brings buttons or a box to answer in. What 8.1's was: 390 x 90, 20 px from the top, against the right edge; flat, in Start's
colour, with a line of 2 px 20 % lighter; the title bold of 15 at 20 px in, two lines under it (three in all: D), the
app's logo at the left, a small white cross; it comes from the right and goes there after 5 s (7 if it asks for it: D). Windows'
banners are turned off in this look while new ones are shown (`quiet_banners` isn't read), as in Windows 10's.

## 4. Start

All of the screen, in one flat colour: a dark shade of the accent (a default 8.1 is `#180053`, M~). The bar goes
and comes over it with the pointer at its edge, as in 8.1 Update.

| | Windows 8.1 | Build |
|---|---|---|
| Title | "Start", 56, light, its left at x 120, its foot at y 100 (M~) | the same |
| User | name, 26, and picture, 40, at the top right, 46 from the edge; then power and search, signs in circles (M~) | the same: name and picture (a click on either: its choices), power, search. With no picture chosen, a grey somebody |
| Tiles | from x 120, y 185. Small 70, medium 150, wide 310, large 310; 10 between two, 70 between groups (M~; 150 and 310 are D) | medium ones, and by dragging a corner one or two places wide and high (`tile_sizes` in `state.toml`), folders too; down and then across, as many rows as fit, six at most (four on 1080 px, two at 150 %) |
| A tile | a light gradient from left to right, a line of 1 px a little lighter, icon in the middle, name at the lower left (M~) | the same, icon of 64 on the desktop apps' |
| Its colour | from the app's icon since 8.1 (D: "similar or complementary") | the commonest vivid colour of the icon, darkened until white reads on it; an icon with none (black, white, grey): the accent. **G**: a quarter darker than that, so that an icon of one colour shows on it |
| What the pointer is on | a lighter frame around it (M~) | the same, 3 px (**G**) |
| Down arrow | in a circle of 30, at x 120 under the tiles: to the apps (M~) | the same |
| Too many | it scrolls sideways | the same: the wheel, the arrows |

**Apps** (M~): title "Apps" and "by name"; columns of 208, rows of 60, each a plate of 40 in the app's colour with its icon and the name beside
it, in one or two lines; a letter over each group, with a line under it; down and then across, and it scrolls sideways. Build: the same. By date, by use
and by category: not built (the most used are pins, if there are none).

**Search** (M~): a pane from the right with a field, and what is found in rows with a plate of 40. Build: typing anywhere
brings it, over the tiles, which stay. Enter opens the first; Esc empties it, then goes back.

Which tiles: lumbak's pins, as in the Windows 10 look (and the seven usual apps if there are none).

## 5. How it moves

Nothing found has a number. All **G**, and all by the compositor:

| What | Build |
|---|---|
| The pane, the search | from the right edge, 250 ms slowing down; back in 167 |
| Volume, clock | fade in 150 while they come up 40 |
| Start | fades in while its tiles come 40 px from the right |
| Start to Apps | one goes up and away as the other comes from under it, 250 |
| Plates, lights | 83 |

## 6. Structure

| Part | Where |
|---|---|
| What is only paint and sizes: colours of the bar, panels, menus, names; how wide a button is; how big an icon | `Skin` (`app/src/bar/looks/skin.rs`), a table with one entry a look: `Skin::WINDOWS10`, `Skin::WINDOWS81` |
| Where each thing goes along the bar | `lumbak_core::flat::Measures`, one of each look, the same `row` |
| Start's grid, the apps' columns | `lumbak_core::tiles`, pure, with tests |
| The colour of a tile, of the pane and of the bar | `lumbak_core::tint`, pure, with tests |
| The plates under an app | `app/src/bar/looks/marks81.rs` |
| The volume, the six tiles, Start | `app/src/bar/flyout/volume81.rs`, `flyout/charm.rs`, `app/src/bar/start/eight.rs` |

A third flat look is one more entry in each table, and files for what is only its own.

## 7. What there is

| Part | State |
|---|---|
| The bar, its plates, arrow, flag and clock (section 1) | built |
| The volume, the clock's box, the hidden icons, menus and names (section 2) | built |
| The pane with six tiles, and the notifications in it (section 3) | built. Its measures but the width are G. The band says "Notifications" and has "Clear all"; what a tile has over it is a white box with a thin line of the accent, as the volume's |
| Start (section 4) | built: the tiles, the apps by name, the search, the user's and the power's ways, the right click and run as administrator. Not there: other sizes of tiles, groups and their names, apps by date or use. A tile is dragged to another place, or onto another to make a folder (ours: 8.1 had none), which opens in the columns after it |
| The windows' previews (section 2) | built. Their items and what is on a card (player, volume) are every look's |
| Folders of apps on the bar (ours: 8.1 had none) | built: a button with the plates of its windows; open, a flat box of the bar's colour, with a plate around the apps that are open |
| The toast | `app/src/bar/main_pill/notice.rs`, the same card as everywhere with this look's place, size and colours |
| The charms | built, with Win + C |
| A list of networks of our own | left out for now |

The look can be chosen in the settings. Never seen on a screen: only in the pictures of its tests (`marks81.rs`; `LUMBAK_SHOTS=<folder>` keeps them, as Windows 7's).
