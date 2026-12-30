# The Windows 10 look

What to build for `look = "windows10"` (`lumbak_core::settings::Look::Windows10`): one choice, no options of its own
([OPTIONS.md](OPTIONS.md)). The point is that it *is* Windows 10's bar, so where v1 and Windows differ, build Windows.

Sizes are px at 100 %; colours are `#rrggbb`, with alpha apart. Where a number comes from:

| Mark | Meaning |
|---|---|
| **v1** | Read in v1's code. What v1 drew, right or not |
| **M** | Measured pixel by pixel in screenshots of real Windows 10 kept in v1's git history (deleted in v1's `3d56212`; get them with `git show 3d56212^:docs/win10-research/...`). "M~" is from a scaled picture: ± 5 % |
| **K** | Known of Windows 10, not measured by us. Check it on a Windows 10 machine before arguing about 1 px |
| **P** | Proposed here, because there is no number |

v1's own comments cite a `docs/win10-research/MEASURED.md`. It is neither on disk nor in git: only the numbers in the
code are left. The research notes that did survive say they found no source for most sizes and colours.

**Three things to know first**

1. v1's look was a template of some twenty settings over a general bar. Its sizes are good. Its line under the apps,
   front fill, clock, desktop strip and previews are not Windows 10's (tables below).
2. "Left to Windows" means the flyout of the Windows it runs on. On Windows 11 a click on the network or the clock
   opens *Windows 11's* panel. Whatever has to look like 10 there, we draw.
