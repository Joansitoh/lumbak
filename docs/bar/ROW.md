# The row of pills

Where each part goes, how the user moves them, the bar at other edges and out of the way.

## How big the buttons are

`button_size` (`Settings::buttons`) gives the place each app takes and its icon: `OURS` in `app/src/bar/looks/flat/sizes.rs` for our
looks, and a `Skin` for each size in Windows' (`Skin::of`). A bar has the size it was made with, as its look: another size is another
bar (`Bar::suits`). When the row is compressed the icons keep their size and the places go down to `fit::CLOSEST`, never up to it.

## What the user writes with

Before the system's signs, where there is more than one keyboard or input method, goes the one in use (`language_sign`;
`app/src/feeds/writing.rs`): three letters, or one sign for Chinese, Japanese and Korean. In the string of signs it is one more, of a
private code that no typeface has, and `Bar::sign` writes the letters in its place. `lumbak_platform::methods` lists them, as
Windows' own switcher does (`ITfInputProcessorProfileMgr`). Windows tells nobody
when it is another (the shell hook's `HSHELL_LANGUAGE` never comes: seen on Windows 10), but it gives the window in front its place
again, before the change with Win+Space and after it with Alt+Shift: from then it is looked at seven times in a second and a bit,
off the loop, and only with more than one. A click has
the list of them (`App::writing_asked`), a second one puts it away. A keyboard is asked of the app in front
(`WM_INPUTLANGCHANGEREQUEST`), and an input method of Windows (`ActivateProfile`). Whether an input method is writing its own signs
or Latin letters isn't said: only itself knows.

## A row wider than its monitor

**A row wider than its monitor** (`app/src/bar/row/fit.rs`; the option is `overflow`). To *compress*, its parts give up room in
this order, each only as much as is still needed (`lumbak_core::fit::compress`, pure, with tests):

1. The air: between the pills 8 px down to 4, at each end inside of the short ones 22 down to 12.
2. The widgets, one after another, told the short way: numbers without their marks, rings without their numbers. (The
   network's keep their arrow, or one couldn't be told from the other. The notifications', wherever they are, the newest icon alone.) It is all of a widget or nothing, so what
   it saves too much goes back to the air.
3. The room of the song's words: up to 234 px, down to 84.
4. From one app to the next: 40 px down to 32. The icons keep their size.

What is still too wide scrolls. To *scroll*, nothing is given up. It is worked out with every panel closed: opening one changes nobody's
form. It is asked again only when the row is laid out again: something came, went or changed width.

*Along the row.* The pills are in one box (`compose::Slide`) whose offset is one number on a spring: a notch of the wheel is a new
target for it, and no glass is told (0.2 ms of ours, with the pointer's boxes). `Glass` takes and tells px of the screen as always
and counts from the box by itself, and `Bar::shapes` answers with it counted: whoever asks where a pill is (the pointer, the lights, names,
previews, panels, menus, what is dragged, the tray's places) is right without knowing of it. The wheel goes along it over the apps, Start, the widgets, the clock
and the gaps, 96 px a notch; over the main pill and the status it is still the volume, but with Shift held. A sideways wheel, or two fingers
sideways on a touchpad, goes along it anywhere. With a panel or a menu open, or something in the hand, it stays. An app that comes to the front is
brought into sight, as is what a panel comes out of; closed, the row goes back to where it was left. Not done: what is dragged to
an edge doesn't push the row along.

*The fade.* In the last 40 px before an edge with more row past it, all fades out; how much is how far there is to go,
so it comes and goes with the row. The row can't be masked whole: in a layer a glass would see only the layer and
not what is behind the window. So each glass has its backdrop, its shade and all it holds masked by the same two strips
(`crates/compose/src/moves/slide.rs`), which expressions keep at the edges of the monitor. Painted once; put on when the row stops
fitting (1 ms) and taken off once it fits again. Nothing runs for it per frame.

*Windows 10's look* has none of it, and the option is asleep there: Windows 10 has no such choice, and we do as it does (`app/src/bar/looks/rows.rs`).
The apps that don't fit go to further rows of the list, one row in sight, and two small arrows come at its end; Start, the widgets, the tray and
the clock stay as they are. How many go in a row is `lumbak_core::flat::row`'s, with tests: with the arrows there may be one less. The tiles and the marks
under them are on two strips in one window as high as the bar (`compose::View` and `Roll`, those of the menus' lists): another row is a new target
for each strip, 200 ms away, and another notch takes them on from where they are. An app has the same place across in every row, and which one is under the
pointer goes by the row in sight, so names, previews, menus, lights and dragging land on it. An arrow clicked, or the wheel over the apps' room,
goes one row; elsewhere on the bar the wheel is what it was. The row of an app that comes to the front comes too, but not while a menu or
the previews of another are being used. An app that changes row leaves one place and comes in at the other, with its marks: only one going along its own row
slides. Not done: a dragged app stays in its row.

`--fake-overflow` plays all of it with made-up apps: in 36 s, and with `look = "windows10"` or `"windows81"` its rows in 18 s.
The tests in `fit.rs` lay out a whole bar on a monitor that isn't there (`Screen::unseen`, windows never shown) and look for every app under
the pointer, with 1 to 59 of them and all along the row; and in Windows 10's look on every row.

## Putting the bar in order

**Putting the bar in order** (`app/src/bar/row/arrange.rs`; what the loop does of it, `app/src/acts/hand.rs`; what decides,
`lumbak_core::order`, with tests). One thing at a time is in the hand, from the press that takes it. Past 6 px along the
row it is a drag and follows the pointer at once; before, the press is the click it always was. What makes room goes on
springs, and nothing is painted.

- *An app*, at any time, along its pill. The light and its mark stand where it would land, and as it passes another both change
  places, on every bar. The pins' order is saved when it is let go. An app that isn't pinned can go anywhere too, also among the
  pins, and that doesn't pin it (v1's rule): it keeps that place while it is open, and opened again it goes last. Pinned
  or unpinned from its menu, it stays where it is.
- *Start's tile*, in our own looks, along the apps too, to one of two places: before them or after them (`start_side`), never among them. It lands at the
  end whose half of the pill its middle is on (`lumbak_core::order::start_side`); as it crosses that middle the apps slide to the end it was at, and the
  pill stays as long as it was, so nothing trembles. Only the bar it is on shows it until it is let go; then it is saved and every bar has it so. Esc
  puts it back, as a pill. All that asks where it is asks `Bar::start_from` (or `start_tile`), and the apps start at `Bar::first`; `seat_start`
  sends it after the last app when there are more or fewer. The apps' numbers count the apps alone.
- *Where each pill is*: the parts have one order (`order`), and two numbers say how many of them are at each end of the bar (`Settings::cuts`; none are
  saved until the user takes one there: islands are together in the middle, and one bar has the apps there and the rest at its ends). A pill in
  the hand goes to the place, of all it could have, whose middle is the nearest to its own (`lumbak_core::order::finds`), which asks nothing of where
  the others are now, so nothing trembles. Meanwhile `zones.rs` marks the two ends and the middle, and an empty one says its name.
- *The pills*, at any time too, by whatever on them has no drag of its own: an app's light, Start's and the tray's icons keep theirs, so the apps'
  pill goes by its ends and by what is between two apps. With one in the hand, and only then, the bar is loose (`Bar::held_part`):
  the pills go a little apart, each with a mark on it, and the taken one goes over the others. Let go, the order is saved (`order`) and
  given to every bar, and all that goes. Esc puts it back (the bar has no keyboard then: it is asked of Windows as a hot key for as long as the drag
  lasts, `pull::Esc`), and so does losing the pointer, or a panel that opens meanwhile. None can be taken with a panel, a menu or a notification's
  card out, which are of one of them, nor on Windows' looks; and a card waits for the pill to be let go. A part out of sight keeps its place.
- *Locked* (`lock_bar`, in Settings and in the bar's menu), no pill can be taken, nor Start's tile. The apps go on as they are.

Another gives way when the side of the dragged thing that comes at it is past its middle, by where all was when it was taken: a wide pill
has no longer way to go than a narrow one, and nothing trembles at a border. `--fake-arrange` drags things by itself.

## What is hooked to another edge

**What is hooked to another edge** (`app/src/bar/row/hooked.rs`, `app/src/acts/hooks.rs`, `lumbak_core::hook`) is a bar of its own for each edge with those parts, no lift and no strip kept from the windows, so their panels,
its menu and its going out of the way of a full-screen app are those of any bar. Those come after the whole bars in the one list (`hooks::whole` says how many are whole). At the end of each turn of the loop
`hooks::settle` makes and removes them by the settings. The bar it came from keeps the pill, told and out of sight under the tab, and that pill is what is in the hand from the moment it is 52 px off
its row, or the tab is pulled. Nothing is drawn around the screen for it. Off the row it is small and goes with the pointer; within 110 px of an edge it sticks to it: `hooks_wanted` has it too then, so what is
seen is the tab itself as it is going to stay, on the same spring as the pill while one fades into the other. Along the edge the tab goes from section to section (`hook_sections` of them, the same on edges
that face each other), and 150 px away the pill takes over again. Let go of in between, it goes to the nearest edge, which a line of the accent has said meanwhile. While the button is down on it the pointer is
ours all over the screen (`gripped`): the bar is never the window in front, and Windows gives the moves to whoever is under the pointer, captured or not. Those in the same section are one piece, in their order in `hooks`: a glass under them all takes the place of their own (`Bar::lay_tab`, `Glass::shed`), and it is that one that grows into the panel of
any of them, while the others wait shut in it. The rest keep apart whatever each is long (`hook::pack`: those that would be over each other give way as much on one side as on the other). What is in the
hand knows where they are (`Bar::told_near`), itself among them once it has stuck, so that joining moves nothing from under the pointer and it doesn't swing between in and out.
At the edge that faces the bar's, if that lies, they may be on a bar from end to end (`far_bar`): the same tab, whole. It is Base's one ground, or loose pills in Islands, its strip is kept from the windows
as any bar's (`strips`), and its first and last sections are at its very ends. `bar/row/far.rs` is the button that comes out beside them to make it; the menu takes it back. Without anything hooked there, there is none.
Any part but the apps can go (`hook::PARTS`, `Bar::can_leave`): what is for one of them is told to, or opened on, the bar that has it (`Bar::has_here`, `hooks::of`). In the looks of Windows the parts keep their
order, so one is taken only by going off the bar, and its tab is a glass with that look's corners. `bar/row/hint.rs` lights the edges it can go to each time one is taken, and the first two times
a card says so too.

## The clock in the status pill

**The clock in the status pill** (`clock_in_status`, off to begin with; `app/src/bar/row/joined.rs`). One pill has the tray, the signs, a quiet line and
the time, and a click anywhere on it but the tray's icons, their arrow and the notifications by the time opens the quick settings, with the month under them. On Base, where there
are no pills, it means the same: one light under both, one click, one part when the bar is arranged.
- *The row.* The clock is no part of it meanwhile (`Bar::has`): what the user chose for its place waits in `order`, and it goes back there. Its glass
  stays as a box over the end of the status pill (`Bar::rides`), told on that pill's swing, and only what it is made of goes (`Glass::shed`): the time isn't
  painted again nor given to another. `Bar::meant` says what a click, the wheel or a menu there is for: the pill. Its name, with the long date, is its own.
- *The month* is `Bar::month` once more, in pieces on the quick settings' own stand. What folds it, its name and its arrows are one line: at the foot,
  with the days over it, where the panel grows upwards; over the days where it hangs from the top or stands beside a bar at a side. So what folds it stays
  under the pointer. While a subview is open the month isn't there.
- *Folded* it is the day, in one line. It is kept (`State::calendar_folded`). Where all of it doesn't fit it comes folded, which isn't kept; unfolded there, its weeks
  are lower, and if that isn't enough the small tiles make room (`Joint::fits`, `lumbak_core::quick::under`). The wheel over it turns it.
- *With the other two options*: the month is there if `calendar_on_clock` is on, and else in the main pill's panel. With `notifications = "clock"` their pile is by the
  time as ever, and is a click of its own (`Hit::Notes`, as a flat bar's button): it opens the clock's panel, and so does Win+N, with them alone. That panel
  is then the status pill grown (`Bar::part_of`, `glass_of`), as the quick settings are: from one to the other it is one glass that changes size. At
  the bottom it leaves the pill's row free under the last card, for a click there to shut it.

- *The two pills become one as drops of water do, and part so.* `core::melt` works out the outline of both at any moment: two round ends that run together as
  far as they are soft (a smooth union), which is a neck when they are near and nothing when they are far. What moves is five numbers on springs (the two far
  ends, where they meet, how far apart they are and how soft), so a switch clicked half way goes on from wherever it is. They reach for each other, touch at
  some 0.05 s and are one at 0.16 s; parting, the neck breaks at some 0.16 s and each goes a little too far. All is still in half a second. Square pills
  round off the ends that face each other meanwhile, or the two flat faces would run together all at once.
- *The water is one glass* (`compose::Water`), under both pills. They lend it what they are made of (`Glass::lend`) and go on holding what they hold, on the
  same spring as its ends: so nothing is painted, there is no seam and nowhere is one glass seen through another. Its clip and its line are two paths, of which the compositor is
  told 41 of each once; the line is left open where the two meet. Liquid, each of the two bends what is behind as far as
  where they meet, and the ends that face each other go into the other pill as they get to be one. Still, it is dropped by the timer that drops what has left, and the pills have it all back.
- *When there is none:* on Base, with another pill between the two, with one of them open, in the hand or out of sight: then the clock's glass goes there and
  what it is made of fades. With Windows' animations off the row is there in a cut. If a panel opens half way, the water is gone at once.
- *Known:* the blur of the clock's own glass has the status pill beside it in it, and the water's hasn't. Over white, as it ends apart, the clock's near
  end gets some 3 % darker in one frame.

`--fake-joined` plays it, made up, in some 21 s, the last of it joining and parting, and twice fast. `--slow 5` has the two pills go five times slower, for
pictures (the rest of the row goes as fast as ever, and may touch them). With `LUMBAK_SHOTS` naming a folder, the test `pictures_of_the_water` leaves strips of it there.

## At the other edges

**At the other edges** (`position`; a flat look, for now, only at the bottom and the top: `Settings::edge`). There is one layout: all is worked out as if the bar lay on
the bottom of its screen, and each box is turned to its edge at the end (`lumbak_core::edge`, pure, with tests). So x and
width are where a thing is *along* the bar, and y and height how *deep* it is in the screen, more towards the edge. For a bar
at a side that screen lies too: as wide as the monitor is high. `Screen::turn` and `Screen::lay` are the way there and
back, `Screen::long` and `deep` its size. What is inside a box is not turned: a panel reads from its top down at every edge.
- `Screen::edge` is set before anything is made on that screen, and a glass takes it from there: it grows away from the edge, and what it holds counts from the side
  that doesn't move. A `Stand` has to be told how high its glass will be (`Stand::tall`), on the glass's own swing, for its
  pieces to stay where they are; at the bottom that does nothing. A `Rise` comes from its edge, down or sideways, and is cut there.
- Nothing else asks which edge it is, only whether the bar stands (`Bar::stands`), and mostly not even that: `run` is the stretch of the
  bar a box takes, `pair` swaps what is along and across, `on_foot` and `beside` say where what comes out of the bar goes. All in `app/src/bar/row/standing.rs`.
- The boxes turned: the row (`Bar::shapes`), the drawer, folders, the Start menus, Windows 10's flyouts, the menus, the docked
  switcher and what calls a hidden bar. Names, previews and a flat bar's panels go beside theirs (`Bar::beside`).
- At the top three insides change, because they are next to the bar: the volume flyout has its slider beside it and the outputs
  under that; the drawer's arrow points down; and the name of the button in a widget's panel goes under the button. The marks stay at
  the icons' foot, as in Windows 10.
- At a side the row is narrow, 44 px for the islands (the least in which "12:34", "100%" and "26 Dec" are written as big as
  lying) and 62 for Windows 10's look, so what was a line of words is said another way:

  | Part | At a side |
  |---|---|
  | Apps, Start | The same tiles, one under another; the marks between the icon and the screen's edge |
  | Load, AI usage, peripherals | Each value a name, a logo or a sign over its number, one under another; its ring over them, or its chart under them; a rate without its "/s", and down and up together as "↑2 K" over "↓18 M" (`bar/widget/standing.rs`) |
  | Calls | The app and its keys under it, and its time over the app with the pointer there; who calls, their app over the two keys (words have no room: they are in the notification) |
  | The pill | A dot; a song's picture with its waves under it; a notification's sender; a volume's number, its line on end and its sign, or its app's icon; a timer's sign over what is left (`Bar::say_standing`) |
  | Status | The arrow, which points where the drawer opens, the icons and the signs, one under another; two abreast in Windows 10's look |
  | Clock | The time, the seconds small, the date small, each on a line |

- At a side a panel can't stay in the row as at the other two edges, or it would push the rest off the screen: the pill
  leaves the row and grows beside it, over its own place, and the rest stays still (`Bar::beside_row`).
- What a flat bar has too many of goes to columns, not rows: `rows.rs` is the same, turned, and rolls sideways (`View::roll_aside`).
- The liquid look's edge is in three parts from top to foot, not from left to right (`bend.rs`).
- With Start in the pill its field is in the row where the pill was: a click on it isn't one that closes the panel.
- A bar is at one edge for life, as it is of one look: when the option changes the old ones leave past their edge and,
  260 ms later, others come in at the other one, with their strip.

## Out of the way

**Out of the way.** A bar is out for one of two reasons: the user wants it to hide by itself, or a full-screen app
has its monitor. One function decides (`lumbak_core::hide`, with tests), each bar for its monitor, at the end of each
turn of the loop, so nothing that opens or closes has anybody to tell: a panel, a menu and the live pictures
count as open in one place (`Bar::engaged`); a notification's card is a reason of its own (`Reasons::notice`). The motion is one too: the pills go under their edge on their springs, and
half a second later the window that shows is hidden; coming back, the window is there first. A timer runs only while a bar
waits to turn.

- *By itself*: 500 ms after the pointer has left with nothing open. It comes when the pointer has been 80 ms at the edge
  of the screen (a line 2 px deep of the input window). While it is in, the ground from the pills to the edge takes the
  pointer too, or the bar would go from under the one that called it. It reserves a strip of 0 px: windows
  reach the edge, and Explorer still tells it of full-screen apps.
- *A full-screen app*: it goes, and comes back, once that has been so for 250 ms. Its edge doesn't call it then, as with
  Windows' own taskbar (v1 had an option for it, off unless asked for).
- *A notification over one* (`Away::alone`): the bar stays out and only the card comes, from past the edge, at the middle of it and as far
  from it as a panel that stands over the bar. So the bar has its place free under it (beside it, at a side): the pointer on the card for
  80 ms brings it there, and the card doesn't move. In the islands the card is the pill's glass, which has no place in the row meanwhile;
  put away then, it closes into it there. The card is held while the pointer is on it or on the bar; 500 ms after it left both, the bar goes,
  and the card with it: it was read (`Bar::read`), and the next one that waits has its place. A call stays. A card that was on the pill when the
  app came goes to the same place. The input window is there for the card and cut to it: the edge of the screen is the app's. A pointer that
  was at rest where the card came calls nothing until it moves. Half a second after the card has gone, so have both windows.
  `--fake-fullscreen-notice` plays it, with no app.
- *That card is a picture* (`compose::Still`) until the pointer is on it: a layered window of its own, as big as the card, with what the
  compositor makes of the bar's tree, whose window stays hidden. Over a game any window of the compositor's has Windows stop handing its
  frames straight to the monitor, and that held it up 17 to 25 ms as the card came and again as it went (at 240 Hz; one of the card's size,
  half of that; blurred or not, the same). Under the picture it goes on as it was: one frame late at most. With the pointer on it the bar's
  window shows, with the card in the same place, and the picture goes. It doesn't move, so its ring doesn't empty.
- *What keeps it from coming* is what does anywhere, but for one: Windows turns do not disturb on by itself in a game and in a full-screen app (System >
  Notifications, on to begin with). It is on then and the profile the user chose is the one that lets all through (`notes::ruled`); and if it came with the
  app (`pill::Rule`, with a test), and not before, as the user's hours do, it is that rule, and the cards come.

Who has a monitor (`platform::fullscreen`) is looked at when the open windows change, and when Explorer (`ABN_FULLSCREENAPP`)
or Windows' shell hook says a window took a monitor or let go of it. Neither is believed; they say when to look.
The cases, each a bug v1 had once:

| Case | What happens |
|---|---|
| A game, a video, a browser's F11, a slide show without a button of its own | Its monitor's bar goes; the others stay |
| The keyboard goes to another monitor | The bar stays out: the order of the windows there decides |
| Another app comes to the front on that monitor, though the game stays on top of all | The bar comes |
| A dialog of the game's, picture in picture, a counter of frames over it | The bar stays out |
| Start, search, quick settings or the window switcher over the game | The bar comes at once, until the app has the keyboard back |
| The pointer on the bar, or something of it open, as the app takes the monitor | The bar stays until both end |
| A maximised window, also where no strip was left free; one dragged to fill the screen | Not full-screen |
| The desktop, our own windows, one marked `NonRudeHWND`, a see-through overlay, a minimised or cloaked one | Not full-screen |
| A window that covers the monitor for an instant (a launcher, a game on its way out) | Nothing moves |
| The game changes the display mode, or puts it back | Looked at again with the new bounds. A bar whose monitor is as it was is not made again, nor its strip; a new one is born out |
| The app leaves a window over the bar | Coming back, the bar puts itself on top again |

Not there: an app that asks for attention doesn't bring a hidden bar, nor does
Win+T (not ours yet). (Something dragged to the edge does, as the pointer.) A maximised window that goes over the strip isn't
pushed back, as v1 did.

Music, notifications and the status (network, sound, battery) are each read on a worker thread when Windows says they
changed, one read at a time and one more if they changed meanwhile.
