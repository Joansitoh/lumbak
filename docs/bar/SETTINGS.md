# The settings and the other windows

The settings' pages, the welcome tour, what is new, and coming from the old lumbak.

## The settings

**The settings** of the bar itself are an app's window (880 x 620, `compose`'s `Window`), opened in the middle of the
screen from the right-click menu (or by starting with `--settings`). It is not a panel: it has its button and its
place in Alt+Tab, it can be minimised, it stays while other windows are used, and asked for again it comes to the front. Windows gives it
its shadow, its round corners and its ways of opening, minimising and closing, and we draw all the rest over what is
behind, blurred (always blurred: the liquid look belongs to a monitor's window). Any place of it that is no
control drags it. Its cross, Esc or Alt+F4 close it, and then nothing of it is left. (Windows' own loops for moving a window and for its
menu drop what is posted to our thread, so the window never enters them: the drag is ours.)

Down its left side the pages in groups: Personalization (Style, Colors and background, Icons), Taskbar (Bar and apps, Notifications, Clock, Tray and panel, Widgets), Menus (Start menu, Keyboard shortcuts), Artificial intelligence (AI accounts), and System and
Performance (`--settings <n>` opens one by its place there, from 0). An option goes where one would look for it by what it changes, not by what part of the program does it: where the bar is, with the bar and
not with its colors; all that is of notifications on one page. A page of more than one matter has a name over each.
Over them there is a box to search all of it (`app/src/bar/sheet/seek.rs`): any letter typed on a page that takes none goes there, and so does Ctrl + F. What can be found is what the pages say of themselves as they are
laid out (`Plan::name`, called by each row, card and tile), gathered with the first letter and let go with the search: a new option is found with nothing more written down, and at rest it takes nothing. A few words people use
and we don't are in `seek::ALSO`. The results are a page after the last one; one of them opens its page with the option in sight and lit twice.
Style has the looks, each with a small drawn picture.
The other pages are rows: a name, what it is about, and a switch, a few words, a few marks, a slider or a button. What is offered
but not built says "Soon"; that, and what another option has switched off, takes no click. Everything that can be
pointed at lights and answers to a press, and the keys do it all too (Tab, arrows, Enter, Space). A place to click
holds the whole of the settings as they would be after it, so there is no list of commands: the loop compares them with
those of before, gives them to every bar and writes `settings.toml` at once (a slider, when it is let go). The
monitors' choice makes the bars anew, as a monitor change does.
The Start menu's search finds the same (`Start::has_ours`): gathered with the first letter and let go with the menu, only what is *called* so, and four at most.
The one chosen is left as word (`Start::led`), and the settings open with it in sight and lit (`Sheet::lead`).

Nothing in it changes in a cut, and choosing paints nothing. A page is two pictures painted once when it is turned to
(what is under the words, and the words); between them go the plates that show a choice: the one under the word
chosen, a switch's colour, and over the words its knob. A choice lays the page out again (measuring only) and sends
the plates where they belong now. Another page comes in from the side its name is on while the one there leaves the
other way; the mark beside the pages' names slides to the new one. The window follows the pointer when taken by
anything in it that is no control (at once: a spring would lag behind the hand; the pointer is captured meanwhile, and
the window's reach is laid when it is let go). Put away, it goes back into the bar, fading, and is dropped when it
has gone (`Bar::bin`, emptied by a timer half a second after the last thing left).

## The Icons page

**The Icons page** (`app/src/bar/sheet/icons.rs`) is where the icons are customised: all at once, or one app's. Over its rows go two
pictures of icons, a sample of the bar's and a grid of tiles to choose an app from: first the bar's apps, then those that have
something of their own and aren't on it. A dot marks whoever has. An app left out of the look of all can have one of its own: the
same rows as the look of all, which come out from under that switch.

- *They are read* as the bar's are, on a worker, by an `Icons` of the page's own, which goes when another page is turned to. A picture
  waits for all of its icons, and then comes through the one before, painted once.
- *A slider that is held* changes the page's icons only, a round at a time: the next starts when the one before has come. The bar's are read
  again when it is let go (`own_icons::follow`).
- *Its rows are on cards* (`icons::Card`): each has its own surfaces on a plate that holds and cuts them. A row that wakes or a word
  that changes repaints its card and nothing else; one that grows uncovers its rows and those under it go down, on the same springs. The
  name of the app chosen is the page's news. So the page itself is painted once: only other apps on the bar have it painted again.
- *A colour of the user's own* (`sheet/colour.rs`) is the last swatch: pressed, a card comes out by it, over the page, with a square of
  shades, a strip of hues and a box with the code, which can be typed. It is chosen from the first moment and follows the hand by the
  sliders' way. Under the hand nothing is painted: the hue is the colour of a plate under the square's shades, the rings are plates, the
  code is `Digits`, and the swatch itself is a plate that takes the colour (`Dot`). A press elsewhere, Esc, Enter or rolling the
  page puts it away.
- *The page can be longer or shorter* after a choice (an app may have a look of its own): how far it rolls goes with it.
- "Customize icon…" in an app's menu opens it with that app chosen, rolled to where its rows are.

## A button with no words of its own

**A button with no words of its own** says what it is for after 400 ms under the pointer (`app/src/bar/sheet/hint.rs`): a page says which of its
spots have one (`Plan::tips`). It is painted as the pointer comes and the wait is the compositor's: no timer.

## The Widgets page

**The Widgets page** (`app/src/bar/sheet/widgets.rs`) is what the user adds to the bar: a card for each widget, which
folds. Folded it is one row: what the widget is, its switch and an arrow. A click on it anywhere but on the switch unfolds it, its options
under it, and folds the one that was unfolded: one at a time. Which one is the window's own (`Doing::unfolded`), not a setting: come to
from the side, all are folded. Off, the options stay where they are, asleep: the switch neither folds nor moves anything. On and with
nothing chosen to show, its line says so.

- *Folding is motion only.* A card's ground is a `Plate` that holds the rest and cuts what is out of it, so its height on a spring
  uncovers the rows or covers them, and the cards below go to their places on springs of the same kind. The arrow turns, the rows fade as they
  travel their last 12 px, and the page's roll goes with its length. Its head is not painted again. The rows are painted when they are to come and
  dropped when they have gone: a folded card keeps none.
- *The head and each part of what is under it are a `Leaf`*, told by itself (`Leaf::tell`): where words change (a row that goes to sleep) only that part comes
  through itself, not the page. A part has a name (`widgets::Part`): told again, those with a name there was go to their new place on a spring, new ones come
  in and the rest leave. The load's values are tiles, the same as those of the providers to add (`Plan::tiles`): a lit one is on, and a click turns it. The network is one, both ways. The row of
  the drives is a part that is only there while the disk is on. The AI accounts are a part each, and so is each row of tiles.
- *What is clicked* goes by its place in the page, as everywhere, so the pointer and the keys know nothing of cards.

## The tray's page

**Tray and panel** (`app/src/bar/sheet/pages/tray.rs`) is two boards and a card. A *board* (`app/src/bar/sheet/board.rs`) is a card with a row for each place: its
name at the left, as in any other row, and at the right the things in it, close together as on the bar. One is dragged to where it is wanted; a click
takes it off, or puts one that isn't there. While one is held the others make room, no place gets shorter, the wheel still rolls the page, and Esc
has it back where it was. A board only tells what was done (`Act::Put`); the page turns it into settings, and the bar follows at once.

- *The icons by the clock*: on the bar, behind the arrow, or not added. Those of the programs, the system's own signs (`acts::signs::here`) and the
  tiles pinned there are all in it. A system sign can't go behind the arrow, and the last of the network, the sound and the battery
  stays, for it is what opens the panel (`fixed`). In the looks that copy a Windows they stay where that Windows has them.
- *The panel's buttons*: wide, small, or not added.

Under them, the theme, the colour, the sliders and the bottom row; with the passwords on the panel, how long until they lock comes out too.

Another widget is another value of `settings::Widget`: the compiler then asks for its name
(`told`), why it isn't on the bar if it is on (`lacks`), its rows (`options`) and its place on the bar (`Widget::part`).
## The AI accounts

**The AI accounts** (`app/src/bar/sheet/widgets/accounts.rs`, `Sheet::ACCOUNTS`) are set up in a page of their own, made of the same cards, always open and never
asleep: the bar's widget and the quick settings' tile use the same ones (`ai_providers`), and neither has to be on. A row for each the user has: whose the sign-in
is or how its key ends, or why it can't be asked (`crate::ai::known`, looked at off the loop when the page comes: nobody is asked), an arrow that takes it one place
up, a cross, and, where there may be several of a provider (`Ai::several`), a pencil that turns its words into a line for the user's own name (Enter keeps it, Esc
leaves it). From the right: the cross, the pencil, the arrow, so that the first row, which has no arrow, has no hole. One with a key, or one signed in to from here, asks before it goes. Then those there are to connect, as tiles in two groups (`offered` is the one
place that says which: of each provider the next account there may be, so one that may have several stays, and one that can't leaves once it is the user's). What is typed narrows them, with no click: the
card's head takes the window's letters (`core::field`, the Start search's). A click on a tile opens a box under its row: which app has to be signed in and whether it
is, or a line to paste a key in, with the page where one is made, and in that of another account of the same provider a line for its name (Tab goes from one to the
other). *Claude's and Antigravity's box* (`offer_signed`) has two ways: the account that is on this PC, which is what Enter adds, or another, signed in to in the browser; or
what is missing for it (`crate::ai::program`). Antigravity's shows a line meanwhile for the code its page gives. That sign-in is `crate::ai`'s and not the page's: `Ais::came` adds the account when somebody is in, with the window
open or not (`signed_in`, with the name that was given), and says so for the loop to save it. The page, opened again, shows the one that goes on or why the last ended. What is being done there, which no setting says, is `widgets::Doing`; Esc undoes it a step at a
time before it closes the window. The clipboard is read on a thread and comes back as `WM_PASTED`, into the box it was asked for or nowhere. Last, the switch of the
bar's widget, which is the one in its card. The way there from elsewhere is `Ask::Accounts` in the settings and `Spot::Connect` in the quick settings: the AI's subview
has that button while there is nobody to tell of. (The widget's own panel needs none: then there is no pill to open it from.)

## The AI's card

**The AI's card**, in Widgets, has only what is of the bar: the names of the accounts with the way to their page, awake with the widget off too; a tile for each,
if there are several, that puts it on the pill or off it; and how it shows them.

## The Performance page

**The Performance page** tells what lumbak itself uses (`platform::own` reads, `core::own` keeps and says, `app/src/program/own.rs` is
between them, `app/src/bar/sheet/usage.rs` shows). A reading is two calls into Windows about our own process, its times and its
memory (private bytes, as `budget.ps1` counts them), and a look at a clock that stands still while the PC sleeps: under a
microsecond, and nothing allocated. The processor is told as Task Manager does, the share of all of them together.

- **At rest** a point is taken when the clock wakes the loop for a new minute, whatever it shows (with the seconds it wakes each
  second, and it is still one point a minute): two calls a minute, no timer and no thread. A hundred and eighty of them are kept, three
  hours, in 2 KB of memory that never grow and are written nowhere. A minute nobody measured is a hole in the line.
- **While the page can be seen** a timer looks every 2 s (half a second after opening, the first time: a share is of the time between
  two looks), and counts the threads too, which is the dear part: 0.2 ms, with a snapshot of our own process. The numbers are
  `Digits`, so none paints. The lines are one picture, painted again only when there is another minute, which comes through the
  one before. On another page, closed, minimised, or with the screen off or locked, the timer ends.

The time it has been running leaves out what the PC slept, and so does the average: counted, a night asleep would make it look
lighter than it is. Windows adds up processor time in steps of 16 ms, so the number of the moment goes by steps
too (0.05 % over 2 s with 16 processors, 0.2 % in the first half second); the average and the minutes hardly show it.
`--fake-own` opens the page with made-up numbers, and a new minute every six seconds.

## The language

**The language** (`app/src/lang.rs`; the option is `language`, Windows' own unless one is chosen: the nearest there is to it, or
English). Every text is written where it is used, in English and in Spanish: `say("English", "Español")`. For those two it is
one read of a number set at the start and when the option changes, and a branch. Any other language is a table by the English line, a
file in `lang/` that goes packed inside the program: the build (`tongues` in `app/build.rs`) puts the English lines of all together once
(16 KB) and each language's own by themselves (some 17 KB), with Windows' own LZMS (`cabinet.dll`), so there is no crate for it. It is
unpacked and read into a map when the language is first chosen, and kept until the program ends (some 200 KB; one for each language
chosen, no more). Our typeface goes packed the same way (725 KB in 351, 8 ms once at the start). A text is then one
look in the map, with nothing allocated, and what isn't there is said in English.

- *The Spanish tells which*, where one English word is two things ("All", of the monitors or of the drives; the T of Tuesday
  and of Thursday): the call has both, so it needs nothing else.
- *A text made with `format!`* arrives filled. It is matched against the few lines with holes (`{name} is ready`), those with
  the most words first, and what is in its holes goes into ours. (A line of holes alone, as the date's, is not one of those: its
  call says the line and fills it after.)
- *The tests read the source* (`lang/texts.rs`) for every text there is: a line of a table that nobody says any more fails, one that is
  missing is only counted. The settings window's texts are measured in each language.

The dates go with it: with a language chosen that the user's region doesn't speak, Windows writes them as in the United States,
Spain or Brazil, and the names we write ourselves are `say`'s. Two things are the region's habit and stay so: 12 or 24 hours, and
the day a week starts on. The names of programs and of the pages of Windows' settings are Windows' own, in its language.
How to add one: `docs/LANGUAGES.md`.

A text already painted follows because what holds it is made again. The bars go under the edge and others come up in 260 ms, as
for another look, and with them goes all they keep (the pill's face, the pieces of the panels, the clock, whatever is added
later). What outlives a bar and has words is told by the loop, in one place (`Said::Chosen`): what the signs say is read again, and
the settings window stays and has its side's words, its page and its title come in the new language, as a page turned to does.
A choice that changes nothing (from Windows' Spanish to Spanish) makes nothing again.

*It is chosen from a list* (`app/src/bar/sheet/languages.rs`): the row on the System page is a button with the flag and the name of the
one chosen, and a press brings a card out by it, over the page, as the free colour's. Windows' own goes first and the rest by their
names, each as its speakers write it and, dimmer, as the language spoken calls it. Past nine it rolls. It is painted once: the light
and the roll are the compositor's. The arrows, a letter and Enter work on it; Esc or a press elsewhere puts it away.
The flags are painted (`compose::flag`: Windows' emoji font has none), each a few shapes in a table; a language without one has a globe.
`--fake-languages` opens the page and plays it.

## The welcome tour

**The welcome tour** (`app/src/bar/sheet/welcome.rs`) is a window of its own in the middle of the main monitor, of the settings' material and
made of their pieces (`Plan`, `Leaf`, the looks' pictures, the swatches). Five steps: hello, the style, the color and the glass, three
things to know, and goodbye. What is chosen goes the settings' way (`Said::Chosen`): done and saved at once, so leaving undoes nothing.

- *When it comes.* By itself only where lumbak is the taskbar (`--take`, no trial), with no `settings.toml` and no `welcomed` in
  `state.toml` (`State::wants_tour`). Closed in any way, or with the program ending under it, `welcomed` is written. The System page has it again.
- *The stage.* The same miniature taskbar runs through all five steps. Its four plates join or part with the style, its marks
  move and change colour, and a small pool of the accent follows the choice. At either end the whole group settles lower.
  The buttons, progress dots and cross stay put. The contents scale down together when the work area is small.
- *Both tours* use `sheet/tour.rs`. A `Frame` keeps the hit map and takes a settings plan apart into small leaves. Each title,
  card or row rises on its own delayed spring. The compositor gets the path once. Choices move a ring, the live plates and the
  miniature. The real bar changes at once.
- *Keys.* Left and right turn the steps, Enter goes on or presses what Tab, up or down lit. Esc leaves.
- *The character* (`compose::Puppet`) stays in a band above the words and controls. The foot carries the whole figure.
  Position, size, jump height and squash run separately. A new jump takes over the values on screen. At the three tips
  it hops along the bar while the matching cards spring forward, all in one commit.
- *Eyes and gestures.* The pointer or the keys' light give the eyes a destination. An expression uses the moving foot and
  scale. A pointer that stays still is looked at for 2.6 s. The face, eyelids and line have separate layers for breathing and
  for waking, nodding, jumping or smiling when clicked. `core::gesture` reads six of the brand's SVGs. Out of the window
  nothing tells of the pointer, so `tour::Lookout` asks where it is 20 times a second: only while a tour is open, not
  minimised, and the pointer is elsewhere. There is no hook, and no picture of the character.
- *Left alone* for 10 s it dozes off, and any of the above wakes it. The whole wait is one key frame animation
  (`Puppet::stir`) that each sign of somebody starts again: no timer is behind it. How awake it is, one number, takes every
  part from its idle gesture to its sleeping one.
- *Done* hands over to the real bar (`Welcome::finish`): the same character, with all it is doing, goes from the tour's window
  to the bar's own showing window, which covers the monitor, lets every click through and never has the focus. It leaps to
  the main pill (or the end with Start), lands at 540 ms, goes in, and the first twelve apps give one after another. At 900 ms
  it is gone (`Bar::guest`). Leaving in any other way takes it along with the window.
- With animation off both tours put everything straight in its final place.

`--fake-welcome` supplies its own pointer, choices and end, with a `--data` folder.

## What's new

**What's new** (`app/src/bar/sheet/latest.rs`) is a window that comes by itself once for each version with other first two numbers, and again from the
settings. Its first page has what stands out (`Hot`), one after another, each with a scene (`latest/scene.rs`), its words and the page of the settings
it is chosen in; the other has the top section of `CHANGELOG.md`. Nothing is asked of the network.

- *A nightly* has only the list, of what is "Unreleased": what wasn't told of in the nightlies before, with what is new said to be in beta, and then the rest. It comes by itself with each nightly that has a line more. The state
  keeps a mark for each line told of (`news_lines`, and `news_known` for those before), never the words.

- *A scene* is a list of things, from the back to the front. Most are painted once (`Painted`): one comes from a little way off, and may fly from another
  place and size (`Surface::fly_after`), fade at a moment, or be a ring that empties. The others are plates that grow. Each has its moment in ms, all is
  given to the compositor in one go, and no timer is behind it. It ends in some 4 s, and at 7 s the next one comes by itself, once round.
- *With animation off* each thing is in its last place, and what leaves before the end isn't made.
- All in them is made up. They have the panels' own shapes, signs and colours, but they are likenesses: a panel that changes leaves its scene as it was.
- *In tests* a word that doesn't fit what it is painted on fails, in every language. With `LUMBAK_SHOTS` each scene is filmed, over something light and something dark.

## Who comes from the old lumbak

**Who comes from the old lumbak** sees their old bar become the new one before that tour (`app/src/bar/sheet/moved.rs`), in a window of its own.
The old bar is a likeness painted from a few of its settings (`Old`: the edge, floating or not, the icons' size, the corners, the accent and how
many pins); nothing of the screen is looked at.

- *The film.* At 680 ms the old glass leaves its edge and its icons gather in two rows. At 1240 ms the character wakes on
  it. At 1900 ms the glass flattens under it, and it goes down with it (`Puppet::ride`). At 2140 ms it jumps to the first of four pills while the same icons fan out
  along arcs. The old glass itself becomes the apps' pill. At 2800 ms the row rises with it on top, and at 3120 ms the offer comes in.
  Each beat is a one-shot timer. All pictures are painted before the first beat. Nothing on the loop drives a frame.
- *Its pieces.* `compose::Mote` moves a picture on springs and bends its path independently. `Glass::go_as` changes the
  spring for each beat and `Glass::cool` takes the glass through the accent to its final tint in RGB.
- *The offer.* A click in the film, Enter, Space, Tab or an arrow brings the offer forward from the current positions.
  That input answers nothing. A held Enter cannot answer on repeat. Once there, Tab and the arrows go through the buttons
  and Enter presses. Esc and the cross can close at any point. With animation off the offer is complete from the outset.
  The film timer is cancelled on skip, close or rebuild, and ends on the last beat.
- *When it comes.* Before the tour, in the installed copy, at every start with no `moved` in `state.toml` and an old lumbak found (`found` in
  `app/src/run/sheets.rs`). An answer writes `moved` and has the old settings deleted, on a thread of its own (`docs/MIGRATE.md`), and the tour comes after it if it was due. Closed without one nothing is written and no tour comes: it is asked at the
  next start. The System page has the film again, with no offer. The two windows are never there at once.
- *Bringing them* (`app/src/program/migrate.rs`) is done by the lumbak that runs, over the settings and the state in its memory. The files are written (the state,
  then the settings; if these fail the state goes back, nothing is marked and no tour comes: both come at the next start). Then the settings go the way of
  those chosen by hand, `Said::Chosen`, which makes the bars again for another look, edge or language. Of the state, three have a copy and are told
  before: the apps (put in order as at a start, with nothing of the order they had), the icons (`own_icons::anew`) and a Start menu that is open. Folders and
  the tray's icons are looked up each time the windows are looked at, which that way ends with.

`--fake-moved` plays it by itself, with a `--data` folder.

*What is pinned to Windows' taskbar* (Settings > Bar and apps; `app/src/acts/bar_pins.rs`) is only read, off the loop, and only added to the pins: by a button, and by itself
as the tour opens for who has nothing pinned here. The order is in the registry (`Taskband\Favorites`), in a form nobody documents: the shell's own lists of items, each after its
length (`lumbak_core::start_pins::on_taskbar`, which gives none if anything of it isn't so). Then the shortcuts Windows keeps of them are read, by name. Each is made an app's key
as those of Start are (`platform::start_pins::known`).

*A report of a fault* (Settings > System; `crates/core/src/program/report.rs`, `carry::report`) is one text file: the version, Windows' build, the
cards and monitors, what lumbak has used, every option, `last.log` and `before.log` (where a panic is, for it goes to the log). The
options with the user's own words or names in them (accounts, mailboxes, vaults, folders, files) only say how many there are, and the
user's folder is `%USERPROFILE%` wherever it is. What is pinned isn't in it. The user says where it is saved; then its folder and
GitHub's page for a new issue open, and they take it there or not: lumbak sends nothing.

What is made up for trying the program (`--fake-…`) is only in the builds not made for size (`cfg(trials)`, `app/build.rs`): the one that ships
leaves it out, 230 KB, and refuses those words.

*Moving lightly* (`light_motion`; `move_lightly` in `crates/compose/src/screens/window.rs`): a `Glass` that changes to another thing (half as
thick again, or less) is as it will be at once, a third seen already, and comes in in 130 ms from 8 px nearer the bar; what goes fades in 80,
where it is. So what is behind it is blurred in one size and not in one for each frame. Other springs don't swing and take half; `idles()` is
what asks whether something may move by itself. At rest the pages in use are given back too (`platform::memory::rest`): Windows keeps them at
hand for whoever needs them, and they are back in a moment.

*A configuration in a file* (Settings > System; `crates/core/src/program/carry.rs`, `app/src/program/carry.rs`) is brought the same way. The file is the settings and what the user
arranged of the state (its keys begin with `state_`), with the user's folder written as `%USERPROFILE%`. What belongs to an account or to one PC (`mail_`, `vault_`,
the updates) neither goes out nor comes in: a new setting of that sort takes one of those beginnings, or a place in `stays`. A new key of the state that
is the user's work goes in `arranged`. A file that comes is not trusted: paths into the network, control characters and lists without end are left out. The last import can be undone until lumbak ends.