3. The bar and what comes out of it are built (steps 1 to 7 of [the plan](#6-the-plan)) and the settings window offers the look. How:
   [ARCHITECTURE.md](ARCHITECTURE.md), "Windows 10's look".

## 1. The bar

| | v1 | Real Windows 10 | Build |
|---|---|---|---|
| Height | 40 (icon 24 + 2 × 8) | 40 (M) | 40 |
| Where | bottom, whole width, no margin, square | same (M) | same |
| Ends | 0: Start and the desktop strip touch the screen's edges | same (M) | 0 |
| Colour, dark | `#050508` α 0.88 (template) or `#101010` α 0.94 (theme): two blacks for one look | looks solid: `#0f0f0f`, `#000200`, `#000f1a`, by what is behind (M) | `#101010` α 0.94 (P: v1's, the nearest to M) |
| Blur | 3.5, saturation 1 | acrylic since 1903, plain blur before (K) | 30, saturation 1 (P: v2's own blur without its 1.5; at α 0.94 it hardly shows) |
| Rim, glow | template: edge 0.22, glow 0.5; theme: none | none (M) | none |
| Transparency off in Windows | not read | solid (K) | α 1 |
| Accent on the bar | not read; the accent was a setting, `#0078d7` | bar `#002d4f`, front button `#073f6e` with accent `#0078d7` (M) | later (step 8) |
| Light mode | not read; dark text only over a light glass (luma × alpha > 0.4) | since 1903: light grey bar, dark glyphs and text (K). No capture, no numbers | later (step 8) |

**Windows' colours**, all under `HKCU\Software\Microsoft\Windows\CurrentVersion`. The four values and the 32 bytes were
seen present on a Windows 11 PC:

| Value | Says |
|---|---|
| `Themes\Personalize\SystemUsesLightTheme` | 1: light bar, Start and flyouts |
| `...\ColorPrevalence` | 1: accent on the bar, Start and flyouts |
| `...\EnableTransparency` | 0: solid |
| `Explorer\Accent\AccentPalette` | 8 colours of 4 bytes, R G B 0, light to dark. **1 is the line under the apps, 3 the accent itself**, 4-6 the darker ones, 7 another colour |

Shade 1 of `#0078d7` is `#76b9ed`, and the line measures `#76b9ec`. Windows 11 makes stronger shades (`#4cc2ff` for
`#0078d4`): there the line will be a little more vivid than on a real 10. That is the user's own palette: leave it.
Read them at the start and when `WM_SETTINGCHANGE` ("ImmersiveColorSet") says so. No timer.

**Several monitors**

| | v1 | Windows 10 (K) | Build |
|---|---|---|---|
| Bars | one on each, or on the main one (`monitors`) | same option | v2's `screens` |
| On the others | the same bar, with its tray | Start, Task View, apps and clock; no tray, no signs, no notifications button | as Windows; keep the strip (P) |

## 2. Along the bar

Left to right: Start · apps · (free) · load, if on · arrow · tray icons · system signs · language · clock · notifications ·
desktop strip.

### Start

| | v1 | Real | Build |
|---|---|---|---|
| Button | 48 × 40 | 48 (M) | 48 × 40, at x 0 |
| Glyph | ~16 visible (24 icon at 88 %); four panes **in perspective** | exactly 16 × 16, x 16-31; four **flat** squares, 1 px between them (M; 1 px at 150 % too, so the panes are 11 and 12 there) | four filled boxes, not a font glyph; whole px |
| Colour | a setting | white (M); the accent under the pointer (K) | white; shade 1 on hover |
| Hover | white 12 % on the whole button | no capture | as an app's |
| Menu open | as an app in front | lit (K) | as an app in front |
| Right click | v1's own menu for Start. Its Win+X list is Windows 8.1's | Win+X menu (K) | v2's menu of today; Win+X in step 8 |

### Search and Task View

v1 has neither. In Windows each is a 48 button (M), search also a box, and the user can take all of them off.
**Leave both out**: Start searches as soon as one types, Win+Tab still works, and offering them would be options in a
look that has none.

### Apps

| | v1 | Real | Build |
|---|---|---|---|
| Button | 48 wide, one against the next | 48 wide, **1 px between: one every 49** (M) | 48, every 49 |
| Icon | 24, centred (x 12, y 8) | 24 (M) | 24 |
| Front | white 20 % | `#272727` on `#0f0f0f` = **white 10 %** (M) | white 10 % |
| Hover | white 12 % | no capture | white 7 %; in front 16 % (P: v1's 12 would outshine the real front) |
| Pressed | nothing of its own | a touch dimmer (K) | white 4 %; in front 7 % (P) |
| Line, open | 44 × 2 at the foot, white 60 % | **40 × 2, 4 in from each side** (M) | 40 × 2 |
| Line, in front | 44 × 2, the accent | **48 × 2, the whole button** (M) | 48 × 2 |
| Line, hovered | no change | grows to the whole button (K) | 48 |
| Line's colour | two colours | **one, front or not: accent's shade 1** (M: `#76b9ec`, `#9bd261`, `#68bb64`) | shade 1 |
| Several windows | **no sign** | the line is cut: 44, a darker 1 px (`#288527` beside `#68bb64`), 3 more. In front, the button's last 4 px are darker too: `#1f1d1c` beside `#272727` (M) | same: one plate 44 + one of 3 at half strength; a 4 px plate for the edge |
| Pins without windows | icon alone | icon alone (M) | same |
| Labels | none | off by default. On: 152 wide, icon and title, line all along (M) | none by default; with `app_names`, those 152 (step 8) |
| Names over the icons | none | a name for an app without windows; previews for one with them (K) | see 3 |
| More than fit | cut | further rows of the same list, one in sight; two small arrows, one over the other, at the list's right end, before the tray; an arrow or the wheel over the list goes a row up or down, at once. Nothing else of the bar moves or shrinks (K) | the same, rolling there in 200 ms; the arrows 17 wide, a scroll bar's width, glyphs 8 (P), the one with nowhere to go dim |
| Asking for attention | the whole button `#f7630c` α 0.7 (hover 0.85) | orange, flashes, then stays (K) | the whole button v1's orange but its line: three pulses, then α 0.7 until it is looked at. The same under the pointer |
| Progress | 4 px bar over the icon's foot | green filling the button from the left (K) | the same, over the line: green, yellow if it is paused, red if it failed; with no end known, a stretch that runs along (`bar/apps/calls.rs`) |
| Badge | red `#d13438`, top right | the app's own small picture at the icon's bottom right (K) | the same, 16 wide; with no picture the number in red, or a dot |

Clicks, wheel, dragging and pins do as in v2's other looks.

### Tray and system signs

| | v1 | Real | Build |
|---|---|---|---|
| Icons | 16, one every 24 | same (M) | same |
| Arrow | slot 24, glyph 14 | slot 24, ink 12 × 6 (M) | `E70E` at 12 |
| Hover | white 12 %, the bar's height | the bar's height (K) | as an app's |
| Signs | v1's own pictures for network, volume, battery, Bluetooth, microphone, bell | network, volume, battery; each its own button, slot 24, ink 16 (M) | network, volume and battery, **apart**, not one button as in v2 |
| Language | "ESP", "ENG" | three letters, 12 px, ink 21 wide, centred (M); only with two or more layouts (K) | later (step 8) |
| Icons in the arrow's panel | dragged in and out | same (K) | what the tray work brings |

Glyphs, **Segoe MDL2 Assets** (Windows 11 has the font too; these were drawn and looked at):

| | |
|---|---|
| Arrow `E70E` | Volume `E992`-`E995`, muted `E74F` |
| Wi-Fi `E872`-`E874`, `E701`; Ethernet `E839` | Battery `EBA0`-`EBAA`, with the bolt `EBAB`-`EBB5` |
| Notifications `E91C`, with some unread `E7E7` | the same in quiet hours `EE79`, `EE7A` |
| Start's rail `E700` | User `E77B`, documents `E7C3` (the sheet with a folded corner), pictures `EB9F`, settings `E713`, power `E7E8` |

`status::{network_glyph, sound_glyph, battery_glyph}` already give these codes. `F384`, v2's "no Internet", is Windows 11's
crossed globe; it exists in MDL2: keep it.

### Clock

| | v1 | Real | Build |
|---|---|---|---|
| Lines | time over date | same (M) | same |
| Sideways | **aligned right** | **each centred on the other** (M, three captures) | centred |
| Letter | 11 | digits 9 high = Segoe UI 12 (M) | Segoe UI 12 |
| Colour | date at 75 % | both the same white (M) | both white |
| Upright | line height 1.25 | digits at y 6-14 and 24-32 of 40: 18 from line to line (M) | same |
| Format | the locale's short date and time | same: `13:05`, `1:05 PM`, `26/12/2026` (M) | `GetTimeFormatEx` (`TIME_NOSECONDS`), `GetDateFormatEx` (`DATE_SHORTDATE`) |
| Button | sides 6, hover white 12 % | no exact edge visible | widest text + 2 × 7 (P) |
| Rests on it | - | the long date, as a name (K) | v2 says the day already |

`clock_seconds` adds the seconds; `clock_date` has nothing to do here: the date is always there. v2's `clock()`
(`app/src/run/clock.rs`) is fixed to 24 h and one line.

### Notifications button and desktop strip

| | v1 | Real | Build |
|---|---|---|---|
| Notifications | a bell among the tray icons | after the clock; glyph 16, its centre 28 left of the strip's line (M) | button 48, 4 px before the strip (P: it puts the glyph there) |
| Strip | **12** wide | **5: a 1 px line and 4** (M); line `#616360` on black, about white 38 % | 5 |
| Strip, hover | white 20 %, 150 ms | peeks at the desktop if that is on; off by default (K) | white 20 %; no peek |
| Click | Win+D; a file held on it 600 ms sends Win+M | shows the desktop, again brings all back (K) | Win+D, as one `SendInput` |

## 3. What comes out of the bar

| | v1 | Build |
|---|---|---|
| Start menu | drew its own, close to the real one | ours |
| Hidden icons | drew its own | ours |
| Calendar | none in this look: the click opened the notifications panel | ours, **done** |
| Volume, network | Windows' own, or v1's modern panels | volume ours, **done**; the network's sign opens v2's status panel, squared |
| Notifications | drew its own | ours, **done** |
| Menus | v1's modern menu with square corners | v2's menu, flat |
| Names, previews | v1's modern ones, floating | ours, square and on the bar |

### Start menu

| Part | v1 | Real | Build |
|---|---|---|---|
| Box | 648 × 600, square, on the bar, at x 0; border white 10 %; shadow blur 12, 4 down, `#000000` α 0.38; `rgb(30,31,38)` | ≈ 648 × 640, the user can resize it (M~) | 648 × 600, less if the screen is lower; the bar's glass, `#1f1f1f` α 0.94 (P) |
| Rail | 48 wide, buttons 48; from the foot up: power, settings, pictures, documents, user; `≡` on top **drawn, does nothing** | same buttons; it **widens to 256 with names** under the pointer (M~) | **done**: 48, names as tips; no `≡` until it widens (step 8) |
| List | at x 48, y 40; 272 wide; rows 36, 15 of them; icon 24 at 16 in; name at 52, 14 px | rows and letters 36, icon 24 at 16, name at **48** (M) | **done**: rows 36, name at 48, Segoe UI **12**, which is what all of the real menu's text measures (M) |
| Letters | 15 px, 600; "#" for the rest | a row of 36 (M); a click shows all letters (K) | **done**: the row, 12 px; the first on the line of the tiles' heading, centred 28 from the top (M). The letters' grid later |
| Folders | among the names, open in place, with a chevron | same (K) | needs folders from `programs::read`; flat first |
| On top | "Recently added", up to 3, for a week | "Recently added", "Most used" (K) | **done**: "Most used", up to six, when `start_used` is on (the count is `Started`'s). No "Recently added" |
| Search | typing filters: a 40 px strip over the list, results in the list's place, tiles hide | a panel of its own (K) | **done**: the field shows only once something is typed; what is found takes the width, up to 15 rows, and the list and tiles wait behind as they were |
| Tiles | 100 × 100, 4 between, 3 a row from x 324; heading row 36, text 13; white 10 %, hover 16 % + a 2 px edge white 50 %; icon 32 at y 22; name 12 px, 8 in, at the foot | medium 100, small 48, 4 between, 40 between groups, first at x 324; about white 10 % (M) | **done**: medium only, **the pins of the bar's Start**; icon 32 in the **middle** (M), name 12 px; the rest scrolls. With no pins the tiles are lent to seven apps every Windows has, under "Suggested": an empty place read as broken |
| Groups | "Pinned" and "Most used" (up to 6) | the user's own (K) | one, "Pinned" |
| What didn't fit | **was left out** | scrolls (K) | scroll it (`Roll`) |
| Power | 192 wide, rows 40; `#2b2b2b`, edge white 18 %: Sleep, Shut down, Restart | 256 wide on the wide rail, rows **32**, `#202223`, lit row `#38393a`, edge `#151617` (M) | **done**: 192 wide, rows 32, those colours |
| User | opens the account's page | lock, sign out, change (K) | **done**: account settings, lock, sign out, in the same box as power's |

It opens on the monitor asked from, with the list at the top and nothing marked; Escape, a click outside or a second click
on Start closes it.

### Hidden icons

| | v1 | Real | Build |
|---|---|---|---|
| Panel | square, on the bar (no gap), `#2b2b2b`, edge white 8 % | square, on the bar (K) | same, the bar's glass |
| Cells | 32, no gap, 4 of padding, 4 a row; hover white 12 % | no capture | 32, 4, 4 a row |
| Place | its right edge 8 past the arrow; 8 from the screen's sides | over the arrow (K) | centred on the arrow |

### Calendar, volume, network

| | v1 | Real | Build |
|---|---|---|---|
| Calendar | nothing | ≈ 336 wide, on the bar, at the right: big time with seconds, long date, month in 7 columns, the day's agenda (K, **no measures**) | **done**: 336 × 432; time in Segoe UI Light, 46 (P); date and month as the region writes them; six weeks. No agenda. The month is v2's (`lumbak_core::month`) |
| Volume | nothing in this look | ≈ 360 wide, on the bar, at the right; ≈ 100 high: output's name 15 px, speaker, slider, number 24 px; ≈ 240 with what plays (M~) | **done**: 360 × 100; the middle of the name 78 over the foot and of the rest 31; speaker 24 in the middle of x 34, track from 65 to 299, handle 8 × 24, number ending at 341 (M~). The outputs unfold up. What plays isn't there |
| Network | nothing in this look | list of networks, 360 wide, and three tiles (K) | v2's status panel, squared: the user's tiles, brightness, volume |

### Notifications panel

| | v1 | Real | Build |
|---|---|---|---|
| Box | 396 wide, from the top to the bar, at the right edge, square | same shape; width not measured | **done**: 396 |
| Top | "Manage notifications", a band of 48; links 12 px, accent | at the top right (M) | **done** |
| List | each app's under its name | same (K) | **done**: a row of 40 with icon and name, cards with 4 between, title and up to 4 lines, cross on the one under the pointer. An app shows 3; with more, its row says how many and a click unfolds them. The cross on the row clears all of the app's |
| Buttons and reply box | both | a row of grey buttons that share the width; a box with a send button (K) | **done**: at the card's foot, 32 high with 4 between, white 12 %; the box over the buttons, a line of the accent around it while it is open. No lists, no pictures |
| Foot | a line of 32: "Expand / Collapse", "Clear all notifications" | same (M) | **done**: a line of 40 |
| Tiles | 4 a row, 64 high, 2 between; glyph 16 at (10, 9); name 11 px, up to **two lines**, at the foot; white 12 %, hover 20 %, on: the accent | 4 a row, ≈ 88 wide, ≈ 4 between (M~) | **done**: v1's |
| Folded | the first row; the rest in 160 ms | same (K) | **done**; kept in `state.toml` (`tiles_unfolded`) |
| Brightness | **none** | a slider at the foot (M): the sun's middle at x 56, track from 83 to 331, its middle ≈ 54 over the foot and ≈ 35 under the tiles, no number (M~) | **done**, where a screen takes it: the one the panel is on, or the first that does |
| What tiles do | most opened a page of Windows' settings | most switch on the spot (K) | **done**: those the user chose for the status panel (`quick_wide`, `quick_small`; what each does, in ARCHITECTURE.md), and all settings the last |

Flight mode, night light, hotspot, battery saver and nearby sharing only open their page: Windows has no documented way to switch them. Left out: VPN
and location. Focus assist goes by a part of Windows that isn't
documented (`notes::set_quiet`, tried by v1 on Windows 11).

v1's tiles: network `E701`, focus `E708`, settings `E713`, project `E7F4`, connect `E703`, Bluetooth `E702`, VPN `E705`,
location `E81D`, flight mode `E709`, hotspot `E704`, snip `E7A8`.

### Menus, names, previews

| | v1 | Real | Build |
|---|---|---|---|
| Menu | modern, 220-320 wide, square; **no Windows 10 one** | flat, square, dark; an app's is a jump list (K, no measures) | v2's menu with radius 0, `#2b2b2b`, edge white 10 %, rows 32 (P). v2 has no jump lists |
| Name | hidden in this look | a small box over the button (K) | v2's, radius 0 |
| Preview: place | floating 8 px off the bar, round | **on the bar, no gap**, square (M) | on the bar |
| Card | picture up to 220 wide, head 30 | 213 wide, 139 high; picture 200 × 94; title band 37, icon 16, letter 12 (M) | 213; the picture as tall as its window asks |
| Colour | modern glass | `#1f1d1c`; under the pointer `#272727` (M) | those |
| Close | red `#e81123` | on the card under the pointer, red (K) | same |
| After | 400 ms; stays 350 / 300 ms once left | 400 ms (K, `ExtendedUIHoverTime`) | v2's waits |
| Look at the window | after 400 ms on a card | at once, others turn to glass (K) | leave out |

## 4. How it moves

v1's times are from its code. Windows' are the Fluent design's published ones (K): none was measured on a real one.

| What | v1 | Windows 10 | Build |
|---|---|---|---|
| Hover, press | 83 ms, ease out | 83 | 83 |
| Line of an app that comes to the front | cut | about 167 | 167: `Plate` moves it |
| Start opens | up 14, fades in 150, lands in 240, slowing down | rises from the bar, 250 | up 40, 250, `cubic-bezier(0,0,0,1)`, cut by the bar's top edge |
| Start closes | 120, fades | 167, `cubic-bezier(1,0,1,1)` | 120, fades |
| Rail widens | - | about 167 | step 8 |
| Hidden icons | up 8, 140, `cubic-bezier(0.33,1,0.68,1)` | rises | 167, up 8 |
| Notifications | from the right, 260, `cubic-bezier(0.1,0.9,0.2,1)`, fades in 200 | from the right, 250 | from the right, 250, `cubic-bezier(0,0,0,1)`; back there in 167 |
| Calendar, volume | - | rise from the bar | as Start |
| Previews | v1's modern ones | fade in; the panel glides from one app to the next | v2's glide |
| Tiles that move | 200, `cubic-bezier(0.1,0.9,0.2,1)`; fade 150 | about 250 | v2's |
| New tray icon | slides and fades, 180 | cut | v2's: nothing changes in a cut |

**No swing anywhere**: nothing in Windows 10 goes past its place and back. v2's glass springs do, and a press gives 2 %:
both off in this look. `Plate`'s spring (damping 0.92) is near enough for the line.

## 5. What v2 already has

| Part | In this look |
|---|---|
| Load pill | **Stays**, if its widget is on: a flat block of the bar's height just before the arrow, no glass of its own, same numbers, hover as an app's. Its island: square, on the bar |
| Main pill | **Goes**: Windows 10 has no such thing and no place for it. Its month goes to the calendar; what plays could go to the volume's flyout (not built); the timer has no place here (say so in the settings). New notifications: a box of 364 over the corner by the clock that comes from the side (`TOAST10` in `app/src/bar/main_pill/notice.rs`), with Windows' own banners turned off while it does; `quiet_banners` isn't asked |
| Status panel | Opens, squared, from the network's and the battery's signs. Its volume and outputs feed the volume flyout too |
| Start menu | Same programs, field, search, keys and reading of icons (`app/src/bar/start.rs`); another layout, and it doesn't pour out of its tile. Of `start_menu` only `windows` counts here: that one stays Windows' own |
| Previews | Same live pictures (`Thumb`), another box |
| Tray | Same icons, clicks and order; arrow and hidden icons from the tray work |
| Alt+Tab, settings window, hiding, full screen, monitors, pins | As they are |
| Liquid glass, corners | Don't apply: square and flat |

Which of today's settings count here (the others are asleep in the settings window):

| Setting | Here |
|---|---|
| `hide_automatically`, `screens`, `alt_tab`, `start_with_windows`, `widgets`, `load_*` and `ai_*`, `clock_seconds`, `drag_previews`, `language` | as in any look |
| `position` | top is Windows 10's too (K): the same bar with the line still at the buttons' foot (K), panels falling from it. In v2 too (`ARCHITECTURE.md`, "At the other edges"): in the volume flyout the outputs unfold under the slider. Left and right are too, below |
| `app_names` | wide buttons: step 8 |
| `islands_glass`, `corners`, `pill_*`, `quiet_banners`, `start_menu`, `window_marks`, `clock_date`, `order` | not read: the look decides |

| v2 lacks | Where |
|---|---|
| One bar instead of islands: `shapes()` centres five glasses in a row, and `lay`, `middle`, `beneath`, `tray_box`, `show`, `sign`, `peek`, `press` and `shine` count on it | `app/src/bar.rs` |
| A bar on the edge itself: `thickness()` is `lift + HEIGHT + MARGIN` (6 + 40 + 6 with `--take`; here just 40, so both are 0) | `bar/row/away.rs`, `run/begin.rs` |
| A glass with no rim, no swing and its own saturation: the white rim (α 46 of 255), blur 30 and saturation 1.5 are fixed | `crates/compose/src/glass.rs` |
| Segoe UI and MDL2 by name: `Text::new` takes Segoe UI Variable first, `Text::glyphs` Segoe Fluent Icons | `crates/compose/src/paint.rs` |
| Windows' accent and modes | the accent done: `app/src/accent.rs`, `crates/platform/src/shell/colours.rs` |
| The desktop shown and brought back; three signs apart; the notifications button; the clock by the locale | `crates/platform`, `bar.rs`, `run/` |
| Tiles, a lettered list | done: `app/src/bar/start/ten.rs` |
| Folders of programs | `platform::programs`; not built |
| Attention, progress, badges | done: `app/src/bar/apps/calls.rs`, `crates/platform/src/shell/calls.rs` |
| Language, jump lists | nothing yet in any look |

## 6. The plan

Every step can be seen on the screen by itself. The look could be chosen in the settings from step 4 on.

| # | On screen | Work |
|---|---|---|
| 1 | One flat black bar, 40 high, edge to edge, with today's apps at the left and the rest at the right | **Done** (`crates/core/src/layout/flat.rs`, `app/src/bar/looks/flat.rs`). A flat `Glass`; `lift`, `MARGIN` and radius 0; where each part goes, as a pure function in `crates/core` with tests. The pill's glass is not made |
| 2 | Start, the apps and their lines as Windows' | **Done.** Flat glyph, 48 every 49, fills, the line (40, 48, cut for several), accent read. All plates: nothing is painted when the front changes |
| 3 | The right side as Windows' | **Done.** Clock in two lines, signs apart, notifications button, desktop strip, load block, no tray on the other monitors |
| 4 | Previews, names, menus and hidden icons square, on the bar | **Done**, and v2's own panels too, squared: the signs' come up in the right corner. All the cards are as high as a window of 16 to 9 asks, and have no cross. Offsets, radius and colours over what there is. **The look can be offered from here**, with v2's Start, square, at the left edge |
| 5 | Windows 10's Start: rail, lettered list, search, power | **Done** (`app/src/bar/start/ten.rs`): new layout in its own file, over the same `Start` data. How deep it stands is one function, `Bar::ten_foot` |
| 6 | Its tiles | **Done**: from the pins; `Roll` for what doesn't fit |
| 7 | Volume flyout, then calendar, then notifications panel | **Done** (`app/src/bar/flyout.rs` and its three). Left out: what plays, in the volume's; some tiles, in the notifications' (section 3) |
| 8 | Light mode and accent on the bar; names on the buttons; attention, progress, badges (**done**); language; widening rail; Win+X | Each when asked. Light mode needs captures first |

**At a side of the screen** a flat bar isn't offered for now: with `position = "left"` or `"right"` it lies at the bottom
(`Settings::edge`), and the settings window has only the two other edges. What follows is built, and only its tests ask for it (from
memory of the real one, not measured): Windows 10's vertical taskbar, 62 px wide: Start on top, the buttons down with their line at the screen's edge, the load, the tray's
icons and the three signs two abreast, the clock over its date, the notifications' button and the desktop's strip at the end.
The apps that don't fit go to further columns, with the two arrows beside each other. Start opens from the top corner,
the volume, the calendar and the Action Center from the bottom one, all beside the bar.
Not as there: Windows' buttons are lower than a square at a side and its bar can be dragged wider; here they keep their 48
along and the bar its width.

**Folders of apps** (ours: Windows 10's bar had none) are the ones of the other looks: a button with the small icons of its apps, the line
under it as any app's, and a square dark box on the bar with the apps in it, each with its own line.

In the Start menu they are as Windows 10's own: a tile with the small icons of its apps, made by holding one tile over another; a click
drops them under its row, with the name over them, and the rest goes down. A tile is dragged to another place too.

**Not to build**: search box, Task View, small icons, tile sizes, live tiles, network
flyout, desktop peek, touch spacing.

How it stays within [the budgets](ARCHITECTURE.md):

| | Cost (worked out, not measured) |
|---|---|
| Glasses | 1 for the bar instead of 5: fewer blurs, though a wider one |
| Hover, front, line | plates: 0 bytes, 0 painting |
| Start's box | 648 × 600 × 4 = 1.5 MB at 100 %, 3.5 MB at 150 %: made when it opens, dropped when it has closed. Measured, with 20 pins: 17.6 MB in the process before, 18.5 to 19.1 open, 18.5 closed again, the same after four times |
| Notifications panel | no picture of its own size: the cards near what shows. Measured, full: 11.0 MB in the process against 9.2 before any |
| Calendar | its seconds, while it is open: 1.2 Mcycles/s, nothing painted |
| At rest | the clock's minute, as today. No thread, no timer. Measured: as Islands, 0.2 Mcycles/s and 11.4 MB |
| Painted | the clock by the minute; signs, tray and icons when they change; never for the pointer |

## 7. What went wrong in v1

| Trap | How to stay out |
|---|---|
| The look was a template: moving one setting made it something else, and nobody knew which | One value of `look`; the other options that don't apply are not read, and are asleep in the settings window |
| Two blacks for the same look, in two files | One table of constants, in one file |
| Padding at the ends of the bar, so the pixel in the corner missed Start and the desktop strip (`fe5de02`) | Hit boxes reach the screen's edge. Test (0, height − 1) and (width − 1, height − 1) |
| The bar raised itself on hover and covered Start's lower edge, which sits right on it; raising Start again hid the previews (`17f0a20`) | v2 has one window per monitor: order the visuals once, panels over the bar |
| Start's opening slid nothing: laying it out had already moved it to its place (`ac590e2`) | `put` first, then animate |
| Motion started by a click jumped after a while at rest (`1be7d0b`) | The compositor's clock, never ours |
| Tiles took no clicks after fading in: their boxes were still 0 wide (`4d0c2c7`) | Hit boxes from the layout, never from what is showing |
| Tiles that didn't fit just weren't there | Scroll |
| The toolkit put 4 px between the hidden icons and the last column fell out (`f2ad7cb`); the cells were first 40, then 32 (`1be7d0b`) | 32, and the panel's width is worked out from them |
| Search marked no first result, so the first arrow went to the second (`a937a62`); files coming in moved the mark (`5a34843`) | v2's search as it is; if the list has nothing marked, the first arrow marks the first |
| A touchpad's small wheel steps scrolled nothing (`61ba1e9`) | Add the parts of a notch up |
| Windows' quick settings stayed open over the notifications panel (`1be7d0b`); two panels at once (`7aa0655`) | One panel at a time, ours or Windows': `flyouts::press` before opening |
| A second click on Start or the clock opened again what the press had just closed | `flyouts::pressed` |
| Win+N typed an "n" in the app on a real Windows 10 | Open Windows' flyouts by their address (`ms-actioncenter:`), not by keys |
| Explorer's own "show desktop" does nothing while its taskbar is hidden | Win+D as one `SendInput`, marked as ours so that our key hook lets it by |
| The desktop strip and the widget for the same, both on (`92fcedd`) | One: the strip |
| An app's progress shown as a red number (`70ff867`) | Progress and badges are two things |
| The names of the notification tiles cut at one line | Two lines, 11 px |
| Start drew a `≡` that did nothing | Draw nothing that does nothing |
| The accent was a setting, so the bar never matched Windows | Read it |

One trap in the pictures themselves: one capture at 150 % has the apps every 66 px and the tray every 32. The likely
reason is Windows 10's wider spacing for tablets. Its bar height and line agree with the others; don't take its widths.

**Still to be seen on a real Windows 10**: hover and press fills, light mode, the calendar's and the notifications panel's
sizes, the menus, and how long anything takes.
