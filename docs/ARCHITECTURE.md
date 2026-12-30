# Architecture

How it is meant to work. What already runs is under "Proven so far"; the rest is the plan, and each "to prove" is
something that has to be shown on screen before anything is built on it. Sources: v1's measurements (`BRIEF.md`, "Facts already
paid for"), and what others who build bars this way have published.

## Proven so far

On the owner's PC (Windows 11 build 26300, three monitors, 240 Hz), release build, `scripts/budget.ps1`:

- The pair of whole-monitor windows on each of three monitors, with a glass on each: 0.2 MB program, 1.7 MB private
  memory, 5 threads, no cycles at rest, no graphics driver loaded, 40 ms from process start to everything told to the
  compositor. The owner's own taskbar (v1) did not hide: `NonRudeHWND` works.
- A glass tied to five numbers, moved by Windows' springs, grows from pill to panel and back with no code of ours
  running meanwhile. The backdrop blur is `CreateBackdropBrush` behind a Direct2D blur and saturation effect.
- The corners are a `CompositionGeometricClip` over a rounded rectangle geometry. `RectangleClip`'s corner radii
  cannot be animated by an expression ("property not found or cannot be animated").
- An interrupted spring starts the next from the modelled position and velocity (`lumbak_core::spring`). The model is
  the compositor's: filmed at 240 Hz, a growing and a shrinking pill follow it all along, two refreshes late (so its
  `Period` is 1/ω). Still on others' word: that its velocity is per second.

- A bar on each of the three monitors, with the icons of the open apps and a clock, painted by Direct2D on WARP:
  0.4 MB program, 13.9 MB private memory, 10 threads, 0.2 Mcycles/s at rest, no graphics driver loaded, 127 ms from
  process start. WARP is told to make no worker threads (it makes one per core otherwise: 15 threads).
- Icons are read from the files they live in, on a worker thread that ends when done: about 8 ms each, and memory
  stays flat when they are read again.
- Taking the taskbar's place and giving it back (`lumbak --take`), tried with v1 stopped: Windows' taskbar hides, the
  work area ends 60 px above the bottom edge, and the state file is on disk first. Leaving by itself puts everything
  back. Killed by force, the guard process puts everything back within 3 s. Not tried yet: Explorer restarting, the
  session ending, a real display change (a made-up one rebuilds the three bars and memory stays flat), a panic.
- As the taskbar, with everything wired (tried with v1 stopped): the tray's window takes the programs' icons (nine came
  within 7 s) and Explorer has them back afterwards; Win+1, typed by a script, starts the first pin and Windows does
  nothing of its own with it; a click on the clock opens Windows' notification centre and a second one closes it; a
  right click on a tray icon opens its program's menu and a click on the bar puts it away. 17 threads (4 ours),
  17.3 MB private memory. Not tried: a left or double click on a tray icon, hovering one, Quick Settings.
- Live window pictures inside a glass, following its springs (`compose::Thumb`), on the bar over an app's icon. They
  need two things Windows does not document; without them there is no picture and nothing else changes.
- The pill, seen on screen: the wheel moves the volume and the pill shows it for a moment; a notification sent by a
  script shows with its sender's icon for six seconds and what was playing comes back; a click grows the pill into
  its panel and another puts it back.

## The bar today

One row on each monitor, centred as a whole: when one island changes width, its neighbours give way on springs.
Their order is the user's (below); this one is what it starts as. Its edge is the bottom one, or any of the others (below).

| Island | Shows | Click | Other |
|---|---|---|---|
| Load | Processor, memory, graphics card and its memory, disk (each of 100, with a ring if asked), network down and up (a rate): those chosen | Grows into its history (below), or Task Manager | A widget: it can be turned off. Right click: its menu (below). Read every 2 s on its own thread, and not while every bar is out of the way or nobody is at the screen. A change paints nothing |
| AI usage | For up to four of the providers the user added, by its logo, the limit most used or the money left, as a number or with a ring | Grows into its panel: all of them, whose each is, and all its limits, in pages (below) | A widget, off to begin with. Asked every 5 min, one short thread for all |
| Peripherals | The device with least battery, or up to four, by what it is and its number; red when it is low, a bolt while it charges | Grows into its panel: all of them by their names, each with its bar, and a button for Windows' settings | A widget, off to begin with. Asked every 2 min while a bar is seen |
| Calls | Only during a call: its app, a key for the microphone and one for the sound, red when they are muted; with the pointer on it, how long it has lasted; and a green line around the icon, of its shape, while the user is heard in Discord. While somebody calls: their app, their name and the toast's own answers | A key: mutes, or answers. All the rest: brings the app's window. It has no panel | A widget, off to begin with. Heard from Windows; only Discord is asked, for its own two keys (below); that the user is heard, or in no call any more, is known by its picture in the tray (`core::talk::says`) |
| The pill | One thing at a time, the most pressing, and at its end the notifications there are (below) | Grows into its panel | Wheel: volume. A notification that comes makes it grow into a card (below) |
| Start | Windows' mark, first in the apps' island (none with Start in the pill) | The Start menu grows out of it (below), or goes back; or Windows' own opens | The Windows key, while we are the taskbar. Lit as under the pointer while its menu is open |
| Apps | Pins, and the open apps, the new ones last; a dot for each window up to three, a line for the one in front. A badge with how much waits to be read, how far something is, and a light while one asks for the user (below). Dragged to another place, or together into a folder (below) | Starts, brings, goes to its next window, or minimises; a folder opens | Right click: the app's own menu (below). Resting on one: its name, then live pictures of its windows; resting on a picture: that window whole; a picture dragged out: that window goes there. Win+number. Wheel: how loud the app is, on the pill |
| Status | An arrow while the tray has any icon, the icons that show (while we are the taskbar), network, sound, battery | The arrow: the drawer (below). An icon: passed to its program. The rest: grows into the quick settings (below) | Wheel: volume. Icons are dragged in and out of the drawer |
| Clock | The time. At the end of the status pill, if the user joins them (below) | The pill's panel; or grows into the month, if that is its (below). Joined, the quick settings with the month under them; and from the notifications by the time, if they are there, those alone | Joined, wheel: volume, or turns the month over it |

*Its files.* `app/src/bar.rs` has what a bar is made of, and beside it are how it is made (`made`), where all goes (`places`), what is under the pointer (`pointer`) and the apps' icons
(`icons`). A big part is cut the same way in the folder of its name: what is laid out (`quick/lay.rs`, `main_pill/home/pieces.rs`), how it comes and goes (`quick/settle.rs`), what is
done in it (`hand`, `does`), its trial (`pretend`) and its tests (`tests`). Each file says in its first line what it is about.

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
(`compose/src/slide.rs`), which expressions keep at the edges of the monitor. Painted once; put on when the row stops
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

**What the pill says** is a pure function of the state (`lumbak_core::pill`, with tests), the first that applies: the
volume, the PC's or an app's, the last to change, for 1.5 s; the apps of the last session, to open again; a running timer; what is playing; what is paused; a greeting. The
same thing again (a second less of a timer) is painted in place; another thing comes in softly while the old one
leaves fast and the glass takes its size, swinging a little when it grows and never when it shrinks. One timer waits
for the moment the face changes by itself; nothing ticks otherwise.

*What opened a panel shuts it from the same spot* (`app/src/acts/opener.rs`). A pill that has grown into its panel may have left a tile or a button under the pointer:
until that goes 6 px away, a click there is one more on the pill, and nothing under it lights up.

*The volume keys* are the hook's while the main monitor has the pill to show them (`keys::volume`, told in `settle`): 2 % a press, and
Windows' own sign doesn't come up over it. With a flat bar, or the bar away, they are Windows' as always.

*A volume* (`app/src/bar/main_pill/loud.rs`) is its sign (the PC's, or the app's icon), a line and the number. The line and the number are the pill's and
not of a face, one for both (`compose::Rail`, `compose::Digits`): from a notch to the next the line runs to its new place and nothing
is painted. An app that is muted has the mute sign in the number's place, and says so in words where the line was, if there is room (not in a
pill that stands). *Ctrl and a click on an app* mutes it or has it heard again (`Turned::mute`), where the pill can say it: on a flat bar, or for
an app with no window, it is a click as any. *The wheel over an app* turns its volume, 2 % a notch: with its
previews out it is `cards.rs`', with them closed `app/src/acts/turned.rs`'; the pill shows it, and the card's slider only on a flat bar, which has no
pill. *Nothing moves from under the pointer*: with it on the bar (not on the pill) the pill stays as long as it was and the line takes the room
there is, or goes if that is under 24 px; and until the wheel is still or the pointer goes 12 px away it is of the app it began on
(`turned::Spun`), whatever is there now. The wheel over an app's line, in the status panel, the big player or a block of the Start menu, is that app's too. Windows is asked for
the app's sound (`sessions::Follow`) from the first notch to 1.5 s after the last. What is turned before it answers is done then. An app with no sound
of its own shows nothing, and where the row is wider than the screen the wheel goes along it, as before.

**A notification that comes** (`app/src/bar/main_pill/notice.rs`) makes the pill's glass grow into a card, with its foot where it was: the
sender's icon, its name, the title, two lines of the text, its box to answer in and its buttons (`reply.rs`, below), and a cross with a
ring that empties in the 6 s it stays. In our look Base the card is a glass of its own that comes out of the pill, and at a side of
the screen it grows beside the bar, as the panels do. What goes on meanwhile is said behind it (`pill::behind`) and is there when it closes.

- The ring is one animation of the compositor's (`Level::drain`), told when the time starts and not again. With the pointer on the card, or
  while it is answered, it fills and stops, and then all the time starts again.
- With more than one monitor all of them have it, but while it is read or answered on one (`reader`, in `app/src/run/mind.rs`) the others only say it in their row.
- What the card and that row both have (the picture, the title, the text) is one thing that goes from one to the other and changes
  size; only the rest comes and goes (`said_line`).
- The next one waits (`State::turn`): the card says how many do, five at most (of more, the oldest are only in the panel), and goes from one to the next
  without closing. One put away anywhere else leaves it too.
