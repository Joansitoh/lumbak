# The looks

Base, Windows', macOS', and the colours, plates and waves they are made of.

## The waves

**The waves** are five bars, 2 px thick and 12 high at their strongest, that stretch from their middle: visuals with one small
picture painted once, which their colour is poured through (`compose::Waves`): another colour is an animation, not a paint. They are five of the
sixteen bands that are heard, from low to high. One property set for all the monitors (`compose::Sound`) holds the last four steps of
the sound and a clock, and every bar's height is tied to them by an expression: where the clock is between two steps. The
clock is the only animation, started when the sound is; fifteen times a second the loop writes the next two steps as plain
numbers and the compositor takes the bars through them at the display's rate, with no paint. (Starting an animation for
each change, as it first did, cost more than twice as much on our side: 14.7 against 6.5 Mcycles/s on the loop's thread.) The steps come from a thread of ours (`platform::levels`) that hears
Windows' own mix (a loopback of the default output) and brings it down to 12,000 samples a second; `core::waves` makes thirty
spectra a second of the last 43 ms, 50 Hz to 5 kHz, with a fast rise and a slow fall. The peak meter of the output is cheaper, but
it is one number: every bar would do the same. The thread and the capture exist only while a track plays, its face shows on a bar that
isn't out of the way, the sound isn't muted, the screen is on and the session isn't locked (`platform::awake`):
all of it is asked in one place, at the end of each turn of the loop, as with the bars that hide. In silence nothing is
told, so nothing is drawn. `--fake-songs` shows made-up songs with a made-up sound (and then the panel's card; `--fake-songs panel`, only that), and `--still` keeps the waves from
moving: `budget.ps1` uses it, or music on the PC would count as rest.

## Plates

**Plates** (`compose::Plate`) are boxes of one colour with round corners that spring to where they are told; they are
shapes of the compositor's, never painted. The marks under the apps are plates too: a dot under an open one stretches
into a line when its window comes to the front, and a change of the window in front paints nothing.
What the PC does (sound, brightness, power) is the quick settings' business and never goes here, and the other way
round.

## The accent

**The accent** (`app/src/accent.rs`; the rules, with tests, in `core::accent`) is the colour of what is on or chosen: ours, Windows' or one of
the user's. It is three numbers of the process, ours and a flat bar's two, and asking for it is one read.

- *What is a plate follows by itself.* A plate, a ring, a rail or a caret made of it (`Tint::Live`) shares the one brush there is of that
  shade (`compose::tint`), and `Painter::recolour` tells those few brushes: all of them on every monitor go to the new colour together, in
  160 ms, with nobody going through them and nothing painted. Such a plate is never told a tint of its own.
- *What is painted keeps the colour beside what it says*, and is painted again only when either is another: the greeting's dot
  on the pill, the buttons and today in its panel, the settings' small pictures cross with the old ones; the charts and the bars of the
  widgets are painted over at once. (The waves, without a picture to take their colour from, go to it.) What is painted often anyway, or anew each time it opens (what is selected in a field,
  the Performance page's line, Windows 10's calendar), has it from the next time.
- *While it is picked by hand* only the brushes follow. What is painted, and the bar's icons, wait for the hand to let go.
- *What is written on it* is white until white is lost (2.5 to 1; for the small sign in the play button, 4), and then dark: the tiles of the status
  panel, today's number, the play sign, and in the settings the words, marks and signs on what is chosen, whose white knobs get a dark edge.
- *On a flat bar* (Windows 7's glass too, which is of that colour) it is Windows' own accent and its light shade, unless the user chose a colour: then that one, darkened until white
  is read on it, and a lighter one for lines and links. Windows 7's and 8.1's bar, panels' glass and box of hidden icons go to the new one (`Bar::recolour`);
  a panel of theirs that is open at that moment has it from the next time it opens. The blue of 7's links and of what is chosen in its white sheets is
  its own, whatever the accent.

`--fake-accent` goes through them by itself in some 17 s; with `--settings 1` the row that chooses it goes along.

## The dye

**The dye** (`compose::cloth`; the rules, with tests, in `core::tint::Dye`) is the colour of all our glass, chosen in Settings > Colors and background
(`bar_tint`, `bar_tint_strength`): the bar's, the panels', the menus', the previews', the card of a notification, Start's and our Alt+Tab's.
`accent::tell` says it once, with the accent, for it may be of it.

- *Each thing keeps its own tint in the code* (`TINT`, and `PANE` for what is there to be read), and the dye makes of it what is seen: another colour, and more or
  less of it. So a panel still lets less through than a pill; undyed, at 50 %, all is as it is written, and at 100 % nothing is seen through any of it.
- *One brush for each tint*, shared by all the glasses that have it (`Glass::new`), as with the accent. While the slider or the picker moves, those two or three brushes
  are told and the compositor takes them there in 160 ms: no glass is gone through, made or painted. A glass of that kind is so never told a tint of its own (`Glass::tint`).
  The liquid look has the same tint over its bend, so the same brushes.
- *How blurred what is behind is* (`bar_blur`; `core::tint::blurs`) goes the same way: one number, which the blur of every glass counts with (`Cloth::blurs`), and
  the lens of every monitor for the liquid look. It is told, and the compositor does the rest.
- *Solid glass has nothing to blur*: its blur has no size while the dye covers all, nor has the bend, and in the liquid look the pictures of the windows go.
  (The gain on the graphics card is reasoned, not measured.)
- *White is read on it*: a colour is darkened until white has 7 to 1 on it, which leaves some 4 for the fainter words. There is no light bar.
- *Not dyed*: the settings window and what floats on its own in a colour of its own (the big player, of its cover). Nor Windows' looks, which are painted in theirs.

## Base

**Base** (`look = "base"`; `app/src/bar/looks/base.rs`) is the islands' program on one bar as long as its edge and flush against it, at any of the
four. All of it is the islands' code; what changes:
- *One glass*, the ground (`Base::ground`), blurred or liquid. The pills are boxes over it that only hold (`Glass::bare`), so there is one blur, or one
  bend, in place of six. It goes 24 px past the screen's edge and its two ends, so its line and the curve of the liquid look are only seen on
  its inner side. 40 px high (44 wide at a side), and the strip kept for it is that.
- *The placing* (`lumbak_core::base::places`, pure): the apps in the middle of the screen, what the order has before them from the start of
  the bar and what it has after them up to its end. With less room the apps are pushed off the middle; with none, it is a row as the islands', that
  compresses or scrolls.
- *The light* under the part the pointer is on is one plate on the ground that goes from part to part: brighter with the button down, with the part
  in the hand, and under a part while its panel is open. The apps have theirs, as always.
- *Panels.* A part has no glass to grow, so its panel is one of its own, as on a flat bar (`Bar::boards`, `Bar::apart` says which bars): born as the
  part's box, it grows out of it to stand over the bar, and goes back into it. The part stays and goes on telling. The main pill's comes out of
  the clock if that was clicked, which may be at the other end of the screen (`Bar::comes_from`); the clock's own month, always.

## Windows 10's look

**Windows 10's look** (`look = "windows10"`; `app/src/bar/looks/flat.rs`, with the measures of [WINDOWS10.md](../WINDOWS10.md)) is
the same bar with other clothes. There is one sheet of glass, the ground, from side to side on the screen's edge; the boxes
that were pills go over it and are nothing by themselves (`Glass::bare`), so all that hangs from them, tiles, tray,
clock and load, is the code of the islands. Where each goes is `lumbak_core::flat::row`, a pure function with tests: Start and
the apps from the left, the rest from the right, and too many apps are cut before they reach it. The main pill is not
made. The rest of the bar asks `flat.rs` for the little that changes: the step from app to app (`Bar::slot`), a corner's
radius (`Bar::round`), what is between the bar and what is over it (`Bar::above`), what a panel is made of (`Bar::pane`).

What says that an app is open, in front, under the pointer or pressed are plates on the ground, four for each app and five
lights that take turns: the compositor fades them (83 ms) and stretches the line (167 ms), and nothing is painted. The colours
are Windows' accent and its light shade, read again when Windows says that they changed, or two shades of the user's own (`accent`). The panels of the signs (but the sound's) and the load are flat
glasses of their own, made the first time each opens and kept; what a panel came out of stays lit while it is open. Nothing
swings here (`Glass::flat`).

A bar is of one look, and of one language, for life. When another is chosen, the bars go under the edge and 260 ms later others come up, by the same
way as when a monitor comes or goes. The other monitors have no tray, signs nor notifications button. The
desktop's strip is Windows' own: Win+D. `--fake-flat` has a made-up pointer go over all of the bar and open
what comes out of it, and says how much was painted.

## A look of Windows' is a table

**A look of Windows' is a table.** `Look::flat` says which looks are flat, and `app/src/bar/looks/skin.rs` has a `Skin` for each of the three: its
sizes along the bar (`lumbak_core::flat::Measures`), what each sheet that comes out of it is made of and what is written on it (a `Stuff` for each
`Kind`), Start's mark, the arrow's and the notifications' signs (`Drawing`), what is under an open app (`Under`) and how strong a light is. A bar
has one skin for life. What only one look has is in files of its own. So a fourth flat look is an entry in `Skin` and in
`Measures`, a line in `Look::flat`, and those files.

## Windows 8.1's look

**Windows 8.1's look** (`look = "windows81"`; measures in [WINDOWS81.md](../WINDOWS81.md)) has of its own the plates under open apps
(`marks81.rs`), the volume (`flyout/volume81.rs`), the calendar's page (`EIGHT` in `flyout/calendar.rs`) and
the white box with a link at its foot that both are in (`flyout/white.rs`). Its bar is the accent, darkened only until white reads on it
(`lumbak_core::tint`), and clear: `Glass::clear` has no blur, as 8.1 had none. The clock's hands are two plates
turned by the compositor once a second, while the box is open. Its pane at the right edge is the notifications' panel with another
width, another band over it and another foot: the list asks what is under it only through `Below` (`flyout/notes.rs`), which Windows 10's quick actions
are (`flyout/actions.rs`) and the six tiles too (`flyout/charm.rs`; which they are, what each does and where they go is
`lumbak_core::charm`). A tile is painted again only when it says something else; the volume's number is `Digits`, so a held slider
paints nothing. The white box over a tile is made when it is asked for (`Spot::Over`) and dropped when it has gone; while it is
there the list answers nothing, and a click on it only puts the box away. The flag and the signs that aren't the sound's open the pane.

Its Start (`start/eight.rs`, `Bar::eight`, in the place `Bar::ten` has for Windows 10's) is all of the screen but the bar: a `Rise`, and on it a
strip of two pages, the tiles and the apps, each a `Strip` that rolls sideways, and the search's pane on a strip of its own. What
there is, what is found, the icons, the right click and running as administrator are `start.rs`'s and `start/item.rs`'s. A tile is a plate in its
icon's colour (`tint::of_icon`, a quarter darker), a coat for the light over it, its name and its icon, each painted once. Only what shows
or is within two screens of it is there (`eight_supply`), and the apps' page is painted the first time somebody goes to it; the
wheel, the arrows and the turn of a page only move strips. The user's picture is read once a time it opens, off the loop, by what Windows 7's
Start has for it (`start::read_face`). Of the previews and the menus it has only paint: a card's plate, its red cross and how high an item is (`marks81.rs`).

## Windows 7's look

**Windows 7's look** (`look = "windows7"`, with the measures of [WINDOWS7.md](../WINDOWS7.md)).
What only 7 has is in `app/src/bar/looks/aero.rs`: the orb, the frame of an app in its five states, the light under
the pointer, the flag and the strip at the end. Its glass is the same blur under a gradient of the compositor's, a `Coat`
(`crates/compose/src/glass/coat.rs`), and its shadow a nine-grid: a surface of any size with nothing painted for it. The orb (three
pictures) and the flag are painted once. The light (`Glow`) is one gradient cut by the frame that the compositor slides to the
pointer with a spring (250 ms) and fades (100 ms in, 250 out); its colour is that of the app's icon, worked out from its small
picture when the pointer comes to it (`lumbak_core::aero::dominant`). At rest nothing runs, and going over the bar paints nothing.
Its panels are white sheets in a frame of glass (`skin::FRAME`: the page is a part of the coat, under what the panel says), over the sign
they came out of. `flyout/frame7.rs` has what they share: the links at the foot, what lights up under the pointer, and the pictures,
drawn from simple shapes. `flyout/volume7.rs` is the volume: its outputs come in a wider sheet that takes the place of the narrow one, with the
slider where it was. `flyout/rows7.rs` is the network and the battery, two signs that open nothing in the other looks. The clock is
`flyout/calendar.rs` on its page `SEVEN`; the hidden icons are `drawer.rs` with three to a row and a link that starts its mode. The flag's is the
one list of `flyout/notes.rs`, which each of the three looks has on a `Page` of its own (sizes and inks); `flyout/notes7.rs` is what 7 has over
it and under it, by the trait `Below`. That panel is as high as what it holds, while it is open too: every part of a coated `Rise` is tied to
its numbers, so `Rise::tall` animates one of them, and what is at its foot (`Rise::stick`) goes along.

Its Start (`start/seven.rs`, `Bar::seven`) is a coated `Rise` in the corner. It is beside `start/ten.rs`, and both use the columns that roll
of `start/pane.rs` (`Pane`, `supply`); what is found, the keys' rules, the icons, the right click and running as administrator are `start.rs`'s and `start/item.rs`'s.
It has three such columns, one of which shows: the pins and the most used, all the programs, and what is found. Something typed widens
the four plates of the white pane on the compositor's springs, and the links, the picture and "All Programs" fade; nothing of them is painted again.
The user's picture is read off the loop each time it opens (`programs::face`: the file Windows keeps for the account), and kept, so that
the next time it is there from the start; it is painted only if it is another. Nothing is read or runs with the menu closed.
The folders of "All Programs" are the shortcuts' own (`programs::read(true)`, asked for only in this look: about 150 ms more the first
time, off the loop); one that opens moves what is under it as a pin that goes does (`settle`), and only its own rows are painted.

Its menus are `menu.rs`'s: the same items, places, clicks and keys. `menu7.rs` has the layout, the painting and the two glasses (a jump list and a
plain one, `skin::JUMP` and `skin::SHEET`), with the words over the light. As the two are of different glass, one that replaces another is new.

## macOS' look

**macOS' look** (`look = "macos"`, with the measures and the workings of [MACOS.md](../MACOS.md)).
It is two `Bar`s on each monitor, each by options of its own that `lumbak_core::mac::dress` makes of the user's: the Dock is an island with only the apps, the
menu bar the look Base at the top with the rest. `Settings::strip` marks those options and is never written; `Bar::set` dresses whatever it is given. `build` makes the
menu bars first, then the Docks, and what is hooked comes after: so `bars[0]`, the one that tells of what is new and the first bar on a monitor are the ones with the
panels, and what wants the apps asks for `bar::with_apps`. What is only of this look is in `app/src/bar/looks/mac.rs`, and the rest asks `Bar::is_dock` or `Bar::is_menu`.
The Dock's magnification is `compose::Swell`: expressions over one property set, with the curve in `lumbak_core::mac::Growth`, which says it both as a number and as an
expression so that the two can't differ. A move of the pointer sets a number and paints nothing.

## Windows Vista's look

**Windows Vista's look** (`look = "windowsvista"`, with the measures of [VISTA.md](../VISTA.md)).
It is Windows 7's with other numbers and coats: `Skin::VISTA`, `seven::VISTA` (a `Cut`), `calendar::VISTA`, `VISTA_FRAMES` (`Bar::glazed`); a bar's height is its
skin's (`Measures::high`), no longer always 40. What only it has is a button with a title for each window (`Measures::titles`, `Bar::titled`).
`crates/core/src/apps/titles.rs` decides: how wide the buttons are for the room there is (`Lane`), and which apps have all their windows in one
when they don't fit (`together`). `app/src/bar/looks/titles.rs` has the rest. Each such bar says how much room it has (`titles::room`), and the loop's
list of apps is split for it (`titles::split`, called where the apps are given to the bars: `Apps::on`): one entry for each window, the pins
with none before, as small icons. So clicks, menus and pictures work on what is there, without knowing of titles. The title is a surface that goes
about with its button, painted when it says something else or has another room; the frames are plates that fade. The list of a button
with several windows is a menu (`Of::Windows`), and Alt+Tab's band is `How::band` in `crates/core/src/switcher/switch.rs`: the same room for all, under the title.

## Windows 10's flyouts

**Windows 10's flyouts** (`app/src/bar/flyout.rs`, and one file for each under `flyout/`) are what the sound's sign, the clock and the
notifications button open in this look. Each is another layout over what v2's own panels show and do: a click in one is the same `Spot`,
answered by the same code. They stand in the right corner, on the bar's top, one at a time. All are a
`compose::Rise`, made when it opens and dropped once it has gone, so closed there is nothing of them: no surface, no timer.

- **The volume**: the output's name, its sign (a click mutes), the slider and the number. With more than one output an arrow unfolds
  them over the name (`Rise::cut`), and choosing one folds them. The wheel over it turns the volume. The slider and the
  figures paint nothing while they move.
- **The calendar**: the time with its seconds, the date, and the month in six filled weeks (`lumbak_core::month`), written as the user's
  region says, or in the language chosen, and begun on the region's day. The date and the month's name go back to today. The seconds tick only while it is open: a
  timer of its own, set again to each whole second, ended when the calendar goes.
- **The notifications**: 396 wide, from the top of the screen to the bar, in from the right. Each app's together, three of them until its
  row is clicked, a cross on the one under the pointer or on the app's row. The list rolls by the compositor, and only what is near what
  shows is painted. Buttons and the box to answer in are at the foot of their card (`reply.rs`). The button on the bar is filled while there is one that hasn't been there with the panel open (`Mind::looked`).
- **Its quick actions** (`flyout/actions.rs`), under the list: a line with "Expand" and "Clear all", tiles four a row, and how bright the
  screen is. Which tiles there are, how high they are folded and how the notifications go under their apps is
  `lumbak_core::action_center`, with tests. What they show and switch is the quick settings', by the same choice of the user's (`quick_wide` and `quick_small`, in one
  list; no list opens, a tile that has one opens Windows' own; Windows' settings are always the last).
  Folding moves one strip and two cuts together (`Roll::glide`, `View::cut`) and paints nothing; whether they are folded is in `state.toml`
  (`tiles_unfolded`).

`--fake-flyouts` opens and uses the three over made-up things (in Windows 8.1's look its six tiles too), with nothing reaching Windows (one alone: `--fake-flyouts volume`,
`calendar` or `notes`; `again` opens them twelve times over). With the islands it plays what notifications carry, in the pill's panel. Measured in a release build at 100 %: open in 1.2, 1.5 and 0.8 ms (3.2 with a full
list); the process goes from 9.2 MB to 9.3 with the first two, and to 11.0 once a full list of notifications has been seen, and stays there after
twelve rounds of the three (11.0 to 11.3). At rest with the calendar open, 1.2 Mcycles/s and no paint; closed, 0.3 to 1.0, as before.
