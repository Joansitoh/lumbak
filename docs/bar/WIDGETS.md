# The widgets

The load, the AI plans, the peripherals, the calls.

## What the widgets share

**What the widgets share** is one file, `app/src/bar/widget.rs`. The pill: some values (`Value`), each its mark, painted once, and its number
(`Digits`) in the room of the widest it can say, with a ring if asked. The panel: lines one under another (`Row`), known by a key, so that
told again (`begin_lines`, `end_lines`) the new ones come in, the rest go to their places with the glass and what is no more leaves, as far
from one another as the screen has room for. One kind of line is everybody's: a value of 100 with a bar and words under it (a drive, a
limit of a plan). A widget with nothing to tell waits under the edge and takes no place. In the rest of the bar a widget is
`Panel::Widget`, `Hit::Widget` and its place in the order (`Widget::part`); its menu, its card and its box on a flat bar follow from that. Apart are where the
numbers come from, what is said of them, and what only one has: the load's lines of the last minutes and its button for Task Manager.

## The load's pill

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

## How hot they are

**How hot they are** (`crates/platform/src/hardware/heat.rs`) is by the name of those that say it, in the panel and in the Start menu's block, never on the pill:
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

## The AI widget

**The AI widget** (`"ai"`, off to begin with) tells how much is used of the user's AI plans, and how much is left in their accounts. When to ask is
`app/src/feeds/ai.rs`'s, asking `platform::ai`'s, what the files and the answers mean `core::ai`'s, and what is shown `app/src/bar/widget/plans.rs`'s. On the pill each provider is
its logo and its tightest limit, a part of 100 or an amount; the panel has a line for whose the plan is and one for each limit, with when it starts anew and,
if at the pace of its window so far it ends before, when it runs out (v1's rule: nothing in a window's first moments, nor when it is only just). `ai_shows` turns
every figure, ring and bar to what is left. One that isn't signed in is not told of; with none there is no pill, and its card says why. They are added in a page of the settings (["The AI accounts"](SETTINGS.md#the-ai-accounts)).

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

## What is read there opens the user's accounts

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

## The peripherals' pill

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

## The calls' pill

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

## A right click on a widget

**A right click on a widget** opens a menu of its own (`menu::Of::Widget`), also on its open panel: "Configure…" opens the settings on the
Widgets page with its card unfolded and in sight, and "Hide" turns it off, which is written down as a choice in the settings is.

At rest on this PC (release, three monitors, the whole program, every way measured at the same moment while the PC was
busy; least and median of twelve stretches of 2 s, in Mcycles/s): off 0.32 and 0.75; two numbers 0.65 and 1.22; two rings
1.36 and 1.84; four numbers 1.47 and 2.04; four rings 1.47 and 3.06; with the history open 4.14 and 5.30.

## Pressed

**Pressed**, a pill gives a little (2 %) until the button comes up: new targets for its glass, moved by Windows'
springs. What takes the pointer stays where it was. (It does not rise under the pointer: the owner didn't want it.)
