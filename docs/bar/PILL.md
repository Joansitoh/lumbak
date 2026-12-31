# The main pill

What it says, the panel it grows into, what is playing, and the notifications.

## What the pill says

**What the pill says** is a pure function of the state (`lumbak_core::pill`, with tests), the first that applies: the
volume, the PC's or an app's, the last to change, for 1.5 s; the apps of the last session, to open again; a running timer; what is playing; what is paused; a greeting. The
same thing again (a second less of a timer) is painted in place; another thing comes in softly while the old one
leaves fast and the glass takes its size, swinging a little when it grows and never when it shrinks. One timer waits
for the moment the face changes by itself; nothing ticks otherwise.

*What opened a panel shuts it from the same spot* (`app/src/acts/opener.rs`). A pill that has grown into its panel may have left a tile or a button under the pointer:
until that goes 6 px away, a click there is one more on the pill, and nothing under it lights up.

*The wheel* over the pill is the PC's volume, or that of the app it tells of, with its panel open too; but not in that panel (`Bar::is_loud_at`, `Bar::on_pill`).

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

## A notification that comes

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
- Over a full-screen app its card comes alone (["Out of the way"](ROW.md#out-of-the-way)), unless `notices_full_screen` is off: then none does.
- A right click on it opens the menu of that notification, and it waits while that is open ("The notifications of one app", below).
- With a panel of that bar open there is no card: the pill says it in its row, as wide as its words, and a click brings its sender.
- Its box takes the keyboard when it is clicked, and gives it back to whoever had it when it is left or sent.
- A flat look has no pill, so no card: there Windows' own banners stay.

`--fake-pill` plays all of it, and the song and an app's volume, made up, in some 18 s.

## The apps of the last session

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

## Music on the pill

**Music on the pill** (`app/src/bar/main_pill/music.rs`): one line: the track's picture at the left end, the title, the artist beside it, dimmer,
and the waves of what is sounding at the right end, in the picture's main colour made light enough for the glass (the accent, with no picture). The title has all it needs; the artist
has what is left, cut, and goes when that is less than a few letters (`share`). With no picture, the icon of the app that plays, on a plate of its main colour taken into
the dark (`core::cover`: the fullest of a dozen hues); with neither, a note on a quiet plate (`bar/main_pill/cover.rs`, the panel's card too). The picture
and the waves are the pill's and not of a face: from one track to the next the words change over, the picture comes
through the last one and the waves go on, each at its end of the glass while that changes width (`compose::Pin`, on the
glass's own swing). Paused, the waves lie down to a row of dots and dim; a word or a picture is painted only when it is another. With the pointer on
the pill the player's three buttons take the place of the waves and of the artist: the words are painted once without them, one through the other, and the title stays where it is. A click on one is the player's; anywhere else it opens the panel.

## The panel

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

## The card of what is playing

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

## Several with something to play

**Several with something to play** (`core::sources`, `platform::media`, `app/src/feeds/sources.rs`, `bar/main_pill/sources.rs`). All of Windows' media sessions are followed, each under a number that
is its own while it is there; one with neither title nor artist is none. Which one shows is a rule: the one the user went to by hand (with the wheel, a dot, a drag, or
a button of its card), until it ends, or another begins to play with it paused; else the one that began to play last; with none playing, the last that did. The pill, the
panel, the big player and the previews all show that one, and what is pressed or sought goes to its session by number, never to whichever is current by then. The
keyboard's media keys are Windows' own. Of those that don't show only their names and whether they play are heard, not their timeline; the loop is told by
`WM_MEDIA` as ever, and one thread looks and ends. While the card is seen the one before and the one after are read whole, with their covers; unseen, both are dropped.
On the card all that is of one source stands on a face, and the faces side by side on a strip which one spring moves, or the hand, under a cut at the card's sides:
going to a neighbour paints nothing. The dots and the ground stay; the ground's light crosses. A drag goes on past a third of the card, or thrown (`sources::lands`). With one source
there is one face and no dots.

## The big player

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
They come from LRCLIB (`core::lyrics` says what is asked and reads the answer, `app/src/feeds/lyrics.rs` asks), which is sent the title, the artist and the
length, and `lumbak/<version>` as who asks: only while the lyrics show, once for each song. The view says so. The answers, that there are none too (for three days), are kept in `lyrics` in the data
folder, 300 at most, each named by a hash. A trial asks nobody and shows made-up ones.

*Free on the screen* (`bar/main_pill/afloat.rs`, and `app/src/acts/float.rs` for the loop's side): the pin at its top right takes the player off its bar. What holds it then is a second
`Bar` with nothing else on it (`Bar::free`, `Bar::floats`), on a pair of windows of its own on the same monitor, always on top and never with the keyboard. The player's
pieces go from one bar to the other as they are (`take_player`: one compositor, one scale), so there is one player and nothing is painted again but its two signs; what is under the
pointer, its line and its lyrics are the same code. `Mind::speak` tells it after the bars (`float::tell`), and what a click on the music does is `song_does` for both. It has a `Hide` of its own, so it fades
out while a full-screen app has the monitor. It is dragged by whatever is no control, kept whole within its monitor and off the bar; on a monitor of another scale it is painted anew. Asked for
the big player while it is free, it swells once and no second one opens. With nothing playing it has the last song for 30 s (one timer), then goes back; `player_free` and `player_at` in `state.toml` say that
the user left it free and where, never what it played, so it comes back there once something plays, also the next time lumbak starts. Its messages are `WM_APP + 77` and `78`, its timers (the end of
a fade, the words of a button, the 30 s) ring once each, and at rest it has none but the song's seconds. `--fake-float` plays it all by itself.

*The passwords can be free too* (`app/src/acts/pinned.rs`, on the same: `Bar::free_view`, `float::led`, `place`): a card as a panel's, that has the keyboard when it is clicked. What is told and what is
painted is as in the panel. `vault_at` in `state.toml` is where it was left. How it is kept safe is in [PASSWORDS](../PASSWORDS.md).

*It leaves* its bar, the player or the passwords, from the very place of the panel: what is free is there in the same frame, the panel's pill is a pill again under it from that frame on (`Bar::emptied`: told before the
panel shuts, for a spring begun and stopped in one frame is seen for the next one or two), and it fades out there (150 ms, one timer) and comes in where the user left it, or over its pill, going up the last 18 px as it does
(`Bar::comes_at`). *It goes*, back or for good, pressed together into the pill it is of (`Bar::packs`, `Glass::pack`: 230 ms, what it shows gone in the first 90, and seen all the way until it is small), or with no bar on
its monitor into its own middle; back on its bar it is then that one's panel, which opens as any from that same pill (`takes_in`). With Windows' animations off it only fades.

The passwords' card is as big as its page (`Bar::at`), on the glass's own spring, and is laid as what hangs from the top: its foot is what moves. Only its top right corner is kept, and remembered: with no room under it the card goes up
as far as it needs, and smaller again it is where it was.

## What a notification carries

**What a notification carries** (`app/src/bar/main_pill/reply.rs`, the same in Windows 10's panel): its buttons, up to five, and one box to answer
in. The buttons and the box's ground are painted with the card; what is typed is on a line of its own, written as in the Start menu's
field (`start::written`), and only that is painted at each letter. An open box has the keyboard before the Start menu and the panel:
Enter or its arrow sends, Ctrl+V pastes (read on a worker thread), Esc or a click elsewhere leaves it with what was typed. The box of the card that is open
under the pointer needs no click (`Way::Ready`): its caret is there, and the first letter begins the answer. What was begun in one stays in it while another is
written in (`Bar::drafts`), until the panel shuts. Not so in the Start menu, where what is typed is looked for: there it takes its click.
While the program takes the answer the line dims; taken, the notification goes; not taken, the text stays, with "Not sent". Which parts
there are is decided in `lumbak_core::toast`, with tests.

## The notifications of one app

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
  nothing else gives way, but for a card that is open already, which stays so. What doesn't fit is told in the key ("+5" by the arrow), and the wheel
  goes along to it, a card a notch, until that number is none (`Bar::stacks_roll`); over a stack with nothing more to show, along the stacks that don't fit.
  Those are told under the last one, in a key with how many notifications they have (`Bar::with_rest`): a click goes on to them, and from the last back to the first. With no room for even one more, it only says how many there are.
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

## The month on the clock

**The month on the clock** (`calendar_on_clock`, `month_on_clock` in the file, off to begin with; `Panel::Month`, `Bar::aside` in `home.rs`). The main pill's panel has no
month then, and a click on the clock has it grow into one of its own, with nothing else in it: the same two pieces, painted by the same
`Bar::month` (with the calendar's dots, see *The calendar*) and turned the same way, in a `home::Pieces` of the clock's. It is always as high. It is opened as the flat looks' flyouts are
(`Bar::flyout_of`), but told first, for a pill grows to what it holds. The time stands on the row of its pill (a `Pin`), so it goes out and comes
back where it is and not with the glass's corner.

## Where the notifications are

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

## What a toast carries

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

## Windows' own banners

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