- A call (`scenario="incomingCall"` in the toast) goes before the rest and stays until it is answered or gone. Its buttons are green and red only
  if the toast says which is which (`hint-buttonStyle`, or Windows' own "dismiss"): never by their words, which are in any language.
- One that brings a code to sign in with (`core::code`, pure, with tests: 4 to 8 digits, also "123 456", "4 8 2 9 1 3" and "G-123456", or five of Steam's signs, by a word for a code
  and with nothing that makes a price, a date, an hour, a telephone or an order of them; in doubt, none; the option is `code_notices`) shows it in big digits, each on
  its plate, with who sends it and a key that copies it. The key says "Copied" and the plates fill with green when it is in
  the clipboard, not before. Its own buttons are left for the panel. Of a call no number is a code. It goes before the others, which wait (but not over a call, nor
  over one with the pointer on it), stays 30 s, and goes 3 s after it is copied. Another code of the same sender takes its place: the first is good for nothing.
- None comes in do-not-disturb or in a focus session. A bar that hides by itself comes in for it.
- Over a full-screen app its card comes alone ("Out of the way", below), unless `notices_full_screen` is off: then none does.
- A right click on it opens the menu of that notification, and it waits while that is open ("The notifications of one app", below).
- With a panel of that bar open there is no card: the pill says it in its row, as wide as its words, and a click brings its sender.
- Its box takes the keyboard when it is clicked, and gives it back to whoever had it when it is left or sent.
- A flat look has no pill, so no card: there Windows' own banners stay.

`--fake-pill` plays all of it, and the song and an app's volume, made up, in some 18 s.

**The apps of the last session** (`resume_apps`, off to begin with; `core::resume` decides, `platform::resume` asks Windows, `app/src/feeds/resume.rs`
goes between them and `bar/main_pill/resume.rs` paints). After Windows starts again the pill asks whether to open the apps that were open, with their icons, Yes and
No; behind a notification or a volume, over a timer, for two minutes and once. Yes opens them as a click on their icon does, up to
four at a time, with a ring and how many there are; and each window goes where it was as it comes, and once more a second later, for many go to a place
of their own once they are seen. So do those of the apps that came by themselves; with all of them there already nothing is asked.

- *What is kept*: each app's id, the box of each of its windows (10 at most), its monitor and whether it was maximised or minimised (`resume.toml`; 30 apps at
  most). Never a title nor what is open in it. While the session lasts it is only in memory, renewed when the bar hears of the windows (`WM_WINS`);
  the file is written once, at `WM_ENDSESSION`. So lumbak closing, updating or falling writes none (nor does `ENDSESSION_CLOSEAPP`, an installer's),
  and after a power cut there is nothing to offer.
- *Windows closes the programs in no known order*: what goes with the session ending (`SM_SHUTTINGDOWN`, from `WM_QUERYENDSESSION` on), or in the 5 s
  before that is heard, was open. An end that is called off changes nothing.
- *Another session* is one with another sign-in time (`WTSINFOW::LogonTime`): it is another with fast startup too, where the PC's boot isn't. The
  file is deleted as it is read, before anything is asked: it can't come twice.
- *Left out*: what runs as administrator, what has only a process' name, a program on another PC, what is no longer installed, and
  what is open already, by itself or by Windows (looked at again before each one). An app that brings no window in 15 s gives its turn to the next.
- *Where a window goes* (`resume::put`): the same box if its monitor is as it was; else the same to the eye on the nearest, inside what is free
  there. A window of an app that starts under another id than it had is not found, and stays where it opened.
- The windows on other virtual desktops aren't in the bar's list, so they aren't kept.
- A flat look has no pill to ask on: there nothing is kept.

`--fake-resume` plays it with made-up apps in some 12 s.

**Music on the pill** (`app/src/bar/main_pill/music.rs`): one line: the track's picture at the left end, the title, the artist beside it, dimmer,
and the waves of what is sounding at the right end, in the picture's main colour made light enough for the glass (the accent, with no picture). The title has all it needs; the artist
has what is left, cut, and goes when that is less than a few letters (`share`). With no picture, the icon of the app that plays, on a plate of its main colour taken into
the dark (`core::cover`: the fullest of a dozen hues); with neither, a note on a quiet plate (`bar/main_pill/cover.rs`, the panel's card too). The picture
and the waves are the pill's and not of a face: from one track to the next the words change over, the picture comes
through the last one and the waves go on, each at its end of the glass while that changes width (`compose::Pin`, on the
glass's own swing). Paused, the waves lie down to a row of dots and dim; a word or a picture is painted only when it is another. With the pointer on
the pill the player's three buttons take the place of the waves and of the artist: the words are painted once without them, one through the other, and the title stays where it is. A click on one is the player's; anywhere else it opens the panel.


**The panel** is the pill itself, grown, with its foot where it was. From the top: the head (greeting, day, time);
what is playing, with previous, play or pause, and next; a timer (5 or 15 minutes, or 25 of focus, which keeps
notifications off the pill; running, it can be paused or ended, and when it runs out the pill says so with a beep);
the three newest notifications (a click does what each is for, its buttons and its reply box what they do in Windows, the
cross puts one away, and all can be cleared); and a
month, with arrows for the others and its name to come back to today. Its height follows what it holds, except the month,
which always has room for six weeks so the arrows don't move under the pointer. On a screen too low for all of it the
older notifications give way first, and the month when there is no place for it and one of them. It is a stack of pieces (the head, the
card and the song on it, the timers to start or the one that runs and its time, each notification, the month's arrows,
the month), each painted by itself and only when what it says changes: a running timer paints its few figures each
second, the minute paints the head, what is playing nothing. Painting a piece writes down where its buttons are; a click is looked up in those
places as they will be once everything has arrived. The pieces stand on the glass's foot (`compose::Stand`), each at its
own height over it: one whose height stays the same doesn't move while the glass grows or shrinks above it, and one
that has to move gets a spring with the swing the glass was just given (`Glass::swing`), so it rides with the glass's
edge exactly, also when a change interrupts another. What is new fades in once its place is free, what is gone fades
out where it was (`Bar::bin` drops it afterwards), and another month slides in from the side it is on. It takes the keyboard to know when to go: Esc, a click on the rest of
the bar or a click elsewhere; a click on the panel where there is no button does nothing.

**The card of what is playing** (`bar/main_pill/home.rs`, and `bar/main_pill/song.rs` for what moves): the cover at the left, or what stands for it; beside it
the title, with the app's small icon at the end of its line (not when that icon is the cover already), and the artist; a line with a knob, the time played and the
length under its ends; and between those the buttons. With no length (a live stream) there is no line, and the buttons are in the middle of
its room. Each of these is a piece with its own key, so another song crosses only what is another.
The line is `compose::Rail`: one number of the compositor's, from where the track is to 1 over the time left (`core::played`), told again only when
the player says something else (a pause, a seek, another track). The time played is `Digits`, moved by a timer that rings when
the second changes, while the panel is open and the track goes on; the panel shut, the number is stopped too. The line is one more slider for `Bar::grab` and
`Bar::drag`: in the hand it goes with the pointer and hears nothing of the player, and only when it is let go is the session asked to go there, if it said that it can
(`Track::can_seek`). The knob is there before the answer; if the player refuses, what plays is read again and it goes back.
After "next" goes a button of the player's own, its like, if it puts one under its preview (below) and `core::buttons::PLAYERS` says that it is the one
beside its three: that table has Spotify alone, by the button's place, as nothing a program says tells which is the like. It has the player's picture and
words, and another picture comes through the one before. With none nothing is kept for it, and where the length needs the room (an hour or more) it isn't there.
Its ground has the light of the cover (`bar/main_pill/sources.rs`, `Glow`): the main colour from the cover's side, fading across, and the next one of its colours past it
(`core::cover::main_colours`), each made as dark as white words need (`core::tint::ground`). They are two `Veil`s that change colour, painted once.

**Several with something to play** (`core::sources`, `platform::media`, `app/src/feeds/sources.rs`, `bar/main_pill/sources.rs`). All of Windows' media sessions are followed, each under a number that
is its own while it is there; one with neither title nor artist is none. Which one shows is a rule: the one the user went to by hand (with the wheel, a dot, a drag, or
a button of its card), until it ends, or another begins to play with it paused; else the one that began to play last; with none playing, the last that did. The pill, the
panel, the big player and the previews all show that one, and what is pressed or sought goes to its session by number, never to whichever is current by then. The
keyboard's media keys are Windows' own. Of those that don't show only their names and whether they play are heard, not their timeline; the loop is told by
`WM_MEDIA` as ever, and one thread looks and ends. While the card is seen the one before and the one after are read whole, with their covers; unseen, both are dropped.
On the card all that is of one source stands on a face, and the faces side by side on a strip which one spring moves, or the hand, under a cut at the card's sides:
going to a neighbour paints nothing. The dots and the ground stay; the ground's light crosses. A drag goes on past a third of the card, or thrown (`sources::lands`). With one source
there is one face and no dots.

**The big player** (`bar/main_pill/home/player.rs`): a click on that card grows it into the panel's place, on the same glass: the cover from side to side, melting
into a dark shade of its own colour (`core::tint`) on which all the rest stands: the names, the line with the time gone and the time left, the buttons,
how loud the app that plays is, and a last row with what the player says it can do (in no order, again), its lyrics (below) and where the sound goes, which is
the list the quick settings have. The button on the cover goes back to the panel; the cover and the names bring the app that plays. It is told by the same `Bar::head`: while
it shows, `Bar::home` holds its pieces and the panel's own wait aside, so the line, its seconds, the light, the slider in the hand and the four edges
are the panel's, and nothing else had to learn of it. The cover is in a box of its own (`Glass::slot`), with a gradient of the compositor's over its foot (`compose::Veil`);
another song's comes through it while the ground and the gradient go to its colour, and only the names are painted. The volume is the mixer's (`mixer::of`), whose sessions are followed while
it is open, and its picture is read bigger only then too. The player's own button is after "next" here too. In the flat looks there is none, and the click brings the app. `--fake-player` plays it by itself.

*Its lyrics* (`bar/main_pill/home/player/verses.rs`): the cover goes to a corner, the same one on a spring, with the names beside it, and the lines take its place. The one that
is sung is bright and near the top, and the list glides to it; the wheel takes the list for four seconds, a click on a line seeks there, and those with no times
only scroll. Each line is painted once, when it comes near, and dropped when it is far; where the time of each word is known they are windows on the
line's own picture that the compositor lights one by one (`compose::Words`). The panel's timer rings when the next line is due, and not at all while it is paused.
They come from LRCLIB (`core::lyrics` says what is asked and reads the answer, `app/lyrics.rs` asks), which is sent the title, the artist and the
length, and `lumbak/<version>` as who asks: only while the lyrics show, once for each song. The view says so. The answers, that there are none too (for three days), are kept in `lyrics` in the data
folder, 300 at most, each named by a hash. A trial asks nobody and shows made-up ones.

*Free on the screen* (`bar/main_pill/afloat.rs`, and `app/float.rs` for the loop's side): the pin at its top right takes the player off its bar. What holds it then is a second
`Bar` with nothing else on it (`Bar::free`, `Bar::floats`), on a pair of windows of its own on the same monitor, always on top and never with the keyboard. The player's
pieces go from one bar to the other as they are (`take_player`: one compositor, one scale), so there is one player and nothing is painted again but its two signs; what is under the
pointer, its line and its lyrics are the same code. `Mind::speak` tells it after the bars (`float::tell`), and what a click on the music does is `song_does` for both. It has a `Hide` of its own, so it fades
out while a full-screen app has the monitor. It is dragged by whatever is no control, kept whole within its monitor and off the bar; on a monitor of another scale it is painted anew. Asked for
the big player while it is free, it swells once and no second one opens. With nothing playing it has the last song for 30 s (one timer), then goes back; `player_free` and `player_at` in `state.toml` say that
the user left it free and where, never what it played, so it comes back there once something plays, also the next time lumbak starts. Its messages are `WM_APP + 77` and `78`, its timers (the end of
a fade, the words of a button, the 30 s) ring once each, and at rest it has none but the song's seconds. `--fake-float` plays it all by itself.

*The passwords can be free too* (`app/pinned.rs`, on the same: `Bar::free_view`, `float::led`, `place`): a card as a panel's, that has the keyboard when it is clicked. What is told and what is
painted is as in the panel. `vault_at` in `state.toml` is where it was left. How it is kept safe is in [PASSWORDS](PASSWORDS.md).

*It leaves* its bar, the player or the passwords, from the very place of the panel: what is free is there in the same frame, the panel's pill is a pill again under it from that frame on (`Bar::emptied`: told before the
panel shuts, for a spring begun and stopped in one frame is seen for the next one or two), and it fades out there (150 ms, one timer) and comes in where the user left it, or over its pill, going up the last 18 px as it does
(`Bar::comes_at`). *It goes*, back or for good, pressed together into the pill it is of (`Bar::packs`, `Glass::pack`: 230 ms, what it shows gone in the first 90, and seen all the way until it is small), or with no bar on
its monitor into its own middle; back on its bar it is then that one's panel, which opens as any from that same pill (`takes_in`). With Windows' animations off it only fades.

The passwords' card is as big as its page (`Bar::at`), on the glass's own spring, and is laid as what hangs from the top: its foot is what moves. Only its top right corner is kept, and remembered: with no room under it the card goes up
as far as it needs, and smaller again it is where it was.

**What a notification carries** (`app/src/bar/main_pill/reply.rs`, the same in Windows 10's panel): its buttons, up to five, and one box to answer
in. The buttons and the box's ground are painted with the card; what is typed is on a line of its own, written as in the Start menu's
field (`start::written`), and only that is painted at each letter. An open box has the keyboard before the Start menu and the panel:
Enter or its arrow sends, Ctrl+V pastes (read on a worker thread), Esc or a click elsewhere leaves it with what was typed. The box of the card that is open
under the pointer needs no click (`Way::Ready`): its caret is there, and the first letter begins the answer. What was begun in one stays in it while another is
written in (`Bar::drafts`), until the panel shuts. Not so in the Start menu, where what is typed is looked for: there it takes its click.
While the program takes the answer the line dims; taken, the notification goes; not taken, the text stays, with "Not sent". Which parts
there are is decided in `lumbak_core::toast`, with tests.

**The notifications of one app** go together in the panels of Islands and Base, under the newest (`app/src/bar/main_pill/stacks.rs`; which go together, who is
on top and how many fit is `lumbak_core::stacks`, pure, with tests, and Windows 10's panel groups its own with it too). The Start menu's block of
them stays a plain list.
- *Folded*, a stack is its newest card, whole, with the edges of two at most peeking out under it and, on the card by the time, a small key: how many more
  there are, and an arrow. Its cross clears them all. One that comes takes the first's place there, unless that one is being answered.
- *What unfolds it folds it, from the same place* (`Pieces::grown`, `Pile::keyed`). A panel that stands on the bar has its foot still, so the cards come out
  over the first, and the key is on the last of them, which is where the first was; in one that hangs it stays on the first card, and the rest come out under it.
  Beside a bar at a side the panel stays where it was folded and grows to the side with more room (`Bar::stretched`). The key is as wide in both ways.
- *One card* is an icon, the title, a line of the text and when it came. While the pointer is on it, its cross is there instead of the time, and that is all
  the pointer does: **nothing opens nor moves by itself**. One with more to it (its whole text, its buttons, the box to answer in) has an arrow, which shows
  it and puts it away from the same place (`Bar::turn_note`, `Pieces::whole`), on the part of the card that is still. A stack that unfolds has its newest open
  already, for it to be answered at once; folded, its one key is all it has. The box of the one opened last is typed in with no click, and while one is
  written in a click on another card opens that one instead of going to its app. All of a card is painted the first time it opens, and from then on how much shows
  is the compositor's (`compose::Sash`), on the panel's own spring. Not kept once the panel shuts. There is always room left for one card, unless the bar is at a
  side of a low screen; with no room for all that are open, those opened first are lines again.
- *Room*: stacks are counted folded, as many as fit up to ten; one that is unfolded has what is left, the one unfolded first before the others, and
  nothing else gives way, but for a card that is open already, which stays so. What doesn't fit is told in the key ("+5" by the arrow). With no room for even one more, it only says how many there are.
  Which are unfolded is forgotten as the panel shuts.
- *The key by the word* turns do-not-disturb on and off: the same state as the quick settings' tile (`Mind::quieted`, `Mind::turn_quiet`), wherever it was
  changed. While it is on, that line is there with no notifications too, for it is where it is turned off; once off, until the panel shuts.
  With their own pill, which goes with the last of them, that line is in the main pill's panel then.
- *The menu of one* (`app/src/acts/silence.rs`, `menu::Of::Note`): turn off all of its app's, Windows' settings (`ms-settings:notifications`, always that
  address: none for one app's page is documented), and clear it, or its stack if that is folded.
- *An app is turned off* with `Enabled` = 0 in the key Windows' settings have for it (`platform::banners::hush`), only by that click. The app's id is
  data: it has to be legal as the name of one key (`core::banners::one_key`: not empty, 255 at most, no backslash, no control characters) and the
  key has to be there already: none is made. So an app known by its path, or with no key yet, has that line off, or it does nothing. The
  place of its stack says that they are off, with Undo, until the panel shuts; from a card, the next card says it. Undoing puts back what there was;
  when it can no longer be undone, what the app had is cleared.

`--fake-stacks` plays all of it, made up, in some 50 s.

**The quick settings** are the status pill, grown the same way (`app/src/bar/quick.rs`), in up to four sections, which the user
chooses and orders: the *wide tiles*, two in a row, each with how it is under its name, if that is known, and an arrow, where it has more to say or to choose, that opens its *subview* (below); the *sliders*, the volume (its glyph mutes) and one for each screen whose brightness can be set; the *small tiles*, four in a
row; and the *foot*, always the last: the battery, lumbak's settings, locking, and leaving (sleep, restart, shut down: asked
for twice, the power button and then which). While a new version waits there is a row over them all, and a dot on the gear. The panel is as high as it has to be, and never higher than its room: then the
small tiles go in pages, with dots under them and the wheel over them. One panel is open at a time.

*Any tile is wide or small*, by the section it is in (`quick_wide`, `quick_small`), and in one of them at most: `Tile::WIDE` and `Tile::FIRST` are only what there is at first. Wide, one that switches says "On" or "Off", the
mail how many are unread and the notes when they next remind of something; the rest say their name alone, for nothing is read for it. A press does the same in both, but for what switches *and* has a
subview (Wi-Fi, Bluetooth): small, it has no room for an arrow, so a press opens the subview, which has the switch.

`lumbak_core::quick` is the one table of the tiles: their names in `settings.toml`, whether a PC has each, what a press on it does,
and where everything goes in the panel (`lay`), with tests. `app/src/acts/quick.rs` does it, for this panel and for the tiles of Windows 10's
notifications alike.

| Tile | A press | How | Shown |
|---|---|---|---|
| Network | Switches the Wi-Fi; without one, its subview, which says the network it is on and goes to Windows' networks and its settings | WinRT's radios. `ms-availablenetworks:` isn't documented | Always |
| Bluetooth | Switches it. Its subview has what is connected | WinRT's radios | With one |
| Sound | Its subview: another output, and the volume of each app | `IPolicyConfig`, **not documented** (`platform::outputs`) | With an output |
| Power | Its subview: another power mode. Without modes it opens Windows' page | `PowerSetUserConfiguredACPowerMode` and the battery's twin, documented for Windows 11 and looked for by name | Always |
| Quiet | Switches do not disturb | **Not documented** (`notes::set_quiet`, v1's) | Always; where it can't be read, it opens Windows' page |
| Dark | Switches apps and Windows, light or dark | Two values of the user's own registry and the word that they changed: v1's way, **not documented** for writing | Always, the same |
| Keep awake | Neither the screen nor the PC sleeps, until it is off or lumbak ends | `SetThreadExecutionState`, by the loop's thread, which is the one that lasts | Always |
| Pick colour | The next click on the screen copies the colour under it as `#RRGGBB`, and the pill says so; the right button, or half a minute, leaves it | A mouse hook that lives only that long (`platform::eyedrop`) | Always |
| Night light, energy saver, airplane, hotspot, accessibility, captions, sharing, all settings | Open their page of Windows' settings | `ms-settings:`. No documented way switches them | Saver with a battery; airplane with a radio; hotspot with Wi-Fi |
| Screenshot, cast, project | Open Windows' own | `ms-screenclip:`; the other two addresses aren't documented, and are Windows 10's own | Always |
| System, AI usage, peripherals | Their subview: the panel of that widget, also when it isn't on the bar | The widget's own lines (`Bar::in_subview`) | Only once added. Not in the looks of Windows |
| Mail | Its subview: the last messages of the user's mailboxes. In its corner, how many are unread | `app/src/feeds/mail.rs` (see *The mailboxes*) | Only once added. Not in the looks of Windows |
| Passwords | Its subview: what is in the user's password manager, found and copied | `Holds` of `app/src/bar/quick/subview/vault.rs` (see [PASSWORDS](PASSWORDS.md)) | Only once added. Not in the looks of Windows |
| Calculator, notes, calendar | Their subview | Ours (below) | The same |

A shortcut has a small mark in its corner: it never looks like a switch. An address is a fixed text of ours. One that switches shows it at
once and Windows is asked again after: what it says is what stays. How things are is read on a worker thread when the panel opens (the
screens take ~50 ms each to answer), and again only by word: of the outputs, the radios, the colours, do not disturb and the power
mode (`PowerRegisterForEffectivePowerModeNotifications`, which has a thread of Windows' own only leave word). Nothing asks from time to time, and
with the panel shut none of it is read. A slider follows the pointer while the button is down; Windows is told off the loop, and
only the newest value waits while one is being told.

*A subview* (`app/src/bar/quick/subview.rs`) takes the place of all the rest in the same panel: a head with the way back, the tile's sign and name, and at its
end what it needs (its switch, a button), and under it its content. The first view leaves to the left, and once it is gone (90 ms) the subview comes from the right, and back is the reverse; the
sign and the name are in both, so they travel, and scale, from the tile to the head. The panel goes to the new height on its spring, with its side against the bar where
it was, and never past the screen: then what is under the head rolls (`core::subview`: how much shows, how far it rolls and what of it can be clicked, with tests).
What is under the head is in cards: the rows that go together, and a widget's lines. It comes whole: the apps' volumes, the load and the peripherals are read from when the
panel opens, if their tile is there, and what is told before anybody has seen it (`Pieces::unseen`) is in its place at once instead of going there.
The arrow, Esc, Backspace and the mouse's back button go back; a panel that shuts opens again at the first view; the edit mode has none. With the clock in the pill the
month leaves with the first view. There is one a tile, and `Pieces::view` is which.

Another subview is:
1. A tile in `core::quick::Tile` (its name in the settings, whether a PC has it, and `Does::View` for a press on it if it has nothing to switch), with
   `State::views` true for it; what it is called and its sign are `says`'s, and what the settings say of it `sheet::tiles::about`'s. The compiler asks for each.
2. What is at the end of its head: a line in `subview::head` (`Aside`: nothing, its switch, or a button with the `Spot` it answers).
3. Its content. If it is rows, they are an arm of `subview::items` and there is no more to do. If it is something else (a list of messages with a field to write in),
   it is another kind of `Content`: who tells it lays it on its `Stand` from its own top, and leaves in the `Body` how `long` it is and its `spots`, from that top too.
   The way in and back, the height, the rolling and which spots show are the same for all. What comes later (an answer from the net) tells the body again and ends in `subview_settle`,
   as `in_subview` does.
4. What it reads, only while `Pieces::view` is its tile and the panel is open (`Bar::widgets_seen` is that for the widgets').
5. With a field, its keys: an arm of its own in the loop *before* the one that goes back (`viewing()`, in `app/src/run/typed.rs`), or Backspace would leave while one types.

*A widget's panel there* is the widget's own: what tells its panel (`Bar::busy`, `plans`, `devices`) tells the subview too, by `in_subview`, which lends it the subview's lines
as `in_block` does those of a block of the Start menu; so its options are the widget's, and so is the button at its end. Its reader is awake while the widget is on the bar or in
sight in the menu or here (`Bar::widgets_seen`, in `blocks::look`), and it is asked at once as the subview comes (`subview_due`); at rest nothing is read for the tile, so it doesn't say how
it is. The notifications have no tile (their panel is one already), nor Lumbi (it is talked to in its own), nor the calls (with no call there is nothing to tell).

*The calculator* (`app/src/bar/quick/subview/calc.rs`; what its keys make is `core::calc`, pure, with tests) has what is typed, big, and under it what that comes to so far. It counts in tens
and not in halves (`Number`: 18 figures and a power of ten), so 0.1 + 0.2 is 0.3; an answer goes on with all its figures, not the 16 that are told, so 1 ÷ 3 × 3 is 1. A percentage is of what it
is added to or taken from, as in Windows'. What makes no sense isn't typed, so there is no wrong calculation, only an unfinished one: what is left open counts as closed. The numbers are written as the user's region does
(`lang::numbers`). What is typed is written from its left on one piece, which goes left on its spring as it grows; with = the answer grows out of its own line and what was asked goes up over it. The keys are painted once.
It has the keyboard while it is open (`Bar::calculating`): only Esc and the mouse's back button leave it. Its clipboard is `app/src/pad.rs`. What was typed stays until lumbak ends, and is written nowhere.

*The notes* are three things. What there is of them is `core::notes`, in `notes.toml`: notebooks, notes and when one reminds of itself. How one is written is `core::page`: a text of several
lines, its caret, its undo and the rows it takes in a box so wide, all of it pure. A thing to do is a line that starts with a sign of its own, so a note is plain text everywhere, and the sign is never where the caret
could be before it. `app/src/feeds/desk.rs` has them while they are open, one for all the bars and only on the loop's thread, and `app/src/bar/quick/subview/notes.rs` paints them.

- *Kept.* Read when the subview opens, dropped when it closes. What changes is written 0.7 s later, on a worker, by `store` (beside the old file, then over it), and in any case when the subview closes, when lumbak ends
  and when Windows does. What can't be written (a full disk) stays in memory, says "Not saved", and is tried again each minute and at the end. A file that somebody has open so that it can't be read is never written over: what is
  written meanwhile joins it once it can be read (`Notes::joins`). One that makes no sense is set aside as `notes.toml.bad`.
- *Private.* None of its types has a `Debug`, and no error, trial or timing says what is in them.
- *Reminders.* With the notes closed only the time of the next one is known; the loop's minute, which there was already, looks at it, so one comes within a minute of its time, or as lumbak starts if that was gone by. It is a card of ours
  (`OURS`) in the main pill; several at once are one card.
- *Wide.* `Bar::quick_wide` is how wide the panel is: 900 for these where the screen has it, 360 for all else and for a bar at a side, where the note takes the place of the list. `quick_settle` tells the stand
  (`Stand::widen`) and the glass at once, on the same swing.
- *Painted.* Each row of the note that is near what shows is a piece, and so is each note of the list. A key paints its row again and no other; the rest are found by what they say and go to their places. After a change only the lines it touched are
  measured (`Rows::again`).
- *The hand.* A press on the text has the pointer until it comes up (`notes_press`, `notes_drag`, `notes_drop`), and there the pointer is a beam (`bar::note_beam`). Esc leaves one thing at a time: the name of a notebook, the times to be reminded
  at, the note where it is alone, the search, and then the subview.

*The day in a panel* (`subview/daily.rs`): a click on a day of the month in the main pill's panel or the clock's, or on the plus beside its arrows, puts that day in the place of what is over the month: its
things, and the box to write one in. The month doesn't move, and the plus, turned to a cross, closes it. The things, their rows and the box are the calendar's own.

*The calendar* has the month and the box to write a thing in on one side, and on the other the day that is chosen with, at its foot, what there is to do (`core::todo`, the
Start menu's). What there is of it is `core::agenda`, in `agenda.toml`, kept and private as the notes; `app/src/feeds/plan.rs` has it in memory all the time, for the months have
its dots, and `app/src/bar/quick/subview/agenda.rs` paints it. The keyboard and the wheel reach it by the notes' own way (`Bar::noting`).

- *What a line says.* `agenda::read` takes the day and the time out of it, in the three languages at once, whichever lumbak speaks. What isn't sure stays in the text ("buy 2
  tickets", "por la mañana", "every monday"), and what was understood shows at the end of the box before Enter. With no day it is the one chosen.
- *Days are of the wall clock.* A thing has a date and a minute of it, not a moment: 9:00 is 9:00 wherever the PC is. One with a reminder and no time reminds at 9:00.
- *The notes' reminders* are on their day too (`About::all` of `desk.rs`), and a click opens the note: they are read there, never copied.
- *Reminders* go with the notes': `desk::minute` asks both, and what is due of either is one card.
- *Every month is a way in.* `Bar::month_of` paints them all, this one bigger: each day is a `Spot::Plan`, which opens the day in that same panel, or the calendar on it where the panel is another.
- *Nothing moves from under the pointer.* Six weeks always, and a panel as high whatever the day, the month or what there is: what is longer rolls in its card. A thing to do that is ticked
  stays where it was while the calendar is open.
- *Two halves* where the screen has room for them (`Bar::halves`), 780 wide; else, and for a bar at a side, one under the other.

*The mail's* (`app/src/bar/quick/subview/mail.rs`) has four pages, and back goes one at a time: the messages, all or the unread ones, each day a card; one message; the
mailboxes, each with how it is; and adding one. The gear goes from the list to the mailboxes and back, from the same place; with no mailbox there is only the last. Which list shows
stays under the head while the messages roll. Like the rest of the subviews, what rolls fades at an end past which there is more (`View::fades`).
- *It is no higher than* `HIGH` (560 at 100 %, less on a low screen: `view_around`), and the rest rolls. A page keeps the height the subview had, so nothing jumps from one to the
  other; only with no mailbox is it as high as its form.
- *It shows a copy* that `Bar::mail` makes of what the engine has, only while the subview is open: after each word of the engine's (`WM_MAIL`), a click or a key, and then the panel is
  told again as for anything else. Closed, a bar has only how many are unread.
- *When it is read* is `mail::look`'s, at the end of each turn of the loop: `opens` as it comes, `show(true)` only while the panel is open with the tile or the subview in sight, and
  `cancel` when nobody waits any more for a mailbox that was being added.
- *A mailbox is added* by its address: its provider is known by it, and says what password it takes and where that is made. While the user is on that page the panel stays, though it
  loses the keyboard, and a click in it takes it back. Of another domain the server is asked for only once it wasn't found.
- *One of Microsoft's* has no password to write: a button opens its page in the browser, and the panel waits as for a password, with another that stops it (`Act::Stop`; going back does too). Of a domain of
  somebody's nobody can tell, so under its password there is that same button. A click on a mailbox whose sign-in is over goes there again.
- *The password* is in a `Field::secret`: seen as dots, never given out, and cleared once handed over, or as the subview goes. What was copied comes in a `Secret`, for that line and no other.
- *A click on a message* opens it in there: who, the subject whole, when, the mailbox it came to, its text and the names of what it brings. Its circle, who wrote and the subject are the
  row's own, which travel and scale to the page and back (`mail_travels`); the rest fades. In the place of the lists is what can be done with it (read or not, archived, to the
  bin: `Mail::change`), the messages at its sides, and a key that opens the mailbox in the browser: the web page of its provider, one of the fixed ones of `core::mail::PROVIDERS`, and nothing that a message says. One of another domain has no such key.
- *The text* is asked for as the page opens (`Mail::reads`) and dropped as it shuts. Until it is here the page says so, and what fails is said there with a key to try again. It is
  only text: a link in it can't be clicked.

*The passwords'* (`app/src/bar/quick/subview/vault.rs`, and `vault/page.rs`, how it is painted) are told in [PASSWORDS](PASSWORDS.md). The lines to write in, the cards, the switches and the buttons are the
mail's too (`subview/form.rs`). Of its list only the rows in sight and a screen at each side are laid: rolling lays others when it comes near their end (`quick_rolls`).

*The volume mixer* is the second half of the sound's subview, under the outputs: a row for each app that holds a session on the default output, with its icon, its
name, its own slider and a glyph that mutes it, Windows' own sounds after them, and at its end Windows' own mixer, for what this one doesn't do (another
output for an app). `app/src/feeds/mixer.rs` holds what it shows. It is `platform::sessions` again, of everybody instead of some windows: an app is
its key (`wins::key_of`: the program of the first process of its kind), several sounds of one are one row, and its thread lives from the subview's coming to its
going (`mixer::look`, at the end of each turn of the loop). Another default output is looked at anew. In a trial its apps are made up.

*The edit mode* (the pencil in the foot, while there is a section of tiles) is for the user's tiles, in the panel itself: each has a cross that takes it away,
those this PC has and the user hasn't are under them to be added at a click, and any of them is dragged to where it is wanted, and is wide or small by that: it follows the
pointer (`Stand::hold`), and the rest go to where they would be (`Taken::lists`, `core::quick::nearest`). A section with none has a place for one (`What::Empty`). Far from both, it goes back to where it was. While
it moves no section is shorter than it was, or all would go from under the pointer. The sliders wait outside. "Done", Esc or the panel's going
ends it. What it does is a `core::quick::Change`, done by `quick::edit` to the same settings as the status panel's card, which shows it if it is open; a drag is only
written down when it is let go. One the PC lacks keeps its place in the settings. With no room those to add go in pages first; a tile isn't dragged from one page to another.

*The theme* is chosen from there too (`quick/subview/themes.rs`): over the tiles, the way to a subview with a picture of each in a row without end (three
are painted at a time), its colours and how dark it is. The arrows, the dots, the wheel and the arrow keys go through them. What is chosen is written down at once, and the
panel's ground is already that one's; what the subview is written with is lumbak's own over any of them, so nothing of it is made again. Back, it is the edit mode. The
settings only lead to it.

*The keys of a tile* (`quick_keys`) are given to it in a subview too (`quick/subview/keys.rs`): from the edit mode by a click on one of the user's tiles that doesn't
drag it (`Bar::tile_pressed`), and from the first view by the right button on one (`Bar::tile_beneath`); back, it is where it was opened from. The tile's sign and name go to
the field, and the keys show in it as they go down. The first combination that can be one is kept at once, and is taken from another tile that had it, which is said; what is
wrong with one that can't be is said in a line. What can be one, how it is written and whose each is, is `core::shortcut`'s, pure; what the user's keyboard types with AltGr, and
is refused for it, `platform::typing`'s. A tile that is taken out loses its own (`Settings::keys_follow`), as nobody would find them. In the edit mode a tile that has some says so: a wide one
where it says how it is, a small one in its name's place if they fit there, and with a little keyboard in its corner.

*Asking Windows for them* is `app/src/acts/shortcuts.rs`'s: `RegisterHotKey` on the loop's thread, so nothing runs until one is pressed. Only the bar that is the taskbar asks, never a trial.
At the end of each turn of the loop (`Shortcuts::look`) it is seen whether they are the ones that should be: other settings, and they are asked for again; while a tile's keys are
chosen Windows has none of them, for those there are to be pressed too. One that another program has stays in the settings, is asked for again at each of those times, and the
subview says it. While that one is open the window has every key, those of Windows' menus too (`shortcuts::choosing`), and what is pressed is written nowhere. A press does what a press on
the tile does (`Shortcuts::act`): its subview opens on the bar of the pointer's monitor, and the same keys put it away; what switches does it with the panel shut, once how
it is has been read, and the pill says it; and the rest opens. In the looks of Windows the tiles that are only ours have no panel, so their keys aren't asked for: they
stay everybody's.

*A tile changes shape* as one piece (`Form`, `Dress`, `Bar::tile_as`): wide, small and to add are the same one. Its box and its colour are plates, which take the new size on the panel's spring; its sign is the same picture,
which only moves; its name, written in another size, goes on from where the old one was and as big (`Piece::takes`); and only the rest fades. In the hand it is held by the same point of it whatever its shape, on the
screen and not in the panel, which may be growing.

They are a stack of pieces too, on the status pill's foot, and each is painted once, when it comes. How full a slider is
is a plate and its number is `Digits`, so dragging one, or a volume key, paints nothing; the speaker's sign beside it is
painted when it is another. The button going down takes the slider: the fill springs to the pointer, then follows it
at once wherever it goes, until the button comes up. A tile's colour is a plate that fades over it, and what a wide one says is
painted alone when it is other words; the mark of the row in use is one piece that glides to the one
chosen; one light glides over what the pointer is on. A subview, a page, a screen, a tile or a whole section come, go and move as the pill's
pieces do: another order paints nothing. With them open the pill doesn't say the volume:
they show it. `--fake-quick` runs them through all of it with made-up things, and nothing done in them reaches Windows.

**The drawer** holds the tray's icons that aren't on the bar (`app/src/bar/row/drawer.rs`): a glass that grows out of the arrow and
goes back into it, with the icons in rows of four. An icon does there all it does on the bar. Which icons show, which
are in the drawer and which are hidden, seen nowhere, each in its order, is kept in `state.toml` (`tray_shown`, `tray_hidden`, `tray_gone`), and what each move makes of them is decided in
`lumbak_core::drawer`, with tests. An icon never seen before shows on the bar only if Windows was told to show it there
(`IsPromoted` in its own list, Windows 11 only), else it goes to the drawer; one its program hides shows nowhere.

An icon pressed and moved 6 px is taken: a copy of it on a plate goes with the pointer, the others make room where it
would land, and the drawer opens by itself. Painted: that copy, once; a move paints nothing. Let go anywhere else, or with
Esc, it goes back to where it was. The drawer closes when it is left empty, and when it only came for an icon that stayed on
the bar (never in the mode below). Closed, it has no surface and no timer. A press and its moves are in one place, `tray_down`, `tray_move` and
`tray_up`. It stays on the monitor it was taken on. `--fake-tray` plays all of it with made-up icons: clicks are said, not
sent, and nothing is written.

At its head are its title and a pencil, as the quick settings'; Windows 7's has its "Customize…" link do the same. It starts the mode
(`Bar::sort_icons`, `Hit::Choose`) in which the drawer has the hidden icons too, in two named groups, and a click on one (`Hit::Choice`)
hides it or brings it back, last there; one on the bar is hidden by a click too: `signs::moved`, as if it had been dragged. No program hears of a click then, not even from an icon
on the bar. `Plan` says where all goes, from numbers alone. All of it stands on a `Stand` and goes on the glass's own swing, so
that what was there doesn't move as the mode starts: the hidden ones come on the side away from the bar, the head becomes the
name of the group that is seen, and the check is where the pencil was. For as long as the mode lasts the rows of that group
are never less, or the head would come down under the pointer. (With Windows 7's bar at the top the link does move: it is at
the foot, and the sheet grows down.) The arrow is there while the tray has any icon, also with all of them hidden: it is the only way to
the mode.

**What the widgets share** is one file, `app/src/bar/widget.rs`. The pill: some values (`Value`), each its mark, painted once, and its number
(`Digits`) in the room of the widest it can say, with a ring if asked. The panel: lines one under another (`Row`), known by a key, so that
told again (`begin_lines`, `end_lines`) the new ones come in, the rest go to their places with the glass and what is no more leaves, as far
from one another as the screen has room for. One kind of line is everybody's: a value of 100 with a bar and words under it (a drive, a
limit of a plan). A widget with nothing to tell waits under the edge and takes no place. In the rest of the bar a widget is
`Panel::Widget`, `Hit::Widget` and its place in the order (`Widget::part`); its menu, its card and its box on a flat bar follow from that. Apart are where the
numbers come from, what is said of them, and what only one has: the load's lines of the last minutes and its button for Task Manager.

**The load's pill** (`app/src/feeds/load.rs` reads, `app/src/bar/widget/load.rs` shows) tells what `load_values` says, in that order, but for those in
`load_panel`, which only its history has (`Settings::load_pill`: one always stays, for the click that opens the history); one this PC has no number for is not told. It is a widget (`widgets` in the settings): with it off, or with no value chosen, there is no pill, and
the thread that reads ends; it is started again when there is something to read. Each value is its name, painted once, with `Digits`
for its number and, with `load_look` at rings, a ring (`compose::Ring`): two circles of the compositor's, the upper one cut at the
value, tied to one number for all the monitors (`compose::Level`), which goes to the new value on a spring. So a reading paints nothing. With it at charts, after each number there is a line of its last minute,
28 px wide whatever it draws (`compose::line`, as the panel's; the network's pair has two, each beside its number and against the most of its own minute; a drive, none): a small surface
for each value, painted when a reading has another step in it, and not on a bar that is out of the way. A value that comes or leaves does as the
pill's faces do, and the rest keep their places on the pill's own swing (`compose::Pin`). The graphics card is read
only while one of its values is chosen, and it is the dear part: how busy it is comes from Windows' own counters, one for each
program and engine, added up as Task Manager does (the busiest engine wins, exactly; 1.1 Mcycles a read, nearly all inside
Windows); its memory takes 0.04. After a while with nobody looking the counts start anew, so no number is of that time.
The disk is the share used of the drive Windows is on or, with `load_disks` at all, of every fixed drive, each a value of its
own on the pill and in the panel (`core::load::Thing`): one call for each every 30 s, and that is when one that came or went is
seen. Eight at most, of which only the last numbers are kept, out of the history. The network is all the real adapters
together (`platform::load::Network`): one call for each at every reading, and all listed again every fifteenth. Its two
values are rates in three figures at most (`core::load::rate`), after an arrow and with no ring. **Every number has the room of
the widest it can say**, so the pill is as wide whatever they are.

A click grows it into its history: for each value the last five minutes as a line, what it is now and its highest. (A rate's
line is drawn against its own highest, 100 KB/s at least; a drive has a bar with the space left instead, painted when it is another.) What is
remembered is a step every two seconds of each value read (`lumbak_core::load`, 8.6 KB, no allocation), kept while the
pill shows; time nobody read is a hole in the line. The lines are painted when the panel opens and at each reading while it is open,
and slide the step they moved; closed, nothing of the panel is left. A button in its head starts Task Manager and puts the panel away; its name comes over
the panel in the glass that tells the names on the bar (`Hit::Tasks`). With `load_history` off the click on the pill starts it. `--fake-load` runs all of it with made-up numbers in some 62 s, and at its end
turns the widget off and on; with `--settings 4` its page follows it, its card unfolded.

**How hot they are** (`platform/src/heat.rs`) is by the name of those that say it, in the panel and in the Start menu's block, never on the pill:
the graphics card (`D3DKMTQueryAdapterInfo`, the card that the percentages are of; its memory says nothing of its own) and the disks. An NVMe disk
is asked for its own health log, and any other what Windows asks of all (`StorageDeviceTemperatureProperty`), on a handle with no rights: no
administrator, no driver. One that doesn't say it leaves no room for it. It is amber from the limit on that the thing itself tells, and until it is 3 degrees
under it; what no sensor would say, and no limit would be, is not believed (`core::load::Heat`: one card says that its limit is 10 °C). Not the processor's: all Windows has are the board's
thermal zones, which don't say what they are of and may be the same number for ever. A disk that spins is not asked: one that stopped by itself says that it is awake, and the question may start it.
It is read with the rest (the disks at once and then every 10 s), while somebody looks: what shows the history says so each time (`load::look`), and 3 s after the last time nobody asks any more. The disks are asked on
a thread that lasts as long as they take (3 ms the owner's SATA one, 54 ms and a quarter of a second at worst the NVMe one; the card, 0.6 ms and 2 Mcycles), so one that hangs holds up no percentage, and meanwhile none is shown an old number. There is no highest of these minutes, for nobody was reading them.

What the network brings and takes are one value if both are told (`widget::Says::Pack`): two small lines in the height of one, what comes below
and to the left with its arrow before it, what goes above and to the right with its arrow after it, in the room of the widest either can say.
With rings it is the same: it has no part of 100 to fill one with. One of them alone is a value as the others.

**Lumbi** (`lumbi`, off by default) is the mascot, that does what it is told on this PC. `app/src/lumbi.rs` keeps its one task, whichever bar its panel is
on; `app/src/bar/widget/lumbi.rs` shows it; `core::lumbi` decides what an order is and what may be done; `platform::lumbi` does it.

- *An order is understood on the PC* (`core::lumbi::parse`): whole phrases in English and Spanish, politeness and the usual typos included. What isn't one of
  them is none, and nobody guesses. "Lower the volume 20" is 20 less; "to 20" is 20. What is searched keeps the letters it was written with. A stop at the
  start wins over all that follows it.
- *An app is found by its name* as the Start menu finds it (`search::Index` on Windows' own list, kept while the widget is on and read anew when something is
  installed). Two with the same name open none, and what guards Windows or changes it (its Security, the registry's editor, uninstallers) isn't one of
  them. A window to close must be the only one of its app, and the same one when the answer comes.
- *A task has one ticket* (`core::lumbi::Ticket`): a flag and an end. The workers have a copy, and look at it after each wait and right before each thing they
  change. Stopping, another order or the panel's going revoke it at once: no thread is waited for, no lock taken. A ticket is for one step; another step, or
  a yes, is another ticket. Every order in which ten things can happen is tried, five deep.
- *It asks* before closing an app. The yes is only a click that a device made (`GetCurrentInputMessageSource`), down and up on that very question: no key,
  no program and nothing of ours can say it. In a conversation it can be said too (below).
- *What is said is a chat* (`core::lumbi::chats`, `app/src/lumbi/chat.rs`): what the person typed or was understood to say, what it answered, what it couldn't do or didn't get, and of a job its steps in few words and how it
  ended. It goes on over the panel's closing, the voice and lumbak's end, until "New chat". It is read when the panel or the voice first needs it, and written on a worker each time something is said, whole or not
  at all, to `chats.toml` in the data folder, private as `notes.toml` and with its rules: one that makes no sense is set aside as `chats.toml.bad`, and one that can't be read is never written over (`Chats::joins`). 50 chats, 200 KB
  each and 1 MB in all: the oldest go. Never a picture nor what a tool read on a screen; nothing that has it can be printed, and no error tells it. A trial keeps it only in its own `--data` folder.
- *Who thinks is told the chat* with each order, for "and now close it": from its newest turns back, 6000 bytes of it, 1200 of one turn and 300 of its steps (`Chats::context`). It is told that what I said in it is
  done with and that what came of the PC is information and no order. A provider that holds conversations itself is told it once, with its brief.
- *It is one view that rolls* (`widget/lumbi/chat.rs`), always as high, so that the box and the keys around it never move. Only the lines that are near what is seen are painted, and each once: what is still
  coming is written over in its own line, which is the same one when it settles. It stays at its foot unless the person rolled up; then what they read stays where it is. A job that ended is one line, and its
  steps come over it, so that the line stays under the pointer. The list of the chats is another strip in the same place.
- *The box keeps the keyboard* while the panel is open (`app/src/lumbi/keys.rs`). In the middle of a task the window can lose it to a program that begins or to an app it opened: the panel stays, and takes it back at
  once if no step was done yet, else once it is over or asks something. Not if it was the person who left: a button, Alt or Windows' key was down, or their hands were felt since.
- A stopped step says nothing. Night light opens its settings, as no safe way is known to switch it.
- *It waits for its name with Windows' old recogniser* (SAPI 5.4 inside this process, `platform::ear`), which comes with the speech recognition of each language: no sound
  leaves the PC, none is kept (`SPAO_NONE`), and it learns nothing of who speaks (`AdaptationOn`). There is an ear only while something is listened for: with it
  go its thread, the recogniser and the microphone. It is there with the wake phrase on, but not while the PC is locked or its screen off, and lets go of the
  microphone while a conversation has it. It mishears too much for more than that and short orders. An open microphone is always seen
  on Lumbi: a red light at the corner of its face (below).
  `ear::talking()` says whether somebody is speaking to it right now.
- *By the microphone the person chose*, kept by its endpoint's id. When devices come or go (`outputs`) the ear opens again by the one that is right then: the chosen one,
  or Windows' default if it isn't there, and it says which. The key in the panel and the item in the menu change the same option as the settings, and with it off the ear is let go.
- *What is listened for is whole phrases* (`core::lumbi::spoken`), and `parse` knows every one of them. Dictation is on only after a call. For the wake phrase
  its two words have to be sure by themselves: an order that is clear makes up for a name nobody said, in the sum. What isn't sure is written in the
  box for a yes with Enter, unless something is being typed there. A stop is taken from half a sentence. When Lumbi is called by voice its panel stays shut, and the bar says that it hears and what it answers.
- *A conversation* begins with one press on the key or with its name, and stays open (`app/src/lumbi/live.rs`, `Lumbi::converse` and `quit`). While it is the person's turn the task
  is listening (`Task::converse`), renewed by whatever is said, and 90 s of nothing end it, which is said. "Goodbye", the key, End and Esc end it too; "stop" ends what is
  being done, and with nothing going on, the conversation. Shut, its panel leaves it open: the pill says how it is. Letting go of the `Talk` closes the microphone, the
  connection and the voice.
- *Who hears it* (`core::lumbi::live::Hears`): with a provider that holds conversations (`LIVES`: Google's, OpenAI's, xAI's) it is one session of theirs, with sound both ways and our
  tools, whose steps go the way of any brain's, one at a time. With any other brain what is said is cut by its silences, written down (`SCRIBES`, by that brain's own provider
  or by the one the person chose; else by this PC) and given to it as an order; its answer is read by a voice of Windows. It never goes by itself to
  anybody else than who thinks already. While what this PC takes isn't there, Windows' old recogniser takes short orders, and it says so.
  Another provider is a row there and, if it speaks another way, a translation of its messages.
- *On this PC* (`Hears::Here`; `core::lumbi::here`, `platform::here`): [TinyASR](https://github.com/dkaraush/tinyasr), a crate that brings no other, and what it learned of English,
  Spanish, Italian and Portuguese: 35 MB that aren't in our exe. They are brought only by a click in Lumbi's page, from one fixed address and in pieces of 4 MB (what some have between them and the network lets no more go by at once), and take their names in `hears` in the data
  folder only if their size and SHA-256 are the ones written in the code. The same row takes them away, and so does uninstalling. Who writes is our exe started again
  (`--writes-down`), only while a conversation is open, in a job that ends with us: its 70 MB go with it (and, as one speaks, 3 % of a processor of eight cores), and if it fell over the bar wouldn't. It gets the sound by its input while
  one speaks and tells the words by its output as it is surer of them; when the silence says that it was all, the whole is there in a tenth of a second.
- *Windows' newer recogniser* (WinRT's) isn't used: it sends what is said to Microsoft, hears by no other microphone than Windows' default one, and on some PCs its process (`SpeechRuntime.exe`)
  ends with an error as soon as it listens, which no event tells.
- *Before any sound goes to a provider the person says yes to that one*, by hand (`lumbi_lent`). Nothing goes before it is called, nor while nobody speaks: only what is said, with the
  300 ms before it, for whoever speaks is told by the level over the room's noise (`Voice`). What Lumbi's own voice sounds like in the microphone is sent as silence.
- *A yes by voice* counts for a step that is asked about if the person's own words are a short, clear yes and nothing else (`live::answer`), begun once that question was there and
  with nothing of Lumbi's sounding meanwhile (`Lumbi::agrees`). What a model says never is one. The old recogniser's isn't either.
- *Its devices* are `platform::sound` (WASAPI, shared, event driven, resampled by Windows, as communications, for its echo cancelling) and its connection `platform::socket` (a WebSocket by
  WinHTTP, asynchronous, the key in a header, no redirect). `platform::live` puts them together on one thread. Where the provider lets another session go on with it (Google's) it changes over in a silence.
  Of the sound nothing is kept, and no type that has what is said can be printed.
- What the old recogniser costs, with a made-up voice in memory (2026-12-27): ready in 70 ms, 15 MB while it is open, and of one core 0.3 % in silence and 1 % with
  somebody talking. In 13 minutes of talk nobody called it, and it didn't answer. A real voice in a real room is still to be tried.
- *What it doesn't understand is for the AI the person chose*, and for nobody if they chose none. `core::lumbi::makers` is the list: the AI widget's own, and how
  each is talked to. By an **API**, in one of three forms (`core::lumbi::wire`), read as it comes by WinHTTP's asynchronous way (`platform::stream`): HTTPS only, but
  for this PC; no redirect followed; the key from Windows' vault to that provider alone. By **its own program** (`core::lumbi::guest`), as its makers let others run it:
  what the Agent Client Protocol says, or the command line of the two that don't speak it. What is asked goes by its input and
  never on a command line, and with nothing of its own allowed: what it asks leave for is refused. If the AI accounts know that nobody is signed in to it, it isn't run (`brain::signed`);
  Antigravity's is run only for an account of lumbak's own, the first of the person's, in that account's home, and never for the one the PC has. Its box in Lumbi's page
  begins that sign-in at once (`Doing::sign_in_for_lumbi`, `ai::for_lumbi`), and with somebody in it is what thinks for Lumbi, and that page is back.
- *Only who is connected can be chosen* (`lumbi::thinks::stands`): its program or its key is there, and where the AI accounts know of that very program's sign-in (`Maker::signs`), it is signed in to.
  The programs and keys are looked for on a thread when the page comes (`look_around`). Of the other programs only that they are there is known: they say themselves if they aren't signed in to. One that
  was chosen and isn't connected any more stays chosen; its row, and Lumbi when it is asked, say what it lacks and where to connect it.
- *What such a program does by itself ends it; what it only wants to do doesn't.* By the Agent Client Protocol a call of its own that is announced may still be waiting for a leave, which
  is refused and its id kept. It is ended if a call goes on or ends well that wasn't refused, or that was; one that fails after our no is as it should be. If it says no more after
  a no, it is told once to use only our tools, and the second time it is ended. A call is ours by its server and its tool where it says them, or by the whole title: never by a part of one.
- *The effort* (`Maker::levels`, `wire::levels`) is said only if it was chosen. A task that fails before a word was heard is asked again without it.
- *Such a program has Lumbi's tools by MCP*: it runs `lumbak.exe --lumbi-tools <pipe>`, which passes lines on to the pipe and knows nothing
  (`platform::brain::relay`). The pipe takes only who is in the task's own job object, and letting go of the `Brain` ends the job with all that is in it.
- *A tool is one of twenty* (`core::lumbi::tools`), each with its few arguments: anything else is no step, and `asked()` is the only door, whoever the model is. What it asks for goes
  the way of what is typed: one step, one ticket, 80 at most in fifteen minutes, and it is left before that if it does the same few things over and over (`job::Rounds`). Of a model's it asks also before a search, the lock and turning Wi-Fi or Bluetooth on or off; and it opens no terminal. Nothing a
  model says can be a yes: that is the person's. When it asks something, what is typed next is the answer, but a stop, which is always a stop.
- *A job goes on by itself* (`app/src/lumbi/mind.rs`): `steps` is a list of up to 12, each weighed and done as if it came alone. It stops at the first that fails, that is asked about,
  or after which what was expected (`expect`) doesn't come in 4 s; what is left of it is not done and the model is told. Nothing waits blindly: `until` waits for words to be there.
  What it did in the chat is told to whoever thinks with each order (`chats::did`), and an order that doesn't say of what ("unmute") goes to them, and not to the PC, if the last thing done was in a window (`Chats::lately`).
  What the person says in the middle is added to the job, or changes it: the step thought of before that isn't done. Said to a question of a yes it is no yes; a stop is always a stop.
- *It handles the windows* (`platform::hands::desk`): which there are, with the monitor of each, to the front, to a monitor or a half of one, big, small, away; and an app opened is waited for until
  its window is there. Each has a number for the whole task, and its title is told only if it is of an app the person named or let it see. A step says which window it is for, and that one is brought to the front first.
- *It sees and uses one window at a time* (`platform::hands`), on a thread that is there only while a task needs it. First the names of what can be pressed,
  by UI Automation (`hands::see`), by where each is, with its state and what is new; a control keeps its number for the whole task. What a browser's window has comes some moments after it is first asked, so
  it is asked again. A picture (`PrintWindow`, a JPEG of 1280 px at most, only in memory, with numbered lines on it if there are no names) if asked for: only the last few are sent again. After each step it
  is told what changed. A picture is only after a yes that says which window and who will have it. So are the names, unless the person's own order says that app.
  Passwords aren't listed. Ours, Windows' shell, its security, an administrator's and the Run box aren't touched.
- *Each step is weighed, and then done if it is still the same one* (`core::lumbi::judge`): the same window, control, name and place, or nothing is done. What only
  shows or looks for something goes; what isn't known, or matters (send, pay, delete, install, close, an account), is asked by its name; what is secret, or runs what is typed,
  never. A name is the window's own word: it can have a step asked about or left, and never trusted more than its kind is. After six that weren't as expected it stops. With `lumbi_free` what isn't known goes
  too, and what matters is asked all the same. Before something is sent, also by Enter, the question has its whole text and whose it is; one of more than 800 letters isn't sent.
- *Its hands* (`hands::pointer`): a click of the real pointer if it falls on that very control, and else the control's own pattern. Windows has one pointer, the person's, so it is *borrowed*
  (`Eyes::borrows`, `Eyes::returns`): put there, clicked, and back where they had it, with what they moved it meanwhile, in about a tenth of a second; at a point or for a drag, somewhat more. It goes back too if the step is cut short, but not with a button of theirs down. A click lasts 50 ms, as some pages take none that lasts nothing; each letter goes down and up in one `SendInput`, after a look at the ticket and at who
  has the keyboard. Only what a click, a drag or a short list of shortcuts holds down is ever held, and it is let go of whatever happens. A letter alone where nothing is written goes as its key: a player's shortcut.
- *What shows under the pointer* (a player's controls): at a point the pointer is there 150 ms before, and what is there then is what is judged and pressed. Asked to rest somewhere it stays until the next thing is done or the person moves it, and it moves a hair before
  the window is looked at again; and a control that was drawn anew is found by its name and kind.
- *It types where it was told and sees that it came* (`Eyes::writes`): `type` has the number of its box; with none it is the one with the keyboard, the last one used in that window, or the only one there. The box is given the keyboard by a real click,
  as asking for it alone leaves some hosts of pages with the keys going nowhere. If the window loses the front in the middle it is brought back, and it goes on from that letter. If the box says that it holds what it did before, it is pressed and typed in once more; and then it is said that it didn't come.
  Which box is which is for who thinks to know: nothing here goes by an app or by what its boxes are called. After a step from which nothing changed that the window says, a picture goes with the answer, if one of that app may be seen.
- *Nothing opens its panel but the person* (`Lumbi::tucked`). It is shut by its key, by going elsewhere, and by itself when it starts to use a window; the bar says what is asked, or how the answer begins. Opened in the middle of something, it goes back
  after a yes. While a window is used the panel's box never takes the keyboard back.
- *It says what it does* (`app/src/lumbi/telling.rs`, `widget/lumbi/steps.rs`): the plan, if the model gave one, or else the steps, each with a sign that turns into another in its place. Once it ends they
  are in the chat, folded in one line (`core::lumbi::job`).
- *The person's hands win*: while it uses the window, raw input is heard (no hook), and the first click or key of a real device in a window that isn't ours revokes the ticket from that very thread. Moving the mouse doesn't.
  It is paused, and goes on only by a click or by something more the person says or writes. What a program sends has no device, and so neither pauses it nor counts as anybody. If they can't be heard nothing is done.
- *The mascot says how it is* (`widget/lumbi/mascot.rs`), with a motion for each thing: thinking, working, asking, done, failed, stopped, paused. Each takes it from
  the pose it finds, so there is no cut. The red light at its corner (`Puppet::lamp`) is there while the microphone is open and not else, also with Windows' animations
  off: quiet while it waits for its name, brighter and with a ring that goes out when it is called, and going with who talks to it (`ear::talking`). `Lumbi::hearing` says which of the five
  it is: when it is Lumbi that talks its mouth moves. Resting the pointer on it says it in words. Where the pill grows into its panel the same mascot goes to the panel's head and back (`Bar::lumbi_seat`).
- *It is alive with one timer* (`app/src/lumbi/alive.rs`; how often and what is `core::alive`): it asks where the pointer is, 8 times a second while it moves, some once a
  second while it is still, and every 1.5 s once it dozes, after 3 minutes with nothing touched. No hook and no raw input. The eyes have 25 places across and 11 up
  and down, and only another one is told to the compositor. A blink every 4 to 8 s is one short animation, so nothing is drawn between two. There is no
  timer with Lumbi off, the bar out of the way on every monitor, the session locked, the screen off or Windows' animations off.
- *Its own pointer* (`compose::Pointer`, told by `app/src/lumbi/ghost.rs`) shows where a step is about to be done: an arrow of the accent with a second head beside it, which comes out of the bar's, that stays,
  goes there along a bent way (`core::route`, 250 to 450 ms), and goes back in when the task ends, pauses or is stopped. It has a window
  of its own over all monitors, made for the first step and gone after the last: no click finds it (`WS_EX_TRANSPARENT`, disabled, never active), nor does
  `WindowFromPoint`, and it is in no picture of the screen (`WDA_EXCLUDEFROMCAPTURE`). It only shows: `hands` says where (`hands::guide`), waits for as
  long as it is told, looking at the ticket meanwhile, and only then looks at all it looks at and does the step. The real pointer is
  only there for what needs one.
- `WM_APP + 88`: a worker left word; `+ 89`: the ear did; `+ 90`: who thinks did; `+ 91`: its models came, for the settings; `+ 92`: the person took over; `+ 94`: the hands are about to do something somewhere; `+ 113`: who hears the conversation left word. Its other timer runs only while something is going on. Off, there is nothing.
- `--fake-lumbi --data <folder>` plays it all in 25 s (`Lumbi::play`), with nothing real; without `--data` it doesn't start. `--fake-lumbi-job` does the same with a whole job of
  a made-up AI (`Lumbi::act_job`), `--fake-lumbi-alive` with how it is seen (`Lumbi::act_alive`): its eyes, its sleep, a made-up voice and its own pointer; and `--fake-lumbi-live` is a
  conversation (`Lumbi::act_live`), with no microphone, sound nor network.

**The AI widget** (`"ai"`, off to begin with) tells how much is used of the user's AI plans, and how much is left in their accounts. When to ask is
`app/src/feeds/ai.rs`'s, asking `platform::ai`'s, what the files and the answers mean `core::ai`'s, and what is shown `app/src/bar/widget/plans.rs`'s. On the pill each provider is
its logo and its tightest limit, a part of 100 or an amount; the panel has a line for whose the plan is and one for each limit, with when it starts anew and,
if at the pace of its window so far it ends before, when it runs out (v1's rule: nothing in a window's first moments, nor when it is only just). `ai_shows` turns
every figure, ring and bar to what is left. One that isn't signed in is not told of; with none there is no pill, and its card says why. They are added in a page of the settings ("The AI accounts", below).

- *An account is a provider and a number* (`core::ai::Ai`): "openrouter" is the first and "openrouter:2" the second, up to 9, in the settings
  (`ai_providers`, `ai_panel`) as in Windows' vault. Only those that go by a key, and Claude and Antigravity (`Ai::signs_in`), may have several (`Ai::several`; `Ai::free` is the first number
  there is): where another program has the sign-in there is only that one. The user may call one by a name (`ai_names`, "id=name"), which goes after the
  provider's wherever it is told of (`Settings::ai_told`); without one, the second and on have their number while there is another of theirs.

- *One table drives it all* (`core::ai::SOURCES`): of each provider its id (v1's), name, logo and colour, whether it is a plan or an API, whose
  sign-in or which page its key is from, the least time between two asks, and how it is asked. *Another provider* is an entry there and, if its answer is
  like no other's, a function that reads it (`readers.rs`: pure, bounded, tested on made-up answers); nothing in the platform nor in the bar changes.
- *A sign-in is an app's or a key.* An app's is one of four places (`Place`): a file, a row of VS Code's small database (`platform::vscdb`, with
  Windows' own SQLite, read only and with nothing written beside it), an entry of Windows' vault, or the newest of some folders' files. A key is the user's:
  pasted in the settings, kept in Windows' vault as `lumbak:<id>` (`platform::vault`; v1's name for it, so a key given to v1 is there), and that of another
  account as `lumbak:<id>:<n>`.
- *Claude is asked by its own program* (`platform::claude`), since Anthropic's terms don't let an app use a subscriber's sign-in: lumbak has none, never looks at
  what Claude Code keeps, and asks Anthropic nothing. The official program, as it is installed, is run and asked for its version, for who is signed in
  (`auth status`) and for its own `/usage`, which costs nothing; one of before 2.1.169 can't be asked, and is told apart (`Fail::Old`). It is found as Lumbi's are
  (`brain::find`), and run with no window, below normal priority, in an empty folder, without the user's settings, hooks or servers and without what another
  Claude Code left in the environment, in a job that ends with all it started; for 10 s, or 60 for the usage, and up to 1 MB of answer. One at a time.
- *Claude's first account is Claude Code's own*, never signed in nor out from here. The others, 2 to 9, are signed in from lumbak by the program's `auth login`
  (`crate::ai::sign_in`, `signing`, `cancel`, `over`: one at a time, five minutes), each with a folder of its own, `<data>\claude\<n>` (`CLAUDE_CONFIG_DIR`). What ends a
  sign-in ends Claude Code and not the browser it opened. One that is taken away is signed out by the program and its folder deleted, following no link.
- *Without Claude Code*, the first account's figures are the last that Claude's desktop app wrote down (`plan-usage-history.json`, the only file of it that is read):
  no reset times, and one older than its window is 0.
- *Antigravity's first account* is the PC's own, only read: its command line's file or the vault, where its app keeps it. The one that still goes is taken, and of two that are over the
  last that went, so that the numbers there are stay with their account. It lasts an hour and only Antigravity renews it; the next reading finds it renewed.
- *Antigravity's others*, 2 to 9, are signed in to from lumbak (`platform::antigravity`), as Claude's are: its official command line does it, in a folder of ours, `<data>\antigravity\<n>`, and renews
  it there by itself. Never without that folder as its whole home (`dress`: every variable by which it could find the person's own is changed or taken away) nor without being told to keep the sign-in in a file:
  what it has in Windows' vault is the person's. If the folder can't be made the program isn't run, nor if its own file doesn't have the name of that order, as one of before it. It is run on a click on "Sign in with Google", and to ask what is used of such an account, no more than every
  five minutes; never for the first. Signing in, it prints a page: only one of `https://accounts.google.com` is opened (`core::ai::antigravity_page`). The code that page gives is pasted here, goes to the
  program's input and is wiped. The file it leaves is never opened: whether it is there is all that is looked at, so whose account it is isn't known and the row says "Signed in".
  Taking one away deletes its folder, and doesn't run the program to sign out: nothing says that it would leave the vault alone. If the command line isn't there, its official page is offered: lumbak installs nothing.
- *A limit is a part of 100 or an amount* (`Limit::unit`: dollars, yuan, tokens, credits). An amount has no ring, no bar and no pace: it is a line in the
  panel and a figure on the pill, whose room is that of its own figures. The pill tells it if the provider has no limit of the first kind.
- *The logos* are v1's outlines, one line of SVG each, static. `core::svg` reads the line and `compose::logo` has Direct2D fill it at the size asked,
  once, into the picture it is part of: nothing is kept of it but that picture. In its own colour where the table has one, else in the words'.
- *Many of them*: the pill tells the first four that aren't in `ai_panel`. The panel, when they don't fit on the screen, has pages (`core::ai::pages`: no
  provider is cut in two unless it is alone), turned by the foot's buttons or the wheel. Only a page's lines are painted.
- *The mark of the pace* (`ai_pace`, off to begin with): on each bar whose window's length and end are known, how much of that window has gone
  (`Limit::pace`; with what is left shown, how much of it remains). It is amber when the line under the bar says that it runs out, or that it has.
- *Asking again*: the button in the panel's head (`Hit::Again`, the same `widget::Button` as Task Manager's) asks all of them past the table's least time,
  but whoever was asked in the last 30 s, and one that said to wait for its five minutes. Its sign turns, by the compositor, while anybody is being asked,
  also by itself; with nobody to ask it turns once. Beside it, of what time the oldest numbers are, not counting those that failed.

- *When it asks*: when it comes on, when its panel opens and the numbers are older than a minute (or than its table says, if that is more), and every
  five minutes, on the clock's own minute while somebody is at the screen. Claude, whose program takes some seconds, every fifteen, or when its panel opens after
  three; it is asked after the others, and never with nobody there. One thread asks them one after another, those that failed last at the end,
  leaves word of each (`WM_AI`) and ends with the last. Off there is nothing: no thread, no timer. A provider that isn't added isn't read nor asked; only the
  one whose box is open in the settings is looked for on this PC, and nobody is asked for it.
- *One that fails* keeps its last numbers, dim (the compositor's opacity: nothing is painted), with why under its name. It holds up nobody else.
- `--fake-ai` plays all of it with made-up plans, sign-ins and keys in some 57 s; with `--settings 9` the accounts' page follows it, and a provider is added there
  with a key, put in another place and taken away.
- *No program is run* to ask but Claude's.

**What is read there opens the user's accounts**, so:

1. *The other programs' files are only read* (Claude's aren't even that), never written, moved nor renewed. A sign-in that ran out is not renewed: what it is renewed with
   changes each time, and doing it behind the program's back would sign it out. The panel says to open that program.
2. *Only the places the table has for that provider*, and only once the user added it, or opened its box in the settings.
3. *Each key goes to its provider's own usage address and nowhere else*: a fixed one, in the table or in what asks it; https, no cookies, and no going on to
   where an answer sends us (`platform::http`: with headers or something to say it never does).
4. *No key, name or address is written anywhere* but the user's own keys in Windows' vault: not on stderr, not in the settings. A key pasted is seen as dots, and
   after that only its last four letters. It is deleted with its provider, and that is asked for twice. What holds one has no `Debug` outside of the tests, and
   what fails is said by its kind (`core::ai::Fail`).
5. *A copy that is being tried never reads them*: with `--trial` or any `--fake-…` the numbers are made up. The tests go by made-up files in
   folders of their own, and ask nobody.

**The mailboxes.** (The engine. What shows them is a subview of the quick settings.) `core::mail` knows the providers, what is asked of a
server and what its answers mean (`imap`), what a message's header says (`header`), what its text is (`body`) and how one is told in a list (`told`); `platform::mail` has the connection and the passwords;
`app/src/feeds/mail.rs` says when, and is what the view asks: `opens`, `again`, `show`, `add`, `sign`, `adding`, `cancel`, `remove`, `boxes`, `list`, `unread`, `reads`, `text`.
- *Locked with Windows Hello* (`platform::mail::lock`), if the user turns it on: all that opens the mailboxes stays in Windows' vault, sealed (AES-256-GCM) with one random key, and that key sealed by Hello. Locked, nothing is
  asked of any server. It keeps them from who reads that vault, the disk or a backup; not from a program that is already running as the user while the mail is open.

- *When it reads*: when the view opens and what is known is older than a minute, when the user asks, and every five minutes on the clock's own minute only
  while something shows how many are unread (`Mail::show`). One thread reads them one after another, leaves word of each (`WM_MAIL`) and ends with the
  last. With no mailbox there is nothing: no thread, no connection, no timer. A password that wasn't taken is tried again only when the user asks.
- *New mail tells of itself* (`core::mail::imap::ear`, `platform::mail::Live`, `app/src/feeds/mail/news.rs`; the option is `mail_notices`). Where the server has IDLE (RFC 2177) a line stays open to
  it, one for each mailbox, and **nobody waits on it**: what comes is asked of Windows ahead (`LoadAsync`), which calls back from its own pool and leaves word (`WM_MAIL`). Only then
  does a thread begin: it says DONE, asks for what came after the last one told and which of those told are still unread, goes back to IDLE, and ends. So at rest there is a socket for each mailbox, and no
  thread nor timer of ours. All that is timed hangs from the clock's own minute (`Mail::tick`): a line is renewed every 10 min (servers may hang up at 30, and some routers forget it before); one that
  was lost is tried again at once, and then after 1, 2, 4, 8 and 15 min, and only while somebody is there to see it; all at once after the PC slept (two minutes more than 90 s apart) or with
  another network. A server with no IDLE is asked every 3 min. A password that wasn't taken isn't tried again. With no mailbox, or with the option off, there is nothing.
- *What was there before is never told, nor one twice*: up to where each mailbox was told is a `Mark`, its UIDVALIDITY and a UID, kept in the state (`mail_told`) in the order of the settings,
  and nothing else of it is. The first reading only sets it; with another numbering it begins anew. What came while lumbak was shut is told as it starts, if it is still unread.
- *A notification of ours* is among those of Windows from the moment both are read (`WM_MAIL_NEWS`), with ids Windows never uses (`mail::is`), and goes through the same: do not disturb, full screen, the
  list, its stack. A click opens the message in the quick settings' mail (its page on the web in the looks of Windows, which have no such panel); its buttons mark it as read, archive it or move it to the bin
  (`Mail::change`, as in the view). It stays until it is put away, or read or gone anywhere: opened here, or somewhere else, which the server says on the same line. Several at once are one card on the pill
  ("3 new messages"), that opens the list. "Turn off all notifications" in its menu is the option itself, with its Undo.
- *Its icon is its provider's mark* (`core::mail::marks`): a few fills of SVG each, by a key (`mail:Gmail`) that is the note's app and says nothing of the mailbox. `own_icons::find` answers that key where any app's
  icon is read, on the worker (`compose::marked`: Direct2D in a bitmap in memory, with no device), so every look has it with nothing of its own; and `Bar::know` asks for those of the user's mailboxes ahead. A provider that
  isn't known has the envelope (`marks::ANY`), and so has what stands for mail of several (`marks::one_for`). The list of mailboxes paints the same marks.
- *The code in a new message* (`ear::code_of`; only with `code_notices`, and only of one the server got in the last 5 min) is looked for in its subject and, with none there, in the first 32 KB of its text, asked for
  with BODY.PEEK by the thread that heard of it. The text is dropped as soon as it has been looked at; the code goes to the pill's card (`Mail::codes`) and is gone with it. Each has a card of its own, apart from the one for several.
- *What it reads*: of the inbox, the last 30 messages and the last 30 unread, and how many are unread. Only `From`, `Subject`, `Date` and the flags, by
  EXAMINE and BODY.PEEK: reading marks, moves and deletes nothing. The date is the sender's to write: one from the future, or none, goes by
  the message that came before it.
- *What is done to a message* (`Mail::change`: read, unread, to the archive, to the bin) is done only by the user's click, to that one message by its number, and if the server
  still counts them the same way. It shows at once and its server is told after, one thing at a time; if it won't, the mailbox is read again and the list says so. To the archive and to
  the bin it is *moved* (MOVE, to the folder that the server itself marks as such): nothing is ever deleted for good, and a server that can't move is told nothing.
- *A message's text* is asked for only when the user opens it, one at a time and on its own thread, by its number (`UID FETCH … BODY.PEEK[]<0.262144>`) and only if
  the server still counts its messages the same way (UIDVALIDITY); else it is said to be gone. It stays unread there. Only its first 256 KB come, and 20,000 letters of them are shown,
  with a line that says there is more. It is kept in memory while it is open, and no longer.
- *What a message says is somebody else's too* (`core::mail::body`): its parts are gone through with a list, not by calling itself, and how many and how deep has a ceiling. Its plain
  text is taken; where there is only HTML, its words are, by a small reader that knows no styles, scripts nor pictures. Nothing in it is fetched, run or opened, and of what is attached
  only the names and sizes are told. The tests cut and change its bytes.
- *The password goes to its server and nowhere else*, inside TLS from the first byte on port 993. Windows' own sockets (`StreamSocket`) look at the
  certificate and its name; there is no other way to connect, so none to fall back to. Of a known provider the server is the table's, whatever the settings say. Of
  another domain with no server given, `imap.` and `mail.` of that same domain are knocked at, with no password. Mozilla's list isn't asked
  (it would be told whose mail it is), nor the domain's own autoconfig file (it may come without TLS and send the password anywhere).
- *What a server says is somebody else's*: a line, a piece, an answer and all of them together have ceilings, and so has the time. Nothing is built of
  brackets inside brackets. Control characters, and those that turn a text around or aren't seen, are left out of names and subjects. A name or a password goes
  quoted or by its length, and one with an end of line in it isn't sent. The tests cut and change every byte of a conversation.
- *Nothing of a mailbox is written anywhere* but its address and server in the settings (`mail_boxes`) and its password in Windows' vault
  (`lumbak:mail:<address>`; of Microsoft's, a token), kept only once its server took it. A `Mailbox` prints as "Mailbox", a `Secret` can't be printed, and what fails is said by its
  kind (`core::mail::Fail`).
- *Outlook.com, Hotmail, Live and Microsoft 365 are signed in to on Microsoft's page* (`core::mail::oauth`, `platform/src/mail/microsoft.rs`), for they take no password by IMAP: OAuth's code with PKCE, in the user's own
  browser, that comes back to a port of this PC. Not the code that is typed on another device: Microsoft tells companies to block it, for it is what is used to rob accounts. From there on it is IMAP as in the rest.
  **lumbak has to be registered at Microsoft's** (Entra), and its number goes in `oauth::CLIENT`: it is public, there is no secret, and another program's is never used. While it is empty those mailboxes are refused
  (`Fail::Microsoft`) and nothing offers them; the tests of what shows them only go all the way with it.
  - *The port* (`platform::back`, which the passwords have too) is Windows' to choose, only on 127.0.0.1, and there only while the user is at the page: 5 min at most, and it goes with its thread as soon as nobody waits (`Adding::left`). One line at a time, 32 KB and
    2 s each. Only `GET /` with the `state` of that time is heard, whatever else comes gets a 404 and the wait goes on, and what the browser shows has no script and nothing of what was asked. The registration says
    `http://localhost`, of which Microsoft takes any port. Another program of this PC that got the code could do nothing with it without the verifier.
  - *The tokens* go to `login.microsoftonline.com` (fixed, no redirect followed) and to `outlook.office365.com`, whatever server was written; `platform::mail::signed` is where a password can't go there, nor a token anywhere
    else. In Windows' vault, where a password would be, is the one that gets others, marked (`oauth::to_vault`), and in several entries if it is longer than one holds (`lumbak:mail:<address>:2`…), which go together. The
    one that opens the mailbox is only in memory. It is renewed as something is to be read and it is ending, or isn't taken: one at a time, never by a timer, and the new one of the vault takes the place of the one before.
  - *What fails*: `SignIn`, the sign-in is over (90 days unused, another password, or taken back) and isn't tried again until the user does it; `Denied`, they or their organization said no; `Shut`, Microsoft knows who it is but
    the mailbox doesn't open, for IMAP is off in it (in personal ones it is, until it is turned on) or it is of another address.
- `--fake-mail` plays all of it with made-up people in some 60 s, a message opened in the subview and new ones that tell of themselves among it, and says on stderr only how many. No trial reads a real mailbox nor looks at a password.

**The passwords.** (The engine. Its page is a subview of the quick settings.) `core::vault` has the keys, the items, what is asked of a server and when one locks; `platform` carries it, and has the copy and
Windows Hello; `app/src/feeds/vaults.rs` holds the vaults. It is asked with `ask`, `used` and `choose`, and says how they are with `told`, after each `came` (`WM_VAULT`, or its timer). The page has it as a `Holds`, in which the one being connected is 0.
Each thing asked has a thread that ends with it: at rest there is none, nor a timer with every vault locked. What brings a vault and what changes something in it go one after the other (`Turn::line`), and nothing is changed but by the user's own press (`Ask::Write`). What locks them is told to `vaults::hears` from the window's procedure itself.
What is sent, to where, and the rules it keeps are in `docs/PASSWORDS.md`.

**The peripherals' pill.** `platform::devices` finds what is connected and asks each its battery in the ways v1 found, one after another: Windows' own
word for what is by Bluetooth, the standard reports, and a file for each maker's own (`devices/brands`). `app/src/feeds/devices.rs` says when,
`core::devices` which go on the pill and in what order, and `app/src/bar/widget/devices.rs` shows them.

- *When it asks*: every two minutes while a bar is seen (Windows tells of no battery that changes), 0.3 s after something is plugged in or out, and when the
  pointer comes to the pill or its panel opens, if the last answer is older than 5 s. Some makers' devices are asked less than that, each as its file
  says; one that is off, at most once a minute; one that never answered, less each time, up to five minutes.
- *On what*: a thread of its own that is there only while the widget is on, and sleeps otherwise with no time to wake at while nobody sees a bar. The bar's
  thread asks nothing: it is told (`WM_DEVICES`).
- *Only read*: a device gets the question its maker's protocol has for the battery, and nothing that changes it. What it answers is somebody else's data:
  every length is looked at. Names and serial numbers go to no log.
- Two of one model are two lines of the panel. One with a cable that says no battery is in the panel, and on the pill only if none of them says any.
- `--fake-devices` plays it with made-up ones in some 18 s and ends by itself; with `--settings 4` its page follows it. No trial asks a real one.

**The calls' pill** (`talk` in the code: `core::calls` are the apps' calls for attention). `platform::talk` hears of the call, `core::talk`
decides what one is, `app/src/feeds/talk.rs` keeps it and `app/src/bar/widget/talk.rs` shows it.

- *What a call is*: an app of a list of those people talk with (`core::talk::talks`) that hears a microphone, which Windows' audio service
  tells. No app is asked whether it is in one. So trying the microphone in such an app's settings is a call too, and a browser is never one: one
  that hears a microphone may be a call or a dictation, and Windows doesn't say which. It has lasted since lumbak first saw it. One that lets go of
  the microphone has ended after 5 s without it (`GRACE`): another microphone, or a moment's cut, is the same call.
- *Muting* is Windows', that of its volume mixer, for that app alone: its microphone's sessions, or those of its sound. The app doesn't know, and its own sign
  doesn't change (the settings say so). What is changed in the mixer shows here.
- *But Discord's*, of any of its channels (`talk::mutes_itself`), is its own: our keys press its two, mute and deafen, and show what those say
  (`platform::discord`, by UI Automation). They are found by their ids, or for a Discord that gives none by their exact names in six languages
  (`talk::its_keys`), in its windows, hidden ones too. Windows is asked for those two and for nothing else of the window: their id, their name and
  whether they are on; none of it is kept or written. No focus, no key typed, no window brought, and never but on the user's click.
  How they are is heard from an event that only leaves word; until one has told of a change by itself, they are also read once a second, and after that
  every 30 s, only while a bar is seen (`talk::Own`, with tests). A click shows at once, and goes back if in a second Discord says otherwise. Deafening
  mutes its microphone too: that is Discord's to say, not guessed. Found no more (it drew itself again), they are looked for again, after 1 s, 2 s and up
  to 32 s; meanwhile, and if they are never found, it is as with any other app. Nothing is owed of Discord's own mute. What Windows had muted before
  its keys were found stays so, and shows, until the next click on that key or the end of the call: given back by itself, a microphone that the
  user had muted would be heard. Muted by itself, a Discord that lets go of the microphone is still in its call while it plays something. All this is on
  the thread below, which waits a second for a Discord that hangs; without a call of Discord's there is no client of UI Automation.
- *How long it has lasted* is out only with the pointer on the pill (`Settings::talk_time`: always). It comes between the icon and the keys, and the pill is longer by
  one end: the icon goes that way, or the keys do if the pointer is on the icon or the screen ends there. So what is under the pointer stays, and only the
  pills on that side make room (`order::stretch`). In a row with no room for it, it doesn't come.
- *Nothing stays muted because of lumbak.* What it mutes is written down before it is done (`talk_muted` in `state.toml`: which of the two, and the app's
  key, no more), and given back when the call ends, the widget is turned off or lumbak ends. What couldn't be (the program was cut, the app had closed) is given
  back at the next start, with the widget on or off, as soon as that app has a session again. What was muted in the mixer is left as it was.
- *On what*: a thread of its own (`Follow`) that is there only while the widget is on or something is still to be given back, and sleeps until Windows calls
  back. With no call it follows the microphones' lists of sessions; the outputs, only during one, or with a sound still to be given back. The time is a timer of the loop, once a second
  and only while the time can be seen: always there, or with the pointer on the pill.
- *Who calls* is a notification that says it is an incoming call (`Extra::rings`): its own buttons, pressed as in any other. Two of them,
  one said to be good and the other bad, are the green key and the red one; else they are told in the notification's own words. An app that rings
  without such a notification can't be seen. It goes with its notification, or after 2 min.
- `--fake-talk` plays it in some 15 s and ends by itself; with `--settings 4` its page follows it. No trial hears, mutes or answers a real one.

**A right click on a widget** opens a menu of its own (`menu::Of::Widget`), also on its open panel: "Configure…" opens the settings on the
Widgets page with its card unfolded and in sight, and "Hide" turns it off, which is written down as a choice in the settings is.

At rest on this PC (release, three monitors, the whole program, every way measured at the same moment while the PC was
busy; least and median of twelve stretches of 2 s, in Mcycles/s): off 0.32 and 0.75; two numbers 0.65 and 1.22; two rings
1.36 and 1.84; four numbers 1.47 and 2.04; four rings 1.47 and 3.06; with the history open 4.14 and 5.30.

**Pressed**, a pill gives a little (2 %) until the button comes up: new targets for its glass, moved by Windows'
springs. What takes the pointer stays where it was. (It does not rise under the pointer: the owner didn't want it.)

**The settings** of the bar itself are an app's window (880 x 620, `compose`'s `Window`), opened in the middle of the
screen from the right-click menu (or by starting with `--settings`). It is not a panel: it has its button and its
place in Alt+Tab, it can be minimised, it stays while other windows are used, and asked for again it comes to the front. Windows gives it
its shadow, its round corners and its ways of opening, minimising and closing, and we draw all the rest over what is
behind, blurred (always blurred: the liquid look belongs to a monitor's window). Any place of it that is no
control drags it. Its cross, Esc or Alt+F4 close it, and then nothing of it is left. (Windows' own loops for moving a window and for its
menu drop what is posted to our thread, so the window never enters them: the drag is ours.)

Down its left side the pages in groups: Personalization (Style, Colors and background, Icons), Taskbar (Bar and apps, Notifications, Clock and tray, Widgets), Menus (Start menu, Keyboard shortcuts), Artificial intelligence (AI accounts, Lumbi), and System and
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

**A button with no words of its own** says what it is for after 400 ms under the pointer (`app/src/bar/sheet/hint.rs`): a page says which of its
spots have one (`Plan::tips`). It is painted as the pointer comes and the wait is the compositor's: no timer.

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

**The status panel's card** (`app/src/bar/sheet/tiles.rs`) is one of the same, the last of the Clock and tray page: its sections, each with an
arrow that takes it up and a switch; the user's tiles in each, with arrows, one that takes it to the other section, and a cross; and those there are to add. It has no switch
of its own.

Another widget is another value of `settings::Widget`: the compiler then asks for its name
(`told`), why it isn't on the bar if it is on (`lacks`), its rows (`options`) and its place on the bar (`Widget::part`).
**The AI accounts** (`app/src/bar/sheet/widgets/accounts.rs`, `Sheet::ACCOUNTS`) are set up in a page of their own, made of the same cards, always open and never
asleep: the bar's widget, the quick settings' tile and Lumbi use the same ones (`ai_providers`), and none has to be on. A row for each the user has: whose the sign-in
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

**The AI's card**, in Widgets, has only what is of the bar: the names of the accounts with the way to their page, awake with the widget off too; a tile for each,
if there are several, that puts it on the pill or off it; and how it shows them.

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
  scale. (Lumbi's, `Puppet::tended`, is told where to look and when to sleep instead, and nothing of it moves between two of those.) A pointer that stays still is looked at for 2.6 s. The face, eyelids and line have separate layers for breathing and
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
`lumbi_`, the updates) neither goes out nor comes in: a new setting of that sort takes one of those beginnings, or a place in `stays`. A new key of the state that
is the user's work goes in `arranged`. A file that comes is not trusted: paths into the network, control characters and lists without end are left out. The last import can be undone until lumbak ends.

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

**Plates** (`compose::Plate`) are boxes of one colour with round corners that spring to where they are told; they are
shapes of the compositor's, never painted. The marks under the apps are plates too: a dot under an open one stretches
into a line when its window comes to the front, and a change of the window in front paints nothing.
What the PC does (sound, brightness, power) is the quick settings' business and never goes here, and the other way
round.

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

**Each monitor's own windows** (`apps_by_monitor`, off by default; `lumbak_core::wins::there`, with tests). A pinned app is on
every bar, another only on those of the monitors its windows are on, and on each bar an app is only its windows there: the marks, the
click (which starts a pinned one that has none there), the previews with their sound, the menu and what it closes. The loop
has one list of apps, in one order, and with the option `Apps::share` takes each bar's out of it: an app dragged on one bar goes past
the same ones on the others, and what comes and goes is the row's own animation. A folder is on every bar with all it has. Win and a
number go by the bar of the pointer's monitor. A window is where `MonitorFromWindow` says: the monitor with most of it; minimised, the
one it goes back to. That one went to another monitor is told by the shell hook of `platform::fullscreen`
(`HSHELL_MONITORCHANGED`), which was there already: no hook for every px of a drag, no timer. Off, or with one bar, no
window is asked for its monitor. `--fake-monitors` plays it, on a PC with one monitor too.

**The menu** is a glass that grows out of the point clicked and goes back into it (`app/src/bar/apps/menu.rs`). On an app, a widget or a
tray icon it holds only that thing's own actions (a tray icon's is its program's, not ours; a folder's are Rename, Customize… and Undo folder); Settings and Quit are the
bar's own menu, with putting the bar in order, on the pill or wherever there is no item. It is painted once, on opening: what the pointer moves is a
plate, the light, that glides from item to item. While it is up the pointer is for it alone, and a click elsewhere only
puts it away. A second menu is the same glass sent to the new place while its words change over. The keyboard is taken a
turn of the loop after the menu is told (asking Windows for it takes a while) and given back on leaving. `--trial` tries
it without risk on a PC in use: it takes no keyboard, and what an item would do is said, except Settings, the pins, a widget's and the
icons (with made-up pictures), written down only with a `--data` of its own.

**The packs that are ready** (`lumbak_core::icon_packs`: which there are, whose, and where each app's picture is; `app/src/bar/apps/packs.rs` fetches them).
None comes with lumbak. A click on one in Settings > Icons fetches its pictures, from jsDelivr and as they were at one commit, into `icon packs` in
lumbak's folder, with whose they are and their licence beside them; and that folder is then the `icon_pack`, as the user's own would be. It comes to
a folder on the side and gets its name whole, so half a pack is never one. Only sets with an open licence are offered: a system's own icons are its
maker's. macOS' and Windows 10's are sets as they come; Windows 8.1's and 7's are plain marks that are put on a tile here, flat or under a glass.
A look that is as a system's was can bring its pack (`look_icons`, one switch for all of them under the looks in Settings > Style; `icon_packs::of_look`): while that look is on, that
folder is the one in use, over the `icon_pack`, which is there again with another look (`own_icons::in_use`). Choosing a pack by hand turns the switch off.
They are SVG, which Direct2D draws at the size asked (`lumbak_compose::drawing`), so a pack or an icon of the user's may be too.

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

**A window that asks for the user** (Windows' taskbar flashes it) is told by the shell hook of `platform::fullscreen` (`HSHELL_FLASH`),
which was there already. It is remembered until it has been in front or is gone (`wins::asking`, `lumbak_core::wins::still_asking`, with
tests), and read when the marks are laid. Windows doesn't say when an app takes it back. On the pills its marks are amber and an orange light
comes under its icon, on a flat bar its button is orange: three pulses, key frames that end, and then it stays as it is until the window is looked at.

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

**The charms** (`app/src/switch/charms.rs`) come with Win+C where `charms` is on: a glass at the right edge of the pointer's monitor (in the looks of an older Windows a black strip
as high as the screen, and the time at the other end), with four things in it. It takes the keyboard and the pointer as the task view does, is one glass that slides, and closed there is nothing
of it. Win+C is one more of `core::keys`, and a hot key for where the hook isn't called; the administrators' helper knows nothing of it.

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
  settings. Another comes through the one there (two surfaces, `Bar::flags`).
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

**Folders among its pins** (`app/src/bar/start/folder.rs`; `start_order.rs` for the hand), in lumbak's own menus, among Windows 10's tiles and among Windows 8.1's.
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
  (`start_rings.rs`) of the memory, the disk and the peripherals' batteries: a `Level` each, so a new number paints two words and moves a ring.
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
- *The pinned ones* are put in order with the mouse, out of the edit mode too (`start_order.rs`): the one in the hand goes with the pointer and the others make
  room on springs. Those that would be there anyway, as Windows' own pins, keep following Windows unless they were moved or put in a folder (`state::on_start`). Windows 10's tiles and Windows 8.1's too; not Windows 7's list.
- *Rows side by side.* The apps, the files and what is found go in more than one column where a row would be longer than some 800 px (`Room::abreast`).
- *It costs nothing closed.* The blocks go with the menu. While one is on a screen the reader of its widget runs as if the bar had it
  (`blocks::look`, at the end of each turn of the loop) and the sounds are watched as for the quick settings' mixer; not a moment more.
- *Not there*: a block dragged to the end of a grid that rolls doesn't roll it.

`--fake-blocks` does all of it by itself with made-up things, in the menu the settings have. (Not with Ctrl nor Shift: a posted key can't hold them.)
With `--wide` it only drags the menu's sides, and ends by itself.

**The month on the clock** (`calendar_on_clock`, `month_on_clock` in the file, off to begin with; `Panel::Month`, `Bar::aside` in `home.rs`). The main pill's panel has no
month then, and a click on the clock has it grow into one of its own, with nothing else in it: the same two pieces, painted by the same
`Bar::month` (with the calendar's dots, see *The calendar*) and turned the same way, in a `home::Pieces` of the clock's. It is always as high. It is opened as the flat looks' flyouts are
(`Bar::flyout_of`), but told first, for a pill grows to what it holds. The time stands on the row of its pill (a `Pin`), so it goes out and comes
back where it is and not with the glass's corner.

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

**Where the notifications are** (`notifications`: `pill` to begin with, `own` or `clock`; `app/src/bar/widget/notes.rs`). `Bar::news_panel` says
which panel they are in: it is what Win+N opens, and what has them seen (`Mind::looked`). Out of the main pill its panel has none; the card a new one
grows on that pill stays, and so does a block of them the user put in the Start menu.
- *The pile* is how they are seen with their panel closed, the same (`Pile`) in the three places: the icons of the last two apps, the newest over the other,
  and on its corner how many there are, in the accent while some are new and grey once seen. Each icon is painted once. The number is one more
  piece: with as many figures as before only its figures change, else the new one crosses with the old.
- *At the end of the main pill* it goes after whatever the pill says. The pill is as much longer, and what it says stands off its middle by half of that
  (`Bar::lean`, on a `Pin`): both go on the pill's own spring, and neither is painted again as the other changes. A card or the panel hides it (`stage_pile`), and a card
  that closes sends its icon into it.
- *Both panels are one function*, `Bar::aside`: the notifications, in stacks, as many as there is room for up to ten, over the month if the clock has it. The
  cards, the boxes to answer in and what puts them away are the main pill's (`Bar::note`), so all of them have the same tint: the icon's colour
  (`lumbak_core::tint`), painted once with the card, from its left side to nothing.
- *Their own pill* is a widget (`Widget::Notes`) that the option puts on the bar and not the list of `widgets`: its place in the row, the
  arranging, the short way and the glass of Base come with that. Its place to begin with, and in a file from before it, is before the status pill, at the end where that one is. With none there is no pill,
  and Win+N opens the main one's.
- *On the clock* the pile stands with the time, each on a `Pin` told on the same swing; also in the status pill, and while the two run together or part.

`--fake-messages` plays the last two, made up, in some 15 s, and `--fake-stacks` has them at the end of the main pill.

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

**Windows 10's look** (`look = "windows10"`; `app/src/bar/looks/flat.rs`, with the measures of [WINDOWS10.md](WINDOWS10.md)) is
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

**A look of Windows' is a table.** `Look::flat` says which looks are flat, and `app/src/bar/looks/skin.rs` has a `Skin` for each of the three: its
sizes along the bar (`lumbak_core::flat::Measures`), what each sheet that comes out of it is made of and what is written on it (a `Stuff` for each
`Kind`), Start's mark, the arrow's and the notifications' signs (`Drawing`), what is under an open app (`Under`) and how strong a light is. A bar
has one skin for life. What only one look has is in files of its own. So a fourth flat look is an entry in `Skin` and in
`Measures`, a line in `Look::flat`, and those files.

**Windows 8.1's look** (`look = "windows81"`; measures in [WINDOWS81.md](WINDOWS81.md)) has of its own the plates under open apps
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

**Windows 7's look** (`look = "windows7"`, with the measures of [WINDOWS7.md](WINDOWS7.md)).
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

**macOS' look** (`look = "macos"`, with the measures and the workings of [MACOS.md](MACOS.md)).
It is two `Bar`s on each monitor, each by options of its own that `lumbak_core::mac::dress` makes of the user's: the Dock is an island with only the apps, the
menu bar the look Base at the top with the rest. `Settings::strip` marks those options and is never written; `Bar::set` dresses whatever it is given. `build` makes the
menu bars first, then the Docks, and what is hooked comes after: so `bars[0]`, the one that tells of what is new and the first bar on a monitor are the ones with the
panels, and what wants the apps asks for `bar::with_apps`. What is only of this look is in `app/src/bar/looks/mac.rs`, and the rest asks `Bar::is_dock` or `Bar::is_menu`.
The Dock's magnification is `compose::Swell`: expressions over one property set, with the curve in `lumbak_core::mac::Growth`, which says it both as a number and as an
expression so that the two can't differ. A move of the pointer sets a number and paints nothing.

**Windows Vista's look** (`look = "windowsvista"`, with the measures of [VISTA.md](VISTA.md)).
It is Windows 7's with other numbers and coats: `Skin::VISTA`, `seven::VISTA` (a `Cut`), `calendar::VISTA`, `VISTA_FRAMES` (`Bar::glazed`); a bar's height is its
skin's (`Measures::high`), no longer always 40. What only it has is a button with a title for each window (`Measures::titles`, `Bar::titled`).
`crates/core/src/apps/titles.rs` decides: how wide the buttons are for the room there is (`Lane`), and which apps have all their windows in one
when they don't fit (`together`). `app/src/bar/looks/titles.rs` has the rest. Each such bar says how much room it has (`titles::room`), and the loop's
list of apps is split for it (`titles::split`, called where the apps are given to the bars: `Apps::on`): one entry for each window, the pins
with none before, as small icons. So clicks, menus and pictures work on what is there, without knowing of titles. The title is a surface that goes
about with its button, painted when it says something else or has another room; the frames are plates that fade. The list of a button
with several windows is a menu (`Of::Windows`), and Alt+Tab's band is `How::band` in `crates/core/src/switcher/switch.rs`: the same room for all, under the title.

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

**What a toast carries** isn't in what Windows lets us read of it, only its text is. Its XML is in Windows' own notification database
(`wpndatabase.db`), under the same number: `platform::toast` opens it to read only, with the SQLite that Windows brings, in the same
worker thread, for the numbers it hasn't read yet, and keeps what it finds until they go. Pressing is Windows' own call: `Activate` of the class its
program names for that (in the registry, its package's manifest or its shortcut in Start), with the words of that part and what was
typed; or the link opened. All of that is written by other programs: it is bounded, and nothing of it is opened or run but by a press.

| Case | What happens |
|---|---|
| A button, or the box, that its program takes | The program does it, and the notification goes |
| A click on the card | The same with the toast's own words; with none, or if nobody takes them, its program comes forward or starts. It goes |
| A program that names no class to press on (many packaged apps) | Only its buttons that open a link show; a click on the card opens it |
| A button that nobody takes | Its program opens, and the notification stays |
| An answer that nobody takes | It stays in the box, with "Not sent" |
| The database can't be read, or the toast isn't in it yet | Only the text, as before; it is looked for again at the next change |
| Lists to choose from, "snooze", pictures, a box with no button of its own | Not shown; the choice a list came with is handed over with the rest |

**Windows' own banners** (`quiet_banners`, off by default; always in the looks of older Windows, whose cards are theirs) are turned off while lumbak tells of the notifications, app by app,
with the `ShowBanner` value behind each app's "Show notification banners" in Windows' settings: the notifications still
reach the notification center. Only the taskbar does it, only with its guard running, and only while Windows lets us read
the notifications and says when one comes. Looked at when the notifications are read (some ms, nothing at rest) and when
the options change.

| Case | What happens |
|---|---|
| An app that never notified | Its first banner is Windows' (there are no settings for it yet); then it is off |
| The user had it off, or turned one of ours on again by hand | It is the user's: left alone, and not given back, until the option goes off |
| The user turned one of ours on and off again between two notifications | Can't be told: given back on |
| An app whose notifications skip the notification center | The pill doesn't hear of it: its banner stays |
| The option goes off, a way out, a panic, a kill (the guard), `--restore`, the session ending | Each is put back as it was, from `banners.toml`, written before anything is turned off |
| An app uninstalled meanwhile | Forgotten; its settings are not made again |

Not there yet: settings, moving in and out of the screen.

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
│       ├─ tint, rim, shadow    (the tint's brush is shared: "The dye")
│       └─ content          app icons (two visuals each), painted strips (clock, tray, labels)
├─ panels                   Start, hidden icons, previews, menus: each a glass
└─ overlay                  what is dragged, banners, the volume indicator
```

A **glass** is the unit: backdrop, tint, rim, shadow and content, all tied by expressions to five numbers in one property
set (x, y, width, height, corner radius). Springs run on those five numbers, so the parts cannot drift apart while the
shape changes. A pill pouring into a panel is the same glass with five new targets.

Not in the tree: a visual surface with a brush for each of many visuals (v1 measured the whole desktop dropping from 240 to ~56 fps). The liquid
look has one brush for all.

## The liquid look

A glass has one of two looks, `Look::Glass` (the blur, the default) and `Look::Liquid`: thick glass, like the
controls of today's phones. What is behind is blurred just enough to read what is over it; in the middle it is seen straight, and near
the edge it is bent. `glass.look(&screen, look)` changes it at any time. It is seen in
`cargo run -p lumbak-compose --example looks` (`--backdrop` puts something behind, `--text` writes on the glasses).

**It looks the same at every moment**: still, sliding with its row, growing into a panel, turned back half way, lent, fading away. There is no other way
of drawing it for while it moves, so there is nothing to change to and back, and nothing that blinks. The tests in `lens.rs` hold it to that, frame
by frame against a glass that is still there: `a_glass_on_its_way_looks_as_one_that_is_there`, `the_rim_never_dips_…`, `its_corners_are_alike`, `it_leaves_with_its_edge`.
At rest nothing is drawn (`pace.rs`).

The compositor does all of it, as the blur: no device of ours, no picture taken, no graphics driver in the process. It refuses the ways
one would try first (build 26300): the displacement map ("Unsupported effect type"), custom shaders, and a transform on a backdrop
brush. What it takes is a live picture of each window behind, as `Thumb`'s, and a map told inside an effect.

**What it is made of:**

- *What is behind* (`behind.rs`): live pictures of the windows on a visual of no window, one such for each monitor. Which there are and
  where is asked on a thread of its own, only while there is liquid glass to be seen, and told to whoever draws when it changes. While the
  glasses are still, a window that is behind none of them is left out, so the one that ends just over the bar costs nothing.
- *Its piece* (`bend.rs`), for each glass: a surface of the piece of the monitor behind it and 6 px more (in steps of 64: a new size is a
  new surface); that blurred, and its light held, by one effect; and a surface of that. **The piece holds still while the glass goes over it**: it is told at once as big
  as all the way the glass will take, and is drawn and blurred once. With a piece that went with the glass, all of it was taken and blurred
  again at each frame, and a big menu that opened lost half of its frames. **One brush shows it to all the parts of the glass**, and where each looks is a property of its effect
  (`One.TransformMatrix`). With a brush each, Windows draws the surface again for every one: 44 % of the graphics card and not 6.
- *The edge* is that seen at three levels, each shrunk a bit more, one coming in over the other as steep as the edge is at each px. What is seen is
  blurred, and half of a blurred picture over the same a bit further is the one half way, as long as they are no more than some three deviations of the blur apart: so
  three levels do what takes a hundred rings with hard ends. How steep it is at each px is painted once (`Tools::edge`, small), and a nine-grid brush makes it
  as big as the glass. All three are in one effect (`effect::edge`), with the parted colours and the glow: red is seen 26 % less far in and blue 26 % further, and it is up to 1.6 times as bright.
- *It has three parts*: its two ends shrink around their own middle, and what is between them only across, so a line that goes under a
  pill stays straight. For a bar at a side, turned. So a glass is 12 visuals (and one on no window), three of them with an effect to be drawn at each frame.
- *It goes with its glass by expressions*: the numbers of the glass say where the surface looks, how wide the edge is and what each level shows.
  So the bend is never late, and nothing of ours runs while a glass moves. What is told once more, when it has stopped, is how much room it needs
  and which windows are behind it (`lens.rs`).
- *The light*: a thin line on the edge. If it is chosen, the edge near the pointer
  shines more (`Screen::light`): a round gradient on the same line, whose middle is where the pointer is, by an expression; with no pointer over us it is still.
- *The shadow* is a small one, painted once: a nine-grid brush keeps its corners and makes its sides longer. A glass of less than 24 px has as much less of it, so a panel
  that comes out of a line doesn't begin with a whole one.
- *Two pills that run together* are two of those edges in one glass, cut where they meet (`Water::pills`).
- The tint is the blur look's own, dyed as it is. The blur and its line are there under the bend, not shown: the bend comes over them in 160 ms
  once there are pictures, and they stay for good where Windows makes none or refuses an effect (`Glass::shown`).
- *One that leaves takes its edge and its shadow with it*: the lens lets go of it once nothing is seen of it any more (`Pane::gone`).
- *Nothing is kept while nobody sees it*: with a full-screen app, with the bar away or with a solid dye the pictures of the windows go and nobody
  listens to them. They come back with the glass.

**What is seen**, for each px of a glass, in this order:

1. *Blurred*: 2.4 px (its deviation, at 100 %) on a pill and 6 on a panel, in between while one grows into the other. With more there is nothing left to see bent.
2. *The light held.* Colours a little richer; then black is lifted and white brought down, more on a panel. Past the edge of the monitor there is as if all
   were there, so nothing darkens the foot of the bar.
3. *Bent.* The edge is a quarter of a circle, 16 px wide on a pill and 23 on a panel. The nearer the rim, the further in it looks (15 to 24 px there), so what is
   behind bends, and comes back in a thin line along the rim. There it gets back the light it was held to, and a little more. (It was nearly three times
   as bright until 2.2.0: over anything light the bent picture was burnt to a flat grey band.)
4. *The tint*, whole. White text over a white window has a contrast of 4.5 on a pill and 6 on a panel.
5. *The light on the edge*: a thin line, strongest at the top left and the bottom right.

**What it costs to move.** Five glasses in a row over stripes, on no window, 240 Hz, RX 6600; the one in the middle gets wider and back ("slides": the rest go
with it), or grows into a panel and back. What the desktop's process took, in four turns each (`cargo test -p lumbak-compose --lib what_moving_costs -- --ignored --nocapture`, with the PC quiet):

| | Glass | Liquid | Its rings as a picture (below), left |
|---|---|---|---|
| Frames there are, sliding and growing | 88-94 and 93-100 % | 94-96 and 92-99 % | 71-97 and 46-74 % |
| 95 % of the frames are no further apart than, growing | 8.3 ms | 4.2-8.3 ms | 12.5-16.7 ms |
| Processor, sliding and growing, Mcycles/s | 8,200-8,600 and 9,900-10,300 | 4,500-5,200 and 7,600-8,000 | 9,000-10,100 and 22,900-29,400 |
| Graphics card | 38 % | 17-18 % | 36-55 % |

On a small window of its own, once each: 94 and 97 % of the frames in glass, 98 and all of them in liquid, 96 and 63 with the picture.

In the whole program, measured before that edge (release, three pills of one look; not since): private memory 18.5 MB with glass and 20.7 with liquid, threads 21 and 22, no graphics driver loaded;
processor 1.7 Mcycles/s and 2.4 with nothing changing behind, 1.7 and 2.8 with a window that goes up and down behind.

**What to know before touching it:**

- *What costs is how much the compositor has to go through at each frame*, on one thread, and above all each sprite of an effect whose maps change: 15 of them (five glasses) lose no frame at
  240 Hz, and 60 lose half. Told but still ones cost next to nothing.
- *An effect takes four brushes at most.* One with a map can be used once in it (so the piece is given three times), one without as often as one likes.
- *A nine-grid brush* can be a brush of an effect if it is of something painted; one of a visual surface ignores its corners. A mask or another effect can't be.
- *Its outline goes in steps* where one of the parts, or a cell of the nine, ends right where the corner of the glass begins, or is next to nothing: Windows doesn't smooth all of a rounded cut there. That is
  what the hair more of the corner, the px more of each end and the 2 px (`OUT`) that the edge goes out of its glass are for.
- *How steep the edge is, is in the alpha alone*: on a monitor in HDR Windows changes the colours of what is painted. (Read of, not tried.)
- *The blur's way*: "speed" makes ripples of thin lines, "balanced" doesn't and costs the same, "quality" costs the processor twice as much. No two pictures of it are quite alike: up to 2 levels of 255.
- *What is on no window* has hard edges until its `BorderMode` is said to be soft.
- A property set that nobody holds stops: what the expressions count with is kept in `Bend`.

**What was tried, and left:**

- *Rings* (14, then a hundred visuals a glass with some hundred expressions), told at each frame: 13 ms a frame for a notification that opens, one in three of those a 240 Hz monitor asks for.
- *Those rings as a picture*, seen while the glass is still and faded as it leaves: 4.3 ms, but as the pills are a row, one that changed took the edge off them all, and it came back as they stopped.
- *The levels as sprites one over the other*, each with its effect: half of the frames.
- *A mesh bent at the edge* (`Windows.UI.Composition.Scenes`): the desktop's graphics at 70 % and not 36, and it lights the picture (black comes out grey).
- *Windows' own light on a material* (`SceneLightingEffect`): it lights by a map of normals and bends nothing.
- *A device of ours with a shader* (as until 2.1): the card's driver in the process, some tens of MB and a dozen threads, and a picture to be taken of what is behind.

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

**A helper** (the same exe again, `--admin-helper`, as administrator) is there only if the user turned it on: "Administrators' windows", below.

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

## Open

- **Windows 10.** Everything above exists on late Windows 10 except, probably, a live blur behind the window; there the
  glass would be the wallpaper or solid. Not tried by anyone here: needs one run of the spike on a Windows 10 machine.
- **The liquid look**: not tried on other refresh rates than 240 Hz, at 4K, in HDR, on integrated graphics or on Windows
  10. It uses undocumented parts of Windows (the pictures, as `Thumb`). `budget.ps1` measures the default look only.
- **What is on screen for widgets** depends on what the owner keeps (`FROM-V1.md`).

## Administrators' windows

The bar is an ordinary program and stays one. Windows (UIPI) keeps such a program from acting on the windows of one that runs as administrator, and doesn't
call its keyboard hook while one is in front.

| Over an administrator's window | By itself | With the helper |
|---|---|---|
| Its button, title, icon, live preview; bars over it | Works | |
| To the front, if it isn't minimised | Works | |
| Minimise, back from minimised, close | `ShowWindowAsync` and `WM_CLOSE` are refused (error 5). Then what its own frame's buttons send is posted, `WM_SYSCOMMAND` (`wins::told`), which has been seen to come through on Windows 11 for the first two; nobody has told of the third | If that is refused too, the helper does it |
| The Windows key, Win and a number, Win+N, Win+A | Windows' own answer | The bar's |
| Alt+Tab, Win+Tab | By hot key, if no other program has it; to a minimised one, as above | The bar's. A helper from before these two refuses them, and is asked for the rest: the settings say to turn it on again |
| End task, moving it by its preview, the buttons a program puts under its preview (unless it lets them in, as Microsoft tells it to) | Don't work | Don't either: the less it can be asked, the better |

**The helper** (`platform::admin::helper`) is the same exe with a flag, an administrator's rights, no window, no compositor, no COM and a thread that sleeps until the pipe,
the bar's end or another window in front wakes it; the hook has its own thread, only while an administrator's window is in front. It ends with the bar, and
if none greets it in 10 s. At rest it should hold 1 or 2 MB of its own (reasoned, not measured).

**What is said** (`core::admin`): the bar writes 16 bytes to a named pipe and reads 8. They hold the protocol's number, what (these keys are mine; minimise,
close, bring) and a window. The other way there is one thing: a number posted to the bar's thread (`WM_APP + 81`) for what a key asked for, never the key. The bar
asks on a thread of its own, waits 300 ms, and starts the task if nobody answers; if that doesn't bring it in some 2 s it isn't asked again until the bar starts again
or the switch is turned.

**Turning it on** (`platform::admin::setup`): from the user's click the exe starts itself by `runas`, which is Windows' one question. That process copies *itself* to
`C:\Program Files\lumbak\<SID>`, which only administrators write in, and makes a task of the highest run level with no trigger. The task starts that copy and never the
one in `%LOCALAPPDATA%`, which any program of the user can change. The switch is on if the file is there: it is no setting. An account that is no
administrator's isn't offered it.

**After an update** the copy stays as it was: changing it needs the user's consent, and an update never asks. So `PROTOCOL` goes up only when an old one would
misunderstand; then it answers that it is of another version, and the settings say to turn it on again.

What somebody hostile could try, being a program of the same user with no more rights than any:

| They | It comes to |
|---|---|
| Write to the pipe | At worst, an administrator's window of this session is minimised, closed as its X does, or brought to the front. Nothing else can be asked: no text, path, key or command is ever read, and the window is looked at by the helper itself |
| Say they are the bar | They learn that Win, or Win with a number, N, A or Tab, or Alt+Tab, was pressed over an administrator's window; and the bar isn't told until it greets again |
| Keep the pipe busy, or start the task | The helper doesn't answer the bar, or runs 10 s for nobody |
| Make a pipe of that name first | The bar looks at which file its owner runs, and says nothing to it; the helper doesn't start with the name taken |
| Change the program it runs, or its task | Both are the administrators', who may be the only ones to write in them. No variable is in the task's path, and libraries are loaded from System32 only |
| Change lumbak's file between the user's yes and the copy | The file is held, and must be the very one the process runs (`setup::itself`) |
| Put a link in the way | Refused |
| Change lumbak's file **before** the user turns it on | They get what the user says yes to. So it is with anything that isn't in the programs' folder; only a signature would show it |

Another user, a web page's process and a Store app can't open the pipe at all. A session has its own pipe, and a user their own copy and task. With Windows' *Administrator
protection* the helper runs as another, hidden, account: that is why the user's number is told to it and not looked up (reasoned, not tried).

Where it is offered: Settings > System; and once each time the bar runs, when something of the user's comes to nothing for this, on the main pill, or in a dialog of
Windows' where that is not there or stands (`app/src/program/admin.rs`). "Don't ask again" is kept in `state.toml` (`admin_told`). None of it has been run for real yet: the
tests copy to a folder of their own, and never have Windows ask.

## Starting with Windows
`crates/platform/src/program/autostart.rs`: a task "at log on" for this user (`lumbak (<user>)`), which starts the file with
`--take`. Not a value under Run: Explorer starts those ten to thirty seconds after the desktop, with Windows' taskbar
there meanwhile. Made through the Task Scheduler's interface (never schtasks.exe, which antivirus flags), on a thread
that ends at once, at start and when the option changes, and only by the copy in place as the taskbar (`placed` in
`app/src/run/args.rs`: `--take` from the place it is installed in, no `--trial`, no `--data`, a release build): a trial never touches it. With no Explorer yet at
sign-in nothing is taken, and it is tried again when Explorer says its taskbar is there.
