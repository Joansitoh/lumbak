# The quick settings

The status pill's panel: its tiles, its subviews, the tray's drawer.

## The quick settings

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
| Passwords | Its subview: what is in the user's password manager, found and copied | `Holds` of `app/src/bar/quick/subview/vault.rs` (see [PASSWORDS](../PASSWORDS.md)) | Only once added. Not in the looks of Windows |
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
it is. The notifications have no tile (their panel is one already), nor the calls (with no call there is nothing to tell).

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

*The passwords'* (`app/src/bar/quick/subview/vault.rs`, and `vault/page.rs`, how it is painted) are told in [PASSWORDS](../PASSWORDS.md). The lines to write in, the cards, the switches and the buttons are the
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
ends it. What it does is a `core::quick::Change`, done by `quick::edit` to the same settings as the Tray and panel page, which shows it if it is open; a drag is only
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

## The drawer

**The drawer** holds the tray's icons that aren't on the bar (`app/src/bar/row/drawer.rs`): a glass that grows out of the arrow and
goes back into it, with the icons in rows of four. An icon does there all it does on the bar. Which icons show, which
are in the drawer and which are hidden, seen nowhere, each in its order, is kept in `state.toml` (`tray_shown`, `tray_hidden`, `tray_gone`), and what each move makes of them is decided in
`lumbak_core::drawer`, with tests. An icon never seen before shows on the bar only if Windows was told to show it there
(`IsPromoted` in its own list, Windows 11 only), else it goes to the drawer; one its program hides shows nowhere.

On a bar of ours (`Bar::mixed`) the system's signs are among the icons, each a `Drawn::Glyph` with a place of its own in `tray_shown` (`lumbak:sign:network`…), and so
are the user's tiles. A sign is dragged along the bar only, never to the drawer; taken out of the pill it is the pill that comes along. A new icon goes before the signs while those
are at the end (`drawer::add`). A menu bar has them at its end, and Windows' own looks where Windows does, painted as one.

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
