//! State, input and the loop. On each monitor, a pill with the pinned and the open apps (a click
//! starts one, brings it to the front, goes to its next window or minimises it; a right click opens
//! its menu), one with the tray's icons and the network, sound and battery (Quick Settings), and
//! the clock (the notification centre). Before them, the pill: what is going on right now, the most
//! pressing thing only (the volume while it changes; else a greeting).
//!
//!   lumbak                 from its place: beside the real taskbar, above it: takes nothing over. From anywhere else, with
//!                           no flag at all: offers to install itself there (see `install`)
//!   lumbak --install, --uninstall [--quiet] [--trial]   the same without being opened, and removing it; `--quiet` asks nothing,
//!                           `--trial` only says on stderr what it would do
//!   lumbak --take          is the taskbar: hides Windows' and gives it back on the way out
//!   lumbak --restore       gives Windows' taskbar and its banners back if a run left them hidden, and ends
//!   lumbak --migrate [--trial] [--over] [--from <folder>] [--data <folder>]   brings the settings and the pins of the old lumbak (v1),
//!                           says what went over and what didn't, by kinds and numbers, and ends. Never over settings there are here,
//!                           but with `--over`; with `--trial` it only says what it would do. `--from`: another folder than v1's own, which is
//!                           only read (see `migrate`, and `docs/MIGRATE.md`)
//!   [--quit-after <seconds>] [--timing] [--data <folder>] [--settings [<page>]] [--lift <px>]   (from the bar's edge, whichever of
//!                           the four `position` says; the page by its place down the side, from 0: 3 is Icons, 4 Widgets, 8 Performance)
//!   --not-main              with `--trial`: no bar on the main monitor, only on the others, for a PC whose main monitor is in use
//!   --trial                 nothing done in the quick settings reaches the PC; the menu takes no keyboard, and only Settings, the pins, the icon and a widget's do anything in it: the
//!                           rest is said on stderr. For trying it on a PC somebody is using
//!   --fake-notes            a trial of the pill's panel: it opens by itself and shows made-up notifications
//!                           and songs that come and go, never the user's (see `pretend`)
//!   --fake-songs [panel]    made-up songs on the pill, with pictures and waves of a made-up sound, and then on the card of its
//!                           panel, which opens by itself (some 67 s; with `panel` only that, 35 s): nothing of the user's
//!                           music is read or listened to, and no button reaches it (see `songs`)
//!   --fake-player           three made-up sources on the card of the pill's panel, which goes from one to another by itself; and the big player with
//!                           made-up songs: it opens by clicks posted to itself, goes through what it can show and goes back (some 24 s; see `fake_player`). No player, no sound and no server is asked anything
//!   --fake-float            the big player with a made-up song leaves its bar by itself, is dragged about, shows its lyrics and goes back (some
//!                           13 s; see `fake_float`). As `--fake-player`, nothing real is asked anything
//!   --fake-panels [times]   (0: from one to the next with no rest, until the trial ends) with `--trial`: each panel of the first bar and the Start menu open and shut, calmly and then fast, and when each
//!                           did is said, for measuring (some 27 s a time; see `hand::pace`). No song and no notification is read
//!   --still                 the waves of what is playing don't move, and nothing is listened to: for measuring rest
//!   --fake-quick            the same of the quick settings: a made-up PC, its tiles on and off, their lists and pages, and
//!                           the options that move them, one after another. Nothing in the panel reaches Windows (some
//!                           57 s; with `--settings 3` the page of its options follows it; see `quick::pretend`)
//!   --fake-load             the same of the load's pill: made-up numbers, and all it can show, one after another. It
//!                           opens and shuts its panel by clicks posted to itself, and at the end the widget is turned off and on
//!                           (some 62 s; with `--settings 4` its page follows it, its card unfolded; see `load::pretend`)
//!   --fake-ai               the same of the AI widget: made-up plans of many providers (some 57 s; with `--settings 9` the accounts' page follows it; see
//!                           `ai::pretend`). No sign-in is read and nobody is asked, as in any trial
//!   --fake-mail             the same of the mailboxes: made-up ones are read, added and taken away, how many messages there are is said on
//!                           stderr, the first bar shows them and opens two, and new ones tell of themselves (some 60 s). In any trial no real mailbox is read, nor its password
//!   --fake-vault [open|locked|many|company]  a trial of the passwords' subview: made-up managers, none yet, one open, one locked, two, or none and all through a
//!                           company's page, which take a moment to answer all that is asked of them (what is to be written is in
//!                           `fake_vault`). In any trial no real vault is opened, no browser either, and nothing is copied
//!   --fake-devices          the same of the peripherals' widget: made-up devices whose batteries change, its panel opened and shut (some
//!                           18 s, and it ends by itself; with `--settings 4` its page follows it; see `devices::pretend`). In any
//!                           trial no real device is asked
//!   --fake-lumbi            Lumbi tries commands on a made-up PC for 25 s. Needs --data.
//!   --fake-lumbi-job        the same of a whole job of a made-up AI, with its plan, its steps, what it asks, and the list of chats. Nothing is
//!                           opened, clicked, typed nor sent (25 s). Needs --data.
//!   --fake-lumbi-alive      the same of how Lumbi is seen: its eyes on a made-up pointer, asleep, hearing a made-up voice, and its
//!                           own pointer over made-up places. Nothing is heard, clicked nor typed (25 s). Needs --data.
//!   --fake-lumbi-live       the same of a conversation by voice: what is said, answered and asked for is made up, with no microphone,
//!                           no sound and no network (25 s). Needs --data.
//!   --fake-talk             the same of the calls' widget: a made-up somebody calls and is answered, the call's keys are pressed, two
//!                           more call, and its pill is clicked (some 15 s, and it ends by itself; see `talk::pretend`). In any
//!                           trial no real call is looked at, and nothing is muted nor answered
//!   --fake-switch           a trial of the window switcher, in the style the settings have (pictures, with none):
//!                           made-up keys move it over the real windows, and none is brought (see `fake_switch::pretend`)
//!   --fake-switch-options   the same with one of its options after another, over windows it makes itself (see
//!                           `fake_switch::options`)
//!   --fake-switch-docked    the same with it docked to the bar, in each of its kinds (some 21 s)
//!   --fake-switch-pace      the same in the style the settings have, to be measured (some 9 s); with --fake-switch, over the real windows
//!   --fake-note-pace        a made-up notification comes and goes, to be measured (some 12 s)
//!   --fake-switch-carousel  the same as the carousel: on and back, Tab held down over many windows, typing, out of the bar (some 15 s)
//!   --fake-task-view        a trial of our task view, whatever `win_tab` says: over twelve windows it makes itself it opens, moves, searches, has
//!                           one close, turns round halfway and chooses one, and when each was is said (some 15 s, and it ends by itself; see
//!                           `fake_task_view`). No real key is pressed, and no other window is shown nor touched
//!   --fake-charms           a trial of the charms (Win+C), whatever `charms` says: they come, a made-up pointer goes over them, and they go (some 8 s)
//!   --fake-tray             a trial of the tray's icons and their drawer: made-up ones, dragged in and out by themselves.
//!                           A click on one is only said, and nothing is written down (see `signs::pretend`)
//!   --fake-start            a trial of the Start menu: it opens by itself, looks through this PC's real apps and has
//!                           things typed in it, of the kind the settings have (`start_menu`: with `--fake-notes`, what the
//!                           pill's panel says is made up too). First, a right click on a pin, on an app and on something found, an entry
//!                           of its menu, and an Enter as administrator (see `bar::start_pretend`). Nothing is started: it is said; and a
//!                           pin is only kept in a `--data` folder (see `pretend_start`)
//!   --fake-start-options    the same menu with each of its options changed after another, with made-up apps as the most used:
//!                           the settings of the folder say of which kind (see `bar::start_steps`)
//!   --fake-blocks           a trial of the Start menu's blocks, in the menu the settings have (its own or the pill's): it opens by itself
//!                           with made-up pins, song, notifications, sounds and numbers, and its pencil is used: a ready-made
//!                           arrangement, blocks added, dragged, sized and taken out, undone, something typed, a timer and something
//!                           to do in their blocks, and as it comes again (some 59 s; see `blocks::pretend`). What is arranged is only written in a `--data` folder.
//!                           With `--wide`, only how wide the menu is: its right side is dragged out and in, a block is added there, undone,
//!                           and something typed; it ends by itself (some 28 s)
//!   --fake-arrange          a trial of putting the bar in order: apps and pills are dragged by themselves (see `hand::pretend`)
//!   --fake-drop             a trial of what is dragged onto the bar from another program: a document held over the app of a window
//!                           made here, which comes; and a made-up program held over the bar, that goes, comes again and is let go, and once
//!                           more at another place. It needs a `--data` folder, where that program (an empty file) and the pins are, and
//!                           it ends by itself (some 14 s; see `drops::pretend`)
//!   --fake-folders          a trial of the folders among the apps: made with made-up pins, opened, their apps' previews walked over
//!                           (with windows it makes itself), one named, given a sign and undone, by messages to the bar's own
//!                           window (see `folders::pretend`)
//!   --fake-flat             a trial of a flat look, when the settings have one (windows10, windows81, windows7, windowsvista): the pointer goes over all of the bar and opens
//!                           what comes out of it (see `bar::flat::pretend`)
//!   --fake-dock             a trial of macOS' look, when the settings have it: the pointer goes along the Dock and out of it (see `bar::pretend_dock`)
//!   --fake-flyouts          the same of what comes out of its right end: made-up sound, outputs and notifications, and
//!                           nothing done there reaches Windows (see `bar::flyout::pretend`). Windows 7's has the network's
//!                           and the battery's too. With the islands, the pill's panel
//!                           opens, for the buttons and the boxes to answer in of made-up notifications
//!   --fake-icons            a trial of the user's own icons: made-up pictures for some apps, one by one and as a pack, put on
//!                           and taken off; then the look of them all, and one's own, step by step (some 36 s). It needs a `--data`
//!                           folder, where it draws them. With `--settings 2` their page is open meanwhile, in a higher window,
//!                           with the first app chosen, and a made-up hand picks a colour there (see `bar::own_icons::pretend`)
//!   --fake-accent           a trial of the accent: it goes by itself through lumbak's own, Windows', two ready ones and one picked
//!                           by hand, and to a light one, with the status pill's panel open in between (made up, as `--fake-quick`'s).
//!                           Nothing is written down (some 17 s; with `--settings 1` its row follows it; see `accent::pretend`)
//!   --fake-update <folder>  the way of an update with nothing real: the feed, the file and the key are read from that folder
//!                           and verified, what would be put in place is said, and it ends (see `update::rehearse`)
//!   --fake-new-version      a trial of all that is told of a new version, made up: looking, its file coming, ready, being put in
//!                           place, what can go wrong, in the settings (which open on their page) and in the quick settings. Nothing
//!                           is asked of the network, and it ends by itself (some 24 s; see `update::pretend`)
//!   --fake-windows          a trial of what the bar does with an app's windows: it makes some of its own, clicks on
//!                           them and drags their pictures about, and touches no other (see `fake_windows`)
//!   --fake-monitors         a trial of each bar with only the windows of its monitor (`apps_by_monitor`): windows of its own
//!                           go from one to another, are minimised and pinned. With one monitor, half of them are said to be on
//!                           a second made-up one; what each bar shows is said at each step (see `fake_windows::monitors`)
//!   --fake-own              a trial of the settings' Performance page: it opens there, with three hours of made-up points and
//!                           made-up numbers that move (see `own`)
//!   --fake-overflow         a trial of a bar wider than its monitor: made-up apps, widgets and song, more and more of them; it
//!                           compresses, then scrolls by the wheel to both ends (36 s; see `overflow`). In a flat
//!                           look, its rows and their arrows (18 s)
//!   --fake-side             a trial of a bar at a side of the screen, in the look and at the edge the settings have: the same made-up
//!                           bar, all that opens from it and then more apps than fit, by clicks posted to itself (49 s; in
//!                           Windows 10's look, 41; see `overflow`)
//!   --fake-welcome          a trial of the welcome tour: it opens and goes through its steps by itself, choosing on the way (some 39 s; see
//!                           `bar::sheet::welcome`). It needs a `--data` folder, where what it chooses is written
//!   --fake-news             a trial of the window with what is new in this version, which comes by itself once after an update (see
//!                           `bar::sheet::latest`)
//!   --fake-moved            a trial of what somebody who comes from the old lumbak sees first: a made-up old bar becomes the new one, and it
//!                           asks whether to bring the old settings; it chooses to by itself, a made-up old lumbak's are brought and the bar changes, the
//!                           tour comes, and then the film again as from the settings. Each step on stderr with its time (see
//!                           `bar::sheet::moved`); some 17 s, and it ends by itself. It needs a `--data` folder, best an empty one: there
//!                           is that old lumbak written, in `made-up old lumbak`, or read if there is one; how much of it would be deleted is only said
//!   --fake-calls            a trial of what apps say on their buttons: made-up ones get badges of every kind, get on with something,
//!                           stop and fail, and ask for the user, in the look the settings have (some 20 s, and it ends by itself; see
//!                           `fake_calls`). No program is heard and Explorer isn't asked
//!   --fake-previews         a trial of what a window can be asked from its card among the previews: windows of its own, one with
//!                           buttons its program put and one with a made-up sound; mutes it, slides its volume, uses its player, presses Space over a card and closes them (see `fake_windows::previews`)
//!   --fake-pill             a trial of what the main pill tells of: a made-up song, an app's volume, notifications on their card, an answer that
//!                           writes itself, a code and a call (some 18 s, and it ends by itself; see `fake_pill`). Nothing of the user's is read, and nothing reaches Windows
//!   --fake-resume           a trial of the main pill asking whether to open the apps of the last session: made-up ones, with a notification over the
//!                           question, Yes, and No (some 12 s, and it ends by itself; see `resume`). Nothing is opened, moved nor kept
//!   --fake-admin            a trial of working with administrators' windows: the main pill offers it, Yes and No, and its switch in the settings goes
//!                           through all it can say (some 12 s, and it ends by itself; see `admin`). Windows is asked nothing, and nothing is put anywhere
//!   --fake-messages         a trial of the notifications out of the main pill: made-up ones come and go in a pill of their own, which opens, and
//!                           then with the clock, whose mark counts them (some 15 s, and it ends by itself; see `fake_messages`)
//!   --fake-stacks           a trial of the notifications of one app together, of their menu and of the key that quiets them: made-up ones, in a pill of
//!                           their own, with the clock, in the main pill's panel and on their card, by clicks posted to the bar (some 50 s, and it
//!                           ends by itself; see `fake_stacks`). Nothing is turned off nor opened, and Windows hears of nothing
//!   --fake-fullscreen-notice  a trial of the notifications over a full-screen app, made up both: the card alone, the bar that comes under it with the
//!                           pointer, one that goes by itself, two, a call, and an app that takes the screen from under a card (some 33 s, and it ends
//!                           by itself; see `fake_full`). No real app, pointer nor notification has a part in it
//!   --fake-joined           a trial of the clock in the status pill: it goes in, the panel opens with the month under made-up quick settings, which
//!                           folds and turns, and it comes out again; then in and out once more, and twice fast (some 21 s, and it ends by
//!                           itself; see `fake_joined`). With `--slow <times>` the two pills join and part so many times slower
#![windows_subsystem = "windows"]

mod accent;
mod admin;
mod carry;
mod ai;
mod bar;
mod bar_pins;
mod fake_switch;
mod cards;
mod desk;
mod devices;
mod drops;
mod fake_calls;
mod fake_full;
mod fake_joined;
mod fake_float;
mod fake_messages;
mod fake_player;
mod fake_pill;
mod fake_stacks;
mod fake_task_view;
mod fake_windows;
mod float;
mod folders;
mod hand;
mod hooks;
mod install;
mod lang;
mod load;
mod lumbi;
mod thinks;
mod lyrics;
mod mail;
mod fake_vault;
mod migrate;
mod mixer;
mod overflow;
mod pad;
mod pinned;
mod plan;
mod blocks;
mod proof;
mod opener;
mod own;
mod quick;
mod pull;
mod resume;
mod shortcuts;
mod signs;
mod silence;
mod songs;
mod sources;
mod switch;
mod talk;
mod turned;
mod update;
mod vaults;

use lumbak_core::line_up::LineUp;
use lang::say;
use bar::talk::Key;
use bar::words::{self, Word};
use bar::{mail_view, vault_view, reply, About, Act, Ask, Bar, Hit, Home, Icons, Latest, player, Moved, Of, Old, Panel, Quick, Said, Scene, Sheet, Spot, Start, TODO, Welcome};
use lumbak_compose::{Engine, Look, PAINTS, Painter, Result, Screen, Sound};
use lumbak_core::buttons::Button;
use lumbak_core::edge::Edge;
use lumbak_core::folders as folding;
use lumbak_core::keys::{Action, Wants};
use lumbak_core::month::{self, Date};
use lumbak_core::offers::Do;
use lumbak_core::pill::{self, Face};
use lumbak_core::played::{self, Played};
use lumbak_core::quick::Change;
use lumbak_core::settings::{self, Part, Settings, Widget};
use lumbak_core::state::{self, State};
use lumbak_core::switch::Takes;
use lumbak_core::timer::{self, Kind, Status, Timer};
use lumbak_core::todo::Todo;
use lumbak_core::toast::{Extra, Go};
use lumbak_core::vault::lock::{Real, Sign};
use lumbak_core::wins::Click;
use lumbak_platform::icons::Icon;
use lumbak_platform::{autostart, awake, banners, brightness, buttons, calls, clipboard, flyouts, fullscreen, keys, levels, media, notes, outputs, power, programs, quick as switches, radios, recent, status, taskbar, tray, wins};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Once, OnceLock, PoisonError};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, FILETIME, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTimeAsFileTime};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcess, GetCurrentThreadId, GetProcessTimes};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetDoubleClickTime, GetKeyState, ReleaseCapture, SetCapture, SetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

/// What a window procedure writes down, and the input window it happened in. The loop reads it:
/// nothing re-enters the program halfway through a change.
enum Event {
    /// The pointer is at this point of the window.
    Move(HWND, f32, f32),
    Out(HWND),
    /// The left button went down there.
    Press(HWND, f32, f32),
    Click(HWND, f32, f32),
    /// The same of the middle one.
    Middle(HWND, f32, f32),
    /// The wheel turned with the pointer there: notches, up is more.
    Wheel(HWND, f32, f32, f32),
    /// The other wheel, the one that goes sideways (or two fingers on a touchpad): more is to the right.
    Sideways(HWND, f32, f32, f32),
    /// A right click there.
    Menu(HWND, f32, f32),
    /// The same from the keys: the menu key, or Shift+F10.
    Asked(HWND),
    /// A key went down while the window had the keyboard (it only has it with a panel open).
    Key(HWND, usize),
    /// What it types, as `WM_CHAR` has it.
    Char(HWND, u16),
    /// Another window took the keyboard from this one.
    Away(HWND),
    /// The pointer, which was this window's wherever it went, no longer is.
    Lost(HWND),
    /// A monitor came, went, or changed its size or scale. Every window hears it, often more than once.
    Display(HWND),
    /// The user chose other colours in Windows.
    Colours(HWND),
    /// Explorer moved something around the strips we reserved.
    Areas(HWND),
    /// Explorer made its taskbar again (it restarted, or the scale changed).
    Explorer(HWND),
}

thread_local! {
    static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
}

/// (In the `windows` crate it sits with the common controls, a feature for one number.)
const WM_MOUSELEAVE: u32 = 0x02A3;
/// How long after the last thing left the bars what it needed is given back to Windows, ms.
const RESTS: u32 = 6_000;
/// `ENDSESSION_CLOSEAPP`: it is not the session that ends.
const CLOSEAPP: isize = 1;
/// What Explorer tells an app bar's window (`taskbar::APPBAR_MSG`'s wParam).
const ABN_POSCHANGED: usize = 1;
const ABN_FULLSCREENAPP: usize = 2;
/// Posted to the main thread when the open windows changed.
const WM_WINS: u32 = WM_APP + 1;
/// Posted to the main thread when the worker has read an icon.
const WM_ICONS: u32 = WM_APP + 2;
/// Posted to the main thread by the keys' hook: Win and the number of the button in wParam.
const WM_KEY: u32 = WM_APP + 3;
/// Posted to the main thread when a program changed its tray icon.
const WM_TRAY: u32 = WM_APP + 4;
/// Posted to the main thread when the network, the sound or the battery changed, and when a
/// worker has read them into `SYSTEM`.
const WM_STATUS: u32 = WM_APP + 5;
const WM_STATUS_READ: u32 = WM_APP + 6;
/// The same two for the notifications Windows holds, and for what is playing.
const WM_NOTES: u32 = WM_APP + 7;
const WM_NOTES_READ: u32 = WM_APP + 8;
const WM_MEDIA: u32 = WM_APP + 9;
const WM_MEDIA_READ: u32 = WM_APP + 10;
/// Posted to the main thread when how busy the PC is has been read (see `load`), with a trial's step or 0.
const WM_LOAD: u32 = WM_APP + 11;
/// Posted when an AI program's provider has answered (see `ai`), with a trial's step or 0.
const WM_AI: u32 = WM_APP + 35;
/// Posted when a mailbox has been read or tried (see `mail`), with a trial's step or 0.
const WM_MAIL: u32 = WM_APP + 95;
/// Posted when there are other notifications of new mail (see `mail::Mail::has_news`).
const WM_MAIL_NEWS: u32 = WM_APP + 101;
/// Posted when the devices have been asked for their battery (see `devices`), with a trial's step or 0.
const WM_DEVICES: u32 = WM_APP + 59;
/// Posted when Windows says something else of the call going on (see `talk`); and by its trial, with its step.
const WM_TALK: u32 = WM_APP + 71;
const WM_PLAY_TALK: u32 = WM_APP + 72;
/// What the user copied has been read, for the settings window's line (`Sheet::pasted`).
const WM_PASTED: u32 = WM_APP + 36;
/// The same for what is typed in the calculator (see `pad`).
const WM_PAD: u32 = WM_APP + 96;
/// Posted when the sound's outputs or the radios changed, and when a worker has read what the
/// quick settings show into `TUNED`.
const WM_QUICK: u32 = WM_APP + 12;
const WM_QUICK_READ: u32 = WM_APP + 13;
/// The colour picker has something to say on the pill (see `quick::picked`).
const WM_PICKED: u32 = WM_APP + 47;
/// Posted to itself by the main thread when a menu opens: take the keyboard for it.
const WM_KEYBOARD: u32 = WM_APP + 14;
/// Posted when a full-screen app may have taken a monitor, or let go of one.
const WM_FULL: u32 = WM_APP + 15;
/// Posted by the keys' hook (or a trial's made-up keys): what the window switcher is asked, by its number.
const WM_SWITCH: u32 = WM_APP + 20;
/// Posted when there are new steps for the waves in `levels`, and when the screen or the session's lock may
/// have changed whether anybody sees them.
const WM_LEVELS: u32 = WM_APP + 16;
const WM_AWAKE: u32 = WM_APP + 17;
/// Posted by the keys' hook: the Windows key, alone. And when a worker has read what the Start menu
/// finds, or an icon of its.
const WM_START: u32 = WM_APP + 21;
const WM_START_READ: u32 = WM_APP + 22;
const WM_START_ICON: u32 = WM_APP + 23;
/// Posted when what is chosen in the Start menu has been so for a moment: it is told of beside the list.
const WM_START_SIDE: u32 = WM_APP + 97;
/// Posted by the trial of the Start menu: Enter, as administrator. (Only a trial hears of it: it is said, and nothing runs.)
const WM_START_RAISE: u32 = WM_APP + 51;
/// Posted by the trial that drags things: where are they?
const WM_PLACES: u32 = WM_APP + 24;
/// Posted when something dragged from another program is over a bar, goes or is let go (`drops`).
const WM_DROP: u32 = WM_APP + 57;
/// Posted when a look for updates is over (0), and by the button in the settings (1), and by the one that restarts (2).
const WM_UPDATE: u32 = WM_APP + 32;
/// Posted when a worker has something to say of a notification's box to answer in (`bar::reply::words`).
const WM_REPLY: u32 = WM_APP + 34;
/// Posted by the trial of a bar that is too wide, with its step (see `overflow`).
const WM_OVERFLOW: u32 = WM_APP + 38;
/// Posted by the made-up songs: what they ask of the pill's panel (see `songs`).
const WM_SONGS: u32 = WM_APP + 49;
/// Posted by `fake_windows`: what it asks of the loop.
const WM_FAKE_WINDOWS: u32 = WM_APP + 25;
/// Posted when an app says something else on its button: a badge, how far something is (`calls`).
const WM_CALLS: u32 = WM_APP + 63;
/// Posted by the trial of the main pill, with its step (see `fake_pill`).
const WM_FAKE_PILL: u32 = WM_APP + 67;
/// And by that of the notifications out of it (`fake_messages`).
const WM_FAKE_MESSAGES: u32 = WM_APP + 73;
/// And by that of their stacks (`fake_stacks`).
const WM_FAKE_STACKS: u32 = WM_APP + 85;
/// And by that of the notifications over a full-screen app (`fake_full`).
const WM_FAKE_FULL: u32 = WM_APP + 93;
/// And by that of the clock in the status pill (`fake_joined`).
const WM_FAKE_JOINED: u32 = WM_APP + 80;
/// Posted when what the last session left open has been read; and by its trial, with its step (see `resume`).
const WM_RESUME: u32 = WM_APP + 75;
const WM_PLAY_RESUME: u32 = WM_APP + 76;
/// Posted when there is something about working with administrators' windows; and by its trial, with its step (see `admin`). (The one before
/// them, `WM_APP + 81`, is what the helper posts: a key, `lumbak_platform::admin::WM_KEY`.)
const WM_ADMIN: u32 = WM_APP + 82;
const WM_PLAY_ADMIN: u32 = WM_APP + 83;
/// Posted when the code of a notification is in the clipboard; the notification is its `LPARAM`.
const WM_COPIED: u32 = WM_APP + 68;
/// Posted when something of the user's own icons is to change (`bar::own_icons`).
const WM_OWN_ICONS: u32 = WM_APP + 30;
/// Posted when a worker has read the icons the settings' page of them shows, or the bar's apps are others.
const WM_SHEET_ICONS: u32 = WM_APP + 33;
/// Posted when the recycle bin is full, or empty, and wasn't.
const WM_BIN: u32 = WM_APP + 114;
/// Posted by that page's trial: its made-up hand does something there.
const WM_PLAY_ICONS: u32 = WM_APP + 39;
/// And on the list of the languages (`--fake-languages`).
const WM_PLAY_LANGUAGES: u32 = WM_APP + 42;
/// Posted by `accent::pretend`: the accent is another, or the status pill's panel opens or shuts.
const WM_PLAY_ACCENT: u32 = WM_APP + 55;
/// Posted by the welcome tour's trial: its made-up hand clicks there, by its number.
const WM_PLAY_WELCOME: u32 = WM_APP + 54;
/// And by that of the film for who comes from the old lumbak (`--fake-moved`).
const WM_PLAY_MOVED: u32 = WM_APP + 60;
/// Win+N: the pill's panel, where the notifications are, comes or goes. With 1, Win+A: the quick settings.
const WM_NOTES_KEY: u32 = WM_APP + 61;
/// Win+Tab: the task view comes, or goes. With more than 0, what is asked of it by its trial: 1 and the number of an `Ask`.
const WM_VIEW: u32 = WM_APP + 99;
/// The charms are asked for (Win+C).
const WM_CHARMS: u32 = WM_APP + 113;
/// The user's vaults have something new, or what was copied for one of the lines of their page is here.
const WM_VAULT: u32 = WM_APP + 100;
/// A configuration was written in a file, or one has come (`carry`).
const WM_CARRY: u32 = WM_APP + 110;
/// Posted when what is pinned to Windows' taskbar has been read (see `bar_pins`).
const WM_BAR_PINS: u32 = WM_APP + 111;
/// The Start menu is arranged as the ready-made one of that number says, or as it is with no blocks for 0: a trial's (`hand::pace`).
const WM_PLAY_STYLE: u32 = WM_APP + 112;
/// A volume key, taken for the main pill to show it: how many steps up (wParam, as a signed number), or 0 to mute.
const WM_VOLUME_KEY: u32 = WM_APP + 84;
/// The windows of the desktop have another order: ours must be over them. One at a time (`ORDER`).
const WM_ORDER: u32 = WM_APP + 62;
static ORDER: AtomicBool = AtomicBool::new(false);
/// A step of `--fake-player`.
const WM_PLAYER: u32 = WM_APP + 69;
/// The big player is to be free on the screen and isn't there (`float`); and a step of `--fake-float`.
const WM_FLOAT: u32 = WM_APP + 77;
const WM_FAKE_FLOAT: u32 = WM_APP + 78;
/// The lyrics of what is playing have come, or it is known that they won't.
const WM_LYRICS: u32 = WM_APP + 70;
/// Posted when there is something new to know of the sound of the windows in the previews (see `cards`).
const WM_SOUNDS: u32 = WM_APP + 31;
/// The notifications as last read, newest first (none until the first read), and what is playing
/// with its picture.
static NOTES: Mutex<Option<Vec<notes::Note>>> = Mutex::new(None);
static MEDIA: Mutex<(Option<media::Track>, Option<Arc<Icon>>)> = Mutex::new((None, None));
/// And that picture bigger, for the big player: none while that doesn't show.
static LARGE: Mutex<Option<Arc<Icon>>> = Mutex::new(None);
/// Between those words.
const BETWEEN: &str = "  ·  ";
/// The glyphs of the network, the sound and the battery, the sound itself, and the three in words,
/// as last read.
static SYSTEM: Mutex<(String, Option<status::Sound>, String)> = Mutex::new((String::new(), None, String::new()));

static MAIN: AtomicU32 = AtomicU32::new(0);
/// `--not-main`: a trial has no bar on the main monitor.
static NOT_MAIN: AtomicBool = AtomicBool::new(false);
/// The message Explorer broadcasts when it has made its taskbar.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
/// Where what must be put back is written down, while we are the taskbar.
static TAKEN: OnceLock<PathBuf> = OnceLock::new();
/// The pill hears of the notifications: Windows lets us read them, and says when one comes.
static HEARS: AtomicBool = AtomicBool::new(false);
/// It is Windows that has them quiet, and not the user.
static RULED: AtomicBool = AtomicBool::new(false);
/// Windows' taskbar is hidden and its place is ours.
static HIDDEN: AtomicBool = AtomicBool::new(false);
/// The window of a bar, for who sees whether the loop still answers (0: none yet).
static BAR: AtomicIsize = AtomicIsize::new(0);
static TUNED: Mutex<Option<Tuned>> = Mutex::new(None);
/// A trial: nothing done in the quick settings may reach the PC (sound, screens, radios, locking, leaving).
static TRIAL: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn input(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = || ((l.0 & 0xFFFF) as i16 as f32, (l.0 >> 16 & 0xFFFF) as i16 as f32);
    let note = |e| EVENTS.with_borrow_mut(|q| q.push(e));
    match msg {
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            _ = unsafe { TrackMouseEvent(&mut t) };
            note(Event::Move(h, at().0, at().1));
        }
        WM_MOUSELEAVE => note(Event::Out(h)),
        WM_LBUTTONDOWN => note(Event::Press(h, at().0, at().1)),
        WM_LBUTTONUP => note(Event::Click(h, at().0, at().1)),
        WM_MBUTTONUP => note(Event::Middle(h, at().0, at().1)),
        WM_RBUTTONUP => note(Event::Menu(h, at().0, at().1)),
        // (With a place it would be a right click's, which is told already.)
        WM_CONTEXTMENU if l.0 as i32 == -1 => note(Event::Asked(h)),
        // (This one says where on the desktop, not in the window. The loop knows the difference.)
        WM_MOUSEWHEEL => note(Event::Wheel(h, at().0, at().1, (w.0 >> 16) as i16 as f32 / 120.0)),
        WM_MOUSEHWHEEL => note(Event::Sideways(h, at().0, at().1, (w.0 >> 16) as i16 as f32 / 120.0)),
        // (While the keys of a tile are chosen, all of them: Alt and F10 are of no menu.)
        WM_KEYDOWN | WM_SYSKEYDOWN if shortcuts::choosing() => note(Event::Key(h, w.0)),
        WM_KEYUP | WM_SYSKEYUP if shortcuts::choosing() => note(Event::Key(h, w.0 | bar::keys::UP)),
        WM_CHAR | WM_SYSCHAR if shortcuts::choosing() => {}
        WM_KEYDOWN => note(Event::Key(h, w.0)),
        WM_XBUTTONUP if w.0 >> 16 == XBUTTON1.into() => note(Event::Key(h, BACK)),
        WM_CHAR => note(Event::Char(h, w.0 as u16)),
        // Alt+F4 with a panel open puts it away. (Windows would make of it the `WM_CLOSE` that ends us.)
        WM_SYSKEYDOWN if w.0 == 0x73 => note(Event::Away(h)),
        WM_ACTIVATE if w.0 & 0xFFFF == 0 => note(Event::Away(h)),
        WM_CAPTURECHANGED => note(Event::Lost(h)),
        // (At a side of the Start menu that can be dragged.)
        WM_SETCURSOR if bar::start_widens() || bar::note_beam() => return LRESULT(1),
        // (Only who installs or removes us. Programs that "free memory" ask all they find to close, and the taskbar isn't theirs.)
        WM_CLOSE if w.0 == lumbak_platform::install::END_US => unsafe { PostQuitMessage(0) },
        WM_CLOSE => {}
        WM_DISPLAYCHANGE | WM_DPICHANGED => note(Event::Display(h)),
        // (It names what changed. Not one of ours: whatever it points at is only there while this runs.)
        WM_SETTINGCHANGE if l.0 != 0 && unsafe { windows::core::PCWSTR(l.0 as _).to_string() }.is_ok_and(|what| what == "ImmersiveColorSet") => note(Event::Colours(h)),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        // (Now, and not in the loop's turn: the PC may be asleep before that.)
        WM_POWERBROADCAST if w.0 as u32 == PBT_APMSUSPEND => {
            vaults::hears(Sign::Sleep);
            return LRESULT(1);
        }
        taskbar::APPBAR_MSG if w.0 == ABN_FULLSCREENAPP => post(WM_FULL),
        taskbar::APPBAR_MSG if w.0 == ABN_POSCHANGED => note(Event::Areas(h)),
        // An installer has whoever uses its files closed, and nobody starts us again: we stay, and hear no more of it.
        WM_QUERYENDSESSION | WM_ENDSESSION if l.0 & CLOSEAPP != 0 => {}
        WM_QUERYENDSESSION => {
            resume::ending(l, false);
            return LRESULT(1);
        }
        // Windows is shutting down and this is the last we hear: there is no loop to go back to.
        // Past 5 s it tells the user that we don't let it shut down.
        WM_ENDSESSION if w.0 != 0 => {
            vaults::hears(Sign::SessionEnds);
            resume::ending(l, true);
            desk::end();
            lumbi::chat::flush();
            if let Some(dir) = TAKEN.get() {
                taskbar::within(Duration::from_secs(1), || _ = banners::restore(dir));
                taskbar::within(Duration::from_secs(1), || taskbar::session_end(dir));
            }
        }
        _ if msg == TASKBAR_CREATED.load(Relaxed) && msg != 0 => note(Event::Explorer(h)),
        _ => return unsafe { DefWindowProcW(h, msg, w, l) },
    }
    LRESULT(0)
}

/// What `wins::watch` calls, inside `GetMessageW`: it only leaves a note for the loop.
fn wins_changed() {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_WINS, WPARAM(0), LPARAM(0)) };
}

fn icons_came() {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_ICONS, WPARAM(0), LPARAM(0)) };
}

fn sheet_icons_came() {
    post(WM_SHEET_ICONS)
}

/// A note for the loop, from any thread.
fn post(message: u32) {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), message, WPARAM(0), LPARAM(0)) };
}

fn play_welcome(n: usize) {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_PLAY_WELCOME, WPARAM(n), LPARAM(0)) };
}

fn play_moved(n: usize) {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_PLAY_MOVED, WPARAM(n), LPARAM(0)) };
}

/// The welcome tour was closed: it doesn't come by itself again. (`keep`: where the state is written, if anywhere.)
fn welcomed(pins: &mut State, keep: Option<&std::path::Path>) {
    if !std::mem::replace(&mut pins.welcomed, true) {
        keep_seen(pins, keep);
    }
}

/// What is new comes, and not by itself again until there is a newer version.
fn show_news(latest: &mut Option<Latest>, engine: &Engine, painter: &Painter, on: RECT, pins: &mut State, keep: Option<&std::path::Path>) -> Result<()> {
    if bar::latest::told(pins) {
        keep_seen(pins, keep);
    }
    Latest::open(latest, engine, painter, on)
}

/// What to bring from the old lumbak was answered: it isn't asked again.
fn moved(pins: &mut State, keep: Option<&std::path::Path>) {
    if !std::mem::replace(&mut pins.moved, true) {
        keep_seen(pins, keep);
    }
}

/// The Start menu has other pins: the one that is open, if one is, shows them. Whether that is in the main pill.
fn start_has(bars: &mut [Bar], painter: &Painter, start: &mut Start, pins: &State) -> Result<bool> {
    let Some(bar) = bars.iter_mut().find(|b| b.starting()) else { return Ok(false) };
    start.on_bar(pins);
    bar.start_pinned(painter, start, &pins.start_buttons())?;
    Ok(bar.start_in_pill())
}

/// Something of the Start menu is pinned, unpinned or taken off a list, and that is kept (in a trial, only in a folder of its
/// own); and the menu shows it. As [`start_has`], whether that is in the main pill.
fn start_keep(bars: &mut [Bar], painter: &Painter, start: &mut Start, (pins, keep): (&mut State, Option<&std::path::Path>), what: Do, key: &str, trial: bool) -> Result<bool> {
    if let Do::Open | Do::Rename = what {
        start.turn(key, what == Do::Rename); // (a folder of its pins)
        return start_has(bars, painter, start, pins);
    }
    if what == Do::Unlist {
        start.unlist(key, keep.is_some());
    } else {
        bar::start_keeps(what, key, pins);
        if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| pins.save(dir))) {
            eprintln!("lumbak: the pins weren't saved: {e}");
        }
        wins_changed(); // the bar shows its own
    }
    if trial {
        eprintln!("would do: {what:?} {}{}", if bar::start_file(key).is_some() { "a file" } else { key }, if keep.is_some() { ", kept in the trial's folder" } else { "" });
    }
    start_has(bars, painter, start, pins)
}

/// The button came up on bar `i`. If a pin of its Start menu was dragged, they are kept in that order, and in those folders, as
/// [`start_keep`] does. Whether one was: then this was no click.
fn start_ordered(bar: &mut Bar, painter: &Painter, start: &mut Start, pins: &mut State, keep: Option<&std::path::Path>) -> Result<bool> {
    let Some(own) = bar.drop_pin(painter, start)? else { return Ok(false) };
    lumbak_core::state::on_start(pins, |now| (now.pins, now.folders) = (own.pins, own.folders));
    pins.tile_sizes = own.tile_sizes;
    start.on_bar(pins);
    keep_seen(pins, keep);
    Ok(true)
}

fn keep_seen(pins: &State, keep: Option<&std::path::Path>) {
    if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| pins.save(dir))) {
        eprintln!("lumbak: what was seen or done wasn't saved: {e}");
    }
}

/// The old lumbak there was on this PC: what its bar looked like, and what would be brought from it, a few words for each
/// thing in the language in use. (Asked as lumbak starts, and at the click that shows the film again.) Never asked in a trial.
fn found(chosen: &Settings) -> Option<(Old, Vec<String>)> {
    migrate::found(&lumbak_platform::migrate::old_folder()?, chosen)
}

fn tray_changed() {
    post(WM_TRAY)
}

/// Something read off the loop whenever it changes (Windows' services answer in tens of ms, or
/// never): one read at a time, and one more after it if it changed meanwhile. A burst of changes is
/// two reads, not twenty.
struct Source {
    read: fn(),
    reading: bool,
    stale: bool,
}

impl Source {
    fn new(read: fn()) -> Self {
        read();
        Source { read, reading: true, stale: false }
    }

    /// One that isn't read until it is first told it changed.
    fn idle(read: fn()) -> Self {
        Source { read, reading: false, stale: false }
    }

    fn changed(&mut self) {
        match self.reading {
            true => self.stale = true,
            false => (self.reading, _) = (true, (self.read)()),
        }
    }

    /// The read is in.
    fn came(&mut self) {
        self.reading = std::mem::take(&mut self.stale);
        if self.reading {
            (self.read)();
        }
    }
}

/// The notifications Windows holds. A list that could not be read leaves the last one standing.
fn read_notes() {
    std::thread::spawn(|| {
        static WATCH: OnceLock<bool> = OnceLock::new();
        let told = *WATCH.get_or_init(|| notes::watch(|| post(WM_NOTES)));
        let list = notes::list();
        HEARS.store(told && list.is_some(), Relaxed);
        RULED.store(notes::ruled(), Relaxed);
        if let Some(list) = list {
            *NOTES.lock().unwrap() = Some(list);
        }
        post(WM_NOTES_READ);
        lumbak_platform::toast::warm();
    });
}

/// In place of what Windows holds and plays, a made-up run of it (each step is said on stderr): one
/// notification, another, one that goes as the next comes, a full list, one gone from the middle, a full
/// list again and one more, a song that comes, changes and goes, and all cleared.
fn pretend() {
    std::thread::spawn(|| {
        let steps: [(&[u32], u8, u64); 12] = [
            (&[], 0, 2600),
            (&[1], 0, 1100),
            (&[2, 1], 0, 1100),
            (&[2], 0, 70),
            (&[3, 2], 0, 1100),
            (&[4, 3, 2], 0, 1100),
            (&[4, 2], 0, 1100),
            (&[5, 4, 2], 0, 1100),
            (&[6, 5, 4, 2], 0, 1100),
            (&[6, 5, 4, 2], 1, 1100),
            (&[6, 5, 4, 2], 2, 1100),
            (&[], 0, 0),
        ];
        for (ids, song, wait) in steps {
            let note = |id: &u32| notes::Note { id: *id, app: String::new(), app_name: "Trial".into(), title: format!("Made-up notification {id}"), text: "Nothing of the user's".into(), when: std::time::SystemTime::now(), extra: Default::default() };
            *NOTES.lock().unwrap() = Some(ids.iter().map(note).collect());
            let track = media::Track { title: format!("Made-up song {song}"), artist: "Nobody".into(), app: String::new(), playing: song > 1, position: None, length: None, can_next: true, can_previous: true, can_seek: true, shuffle: None, repeat: None, rate: 1.0, read: Instant::now() };
            *MEDIA.lock().unwrap() = ((song > 0).then_some(track), None);
            eprintln!("step {ids:?} {song}");
            post(WM_NOTES_READ);
            post(WM_MEDIA_READ);
            std::thread::sleep(Duration::from_millis(wait));
        }
    });
}

/// What is playing, and its picture big enough for the panel on any monitor.
fn read_media() {
    // One reader at a time, which reads again for what changed meanwhile: if Windows' service doesn't answer, one
    // thread waits on it, not one for each change.
    static READING: AtomicBool = AtomicBool::new(false);
    static AGAIN: AtomicBool = AtomicBool::new(false);
    AGAIN.store(true, Relaxed);
    if READING.swap(true, Relaxed) {
        return;
    }
    std::thread::spawn(|| {
        static WATCH: Once = Once::new();
        loop {
            while AGAIN.swap(false, Relaxed) {
                WATCH.call_once(|| _ = media::watch(|| post(WM_MEDIA)));
                sources::read();
                post(WM_MEDIA_READ);
            }
            READING.store(false, Relaxed);
            if !AGAIN.load(Relaxed) || READING.swap(true, Relaxed) {
                break;
            }
        }
    });
}

/// What the system's signs say, or one of them. None: it is something else.
fn system_says(on: Hit) -> Option<String> {
    let system = SYSTEM.lock().unwrap();
    match on {
        Hit::System => Some(system.2.clone()),
        // (Each has its words, in the same order.)
        Hit::Sign(n) => Some(system.2.split(BETWEEN).nth(n).unwrap_or_default().to_string()),
        _ => None,
    }
    .filter(|words| !words.is_empty())
}

/// The network, the sound and the battery.
fn read_status() {
    std::thread::spawn(|| {
        static WATCH: Once = Once::new();
        WATCH.call_once(|| _ = status::watch(|_| post(WM_STATUS)));
        let (network, sound, battery) = (status::network(), status::sound(), status::battery());
        let mut glyphs = String::from(status::network_glyph(&network));
        glyphs.extend(sound.map(|s| status::sound_glyph(&s)));
        glyphs.extend(battery.map(|b| status::battery_glyph(&b)));
        let mut words = vec![if network.name.is_empty() { say("No network", "Sin red").to_string() } else { network.name.clone() }];
        words.extend(sound.map(|s| match s.muted {
            true => say("Muted", "Silenciado").to_string(),
            false => format!("{} {:.0}%", say("Volume", "Volumen"), s.volume * 100.0),
        }));
        words.extend(battery.map(|b| format!("{} {}%", say("Battery", "Batería"), b.percent)));
        *quick::AROUND.lock().unwrap_or_else(PoisonError::into_inner) = (network, battery);
        *SYSTEM.lock().unwrap() = (glyphs, sound, words.join(BETWEEN));
        post(WM_STATUS_READ);
    });
}

/// What the quick settings show besides the sound's volume. Read when the panel opens, and again
/// if Windows says that something of it changed while it is open.
#[derive(Clone, Default)]
struct Tuned {
    outputs: Vec<outputs::Output>,
    /// Only those whose brightness can be set.
    screens: Vec<brightness::Screen>,
    radios: radios::Radios,
    /// The names of the Bluetooth devices connected.
    devices: Vec<String>,
    /// Do not disturb; none if Windows doesn't say.
    quiet: Option<bool>,
    /// Dark mode and the power mode, none if Windows doesn't say; and whether lumbak keeps the PC awake.
    dark: Option<bool>,
    mode: Option<lumbak_core::quick::Mode>,
    awake: bool,
    /// It has been read at all.
    read: bool,
}

fn read_tuned() {
    std::thread::spawn(|| {
        static WATCH: Once = Once::new();
        WATCH.call_once(|| {
            _ = outputs::watch(|| post(WM_QUICK));
            _ = radios::watch(|| post(WM_QUICK));
            _ = switches::watch(|| post(WM_QUICK));
        });
        let screens = brightness::list().into_iter().filter(|s| s.percent.is_some()).collect();
        *TUNED.lock().unwrap() = Some(Tuned { outputs: outputs::list(), screens, radios: radios::now(), devices: radios::connected(), quiet: notes::quieted(), dark: switches::dark(), mode: switches::mode(), awake: switches::awake(), read: true });
        post(WM_QUICK_READ);
    });
}

/// Things typed in the Start menu open on `bar` (each is said on stderr), by messages to its own window and
/// no key at all: one, more, less, something else, the arrows, a long word, and Esc; in the pill, all the apps
/// and back; then the buttons of the foot, the ways of leaving there and back, and the user's. All that after `first`.
fn pretend_start(bar: HWND, pill: bool, first: impl FnOnce() + Send + 'static) {
    let bar = bar.0 as isize;
    std::thread::spawn(move || {
        first();
        const ESC: usize = 0x1B;
        const DOWN: usize = 0x28;
        const UP: usize = 0x26;
        const BACK: &str = "\u{8}";
        const TAB: usize = 0x09;
        const ENTER: usize = 0x0D;
        // What is typed, or the key; and ms to the next.
        let mut steps: Vec<(&str, usize, u64)> = vec![("", 0, 2500), ("c", 0, 1200), ("a", 0, 1200), ("l", 0, 1500), (BACK, 0, 250), (BACK, 0, 250), (BACK, 0, 1200)];
        steps.extend([("v", 0, 120), ("s", 0, 120), ("c", 0, 1500), (BACK, 0, 90), (BACK, 0, 1000), ("", DOWN, 350), ("", DOWN, 350), ("", DOWN, 700), ("", UP, 350), ("", UP, 1000), (BACK, 0, 1200)]);
        steps.extend(["c", "o", "n", "f", "i", "g", "u", "r", "a", "c", "i", "o", "n"].map(|c| (c, 0, 70)));
        steps.extend([("", 0, 1500), ("", ESC, 1500)]);
        if pill {
            steps.extend([("", TAB, 300), ("", TAB, 500), ("", ENTER, 1500), ("", DOWN, 300), ("", DOWN, 300), ("", DOWN, 900), ("", ESC, 1500)]);
        }
        // The user's, (all the apps,) locking, and leaving; that one twice, and on to the user's again.
        steps.extend((0..3 + pill as u8).map(|_| ("", TAB, 300)));
        steps.extend([("", ENTER, 1200), ("", ENTER, 1000), ("", TAB, 300), ("", TAB, 800), ("", ENTER, 0)]);
        for (text, key, wait) in steps {
            if !text.is_empty() || key != 0 {
                eprintln!("step {text:?} {key:#x}");
            }
            let post = |message, what: usize| unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), LPARAM(0)) };
            text.encode_utf16().for_each(|unit| post(WM_CHAR, unit as usize));
            if key != 0 {
                post(WM_KEYDOWN, key);
            }
            std::thread::sleep(Duration::from_millis(wait));
        }
    });
}

/// The options of the Start menu one after another, each told to the loop by its number and said on stderr.
fn pretend_start_options(kind: settings::StartMenu) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2000));
        for (n, step) in bar::start_steps(kind).iter().enumerate() {
            eprintln!("start option {n}: {}", step.says);
            unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_START, WPARAM(n + 1), LPARAM(0)) };
            std::thread::sleep(Duration::from_millis(1500));
        }
        eprintln!("start options: done");
    });
}

/// Pins that every Windows has, for a trial on a folder with none.
fn made_up_pins() -> Vec<String> {
    let some = ["Microsoft.Windows.Explorer", "MSEdge", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Microsoft.Paint_8wekyb3d8bbwe!App", "Microsoft.WindowsStore_8wekyb3d8bbwe!App", "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel"];
    some.map(|id| format!("shell:AppsFolder\\{id}")).to_vec()
}

/// Nothing is really done to the PC: this copy is being tried, or it is a test.
fn only_said() -> bool {
    cfg!(test) || TRIAL.load(Relaxed)
}

/// Something of the quick settings' done to the PC, off the loop. In a trial it isn't, only said.
fn really(what: impl std::fmt::Debug, job: impl FnOnce() + Send + 'static) {
    if only_said() {
        eprintln!("would do: {what:?}");
    } else {
        std::thread::spawn(job);
    }
}

/// What a click asks of a trial's made-up notifications, done to them.
fn pretend_away(spot: Spot) {
    if let Some(held) = &mut *NOTES.lock().unwrap() {
        let away = bar::flyout::put_away(spot, held);
        held.retain(|n| !away.contains(&n.id));
    }
    post(WM_NOTES_READ);
}

/// The code of notification `id` goes to the clipboard, and its card says so once it is there. In a trial the user's stays
/// as it is.
fn copy(id: u32, code: String, pretend: bool) {
    let told = move || unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_COPIED, WPARAM(0), LPARAM(id as isize)) };
    std::thread::spawn(move || {
        if pretend {
            eprintln!("would copy a code");
            return told();
        }
        // (It says who the user is for a while: out of Windows' history, and gone as soon as it is of no use.)
        let Ok(number) = lumbak_platform::clipboard::copy_secret(&code) else { return };
        told();
        std::thread::sleep(Duration::from_secs(lumbak_core::vault::COPIED));
        lumbak_platform::clipboard::forget(number);
    });
}

/// A part of notification `id` is pressed. Of a made-up one it is said what it would have done; in a trial, only what
/// was pressed.
fn press(held: &Option<Vec<notes::Note>>, id: u32, part: notes::Part, fake: bool) {
    let Some(note) = held.iter().flatten().find(|n| n.id == id) else { return };
    let answers = matches!(part, notes::Part::Reply(_));
    let over = move |gone: bool| {
        if answers && !gone {
            reply::tell(reply::Word::NotTaken(id));
        }
    };
    if fake {
        let go = note.go(&part).cloned();
        eprintln!("would do: {go:?}, of {part:?} of {id}");
        std::thread::spawn(move || {
            // (An app takes a moment to take an answer.)
            std::thread::sleep(Duration::from_millis(if answers { 700 } else { 0 }));
            let gone = !matches!(go, Some(Go::App(to)) if to == bar::flyout::NOBODY);
            if gone {
                pretend_away(Spot::Dismiss(id));
            }
            over(gone);
        });
    } else if TRIAL.load(Relaxed) {
        eprintln!("would press a part of a notification");
        over(false);
    } else {
        notes::press(note, part, move |gone| {
            over(gone);
            post(WM_NOTES);
        });
    }
}

/// What is typed in the box of notification `id` is sent, if there is anything.
fn send_answer(bar: &mut Bar, painter: &Painter, mind: &mut Mind, id: u32, fake: bool) -> Result<bool> {
    let Some(text) = bar.answer_sent(painter, id)? else { return Ok(false) };
    if id == TODO {
        mind.do_this(|todo| _ = todo.add(&text));
        return bar.answer_anew(painter, id).map(|_| true);
    }
    press(&mind.held, id, notes::Part::Reply(text), fake);
    Ok(true)
}

/// The settings have other mailboxes: they are written down (`keep`: where, if anywhere), and the settings window knows. (It writes
/// them from its own copy: without the new one it would lose it.)
fn mails_kept(chosen: &Settings, keep: Option<&std::path::Path>, sheet: Option<&mut Sheet>, painter: &Painter) -> Result<()> {
    if let Some(Err(e)) = keep.map(|dir| chosen.save(dir)) {
        eprintln!("lumbak: the settings weren't saved: {e}");
    }
    sheet.map_or(Ok(()), |open| open.tell(painter, chosen))
}

/// The message that notification is of is opened in the quick settings' mail; or the list, by the one that stands for several.
fn mail_opens(bars: &mut [Bar], i: usize, painter: &Painter, opened: &mut Option<(HWND, HWND)>, (mails, id): (&mut mail::Mail, u32), (mind, heard, tuned): (&mut Mind, Option<status::Sound>, &Tuned)) -> Result<()> {
    let told = mails.told(id).map(|(of, message)| (of.clone(), message.clone()));
    // (The looks of Windows have no such panel: there it is the mailbox on the web, of a provider that is known.)
    if bars.first().is_some_and(Bar::flat) {
        mail::put_away(&[id]);
        if let Some(provider) = told.as_ref().and_then(|(of, _)| of.provider()) {
            if TRIAL.load(Relaxed) { eprintln!("would open a mailbox on the web") } else { wins::launch(provider.web) }
        }
        return Ok(());
    }
    let i = hooks::of(bars, i, Part::Status);
    clear(bars, i, opened)?;
    bars[i].quick_view(lumbak_core::quick::Tile::Mail);
    if let Some((of, message)) = &told {
        bars[i].mail_reads(of, message);
    }
    open_quick(&mut bars[i], painter, mind, heard, tuned)?;
    if !TRIAL.load(Relaxed) {
        post(WM_KEYBOARD);
    }
    Ok(())
}

/// The mailboxes are listened to as the options say; up to where each was told is written down, and there is word of other notifications.
/// The end of each turn of the loop.
fn mails_heard(mails: &mut mail::Mail, chosen: &Settings, mind: &Mind, pins: &mut State, keep: Option<&std::path::Path>) {
    mails.listens(chosen.mail_notices, chosen.code_notices && chosen.pill_notifications, mind.mail_off());
    if let Some(marks) = mails.marks().filter(|marks| *marks != pins.mail_marks) {
        pins.mail_marks = marks;
        if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| pins.save(dir))) {
            eprintln!("lumbak: up to where the mail was told wasn't written down: {e}");
        }
    }
    if mails.has_news() {
        post(WM_MAIL_NEWS);
    }
}

/// The key the mouse's back button is told as: a keyboard's own.
const BACK: usize = 0xA6;

/// Whether that bar has a panel open that shows any of the quick settings.
fn tuned_to(bar: &Bar) -> bool {
    matches!(bar.opened(), Some(Panel::Quick | Panel::Volume | Panel::Notes | Panel::Network | Panel::Power))
}

/// Every open quick settings panel shows these.
fn tune(bars: &mut [Bar], painter: &Painter, heard: Option<status::Sound>, tuned: &Tuned, leaving: bool) -> Result<()> {
    bars.iter_mut().filter(|b| tuned_to(b)).try_for_each(|bar| tune_one(bar, painter, heard, tuned, leaving))
}

/// That bar's quick settings, open or about to be, show these.
fn tune_one(bar: &mut Bar, painter: &Painter, heard: Option<status::Sound>, tuned: &Tuned, leaving: bool) -> Result<()> {
    let outputs: Vec<(&str, &str, bool)> = tuned.outputs.iter().map(|o| (&o.id[..], &o.name[..], o.is_default)).collect();
    let screens: Vec<(&str, &str, u8)> = tuned.screens.iter().filter_map(|s| Some((&s.id[..], &s.name[..], s.percent?))).collect();
    let (network, battery) = quick::AROUND.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let apps = mixer::playing();
    let quick = Quick {
        apps: apps.as_deref(),
        sound: heard.map(|s| (status::sound_glyph(&s), (s.volume * 100.0).round() as u8)),
        outputs: &outputs,
        screens: &screens,
        state: quick::state(tuned, heard.is_some()),
        network: &network,
        devices: &tuned.devices,
        battery,
        known: tuned.read,
        leaving,
    };
    match bar.opened() {
        Some(Panel::Volume) => bar.volume(painter, &quick),
        Some(Panel::Notes) => bar.actions(painter, &quick),
        Some(panel @ (Panel::Network | Panel::Power)) => bar.rows7(painter, panel, &quick),
        _ => bar.quick(painter, &quick),
    }
}

/// That bar opens its quick settings, on this month if they have one under them.
fn open_quick(bar: &mut Bar, painter: &Painter, mind: &mut Mind, heard: Option<status::Sound>, tuned: &Tuned) -> Result<()> {
    mind.month = None;
    mind.home(|home| bar.days(home))?;
    tune_one(bar, painter, heard, tuned, false)?;
    bar.open(Some(Panel::Quick))
}

/// The month folds, or unfolds, and is to be found so the next time.
fn fold_month(bar: &mut Bar, pins: &mut State, keep: Option<&std::path::Path>) {
    pins.calendar_folded = bar.fold_month();
    bar::joined::FOLDED.store(pins.calendar_folded, Relaxed);
    keep_folds(pins, keep);
}

fn keep_folds(pins: &State, keep: Option<&std::path::Path>) {
    if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| pins.save(dir))) {
        eprintln!("lumbak: what is folded wasn't saved: {e}");
    }
}

/// Tell Windows the volume, off the loop (its sound service may take its time). While one is being
/// told, only the newest waits: a slider dragged or a wheel spun never ends on an old value.
fn volume(to: f32) {
    // (Whether a thread is telling, and the newest not yet told.)
    static NEXT: Mutex<(bool, Option<f32>)> = Mutex::new((false, None));
    if TRIAL.load(Relaxed) {
        return eprintln!("would set the volume to {to:.2}");
    }
    let mut next = NEXT.lock().unwrap();
    next.1 = Some(to);
    if !std::mem::replace(&mut next.0, true) {
        std::thread::spawn(|| {
            loop {
                let newest = {
                    let mut next = NEXT.lock().unwrap();
                    next.0 = next.1.is_some();
                    next.1.take()
                };
                match newest {
                    Some(volume) => status::set_volume(volume),
                    None => break,
                }
            }
        });
    }
}

/// A slider of the quick settings moved to `part` of its length.
fn slide(spot: Spot, part: f32, heard: &mut Option<status::Sound>, tuned: &mut Tuned) {
    match spot {
        Spot::Volume => {
            if let Some(sound) = heard {
                sound.volume = part;
                volume(part);
            }
        }
        Spot::App(id) => mixer::loud(id, part),
        Spot::Bright(n) => {
            if let Some(screen) = tuned.screens.get_mut(n) {
                let percent = (part * 100.0).round() as u8;
                screen.percent = Some(percent);
                if !TRIAL.load(Relaxed) {
                    brightness::set(&screen.id, percent); // (returns at once, and keeps only the newest)
                }
            }
        }
        _ => {}
    }
}

/// The one for the hour it is.
fn greeting_now() -> &'static str {
    greeting(match unsafe { GetLocalTime() }.wHour {
        5..=11 => pill::Greeting::Morning,
        12..=19 => pill::Greeting::Afternoon,
        _ => pill::Greeting::Evening,
    })
}

fn greeting(of: pill::Greeting) -> &'static str {
    match of {
        pill::Greeting::Morning => say("Good morning", "Buenos días"),
        pill::Greeting::Afternoon => say("Good afternoon", "Buenas tardes"),
        pill::Greeting::Evening => say("Good evening", "Buenas noches"),
    }
}

/// The day in words: "Friday, December 25", "viernes, 25 de diciembre".
pub fn today() -> String {
    let t = unsafe { GetLocalTime() };
    let day = say(
        ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
        ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"],
    )[t.wDayOfWeek as usize % 7];
    let month = say(
        ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
        ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"],
    )[(t.wMonth as usize + 11) % 12];
    say("{day}, {month} {n}", "{day}, {n} de {month}").replace("{day}", day).replace("{month}", month).replace("{n}", &t.wDay.to_string())
}

#[link(name = "user32")]
unsafe extern "system" {
    /// (Declared here: the one function wanted from a part of Windows' API nothing else needs.)
    fn MessageBeep(kind: u32) -> i32;
}

/// The id of a notification of our own on the pill: Windows counts its own up from 1.
const OURS: u32 = u32::MAX;

/// What lumbak itself says on the pill, under its own icon: the one its file has.
fn ours(title: String, text: String) -> pill::Notification {
    pill::Notification { id: OURS, title, text, sender: ourselves().into(), call: false, code: None }
}

fn ourselves() -> &'static str {
    static US: OnceLock<String> = OnceLock::new();
    US.get_or_init(|| std::env::current_exe().map(|exe| exe.to_string_lossy().into_owned()).unwrap_or_default())
}

/// What the pill and its panel go by.
struct Mind {
    state: pill::State,
    /// The notifications Windows holds (none known before the first read), and the picture of
    /// what is playing.
    held: Option<Vec<notes::Note>>,
    /// Of those, the ones that were there with their panel open, by Windows' ids: they are no news.
    looked: Vec<u32>,
    /// Whether they are quiet (none: Windows can't say), and the app that was just turned off, which can still be undone (`silence`).
    quiet: Option<bool>,
    rule: pill::Rule,
    off: Option<silence::Off>,
    cover: Option<Arc<Icon>>,
    /// And all the others that have something to play.
    sources: sources::Sources,
    /// Where that is, if it has a length.
    played: Option<Played>,
    /// And what only the big player says of it.
    more: player::Now,
    /// Its app's own button that goes with it, as the like, and in which window.
    own: Option<(isize, Button)>,
    /// The month the panel shows, when it isn't this one.
    month: Option<(i32, u8)>,
    /// A timer of the thread: it runs while the pill says something that passes, and is 0 otherwise.
    passing: usize,
    /// What the user wrote that there is to do, and where it is written, if anywhere.
    todo: Todo,
    todo_in: Option<PathBuf>,
    /// The big player, while it is off its bar; and the passwords.
    float: float::Float,
    pinned: pinned::Pinned,
}

/// The bar whose card of a notification is being read, or answered. The others have none meanwhile: their pills tell of it in a
/// line, and all have it again when it is left.
fn reader(bars: &[Bar]) -> Option<usize> {
    bars.iter().position(Bar::on_notice).or_else(|| teller(bars))
}

/// The only bar that tells of what is new, the main one's to begin with, and while the one chosen isn't there; none if they all do.
fn teller(bars: &[Bar]) -> Option<usize> {
    let on = &bars.first()?.chosen().notices_on;
    (on != settings::ALL).then(|| bars.iter().position(|bar| bar.screen.id == *on).unwrap_or(0))
}

/// Every bar tells of the notification as it has to.
fn all_told(bars: &[Bar], notified: bool) -> bool {
    let reader = reader(bars);
    bars.iter().all(|bar| bar.told(notified && reader.is_none_or(|on| bars[on].beside_bar(bar))))
}

impl Mind {
    fn new() -> Mind {
        Mind { state: pill::State::default(), sources: Default::default(), held: None, looked: Vec::new(), quiet: Some(false), rule: Default::default(), off: None, cover: None, played: None, more: Default::default(), own: None, month: None, passing: 0, todo: Todo::default(), todo_in: None, float: Default::default(), pinned: Default::default() }
    }

    /// The bars that are only what the user has taken off the others, for what is done to every bar.
    fn free_mut(&mut self) -> impl Iterator<Item = &mut Bar> {
        self.float.bar_mut().into_iter().chain(self.pinned.bar_mut())
    }

    /// What there is to do is another, and is written down.
    fn do_this(&mut self, does: impl FnOnce(&mut Todo)) {
        does(&mut self.todo);
        plan::with(|plan| plan.todo = self.todo.things.clone());
        if let Some(Err(e)) = self.todo_in.as_deref().map(|dir| std::fs::create_dir_all(dir).and_then(|_| self.todo.save(dir))) {
            eprintln!("lumbak: what there is to do wasn't saved: {e}");
        }
    }

    /// The pill of every bar says what is most pressing now, an open panel shows what there is,
    /// and one timer is left for when that may change by itself.
    fn speak(&mut self, painter: &Painter, bars: &mut [Bar], icons: &mut Icons) -> Result<()> {
        let now = Instant::now();
        // A timer that ran out says so, once.
        if let Some(over) = self.state.timer.take_if(|t| t.state(now) == Status::Over) {
            let title = if over.kind() == Kind::Focus { say("Focus is over", "Fin de la concentración") } else { say("Time is up", "Se acabó el tiempo") };
            self.state.note(ours(title.into(), String::new()), now);
            unsafe { MessageBeep(0x40 /* MB_ICONASTERISK */) };
        }
        self.state.hour = unsafe { GetLocalTime() }.wHour as u8;
        if let Some(chosen) = bars.first().map(Bar::chosen) {
            (self.state.hide_notifications, self.state.hide_media) = (!chosen.pill_notifications, !chosen.pill_media);
        }
        self.state.turn(now);
        self.own = self.offers();
        let (face, behind) = (pill::face(&self.state, now), pill::behind(&self.state, now));
        let held = || self.held.iter().flatten().map(|n| n.id);
        if bars.iter().any(|bar| bar.opened() == Some(bar.news_panel())) {
            self.looked = held().collect();
        }
        let new = held().filter(|id| !self.looked.contains(id)).count();
        let from: Vec<&str> = self.held.iter().flatten().map(|n| &n.app[..]).collect();
        // (Of a monitor: its pill may be hooked to another edge than its bar.)
        let of = |one: Option<usize>| bars.iter().map(|bar| one.is_none_or(|on| bars[on].beside_bar(bar))).collect::<Vec<bool>>();
        let (reads, says) = (of(reader(bars)), of(teller(bars)));
        for ((bar, reads), says) in bars.iter_mut().zip(reads).zip(says) {
            // (Where nothing is told its pill doesn't say it either; nor does ever a menu bar, where they are cards and nothing else.)
            let face = if says && !bar.is_menu() { &face } else { &behind };
            bar.know(ourselves(), icons);
            mail::senders(bar.chosen()).for_each(|sender| bar.know(sender, icons));
            bar.noted(painter, new > 0)?;
            bar.heard(painter, icons, &from, new)?;
            // (On a card of its own a notification covers nothing the pill says. And a card that goes is told what it goes into.)
            let notice = self.notice(now).filter(|_| reads);
            if notice.is_none() {
                bar.say(face, icons, self.cover.as_ref())?;
            }
            bar.notice(painter, notice.as_ref(), icons)?;
            bar.say(if bar.noticed() { &behind } else { face }, icons, self.cover.as_ref())?;
            if bar.playing() {
                bar.hear(self.more(bar.sings()));
            }
            bar.song(painter, self.state.media.as_ref(), self.cover.as_ref(), icons)?;
            if bar.joined() {
                self.home(|home| bar.days(home))?;
            }
            match bar.opened() {
                Some(Panel::Home) => self.home(|home| bar.head(painter, home, icons))?,
                Some(Panel::Start) => self.home(|home| bar.blocks_say(painter, home, icons))?,
                Some(panel @ (Panel::Month | Panel::Widget(Widget::Notes))) => self.home(|home| bar.aside(painter, panel, home, icons))?,
                Some(Panel::Calendar) => self.home(|home| bar.calendar(painter, home))?,
                Some(Panel::Quick) => bar.plan_again(painter)?,
                Some(Panel::Notes) => bar.notes(painter, self.held.as_deref().unwrap_or_default(), icons)?,
                _ => {}
            }
        }
        float::tell(self, painter, bars.first().map(Bar::chosen), icons)?;
        icons.fetch(icons_came);
        unsafe {
            if self.passing != 0 {
                _ = KillTimer(None, self.passing);
            }
            // (A timer may ring a moment early: then the face is the same, and this asks again.)
            self.passing = pill::next_change(&self.state, now).map_or(0, |wait| SetTimer(None, 0, wait.as_millis() as u32 + 15, None));
        }
        Ok(())
    }

    /// The month shown is the one after, or before.
    fn turn_month(&mut self, spot: Spot) {
        let t = unsafe { GetLocalTime() };
        let (year, month) = self.month.unwrap_or((t.wYear as i32, t.wMonth as u8));
        self.month = Some(if spot == Spot::Earlier { month::previous(year, month) } else { month::next(year, month) });
    }

    /// What `own` is now.
    fn offers(&self) -> Option<(isize, Button)> {
        self.state.media.as_ref().and_then(|track| buttons::beside(&track.app))
    }

    /// What the big player shows besides that; with the lyrics, which are looked for then, if it `sings`.
    fn more(&self, sings: bool) -> player::Now {
        let track = self.state.media.as_ref();
        let song = |track: &pill::Track| lumbak_core::lyrics::Song { title: track.title.clone(), artist: track.artist.clone(), length: self.played.map(|p| p.length) };
        player::Now { sound: track.and_then(|track| mixer::of(&track.app)), lyrics: track.filter(|_| sings).map(|track| lyrics::of(song(track))), ..self.more.clone() }
    }

    /// The notification that is news, with what else is known of it.
    fn notice(&self, now: Instant) -> Option<bar::Notice<'_>> {
        let note = self.state.notified(now)?;
        let held = self.held.iter().flatten().find(|n| n.id == note.id);
        Some(bar::Notice { note, name: held.map_or(if mail::is(note.id) { say("Mail", "Correo") } else { "lumbak" }, |n| &n.app_name), extra: held.map(|n| &*n.extra).or_else(|| self.off_extra(note)), more: self.state.more(), until: self.state.until() })
    }

    /// What the pill's panel shows now.
    fn home<R>(&self, then: impl FnOnce(&Home) -> R) -> R {
        let (t, now) = (unsafe { GetLocalTime() }, Instant::now());
        let months = say(
            ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
            ["Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio", "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre"],
        );
        let shown = self.month.unwrap_or((t.wYear as i32, t.wMonth as u8));
        // A notification without a title goes by its sender's name.
        let notes: Vec<bar::Noted> =
            self.held.iter().flatten().map(|n| (n.id, &n.app[..], if n.title.is_empty() { &n.app_name[..] } else { &n.title[..] }, &n.text[..], &*n.extra, n.sender(), n.when)).collect();
        then(&Home {
            greeting: greeting_now(),
            date: &today(),
            time: &clock(false, false).0,
            today: Date { year: t.wYear as i32, month: t.wMonth as u8, day: t.wDay as u8 },
            shown,
            month: &format!("{} {}", months[(shown.1 as usize + 11) % 12], shown.0),
            days: say(["M", "T", "W", "T", "F", "S", "S"], ["L", "M", "X", "J", "V", "S", "D"]),
            track: self.state.media.as_ref(),
            cover: self.cover.as_ref(),
            among: Some(&self.sources.among),
            own: self.own.as_ref().map(|own| &own.1),
            played: self.played,
            timer: self.state.timer.filter(|t| t.state(now) != Status::Over).map(|t| {
                let paused = t.state(now) == Status::Paused;
                let kind = match (paused, t.kind()) {
                    (true, _) => say("Paused", "En pausa"),
                    (_, Kind::Focus) => say("Focus", "Concentración"),
                    _ => say("Timer", "Temporizador"),
                };
                (timer::label(t.left(now)), kind, paused)
            }),
            part: self.state.timer.map_or(0.0, |t| t.fraction(now)),
            todo: &self.todo.things,
            notes: &notes,
            quiet: self.quiet,
            off: self.off(),
            volume: match pill::behind(&self.state, now) {
                Face::Volume(v) => Some((v.level, v.muted)),
                _ => None,
            },
        })
    }
}

/// Each bar goes out of the way or comes back, as things are now, and so does the free player; and `waiting` is the timer (0: none)
/// for the first that has to wait for it, and when it rings. The end of each turn of the loop.
fn settle<'a>(bars: &mut [Bar], free: impl Iterator<Item = &'a mut Bar>, waiting: &mut (usize, Option<Instant>)) -> Result<()> {
    let (now, mut due) = (Instant::now(), None::<Instant>);
    let mut one = |bar: &mut Bar| bar.settle(now).map(|its| due = [due, its].into_iter().flatten().min());
    bars.iter_mut().try_for_each(&mut one)?;
    free.into_iter().try_for_each(one)?;
    let seen = bars.iter().any(|b| !b.out()) && awake::now();
    load::seen(seen);
    devices::seen(seen);
    talk::seen(seen);
    // Windows shows its own sign of the volume on the main monitor: the pill is in its place while it is there to be seen.
    keys::volume(bars.iter().any(|b| (b.screen.rect.left, b.screen.rect.top) == (0, 0) && !b.flat() && !b.out() && b.has_here(Part::Pill)) && awake::now());
    if due != waiting.1 {
        unsafe {
            if waiting.0 != 0 {
                _ = KillTimer(None, waiting.0);
            }
            *waiting = (due.map_or(0, |at| SetTimer(None, 0, (at - now).as_millis() as u32 + 1, None)), due);
        }
    }
    Ok(())
}

/// What the pointer asks to have over what it rests on: something of a bar (and whether it has
/// windows to show, as an open app does), or nothing. `shown` is what is there: the bar, the thing,
/// and whether windows are out or only words. Starts the wait before it is done (a moment for the name, longer for the
/// windows after it, short from one app to the next, and a moment to put them away so the pointer
/// can cross to them), or stops it if all there is to show of that is shown already.
fn ask(wanted: &mut Option<(HWND, Option<Hit>)>, waiting: &mut usize, shown: Option<(HWND, Hit, bool)>, bar: HWND, app: Option<(Hit, bool)>) {
    let stop = |waiting: &mut usize| unsafe {
        if *waiting != 0 {
            _ = KillTimer(None, *waiting);
        }
        *waiting = 0;
    };
    let same = |n: Hit| shown.is_some_and(|(b, m, _)| b == bar && m == n);
    let done = match (app, shown) {
        (Some((n, windows)), Some((.., out))) => same(n) && (out || !windows),
        (None, None) => true,
        _ => false,
    };
    if done {
        return stop(waiting);
    }
    let app = app.map(|a| a.0);
    if *wanted == Some((bar, app)) && *waiting != 0 {
        return;
    }
    stop(waiting);
    *wanted = Some((bar, app));
    let wait = match (app, shown) {
        (None, _) => 260,
        (Some(n), Some(_)) if same(n) => 330, // its name is up
        // (On the way to the pictures of an app of a folder one crosses others: only a rest on one is for that one.)
        (Some(Hit::Inside(_)), Some((.., true))) => 180,
        (Some(_), Some(_)) => 60,
        (Some(_), None) => 120,
    };
    *waiting = unsafe { SetTimer(None, 0, wait, None) };
}

/// What is over something on any bar: the bar, the thing, and whether windows are out.
fn shown(bars: &[Bar]) -> Option<(HWND, Hit, bool)> {
    bars.iter().find_map(|b| b.peeked().map(|p| (b.screen.input(), p.0, !p.1.is_empty())))
}

/// The window among the live pictures the pointer is on, or none. After a rest on one it is shown
/// whole; from that one to another at once; with none that ends.
fn rest(bars: &mut [Bar], engine: &Engine, painter: &Painter, gazed: &mut Option<isize>, gazing: &mut usize, card: Option<isize>) -> Result<()> {
    if *gazed == card {
        return Ok(());
    }
    *gazed = card;
    if *gazing != 0 {
        unsafe { _ = KillTimer(None, *gazing) };
        *gazing = 0;
    }
    if card.is_some() && !bars.iter().any(Bar::gazing) {
        *gazing = unsafe { SetTimer(None, 0, 400, None) };
        return Ok(());
    }
    gaze(bars, engine, painter, card)
}

/// `window` is shown whole by the bar of the monitor it is on (its middle), and by no other.
// ponytail: on a monitor with no bar of ours it isn't shown. A bare screen for it if that is missed.
fn gaze(bars: &mut [Bar], engine: &Engine, painter: &Painter, window: Option<isize>) -> Result<()> {
    let place = window.and_then(|w| Some((w, wins::place(w)?)));
    for bar in bars {
        let r = bar.screen.rect;
        let here = place.filter(|(_, at)| {
            let (x, y) = ((at.left + at.right) / 2, (at.top + at.bottom) / 2);
            x >= r.left && x < r.right && y >= r.top && y < r.bottom
        });
        bar.gaze(engine, painter, here)?;
    }
    Ok(())
}

/// What the keys' hook calls, on its thread and inside the hook.
fn key_pressed(action: Action) {
    match action {
        Action::Button(n) => unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_KEY, WPARAM(n), LPARAM(0)) },
        Action::Start => post(WM_START),
        Action::Volume(steps) => unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_VOLUME_KEY, WPARAM(steps as isize as usize), LPARAM(0)) },
        Action::Notes => post(WM_NOTES_KEY),
        Action::View => post(WM_VIEW),
        Action::Charms => post(WM_CHARMS),
        Action::Tab { back } => keys::tabbed(back),
        Action::Quick => unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_NOTES_KEY, WPARAM(1), LPARAM(0)) },
    }
}

/// The same for the window switcher.
fn switch_asked(ask: lumbak_core::switch::Ask) {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_SWITCH, WPARAM(ask.number()), LPARAM(0)) };
}

/// The `taskbar` thread. Whoever asks Explorer something waits for its answer, and Explorer may
/// never give it: the loop only leaves the request here and goes on.
struct Asker(Sender<Box<dyn FnOnce() + Send>>);

impl Asker {
    fn new() -> Self {
        let (to, jobs) = channel::<Box<dyn FnOnce() + Send>>();
        _ = std::thread::Builder::new().name("taskbar".into()).spawn(move || jobs.into_iter().for_each(|job| job()));
        Asker(to)
    }

    fn ask(&self, job: impl FnOnce() + Send + 'static) {
        _ = self.0.send(Box::new(job));
    }
}

/// When Windows handed the process over, in ms since it was made: before it, only Windows loading the file and its libraries.
static ENTERED: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

fn main() {
    _ = ENTERED.set(since_start());
    // (Run by who thinks for Lumbi: it passes its tools on, and is nothing else.)
    if let [_, what, pipe] = &std::env::args().collect::<Vec<_>>()[..] && what == lumbak_platform::brain::TOOLS {
        return lumbak_platform::brain::relay(pipe);
    }
    // Before anything else: this process may have been started to be the guard, to put an update in place, to be the helper for administrators' windows, to write down what is said, or to install or remove it.
    if std::env::args().nth(1).is_some_and(|arg| arg == lumbak_platform::update::READY) {
        return;
    }
    if let Some(code) = taskbar::guard_main().or_else(update::swap_main).or_else(lumbak_platform::admin::main).or_else(lumbak_platform::here::main).or_else(install::main) {
        std::process::exit(code);
    }
    if let Err(e) = run() {
        eprintln!("lumbak: {e}");
        give_back();
        std::process::exit(taskbar::FELL as i32); // (the guard starts another)
    }
}

/// Windows' own banners are off while the pill tells of its notifications, if the options say so, and are given
/// back when it doesn't. Called when the notifications were read and when the options change; `was`: whether
/// they were to be off the last time. Only the taskbar (`real`) touches Windows' switches: a trial says what it would do.
fn hush(explorer: &Asker, dir: &std::path::Path, chosen: &Settings, real: bool, was: &mut Option<bool>) {
    // (In the looks of other systems ours are those that system has, and Windows' have no place beside them.)
    let chosen = chosen.pill_notifications && (chosen.quiet_banners || is_flat(chosen) || chosen.look == settings::Look::Macos);
    let on = chosen && (HEARS.load(Relaxed) || !real);
    // Once off there is nothing to look at. On, there is each time: an app may have notified for the first time.
    if was.replace(on) == Some(on) && !on {
        return;
    }
    let dir = dir.to_path_buf();
    // (On that thread because it is there that the guard is started, before anything is taken.)
    explorer.ask(move || {
        let done = match (real, on) {
            (true, true) if TAKEN.get().is_none() => return,
            (true, true) => banners::take(&dir),
            (true, false) => banners::give_back(&dir, !chosen),
            (false, true) => return rehearse(),
            (false, false) => return,
        };
        match done {
            Ok(plan) if plan.off.is_empty() && plan.back.is_empty() => {}
            Ok(plan) => eprintln!("lumbak: Windows' banners: {} turned off, {} given back", plan.off.len(), plan.back.len()),
            Err(e) => eprintln!("lumbak: Windows' banners, not all as asked: {e}"),
        }
    });
}

/// A trial with the banners to be off: whose they would be, said when it changes.
fn rehearse() {
    static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let start = Instant::now();
    match banners::rehearse() {
        Ok(off) if *SAID.lock().unwrap() == off => {}
        Ok(off) => {
            eprintln!("trial: would turn off the banners of {} apps (looked in {:.1?}): {off:?}", off.len(), start.elapsed());
            *SAID.lock().unwrap() = off;
        }
        Err(e) => eprintln!("trial: Windows' banners can't be read: {e}"),
    }
}

/// Something failed `now`, besides what `failed` in the last minute: the ms to wait before making it all again. None:
/// it has failed for too long.
fn patience(failed: &mut Vec<Instant>, now: Instant) -> Option<u32> {
    failed.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
    failed.push(now);
    (failed.len() <= 10).then(|| 250 << (failed.len() - 1).min(4))
}

/// Windows' banners, tray and taskbar back, if we took them. Two seconds each at most: past that the guard
/// puts the banners and the taskbar back.
fn give_back() {
    // (Nor does a password of ours stay in the clipboard.)
    taskbar::within(Duration::from_secs(1), lumbak_platform::clipboard::forget_all);
    if let Some(dir) = TAKEN.get() {
        taskbar::within(Duration::from_secs(2), || _ = banners::restore(dir));
        taskbar::within(Duration::from_secs(2), || tray::stop(dir));
        taskbar::within(Duration::from_secs(2), || _ = taskbar::restore(dir));
    }
}

/// Milliseconds since Windows made this process: what "start to bar on screen" is counted from.
fn since_start() -> f64 {
    let (mut made, mut unused) = Default::default();
    let now = unsafe {
        _ = GetProcessTimes(GetCurrentProcess(), &mut made, &mut unused, &mut unused, &mut unused);
        GetSystemTimeAsFileTime()
    };
    let ticks = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    (ticks(now) - ticks(made)) as f64 / 1e4
}

/// The time as the clock shows it (with the seconds, and the day before it, if the options say), and
/// the ms until it shows another.
// ponytail: with the seconds the clock is painted once a second (some 20 px of text). Its digits as
// `compose::Digits` if that ever shows in the budget.
fn clock(seconds: bool, date: bool) -> (String, u32) {
    let t = unsafe { GetLocalTime() };
    // (In halves it has what the region says after it. Whole, always as wide: it moves nothing at ten.)
    let mut text = if lang::halves() { lang::time(Some(&t), seconds) } else { format!("{:02}:{:02}", t.wHour, t.wMinute) };
    if seconds && !lang::halves() {
        text += &format!(":{:02}", t.wSecond);
    }
    if date {
        let month = say(
            ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
            ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"],
        )[(t.wMonth as usize + 11) % 12];
        text = format!("{} {month}   {text}", t.wDay);
    }
    let passed = t.wSecond as u32 * 1000 + t.wMilliseconds as u32;
    (text, if seconds { 1000 - passed % 1000 } else { 60_000 - passed } + 20)
}

/// What the bar's clock says, by those options. (A menu bar's has always the day of the week and its date.)
fn bar_clock(chosen: &Settings) -> (String, u32) {
    let mac = chosen.look == settings::Look::Macos;
    let (mut text, next) = clock(chosen.clock_seconds, chosen.clock_date || mac);
    if mac {
        text = format!("{} {text}", lang::date(&unsafe { GetLocalTime() }, w!("ddd")).trim_end_matches('.'));
    }
    (text, next)
}

/// The bar's apps: the pins, open or not (one without windows isn't), and the other open ones, each
/// keeping the place it had, or last. And the window in front.
#[derive(Default)]
struct Apps {
    /// As the bar shows them: a folder is one, with the windows of all its apps (`lumbak_core::folders`).
    list: Vec<wins::Button>,
    /// Every app by itself.
    all: Vec<wins::Button>,
    /// Something is being dragged onto a bar: it has a place among them, as [`state::COMING`].
    coming: bool,
    /// Those a click has just started, until the bars show it (`bar/starting.rs`).
    begun: Vec<String>,
    /// (While the keyboard is with one of our bars, for something open on it, the one that had it before.)
    front: isize,
    /// And whether it is with one of our bars now.
    ours_in_front: bool,
    keys: HashMap<isize, String>,
    /// The bars, by their windows.
    bars: Vec<isize>,
    /// The recycle bin is the last, pinned or not (in the look of macOS).
    bin: bool,
    /// With `apps_by_monitor`: the open windows, the last used first, and what each bar shows. Both empty without it.
    stack: Vec<isize>,
    each: Vec<Vec<wins::Button>>,
}

impl Apps {
    fn look(&mut self, pins: &State, chosen: &Settings) {
        let order = folding::unfold(self.list.iter().map(|b| &b.app));
        let mut now = wins::list_windows(&mut self.keys);
        wins::join_pins(&mut now.windows, &pins.pins, wins_changed);
        self.fronted(now.active);
        self.bin = chosen.look == settings::Look::Macos;
        if self.bin && !only_said() {
            lumbak_platform::bin::watch(|| post(WM_BIN));
        }
        self.stack = if chosen.apps_by_monitor { now.windows.iter().map(|w| w.hwnd).collect() } else { Vec::new() };
        self.place(wins::buttons(now.windows, &order), &order, pins);
    }

    /// That window is in front. What opens on a bar takes the keyboard only to know when to go: the app in front keeps its
    /// mark, or every panel would have it go out and come back.
    fn fronted(&mut self, window: isize) {
        self.ours_in_front = self.bars.contains(&window);
        if !self.ours_in_front {
            self.front = window;
        }
    }

    /// The pins are others, or their folders: the same windows, as they say now.
    fn refold(&mut self, pins: &State) {
        self.reorder(&folding::unfold(self.list.iter().map(|b| &b.app)), pins);
    }

    /// The same, and they had this order before.
    fn reorder(&mut self, order: &[String], pins: &State) {
        let open = std::mem::take(&mut self.all).into_iter().filter(|b| !b.windows.is_empty()).collect();
        self.place(open, order, pins);
    }

    fn place(&mut self, mut open: Vec<wins::Button>, order: &[String], pins: &State) {
        folders::lend(&mut open);
        bar::pinned(&pins.pins);
        if self.coming {
            open.push(wins::Button { app: state::COMING.into(), windows: Vec::new(), recent: 0 });
        }
        let names: Vec<String> = open.iter().map(|b| b.app.clone()).collect();
        self.all = state::arrange(&pins.pins, &names, order)
            .into_iter()
            .map(|app| match open.iter().position(|b| wins::same_key(&b.app, &app)) {
                Some(i) => open.remove(i),
                None => wins::Button { app, windows: Vec::new(), recent: 0 },
            })
            .collect();
        bar::own_icons::seat(&self.all, &pins.folders);
        let names: Vec<String> = self.all.iter().map(|b| b.app.clone()).collect();
        let of = |app: String| {
            let mut apps = self.all.iter().filter(|b| folding::kin(&b.app, &app));
            match apps.next() {
                Some(b) if !folding::is(&app) => b.clone(),
                first => wins::Button { windows: first.into_iter().chain(apps).flat_map(|b| b.windows.iter().cloned()).collect(), app, recent: 0 },
            }
        };
        self.list = folding::fold(&names, &pins.folders).into_iter().map(of).collect();
        self.share(pins);
        overflow::fill(self);
        fake_calls::fill(self);
        if self.each.is_empty() {
            self.split();
        }
    }

    /// Each bar has what is on its monitor, if that is the option and there is more than one. (Windows is asked for the
    /// monitors every time: their numbers don't outlive a change of them.) A folder is on every bar, with all it has.
    fn share(&mut self, pins: &State) {
        if self.bin {
            let own = self.list.iter().position(|b| lumbak_core::offers::is_bin(&b.app)).map(|at| self.list.remove(at));
            self.list.push(own.unwrap_or(wins::Button { app: lumbak_platform::bin::KEY.into(), windows: Vec::new(), recent: 0 }));
        }
        self.by_monitor(pins);
        self.split();
    }

    /// And in a look with a button for each window, its windows apart (`bar/titles.rs`).
    fn split(&mut self) {
        let split: Vec<_> = self.bars.iter().enumerate().map(|(i, bar)| bar::titles::split(*bar, self.on(i))).collect();
        if split.iter().any(Option::is_some) {
            self.each = split.into_iter().enumerate().map(|(i, own)| own.unwrap_or_else(|| self.on(i).to_vec())).collect();
        }
    }

    fn by_monitor(&mut self, pins: &State) {
        self.each.clear();
        if self.stack.is_empty() {
            return;
        }
        let monitors = fake_windows::with_made_up(self.bars.iter().map(|b| wins::monitor(*b)).collect());
        if monitors.len() < 2 {
            return;
        }
        let places: Vec<(isize, isize)> = self.stack.iter().map(|w| (*w, fake_windows::monitor(*w))).collect();
        let on = |b: &wins::Button, monitor| {
            if folding::is(&b.app) {
                return Some(b.clone());
            }
            let all: Vec<isize> = b.windows.iter().map(|w| w.hwnd).collect();
            let kept = state::is_pinned(pins, &b.app) || b.app == state::COMING || lumbak_core::offers::is_bin(&b.app);
            let (here, recent) = lumbak_core::wins::there(&all, b.recent, kept, &places, monitor)?;
            Some(wins::Button { app: b.app.clone(), windows: b.windows.iter().filter(|w| here.contains(&w.hwnd)).cloned().collect(), recent })
        };
        self.each = monitors.into_iter().map(|m| self.list.iter().filter_map(|b| on(b, m)).collect()).collect();
    }

    /// What bar `i` shows.
    fn on(&self, i: usize) -> &[wins::Button] {
        self.each.get(i).unwrap_or(&self.list)
    }

    /// The app, or the folder, that is under the pointer at that place of `bar`, which is bar `i`: there, or in its open
    /// folder. What it is called and its windows come from here for both. (Not with one of the folder's in the hand.)
    fn under(&self, bar: &Bar, i: usize, at: Hit) -> Option<&wins::Button> {
        match at {
            Hit::App(n) => self.on(i).get(n),
            Hit::Inside(n) if !bar.folder_pulls() => bar.folder_app(n).and_then(|key| self.all.iter().find(|b| wins::same_key(&b.app, key))),
            _ => None,
        }
    }

    /// The bar that Win and a number are for: they are all the same, or it is the one the pointer's monitor has.
    fn pointed(&self) -> usize {
        let there = || self.bars.iter().position(|b| wins::monitor(*b) == wins::monitor_pointed());
        if self.each.is_empty() { 0 } else { there().unwrap_or(0) }
    }

    /// The app in place `from` of bar `i` goes to the place `to` there, and past the same apps on the others.
    fn shift(&mut self, i: usize, from: usize, to: usize) {
        let shown = self.on(i);
        let at = |n: usize| shown.get(n).and_then(|app| self.list.iter().position(|b| b.app == app.app));
        if let (Some(from), Some(to)) = (at(from), at(to.min(shown.len().saturating_sub(1)))) {
            lumbak_core::order::shift(&mut self.list, from, to);
        }
    }

    /// A click on the app in place `n` of bar `i`, which is no folder.
    fn press(&mut self, i: usize, n: usize) {
        let Some(app) = self.on(i).get(n).filter(|b| !folding::is(&b.app)).cloned() else { return };
        // (It has no window of its own to wait for.)
        if lumbak_core::offers::is_bin(&app.app) {
            return wins::launch("shell:RecycleBinFolder");
        }
        let click = self.click(&app);
        self.go(&app.app, click);
    }

    /// The window last used of the app of that key comes to the front, if it has one open.
    fn bring(&mut self, app: &str) {
        if let Some(window) = self.all.iter().find(|b| wins::same_key(&b.app, app) && !b.windows.is_empty()).map(|b| b.recent) {
            self.go(app, Click::Bring(window));
        }
    }

    /// What a click on that app means: one that isn't open starts; for the rest, `lumbak_core::wins::click` says.
    fn click(&self, app: &wins::Button) -> Click {
        // With something of ours open, or a flyout of Windows' (this press closed it), none was in front: the app comes.
        let front = app.windows.iter().find(|w| w.hwnd == self.front && !self.ours_in_front && !w.minimized && flyouts::pressed().is_none()).map(|w| w.hwnd);
        let windows: Vec<isize> = app.windows.iter().map(|w| w.hwnd).collect();
        lumbak_core::wins::click(&windows, app.recent, front)
    }

    /// And that done, for the app of that key.
    fn go(&mut self, app: &str, click: Click) {
        // What is in front from now on, before Windows says it: a quick second click counts from there.
        let front = match click {
            Click::Start => {
                self.begun.push(app.to_string());
                return wins::launch(app);
            }
            Click::Bring(window) => {
                wins::activate(window);
                window
            }
            Click::Away(window) => {
                wins::minimize(window);
                0
            }
        };
        self.fronted(front);
    }

    /// Whether that one is open and all its windows are this program's: the only ones a trial touches.
    fn ours(&self, i: usize, n: usize) -> bool {
        self.on(i).get(n).is_some_and(|app| !app.windows.is_empty() && app.windows.iter().all(|w| wins::ours(w.hwnd)))
    }
}

/// The menu showing goes, on whatever bar it is, and the keyboard with it to the window that had it;
/// unless a panel was open under the menu, which keeps it.
fn dismiss(bars: &mut [Bar], opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    let Some(bar) = bars.iter_mut().find(|b| b.menu_shown()) else { return Ok(()) };
    bar.menu_away()?;
    if let Some((_, before)) = opened.take_if(|_| bar.opened().is_none()) {
        // (Only if it is ours to give: another program may have taken it.)
        unsafe {
            if GetForegroundWindow() == bar.screen.input() {
                _ = SetForegroundWindow(before);
            }
        }
    }
    Ok(())
}

/// The menu of that word of the menu bar `i` opens, in the place of whatever panel is out: the app it is about.
fn word_opens(bars: &mut [Bar], i: usize, (engine, painter): (&Engine, &Painter), word: Word, apps: &Apps, opened: &mut Option<(HWND, HWND)>) -> Result<Option<wins::Button>> {
    let before = opened.take().map(|(of, before)| (bars.iter_mut().find(|b| b.screen.input() == of && b.opened().is_some()), before));
    let before = match before {
        Some((bar, before)) => {
            bar.map_or(Ok(()), |bar| bar.open(None))?;
            before
        }
        None => unsafe { GetForegroundWindow() },
    };
    *opened = Some((bars[i].screen.input(), before));
    let app = apps.all.iter().find(|app| app.windows.iter().any(|w| w.hwnd == apps.front)).cloned();
    bars[i].word_menu(engine, painter, word, app.as_ref())?;
    Ok(app)
}

/// What one of those menus was asked for.
fn word_does(what: words::Do, app: Option<&wins::Button>, apps: &Apps) {
    let front = apps.front;
    let all = || apps.all.iter().flat_map(|app| &app.windows);
    if only_said() {
        return eprintln!("would do: {what:?}");
    }
    match what {
        words::Do::Open(what) => wins::launch(what),
        words::Do::Power(action) => _ = std::thread::spawn(move || power::run(action)),
        words::Do::Ask(_) | words::Do::Never => {}
        words::Do::Others => all().filter(|w| !w.minimized && app.is_none_or(|app| app.windows.iter().all(|own| own.hwnd != w.hwnd))).for_each(|w| wins::minimize(w.hwnd)),
        words::Do::All => {
            all().filter(|w| w.minimized).for_each(|w| wins::bring_back(w.hwnd));
            if app.is_some() {
                wins::activate(front);
            }
        }
        _ if app.is_none() => {} // (it went meanwhile)
        words::Do::Close => wins::close_window(front),
        words::Do::Minimize => wins::minimize(front),
        words::Do::Grow => wins::grow(front),
        words::Do::Keys(keys) => lumbak_platform::keys::press_in(front, keys),
    }
}

/// The keys the bar wants for itself, with these options.
fn wants(chosen: &Settings) -> Wants {
    Wants { start: own_start(chosen) && (chosen.start_key || is_flat(chosen)), numbers: true, notes: true, quick: true, view: lumbak_core::mac::keyed(chosen).win_tab == settings::WinTab::Lumbak, charms: chosen.charms, tabs: false }
}

/// Whether Start is ours, whatever opens it.
fn own_start(chosen: &Settings) -> bool {
    chosen.start_menu != settings::StartMenu::Windows || is_flat(chosen)
}

/// The bars have these options from now on, and the Start menu that is open on one with them.
fn give(bars: &mut [Bar], painter: &Painter, start: &mut Start, chosen: &Settings) -> Result<()> {
    start.look_in(&chosen.search);
    bars.iter_mut().try_for_each(|bar| bar.set(chosen).and_then(|_| bar.start_follow(painter, start)))
}

fn take_keys(wants: Wants) {
    if let Err(e) = keys::start(wants, key_pressed) {
        eprintln!("lumbak: the keys stay with Windows: {e}");
    }
    lumbak_platform::admin::keys(wants);
}

/// The pill grows into its panel, and the Start menu comes in it if they are one thing.
fn home(bar: &mut Bar, engine: &Engine, painter: &Painter, start: &mut Start, pins: &State, mind: &mut Mind, icons: &mut Icons) -> Result<()> {
    mind.month = None;
    start.on_bar(pins);
    bar.start_room(start, &pins.start_buttons());
    mind.home(|home| bar.head(painter, home, icons))?;
    bar.open(Some(Panel::Home))?;
    if bar.start_in_pill() { bar.start(engine, painter, start, &pins.start_buttons()) } else { Ok(()) }
}

/// The button came up on bar `i`. If it held the line of what is playing, that goes on from there: it shows so before its
/// player says it, and one that won't is asked where it is. True if it held any slider: then this was no click.
fn let_go(bars: &mut [Bar], i: usize, painter: &Painter, mind: &mut Mind, icons: &mut Icons, fake: bool, trial: bool) -> Result<bool> {
    let Some(bar) = bars.get_mut(i) else { return Ok(false) };
    // (Its card was dragged: to another that has something to play, or back.)
    if let Some(by) = bar.card_let_go()? {
        let to = mind.sources.among.at.checked_add_signed(by);
        return to.map_or(Ok(()), |to| mind.goes_to(to, bars, painter, icons)).map(|_| true);
    }
    if let Some(there) = bar.sought() {
        seek(there, mind, fake, trial);
        mind.speak(painter, bars, icons)?;
    }
    bars[i].drop_slider()
}

/// What a click on the music does, in the pill's panel or in the big player, on its bar or free. In a trial, or with a
/// made-up song, its player doesn't hear of it: that is only said.
fn song_does(spot: Spot, bar: &mut Bar, y: f32, mind: &mut Mind, apps: &mut Apps, (fake, trial): (bool, bool)) {
    let of = mind.source();
    match spot {
        // Its lyrics, and back to its cover; and from one of their lines.
        Spot::Lyrics | Spot::Back => {
            lyrics::again();
            let on = !bar.sings();
            bar.sing(on);
        }
        Spot::Verses => {
            if let Some(there) = bar.line_there(y) {
                seek(there, mind, fake, trial);
            }
        }
        Spot::Hush(id) => mixer::hush(id),
        // (Shown at once; a player that won't is asked how it is.)
        Spot::Shuffle => {
            let on = !mind.more.shuffle.unwrap_or_default();
            mind.more.shuffle = Some(on);
            really(spot, move || if !media::shuffle(of, on) { post(WM_MEDIA) });
        }
        Spot::Repeat => {
            let next = match mind.more.repeat {
                Some(media::Repeat::Off) => media::Repeat::All,
                Some(media::Repeat::All) => media::Repeat::One,
                _ => media::Repeat::Off,
            };
            mind.more.repeat = Some(next);
            really(spot, move || if !media::repeat(of, next) { post(WM_MEDIA) });
        }
        _ if fake || trial => eprintln!("would do: {spot:?}"),
        Spot::Player | Spot::Bring => {
            if let Some(player) = mind.state.media.as_ref().map(|track| track.app.clone()) {
                apps.bring(&player);
            }
        }
        Spot::Previous => _ = std::thread::spawn(move || media::previous(of)),
        Spot::Play => _ = std::thread::spawn(move || media::play_pause(of)),
        Spot::Next => _ = std::thread::spawn(move || media::next(of)),
        // (What it shows is another once its app says so.)
        Spot::Own => mind.own.iter().for_each(|(window, own)| buttons::press(*window, own.id)),
        _ => {}
    }
}

/// What is playing goes on from there, in its player and in what we show of it.
fn seek(there: Played, mind: &mut Mind, fake: bool, trial: bool) {
    if fake || trial {
        eprintln!("would do: {:?} to {}", Spot::Seek, played::figures(there.at));
    } else {
        let of = mind.source();
        std::thread::spawn(move || {
            if !media::seek(of, there.at) {
                post(WM_MEDIA);
            }
        });
    }
    // (In a trial over what really plays, it goes back to where that is.)
    if fake || !trial {
        mind.played = Some(there);
    }
}

/// The Start menu opens on that bar, of the kind the user chose, once `start_asked` says so.
fn start_menu(bar: &mut Bar, engine: &Engine, painter: &Painter, start: &mut Start, pins: &State, mind: &mut Mind, icons: &mut Icons) -> Result<()> {
    start.on_bar(pins);
    if bar.start_in_pill() { home(bar, engine, painter, start, pins, mind, icons) } else { bar.start(engine, painter, start, &pins.start_buttons()) }
}

/// The keyboard is that window's.
fn keyboard(h: HWND) {
    unsafe {
        _ = SetForegroundWindow(h);
        _ = SetFocus(Some(h));
        if GetForegroundWindow() != h {
            keys::insist(h);
        }
    }
}

/// The Start menu was asked for on bar `i`: whatever is out on any goes, for it to open (true); or, open there
/// already, it goes itself. (`WM_KEYBOARD` gives it the keyboard.)
fn start_asked(bars: &mut [Bar], i: usize, opened: &mut Option<(HWND, HWND)>) -> Result<bool> {
    if bars[i].starting() {
        return start_away(bars, i, opened, true).map(|_| false);
    }
    clear(bars, i, opened)?;
    Ok(true)
}

/// Whatever is out on any bar goes, for something of bar `i` that takes the keyboard, and whoever had it is remembered.
fn clear(bars: &mut [Bar], i: usize, opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    let before = match opened.take() {
        Some((of, before)) => {
            if let Some(bar) = bars.iter_mut().find(|b| b.screen.input() == of) {
                bar.open(None)?;
            }
            before
        }
        None => unsafe { GetForegroundWindow() },
    };
    *opened = Some((bars[i].screen.input(), before));
    Ok(())
}

/// The Start menu goes, or the drawer, and the keyboard back to who had it if it is to be given back.
fn start_away(bars: &mut [Bar], i: usize, opened: &mut Option<(HWND, HWND)>, back: bool) -> Result<()> {
    bars[i].open(None)?;
    if let Some((of, before)) = opened.take().filter(|_| back) {
        // (Only if it is ours to give: another program may have taken it.)
        unsafe {
            if GetForegroundWindow() == of {
                _ = SetForegroundWindow(before);
            }
        }
    }
    Ok(())
}

/// What was pressed of the passwords on bar `i`, or chosen in the menu of one.
fn vault_does(bars: &mut [Bar], i: usize, act: vault_view::Act, vaults: &mut dyn vault_view::Holds, opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    match bars[i].vault_does(act, vaults) {
        vault_view::Asked::Nothing => {}
        vault_view::Asked::Page(page) => really(act, move || wins::launch(&page)),
        vault_view::Asked::Web(page) => {
            start_away(bars, i, opened, false)?;
            really(act, move || wins::launch(&page));
        }
    }
    bars[i].vaults(vaults);
    Ok(())
}

/// What the Start menu on bar `i` asked for, done; or only said, in a trial. It goes with any of it.
fn start_does(bars: &mut [Bar], i: usize, start: &mut Start, opened: &mut Option<(HWND, HWND)>, ask: Ask, trial: bool) -> Result<()> {
    match &ask {
        Ask::Close | Ask::Keep(..) => {} // (that one, `start_keep`)
        Ask::Start(key) if start.leads(key, bars[i].screen.rect) => {} // (see where `led` is asked)
        Ask::File(_) if trial => eprintln!("would open a file"), // (which one is nobody's business)
        Ask::With(what, _) if trial => eprintln!("would do with a file: {what:?}"),
        _ if trial => eprintln!("would do: {ask:?}"),
        Ask::Start(key) => start.start(key, bars[i].start_text()),
        // The only place where anything is asked for as administrator: from the user's own key or click, and Windows asks
        // them. (Not written down as started: they may say no, and nobody tells us.)
        Ask::Elevate(key) => programs::elevate(key, bars[i].screen.input().0 as isize),
        Ask::Place(key) => programs::show_place(key),
        Ask::Empty => programs::empty_bin(bars[i].screen.input().0 as isize),
        Ask::Account => wins::launch("ms-settings:yourinfo"),
        Ask::Open(what) => wins::launch(what),
        Ask::File(path) => recent::open(path),
        Ask::With(what, path) => match what {
            Do::Elevate => programs::elevate(path, bars[i].screen.input().0 as isize),
            Do::With => programs::open_with(path),
            Do::Place => programs::show_file(path),
            Do::Details => programs::details(path),
            // (Nothing opens: whoever copies one may want another, so the menu stays as it is.)
            Do::Copy | Do::CopyPath => {
                let (whole, path) = (*what == Do::Copy, path.clone());
                std::thread::spawn(move || if whole { clipboard::copy_file(&path) } else { clipboard::copy(&format!("\"{path}\"")) });
            }
            _ => {}
        },
        Ask::Power(action) => {
            let action = *action;
            std::thread::spawn(move || power::run(action));
        }
    }
    if let Ask::With(Do::Copy | Do::CopyPath, _) = ask {
        return Ok(());
    }
    // What starts comes to the front by itself, which Windows allows it while we are there: the window
    // that was in front is not brought back before it.
    start_away(bars, i, opened, !matches!(ask, Ask::Start(_) | Ask::Elevate(_) | Ask::Place(_) | Ask::Empty | Ask::Account | Ask::Open(_) | Ask::File(_) | Ask::With(..)))
}

/// The bar is one that Windows had: flat, and with a Start menu of its own whatever that option says.
fn is_flat(chosen: &Settings) -> bool {
    chosen.look.flat()
}

/// A bar on every monitor there is now, showing what there is to show.
fn look(chosen: &Settings) -> Look {
    if chosen.islands_glass == settings::Glass::Liquid { Look::Liquid } else { Look::Glass }
}

/// A bar for each monitor that is to have one. Those in `kept` whose monitor is as it was stay as
/// they are, with whatever they show, unless they were told to leave; the rest of `kept` goes.
fn build(engine: &Engine, painter: &Painter, sound: &Sound, lift: f32, chosen: &Settings, icons: &mut Icons, apps: &mut Apps, pins: &State, time: &str, says: &Face, cover: Option<&Arc<Icon>>, mut kept: Vec<Bar>) -> Result<Vec<Bar>> {
    let mut bars = Vec::new();
    // (What is hooked goes on as it is with its monitor. `hooks::settle` says if it is still wanted.)
    let mut tabs = kept.split_off(hooks::whole(&kept));
    // (The main monitor is the one whose corner is the desktop's.)
    let wanted = |s: &Screen| {
        let main = s.rect.left == 0 && s.rect.top == 0;
        if NOT_MAIN.load(Relaxed) { !main } else { chosen.screens == settings::Screens::All || main }
    };
    // (macOS' look has two on each: see `lumbak_core::mac`.)
    let own = lumbak_core::mac::worn(chosen);
    let mut screens: Vec<(Screen, &Settings)> = Vec::new();
    for own in &own {
        screens.extend(Screen::all(engine, Some(input))?.into_iter().filter(wanted).map(|screen| (screen, own)));
    }
    apps.bars = screens.iter().map(|(s, _)| s.input().0 as isize).collect();
    BAR.store(0, Relaxed);
    if std::mem::take(&mut apps.coming) {
        apps.refold(pins); // (the bar that something was over may go: it will be heard of again)
    }
    let places = wins::places();
    for (i, (mut screen, own)) in screens.into_iter().enumerate() {
        screen.edge = own.edge();
        screen.id = places.iter().find(|p| (p.at.left, p.at.top) == (screen.rect.left, screen.rect.top)).map(|p| p.id.clone()).unwrap_or_default();
        if let Some(n) = kept.iter().position(|b| b.screen.rect == screen.rect && b.screen.scale == screen.scale && b.mac_strip() == own.strip && b.suits(chosen)) {
            let mut bar = kept.swap_remove(n);
            bar.screen.place();
            bar.screen.id = std::mem::take(&mut screen.id);
            apps.bars[i] = bar.screen.input().0 as isize; // (the new windows go)
            apps.share(pins);
            bar.show(painter, icons, apps.on(i), apps.front)?;
            bars.push(bar);
            continue;
        }
        let mut bar = Bar::new(engine, painter, sound, screen, lift, own)?;
        bar.set(chosen)?;
        bar.born(chosen.hide_automatically, chosen.hide_only_covered);
        bar.look(look(chosen))?;
        bar.tell(time)?;
        apps.share(pins); // (it has its room by now)
        bar.show(painter, icons, apps.on(i), apps.front)?;
        bar.say(says, icons, cover)?;
        bar.drops = drops::accept(&bar.screen);
        bars.push(bar);
    }
    BAR.store(bars.first().map_or(0, |bar| bar.screen.input().0 as isize), Relaxed);
    tabs.retain(|tab| !tab.is_over() && bars.iter().any(|bar: &Bar| bar.beside_bar(tab)));
    tabs.iter().for_each(|tab| tab.screen.place());
    bars.extend(tabs);
    Ok(bars)
}

/// A loop that no longer answers is a taskbar that nobody has, and nobody else would say so: it ends as if it had fallen, and the
/// guard starts another. (From the thread of its own, which is all that still runs then.)
fn watchdog() {
    _ = std::thread::Builder::new().name("watchdog".into()).spawn(|| {
        let mut missed = 0;
        while missed < 4 {
            std::thread::sleep(Duration::from_secs(20));
            let bar = HWND(BAR.load(Relaxed) as _);
            let answers = || unsafe { SendMessageTimeoutW(bar, WM_NULL, WPARAM(0), LPARAM(0), SMTO_NORMAL, 10_000, None) }.0 != 0;
            missed = if !unsafe { IsWindow(Some(bar)) }.as_bool() || answers() { 0 } else { missed + 1 };
        }
        eprintln!("lumbak: the loop has not answered for two minutes");
        give_back();
        std::process::exit(taskbar::FELL as i32);
    });
}

/// A bar's strip, for the `taskbar` thread: its window, its monitor, the edge it is at, and how deep.
type Strip = (isize, RECT, Edge, i32);

/// What is hooked at the edge that faces the bar's is on a bar too from now on, or no longer.
fn far(on: bool, chosen: &mut Settings, keep: Option<&std::path::Path>, bars: &mut [Bar], sheet: &mut Option<bar::Sheet>, painter: &Painter) -> Result<()> {
    chosen.far_bar = on;
    if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| chosen.save(dir))) {
        eprintln!("lumbak: the settings weren't saved: {e}");
    }
    bars.iter_mut().try_for_each(|bar| bar.set(chosen))?;
    sheet.as_mut().map_or(Ok(()), |open| open.tell(painter, chosen))
}

fn strips(bars: &[Bar]) -> Vec<Strip> {
    // (What is hooked is over the windows, and keeps nothing from them, unless it is on a bar.)
    bars.iter().filter(|b| b.tab_edge().is_none_or(|(_, whole)| whole)).map(|b| (b.screen.input().0 as isize, b.screen.rect, b.screen.edge, b.thickness())).collect()
}

fn reserve(strips: Vec<Strip>) {
    for (bar, monitor, edge, deep) in strips {
        taskbar::reserve(HWND(bar as _), monitor, edge, deep);
    }
}

/// Starting with Windows follows its option: the task at log on is made (for this file, wherever it is now) or
/// taken away. Off this thread: it talks to a service.
fn with_windows(on: bool) {
    std::thread::spawn(move || {
        if let Err(e) = std::env::current_exe().map_err(|e| e.to_string()).and_then(|exe| autostart::set(&exe, on).map_err(|e| e.to_string())) {
            eprintln!("lumbak: starting with Windows stays as it was: {e}");
        }
    });
}

/// Hide Windows' taskbar and take its place, or what isn't ours of it yet: the strips and the tray. On the `taskbar` thread. With
/// no Explorer (at sign-in) nothing is taken, and it is tried again when Explorer says it is there, and each minute.
fn take_over(dir: &std::path::Path, strips: Vec<Strip>) {
    // No guard, no hiding: nothing is taken that might not be given back.
    if TAKEN.get().is_none() {
        if let Err(e) = taskbar::spawn_guard(dir) {
            return eprintln!("lumbak: no guard, Windows' taskbar stays: {e}");
        }
        guarded(dir);
    }
    if !HIDDEN.load(Relaxed) {
        if let Err(e) = taskbar::hide(dir) {
            return eprintln!("lumbak: Windows' taskbar stays for now: {e}");
        }
        HIDDEN.store(true, Relaxed);
        reserve(strips);
        calls::on_change(|| post(WM_CALLS));
    }
    if !tray::start(dir, tray_changed) {
        eprintln!("lumbak: the tray stays with Windows");
    }
}

/// There is a guard: only now is there something to give back on the way out.
fn guarded(dir: &std::path::Path) {
    _ = TAKEN.set(dir.into());
    // Whoever looks for Explorer's taskbar must not find our tray's window instead.
    taskbar::set_bypass(tray::bypass);
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1));
    // What is made up for trying the program isn't in the one that ships (`build.rs`), and a constant is what leaves it out.
    macro_rules! fake { ($flag:literal) => { cfg!(trials) && has($flag) } }
    macro_rules! faked { ($flag:literal) => { if cfg!(trials) { after($flag) } else { None } } }
    if !cfg!(trials) && args.iter().any(|a| a.starts_with("--fake-")) {
        eprintln!("lumbak: what is made up is only in the builds for trying it (cargo build --profile quick)");
        return Ok(());
    }
    let alive = fake!("--fake-lumbi-alive");
    let (job, converses) = (fake!("--fake-lumbi-job"), fake!("--fake-lumbi-live"));
    let demo = fake!("--fake-lumbi") || alive || job || converses;
    if demo && after("--data").is_none_or(|p| p.starts_with("--") || p.is_empty()) {
        eprintln!("--fake-lumbi needs a --data folder");
        return Ok(());
    }
    let quit_after = after("--quit-after").and_then(|s| s.parse::<f32>().ok()).or(demo.then_some(lumbi::TRIAL));
    // Ours, not v1's `%APPDATA%\lumbak`.
    let data = after("--data").map(PathBuf::from).unwrap_or_else(lumbak_core::store::default_dir);
    lumbak_platform::here::keep_in(&data);
    if has("--restore") {
        banners::restore(&data);
        taskbar::restore(&data);
        return Ok(());
    }
    if let Some(folder) = faked!("--fake-update") {
        // (The channel of the settings only when they are a trial's: the user's are not looked at.)
        let channel = if has("--data") { Settings::load(&data).update_channel } else { settings::Channel::default() };
        std::process::exit(!update::rehearse(std::path::Path::new(folder), channel) as i32);
    }
    // (A made-up run is a trial: nothing real is reached.)
    let (take, trial) = (has("--take"), has("--trial") || args.iter().any(|a| a.starts_with("--fake-")));
    let no_data = after("--data").is_none_or(|path| path.is_empty() || path.starts_with("--"));
    if fake!("--fake-moved") && no_data {
        eprintln!("--fake-moved needs a --data folder: that it was seen is written down");
        return Ok(());
    }
    if fake!("--fake-welcome") && no_data {
        eprintln!("--fake-welcome needs a --data folder: what is chosen in the tour is written down");
        return Ok(());
    }
    own::begin(fake!("--fake-own"));
    // Alt+Tab is taken only by the copy that is the taskbar, and never by a trial, whatever the settings say.
    let real = take && !trial;
    // The copy installed as the taskbar: one somewhere else, with data of its own, or built for trying, is not it. Only that one
    // starts with Windows, updates itself, and asks what to do with what the old lumbak left.
    let placed = real && !has("--data") && !cfg!(debug_assertions) && lumbak_platform::install::roots().is_ok_and(|roots| lumbak_platform::install::in_place(&roots));
    let migrating = has("--migrate");
    // One at a time (the handle lives as long as the process), but for those that are not the taskbar and have a folder of their
    // own: several of those may run beside each other and beside the real one. (And for only telling what a migration
    // would do: that writes nothing. One that does write waits for the bar to be closed, which has it all in its memory.)
    if (real || !has("--data")) && !(migrating && trial) && (unsafe { CreateMutexW(None, false, &lumbak_platform::install::only_one()) }.is_err() || unsafe { GetLastError() } == ERROR_ALREADY_EXISTS) {
        eprintln!("lumbak: already running");
        if migrating {
            std::process::exit(1);
        }
        return Ok(());
    }
    if migrating {
        std::process::exit(!migrate::main(after("--from").map(PathBuf::from), &data, has("--over"), trial) as i32);
    }
    unsafe { _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    // First of all, for whatever may fail from here on: the guard starts another. (Aside: starting a process takes a while.)
    let guard = take.then(|| {
        let dir = data.clone();
        std::thread::spawn(move || taskbar::spawn_guard(&dir))
    });

    // With `--timing`, where the start's time goes: each part as it is done.
    let timing = has("--timing");
    let mark = |what: &str| {
        if timing {
            eprintln!("start: {what} at {:.1} ms", since_start());
        }
    };
    if timing {
        eprintln!("start: handed over by Windows at {:.1} ms", ENTERED.get().copied().unwrap_or_default());
    }
    mark("begun");
    wins::warm();
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    let sound = Sound::new(&painter)?;
    mark("the engine and the painter");
    // Beside the real taskbar it floats above it; as the taskbar it sits at the edge.
    // Beside the real taskbar it floats over it; `--lift <px>` puts a trial somewhere else.
    NOT_MAIN.store(trial && has("--not-main"), Relaxed);
    let lift = if take { bar::MARGIN } else { after("--lift").and_then(|s| s.parse().ok()).unwrap_or(96.0) };
    let mut icons = Icons::new();
    let mut start = Start::new(data.clone(), [|| post(WM_START_READ), || post(WM_START_ICON)], has("--timing"));
    let mut apps = Apps::default();
    let mut pins = State::load(&data);
    if (fake!("--fake-arrange") || fake!("--fake-drop") || fake!("--fake-icons") || fake!("--fake-monitors")) && pins.pins.is_empty() {
        pins.pins = made_up_pins();
    }
    // (On a folder with no pins, some that every Windows has: only in the menu, not on the bar.)
    if (fake!("--fake-start") || fake!("--fake-start-options") || fake!("--fake-blocks")) && pins.start_pins().is_empty() {
        pins.start = Some(made_up_pins());
    }
    if fake!("--fake-folders") {
        pins = State { pins: made_up_pins(), ..State::default() };
    }
    // What Start's pins are called, known by the time it first opens: the shell takes a while to say.
    let named = pins.start_pins();
    std::thread::spawn(move || named.iter().for_each(|app| _ = wins::name(app, None)));
    bar::flyout::UNFOLDED.store(pins.tiles_unfolded, Relaxed);
    bar::HOOKS_LEARNT.set(pins.hooks_learnt);
    bar::joined::FOLDED.store(pins.calendar_folded, Relaxed);
    // The welcome tour comes by itself only where lumbak is the taskbar: never in a trial, nor beside Windows' own.
    let tour = fake!("--fake-welcome") || real && pins.wants_tour(Settings::are_there(&data));
    // And before it what to bring from the old lumbak, if there was one: at every start until it is answered. Only the installed one asks,
    // for the old settings are deleted with the answer.
    // What the settings file says. ponytail: only what their sheet offers is read (the glass, the
    // load's pill, the monitors, hiding); the rest of `Settings` as each thing comes to be.
    // (After a fall they may not be the user's: what made it fall is undone.)
    let keep = (!trial || has("--data")).then_some(&*data);
    let (mut chosen, undone) = keep.map_or_else(|| (Settings::load(&data), None), |data| proof::begin(data, taskbar::falls()));
    painter.write_with(chosen.font == settings::Font::Inter);
    let mut proof = proof::Proof::new(keep);
    let mut rested = None::<Instant>;
    if demo && !chosen.has(Widget::Lumbi) { chosen.widgets.push(Widget::Lumbi); }
    lang::choose(chosen.language);
    lang::count(chosen.hours);
    if let Some(undone) = undone {
        proof::tell(undone, trial);
    }
    let old = if fake!("--fake-moved") { Some((Old::default(), bar::moved::made_up())) } else if placed && !pins.moved { found(&chosen) } else { None };
    // What is new, to who had another version before: to who is new here, or comes from the old lumbak, all of it is.
    let mut news = fake!("--fake-news") || placed && !tour && old.is_none() && bar::latest::due(&pins);
    if tour || old.is_some() {
        bar::latest::told(&mut pins); // (written with their own answer)
    }
    if !chosen.start_windows {
        pins.windows.clear();
    }
    accent::tell(&painter, &chosen, true)?;
    if placed {
        with_windows(chosen.start_with_windows);
    }
    let side = fake!("--fake-side");
    let too_wide = side || fake!("--fake-overflow");
    if too_wide {
        overflow::begin(&mut chosen, side);
    }
    if fake!("--fake-calls") {
        fake_calls::begin();
    }
    // (A trial with no folder of its own draws and writes nothing.)
    bar::own_icons::begin(&mut pins, &chosen, (trial && has("--data")).then_some(&*data), (!trial || has("--data")).then_some(&*data), fake!("--fake-icons"));
    start.look_in(&chosen.search);
    let fake_switch = fake!("--fake-switch");
    let fake_run = [("--fake-switch-docked", fake_switch::Run::Docked), ("--fake-switch-carousel", fake_switch::Run::Carousel), ("--fake-switch-pace", fake_switch::Run::Pace), ("--fake-switch-options", fake_switch::Run::Options)].into_iter().find(|(flag, _)| has(flag)).map(|(_, run)| run);
    if (fake_switch || fake_run.is_some()) && chosen.alt_tab == settings::AltTab::Windows {
        chosen.alt_tab = settings::AltTab::Pictures;
    }
    let mut updater = update::Updater::new(placed, &data, &pins);
    let mut switcher = switch::Switcher::new(trial, has("--timing"));
    let mut view = switch::view::TaskView::new(trial, has("--timing"));
    let mut charms = switch::charms::Charms::new(trial);
    let mut pull = pull::Pull::new(trial, has("--timing"));
    mark("settings, state, icons of the user's, updater, switcher");

    MAIN.store(unsafe { GetCurrentThreadId() }, Relaxed);
    wins::watch(wins_changed);
    fullscreen::watch(|| post(WM_FULL));
    fullscreen::watch_order(|| {
        if !ORDER.swap(true, Relaxed) {
            post(WM_ORDER);
        }
    });
    mark("the windows' and fullscreen's watch");
    // ponytail: the first list takes ~40 ms, nearly all of it the Apps folder's first answer (`wins::warm` has it half
    // done by now). The whole list on a worker thread if the start ever needs those too.
    apps.look(&pins, &chosen);
    mark("the apps there are");
    let (time, next) = bar_clock(&chosen);
    // What the pill chooses from, the sound as last heard (for the wheel), the notifications held
    // (none known before the first read) and the picture of what is playing.
    let mut mind = Mind::new();
    mind.float = float::Float::new(pins.float.clone());
    mind.pinned = pinned::Pinned::new(pins.vault.clone());
    mind.todo_in = (!trial || has("--data")).then(|| data.clone());
    mind.todo = mind.todo_in.as_deref().map(Todo::load).unwrap_or_default();
    desk::begin(mind.todo_in.clone());
    plan::begin(mind.todo_in.clone());
    plan::with(|plan| plan.todo = mind.todo.things.clone());
    if fake!("--fake-blocks") {
        mind.todo = Todo::default();
        blocks::THINGS.iter().for_each(|text| _ = mind.todo.add(text));
    }
    mind.state.hour = unsafe { GetLocalTime() }.wHour as u8;
    let mut heard = None::<status::Sound>;
    let mut bars = build(&engine, &painter, &sound, lift, &chosen, &mut icons, &mut apps, &pins, &time, &pill::face(&mind.state, Instant::now()), None, Vec::new())?;
    mark("the bars built");
    if let (true, Some(bar)) = (fake!("--fake-tray") || side, bars.first()) {
        signs::fake(bar.screen.input());
    }
    // The tray's icons as shown.
    let mut tray_keys = signs::sign(&mut bars, &painter, &SYSTEM.lock().unwrap().0, &mut pins)?;
    switcher.prepare(&chosen, &apps.all, &bars, &mut icons);
    icons.fetch(icons_came);
    mark("the tray's signs, the switcher ready, icons asked for");
    let (songs, previews, player_plays) = (fake!("--fake-songs"), fake!("--fake-previews"), fake!("--fake-player") || fake!("--fake-float"));
    let flyouts_play = fake!("--fake-flyouts");
    let (messages_play, stacks_play) = (fake!("--fake-messages"), fake!("--fake-stacks"));
    let (pill_play, resume_play) = (fake!("--fake-pill") || fake!("--fake-note-pace") || messages_play || stacks_play || fake!("--fake-fullscreen-notice"), fake!("--fake-resume"));
    let (admin_play, update_play) = (fake!("--fake-admin"), fake!("--fake-new-version"));
    let fake = fake!("--fake-notes") || songs || flyouts_play || player_plays || pill_play || resume_play || admin_play;
    let accents_play = fake!("--fake-accent");
    let blocks_play = fake!("--fake-blocks");
    let joined_play = fake!("--fake-joined");
    let made_up = joined_play || fake!("--fake-quick") || flyouts_play || accents_play || side || blocks_play || update_play;
    // Whether Windows' banners were to be off when last looked at (see `hush`).
    let mut hushed = None;
    TRIAL.store(trial || stacks_play, Relaxed);
    let mut again = resume::Again::new((!trial || has("--data")).then_some(&*data), resume_play);
    again.want(&chosen, &mut mind.state);
    resume::saw(&apps.all);
    again.begin();
    _ = lyrics::KEPT.set(data.join("lyrics"));
    let (mut system, mut noted, mut playing) = (Source::new(if made_up { || {} } else { read_status }), Source::new(if songs || flyouts_play || side || blocks_play || player_plays || fake!("--fake-panels") { || {} } else if messages_play { fake_messages::begin } else if stacks_play { fake_stacks::begin } else if fake!("--fake-fullscreen-notice") { fake_full::begin } else if fake!("--fake-note-pace") { fake_pill::pace } else if pill_play { fake_pill::begin } else if resume_play { resume::pretend } else if admin_play { admin::pretend } else if fake { pretend } else { read_notes }), Source::new(if songs { songs::pretend } else if fake!("--fake-float") { fake_float::pretend } else if player_plays { fake_player::pretend } else if fake || previews || too_wide || blocks_play || fake!("--fake-panels") { || {} } else { read_media }));
    let mut cards = cards::Cards::new(trial, fake, previews, has("--timing"));
    let mut shortcuts = shortcuts::Shortcuts::new(real);
    let mut turned = turned::Turned::new(trial);
    mark("the readers and the cards");
    // What the quick settings show, whether their foot offers the ways of leaving, and their reader.
    let (mut tuned, mut leaving, mut tuning) = (Tuned::default(), false, Source::idle(if made_up { || {} } else { read_tuned }));
    // (The user's accounts and devices are looked at only by a copy that isn't being tried in any way.)
    let own_plans = !trial && !args.iter().any(|a| a.starts_with("--fake"));
    if own_plans {
        lumbak_platform::ai::keeps_in(&data);
    }
    let mut ais = ai::Ais::watch(&mut chosen, own_plans, fake!("--fake-ai"), |step| unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_AI, WPARAM(step), LPARAM(0)) });
    let mut mails = mail::Mail::watch(&mut chosen, own_plans, fake!("--fake-mail"), |step| unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_MAIL, WPARAM(step), LPARAM(0)) });
    if own_plans {
        mails.remembers(&pins.mail_marks);
    }
    let mut mail_seen = mail_view::Seen::default();
    let mut vaults: Box<dyn vault_view::Holds> = if fake!("--fake-vault") { Box::new(fake_vault::Fake::begin(faked!("--fake-vault").map_or("", |how| how))) } else { Box::new(vaults::Vaults::watch(Real::of(&args), &data, chosen.vault_lock, || post(WM_VAULT))) };
    let mut vault_seen = vault_view::Seen::new(&pins.vault_make);
    let mut devices = devices::Devices::watch(&mut chosen, own_plans, fake!("--fake-devices"), |step| unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_DEVICES, WPARAM(step), LPARAM(0)) });
    let mut talks = talk::Talks::watch(&mut chosen, &pins, own_plans, fake!("--fake-talk"), |step| unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_PLAY_TALK, WPARAM(step), LPARAM(0)) });
    let load_came = |step| unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_LOAD, WPARAM(step), LPARAM(0)) };
    let mut loads = if too_wide || blocks_play { load::Loads::made_up(load_came) } else { load::Loads::watch(&mut chosen, fake!("--fake-load"), load_came)? };
    if let Err(e) = awake::watch(|| {
        vaults::windows();
        post(WM_AWAKE)
    }) {
        eprintln!("lumbak: the waves won't stop with the screen off or locked: {e}");
    }
    if has("--timing") {
        eprintln!("start {:.1} ms", since_start());
    }

    // The settings a file brought, until the loop makes them the ones there are.
    let mut carried: Option<Settings> = None;
    let mut administrators = admin::Admin::new((!trial || has("--data")).then(|| data.clone()), placed, trial, admin_play);
    let explorer = Asker::new();
    let mut tray = taskbar::explorer_tray().map(|h| h.0 as isize);
    let mut wanting = wants(&chosen);
    lumbak_compose::move_lightly(chosen.light_motion);
    if real {
        // Win opens our Start menu, and Win and a number is that button. Without the hook they stay Windows'.
        take_keys(wanting);
        keys::switcher(switch::wants(real, &chosen).0, switch_asked);
    }
    if take {
        _ = std::fs::create_dir_all(&data);
        // What the taskbar says has nowhere to go: to a file, the last run's. (A trial is being listened to.)
        // The run before's stays too: if it fell, there is why.
        if !trial {
            _ = std::fs::rename(data.join("last.log"), data.join("before.log"));
        }
        if let (false, Ok(log)) = (trial, std::fs::File::create(data.join("last.log"))) {
            use std::os::windows::io::IntoRawHandle;
            use windows::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};
            _ = unsafe { SetStdHandle(STD_ERROR_HANDLE, windows::Win32::Foundation::HANDLE(log.into_raw_handle())) };
        }
        TASKBAR_CREATED.store(unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }, Relaxed);
        // A panic ends the process: Windows' taskbar goes back first.
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            before(info);
            give_back();
            std::process::exit(101);
        }));
        let (dir, strips) = (data.clone(), strips(&bars));
        explorer.ask(move || {
            if guard.is_some_and(|guard| matches!(guard.join(), Ok(Ok(())))) {
                guarded(&dir);
            }
            take_over(&dir, strips.clone());
            // (Explorer may be busy with its own start.)
            if !HIDDEN.load(Relaxed) || !tray::on() {
                std::thread::sleep(Duration::from_secs(3));
                take_over(&dir, strips);
            }
        });
        if !trial {
            watchdog();
        }
    }

    unsafe {
        // Timers of the thread, told apart by the number Windows gives each. (Others have theirs:
        // `wins` waits for a burst of changes to calm down with one.)
        let quit = quit_after.map_or(0, |s| SetTimer(None, 0, (s * 1000.0) as u32, None));
        let mut minute = SetTimer(None, 0, next, None);
        // Runs while the monitors are changing, and 0 when they aren't. (With no bar no window hears of a monitor that comes: it is
        // looked at again until there is one.)
        let none = |bars: &[Bar]| if bars.is_empty() { SetTimer(None, 0, 2000, None) } else { 0 };
        let mut settling = none(&bars);
        // The previews that are out are pictured again when this ends.
        let mut posing = 0;
        // The settings window, while it is open, and the page last looked at.
        let (mut sheet, mut tab) = (None::<Sheet>, if fake!("--fake-own") { Sheet::PAGES - 1 } else if fake!("--fake-languages") || admin_play || update_play { Sheet::SYSTEM } else { after("--settings").and_then(|n| n.parse().ok()).filter(|n| *n < Sheet::PAGES).unwrap_or(0) });
        // The welcome tour, while it is open; and where: on the main monitor, whose corner is the desktop's.
        let mut welcome = None::<Welcome>;
        let mut opener = opener::Opener::default();
        let main = |bars: &[Bar]| bars.iter().map(|b| b.screen.rect).find(|r| r.left == 0 && r.top == 0).or(bars.first().map(|b| b.screen.rect));
        // The film for who comes from the old lumbak: before the tour, and never both at once.
        let mut scene = None::<Scene>;
        if let (Some((old, lines)), Some(on)) = (old, main(&bars)) {
            Scene::open(&mut scene, &engine, &painter, old, Some(lines), on)?;
            if fake!("--fake-moved") {
                bar::moved::pretend();
            }
        } else if let (true, Some(on)) = (tour, main(&bars)) {
            // (Who is new here finds the bar with what they had pinned on Windows'.)
            if pins.pins.is_empty() {
                bar_pins::ask(trial);
            }
            let started = Instant::now();
            Welcome::open(&mut welcome, &engine, &painter, &chosen, on)?;
            if has("--timing") {
                eprintln!("welcome {:.1} ms", started.elapsed().as_secs_f64() * 1e3);
            }
            if fake!("--fake-welcome") {
                bar::welcome_pretend();
            }
        }
        // What is new in this version: now, on the first monitor with nothing full screen, or as soon as there is one.
        let mut latest = None::<Latest>;
        let free = |bars: &[Bar]| bars.iter().all(|b| fullscreen::monitor(b.screen.rect) == lumbak_core::hide::Monitor::Free);
        let room = |bars: &[Bar]| {
            let free = |on: &RECT| fullscreen::monitor(*on) == lumbak_core::hide::Monitor::Free;
            main(bars).filter(free).or_else(|| bars.iter().map(|b| b.screen.rect).find(free))
        };
        if news && let Some(on) = room(&bars) {
            news = false;
            show_news(&mut latest, &engine, &painter, on, &mut pins, keep)?;
        }
        // The window that has a panel or a menu, and the one that had the keyboard before it.
        let mut far_was: Vec<Strip> = Vec::new();
    let mut opened: Option<(HWND, HWND)> = None;
        let mut lumbi = lumbi::Lumbi::new(own_plans, demo);
        lumbi.keeps_in(mind.todo_in.as_deref());
        if alive { lumbi.pretend(); }
        lumbi.works = job;
        if converses { lumbi.talked(); }
        lumbi.show(&mut bars, &painter, &chosen)?;
        if demo && !alive && let Some(bar) = bars.first_mut() {
            lumbi.open(bar, &painter)?;
            bar.open(Some(lumbi::PANEL))?;
            opened = Some((bar.screen.input(), GetForegroundWindow()));
        }
        // (That was for the box of a card that came by itself.)
        let mut replying = false;
        // The app the menu showing is about, as it was when it was asked for.
        let mut about: Option<wins::Button> = None;
        // Asked for from outside (a shortcut, a trial).
        if let (true, Some(bar)) = (has("--settings") || fake!("--fake-own") || fake!("--fake-languages") || admin_play || update_play, bars.first()) {
            let started = Instant::now();
            Sheet::open(&mut sheet, &engine, &painter, &chosen, bar.screen.rect, tab)?;
            if has("--timing") {
                eprintln!("settings {:.1} ms", started.elapsed().as_secs_f64() * 1e3);
            }
            if let (true, Some(open), Some(first)) = (fake!("--fake-icons") && tab == Sheet::ICONS, &mut sheet, pins.pins.first()) {
                open.pick(&painter, &chosen, first)?;
            }
            let played = [("--fake-load", Widget::Load), ("--fake-ai", Widget::Ai), ("--fake-devices", Widget::Devices), ("--fake-talk", Widget::Talk)].into_iter().find(|(flag, _)| has(flag) && tab == Sheet::WIDGETS);
            if let (true, Some(open)) = (fake!("--fake-quick") && tab == Sheet::CLOCK, &mut sheet) {
                open.quick(&painter, &chosen)?;
            }
            if let (Some((_, widget)), Some(open)) = (played, &mut sheet) {
                open.widget(&painter, &chosen, widget)?;
            }
        }
        // (It doesn't take the keyboard, so nothing puts it away.)
        let start_play = fake!("--fake-start") || fake!("--fake-start-options") || blocks_play;
        if let (true, Some(bar)) = (fake && !songs && !start_play && !pill_play && !resume_play && !admin_play, bars.first_mut().filter(|bar| !flyouts_play || !bar.flat())) {
            home(bar, &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?;
        }
        if joined_play {
            fake_joined::begin();
        }
        if let (true, Some(bar)) = (flyouts_play, bars.first()) {
            bar::flyout::pretend(bar.screen.input(), || post(WM_PLACES), bar.flat(), bar.aero());
        }
        if let (true, Some(bar)) = (made_up && !flyouts_play && !accents_play && !side && !blocks_play && !joined_play && !update_play, bars.first_mut()) {
            quick::play(0, quick::Stage { bar, tuned: &mut tuned, leaving: &mut leaving, chosen: &mut chosen })?;
            tune_one(bar, &painter, heard, &tuned, leaving)?;
            bar.open(Some(Panel::Quick))?;
            opened = Some((bar.screen.input(), GetForegroundWindow())); // (as a click would: a click on its foot puts it away)
            quick::pretend();
        }
        if fake_switch {
            fake_switch::pretend(Takes::new(&chosen), switch_asked, has("--fake-switch-pace"));
        }
        if let Some(run) = fake_run.filter(|_| !fake_switch) {
            fake_switch::options(chosen.clone(), bars.iter().map(|b| b.screen.rect).collect(), run, switch_asked);
        }
        if fake!("--fake-task-view") && trial && !bars.is_empty() {
            fake_task_view::begin(bars.iter().map(|b| (b.screen.input().0 as isize, b.screen.rect)).collect());
        }
        if let (true, Some(bar)) = (fake!("--fake-charms") && trial, bars.first()) {
            fake_task_view::charms(bar.screen.input().0 as isize, bar.screen.rect);
        }
        if let (true, Some(bar)) = (fake!("--fake-windows"), bars.first()) {
            fake_windows::play(bar.screen.input());
        }
        if let (true, Some(bar)) = (previews, bars.first()) {
            fake_windows::previews(bar.screen.input());
        }
        if let (true, Some(bar)) = (fake!("--fake-monitors"), bars.first()) {
            fake_windows::monitors(bar.screen.input());
        }
        if start_play && !bars.is_empty() {
            let i = bar::with_apps(&bars, |_| true);
            if !own_start(&chosen) {
                eprintln!("Start is Windows' own: there is nothing of ours to play");
            } else if start_asked(&mut bars, i, &mut opened)? {
                start_menu(&mut bars[i], &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?;
                // (Windows 10's has a play of its own, after what both have.)
                let bar = bars[i].screen.input().0 as isize;
                let first = move || bar::start_pretend(HWND(bar as _), [|| post(WM_PLACES), || post(WM_START_RAISE)]);
                if blocks_play {
                    blocks::pretend(bars[i].screen.input(), bars[i].screen.scale, has("--wide"));
                } else if !bars[i].flat() && fake!("--fake-start-options") {
                    pretend_start_options(chosen.start_menu);
                } else if !bars[i].pretend_ten(first) {
                    pretend_start(bars[i].screen.input(), bars[i].start_in_pill(), first);
                }
            }
        }
        if let (true, Some(bar)) = (fake!("--fake-arrange"), bars.first()) {
            hand::pretend(bar.screen.input());
        }
        if let (true, Some(bar)) = (fake!("--fake-drop"), bars.first()) {
            drops::pretend(&bar.screen, has("--data").then(|| data.clone()));
        }
        if let (true, true, Some(bar)) = (fake!("--fake-panels"), trial, bars.first()) {
            hand::pace(bar.screen.input(), faked!("--fake-panels").and_then(|n| n.parse().ok()).unwrap_or(1));
        }
        if update_play {
            update::pretend();
        }
        if fake!("--fake-languages") {
            Sheet::pretend_languages();
        }
        if accents_play {
            accent::pretend();
        }
        if fake!("--fake-icons") {
            bar::own_icons::pretend(pins.pins.clone());
        }
        match bars.first() {
            Some(bar) if fake!("--fake-folders") => folders::pretend(bar.screen.input()),
            _ => {}
        }
        if let (true, Some(bar)) = (fake!("--fake-tray"), bars.first()) {
            signs::pretend(bar.screen.input());
        }
        if let (true, Some(bar)) = (fake!("--fake-flat"), bars.first().filter(|bar| bar.flat())) {
            bar::flat::pretend(bar.screen.input(), bar.screen.edge, || post(WM_PLACES));
        }
        if let (true, Some(bar)) = (fake!("--fake-dock"), bars.iter().find(|bar| bar.is_dock())) {
            bar::pretend_dock(bar);
        }
        // The live pictures the pointer asked for (see `ask`), and the timer that waits to show them.
        let (mut wanted, mut waiting) = (None::<(HWND, Option<Hit>)>, 0);
        // The window among the live pictures the pointer is on, the timer before it is shown
        // whole, and whether what was over an icon has just gone.
        let (mut gazed, mut gazing, mut gone) = (None::<isize>, 0, false);
        let mut clicks = signs::Clicks::new();
        // What is dragged onto the bars from other programs.
        let mut dropped = drops::Drops::default();
        // The button went down out of a menu that was over the Start menu: that click only puts the menu away.
        let mut shut = false;
        // And out of a notification's box: on another card, that click is to answer there.
        let mut unboxed = false;
        // The timer of the bars that wait to go or to come (see `settle`).
        let mut hiding = (0, None);
        settle(&mut bars, std::iter::empty(), &mut hiding)?;
        // Whether what sounds is being listened to, for the waves; and what for, but in a trial.
        let mut listening = false;
        let (source, waves) = (if songs || previews || too_wide || pill_play { levels::Source::MadeUp } else { levels::Source::Sound }, !has("--still"));
        let mut m = MSG::default();
        // (What the free player needs of all this.)
        macro_rules! room {
            () => {
                float::Room { engine: &engine, painter: &painter, sound: &sound, bars: &mut bars, icons: &mut icons, apps: &mut apps, opened: &mut opened, fake, trial }
            };
        }
        // (And the passwords, free on the screen.)
        macro_rules! pinned_room {
            () => {
                pinned::Room { engine: &engine, painter: &painter, sound: &sound, bars: &mut bars, mind: &mut mind, vaults: &mut *vaults, opened: &mut opened, heard, tuned: &tuned, trial: trial || fake }
            };
        }
        // What failed is made anew: everything, `afresh`. The bars that went and still have their strip; and when it failed.
        let (mut afresh, mut stale, mut failed) = (false, Vec::<isize>::new(), Vec::<Instant>::new());
        // (To see it: the bars are made again after a while, and that many times it fails.)
        let mut fails = faked!("--fake-fail").and_then(|n| n.parse().ok()).unwrap_or(0);
        if fails > 0 {
            settling = SetTimer(None, 0, 2000, None);
        }
        // (What the start itself no longer needs goes too.)
        let mut resting = SetTimer(None, 0, RESTS, None);
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            // One message. False: that was the last. (A loop of one, for its `continue`s to end it.)
            let begun = timing.then(Instant::now);
            lumbak_core::spring::turn_begins();
            let mut turn = || -> Result<bool> { for () in [()] {
            // (Before the settings, for who opens them meanwhile: what changed in them is there.)
            if news && (sheet.is_some() || m.hwnd.is_invalid() && matches!(m.message, WM_FULL | WM_TIMER))
                && let Some(on) = room(&bars).or_else(|| main(&bars).filter(|_| sheet.is_some()))
            {
                news = false;
                show_news(&mut latest, &engine, &painter, on, &mut pins, keep)?;
            }
            // (With the pointer still it comes once a second, and there is nothing in it for anybody else.)
            if lumbi.beat(&m, &mut bars)? { continue }
            // (What another key of the bar's opens takes the task view's place, and the keyboard is back where it was.)
            if view.shows() && m.hwnd.is_invalid() && matches!(m.message, WM_START | WM_KEY | WM_NOTES_KEY | WM_SWITCH | WM_CHARMS) {
                view.close(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
            }
            if charms.shows() && m.hwnd.is_invalid() && matches!(m.message, WM_START | WM_KEY | WM_NOTES_KEY | WM_SWITCH | WM_VIEW) {
                charms.close(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
            }
            lumbi.message(&m, &apps);
            if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == quit && quit != 0 {
                return Ok(false);
            } else if float::turn(&m, &mut mind, &mut room!())? || pinned::turn(&m, &mut pinned_room!())? {
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == settling && settling != 0 {
                // The monitors are what they will be: new windows and bars for them, in place of the old.
                _ = KillTimer(None, settling);
                settling = 0;
                pull.end(&mut bars)?;
                switcher.close(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                view.cut(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                charms.cut(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                stale.extend(bars.iter().map(|b| b.screen.input().0 as isize));
                icons.arrived();
                // Windows may take the painting device away with a monitor.
                let lost = painter.lost() || afresh;
                if lost {
                    painter.renew()?;
                }
                // The bars whose monitor is as it was are not made again (the settings asked for others,
                // or a game changed the mode and put it back): what they show doesn't blink, they are as
                // out of the way as they were, and nothing maximised is resized twice for their strips.
                let kept = if lost { Vec::new() } else { std::mem::take(&mut bars) };
                if fails > 0 {
                    fails -= 1;
                    drop(kept);
                    return Err(windows::Win32::Foundation::E_FAIL.into());
                }
                bars = build(&engine, &painter, &sound, lift, &chosen, &mut icons, &mut apps, &pins, &bar_clock(&chosen).0, &pill::face(&mind.state, Instant::now()), mind.cover.as_ref(), kept)?;
                ais.show(&chosen, &mut bars, &painter)?;
                devices.came(0, &mut chosen, &mut bars, &painter)?;
                post(WM_TALK);
                tray_keys = signs::sign(&mut bars, &painter, &SYSTEM.lock().unwrap().0, &mut pins)?;
                mind.speak(&painter, &mut bars, &mut icons)?; // (whether there are notifications, for a new bar's button)
                stale.retain(|h| !bars.iter().any(|b| b.screen.input().0 as isize == *h));
                bars.iter_mut().for_each(Bar::check);
                float::moved(lost, &mut mind, &mut room!())?;
                pinned::moved(lost, &mut pinned_room!())?;
                if opened.is_some_and(|(of, _)| !bars.iter().any(|b| b.screen.input() == of)) {
                    opened = None;
                }
                let old = std::mem::take(&mut stale);
                if take {
                    let strips = strips(&bars);
                    explorer.ask(move || {
                        old.into_iter().for_each(|h| taskbar::unreserve(HWND(h as _)));
                        reserve(strips);
                        taskbar::end_display_change();
                    });
                }
                if let (true, Some(sheet)) = (lost, &mut sheet) {
                    sheet.renew(&painter, &chosen)?;
                }
                if let (true, Some(open)) = (lost, &mut welcome) {
                    open.renew(&painter, &chosen)?;
                }
                if let (true, Some(open)) = (lost, &mut scene) {
                    open.renew(&painter)?;
                }
                if let (true, Some(open)) = (lost, &mut latest) {
                    open.renew(&painter)?;
                }
                afresh = false;
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == hiding.0 && hiding.0 != 0 {
                // A bar has waited to go or to come: is it still so?
                _ = KillTimer(None, hiding.0);
                hiding = (0, None);
                bars.iter_mut().chain(mind.free_mut()).for_each(Bar::check);
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == clicks.waits && clicks.waits != 0 {
                clicks.lapse(&mut bars, &mut opened)?;
            } else if m.hwnd.is_invalid() && m.message == WM_ORDER {
                ORDER.store(false, Relaxed);
                bars.iter().chain(mind.float.bar()).chain(mind.pinned.bar()).for_each(|b| b.screen.still_over());
            } else if m.hwnd.is_invalid() && m.message == WM_FULL {
                bars.iter_mut().chain(mind.free_mut()).for_each(Bar::check);
                bars.iter().chain(mind.float.bar()).chain(mind.pinned.bar()).for_each(|b| b.screen.keep_over());
                // The same notice is all that tells of a window that went to another monitor.
                if chosen.apps_by_monitor {
                    wins_changed();
                }
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == bar::TIDY.load(Relaxed) && m.wParam.0 != 0 {
                // What left the bars has faded by now.
                _ = KillTimer(None, bar::TIDY.swap(0, Relaxed));
                bars.iter_mut().chain(mind.free_mut()).for_each(Bar::tidy);
                sheet.iter_mut().for_each(Sheet::tidy);
                welcome.iter_mut().for_each(Welcome::tidy);
                latest.iter_mut().for_each(Latest::tidy);
                if !bars.iter().any(Bar::starting) {
                    start.rest();
                }
                resting = SetTimer(None, resting, RESTS, None);
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == resting && resting != 0 {
                // Nothing has left for a while. With something still open, it is when that leaves.
                _ = KillTimer(None, resting);
                resting = 0;
                if opened.is_none() && !view.shows() && !charms.shows() && sheet.is_none() && welcome.is_none() && scene.is_none() && latest.is_none() {
                    let (begun, was) = (Instant::now(), timing.then(lumbak_platform::memory::heaps_have));
                    painter.rest();
                    let painted = begun.elapsed();
                    lumbak_platform::memory::give_back();
                    if chosen.light_motion {
                        lumbak_platform::memory::rest();
                    }
                    if let Some(was) = was {
                        eprintln!("rest: heaps {was:.1?} MB used and given, then {:.1?}, in {:.1} and {:.1} ms", lumbak_platform::memory::heaps_have(), painted.as_secs_f64() * 1e3, (begun.elapsed() - painted).as_secs_f64() * 1e3);
                    }
                }
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == minute {
                // Once a minute, on the minute (or once a second, with the seconds): the only thing that runs by itself.
                let (time, next) = bar_clock(&chosen);
                _ = KillTimer(None, minute);
                minute = SetTimer(None, 0, next, None);
                own::minute();
                ais.tick();
                mails.tick();
                for bar in &mut bars {
                    bar.tell(&time)?;
                    bar.notes_again(&painter)?; // (what is "now" there isn't any more)
                }
                // A note has something to remind of.
                if let Some((title, text)) = desk::minute() {
                    mind.state.note(ours(title, text), Instant::now());
                    MessageBeep(0x40 /* MB_ICONASTERISK */);
                }
                mind.speak(&painter, &mut bars, &mut icons)?; // the greeting follows the hour
                // A new version takes its place when nothing would be cut short: no panel, menu nor settings open, no
                // timer of the pill's (it is only in memory), and nothing full screen on any monitor with a bar.
                let quiet = || opened.is_none() && sheet.is_none() && welcome.is_none() && scene.is_none() && latest.is_none() && mind.state.timer.is_none() && free(&bars);
                if updater.tick(&chosen, &mut pins, quiet) {
                    if admin::in_dialog(&chosen) { update::offer() } else { mind.state.update = Some(Instant::now() + update::ASKS) }
                    mind.speak(&painter, &mut bars, &mut icons)?;
                }
                proof.tick();
                // (They take some of it back little by little.)
                if take && chosen.rest_windows && own_start(&chosen) && rested.is_none_or(|at| at.elapsed() > Duration::from_secs(900)) {
                    rested = Some(Instant::now());
                    std::thread::spawn(lumbak_platform::rest::windows_start);
                }
                if take && (!HIDDEN.load(Relaxed) || !tray::on()) {
                    let (dir, strips) = (data.clone(), strips(&bars));
                    explorer.ask(move || take_over(&dir, strips));
                }
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && desk::ticks(m.wParam.0) {
                bars.iter_mut().try_for_each(|bar| bar.notes_again(&painter))?;
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && cards.rests(m.wParam.0) {
                bars.iter_mut().try_for_each(Bar::rest_controls)?;
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && turned.rests(m.wParam.0) {
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && let Some(bar) = bars.iter_mut().chain(mind.free_mut()).find(|bar| bar.ticks(m.wParam.0)) {
                bar.tick(&painter)?; // the calendar that is open there, each second
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && let Some(open) = sheet.as_mut().filter(|s| s.ticks(m.wParam.0)) {
                open.tick(&painter)?; // the page of what is used, while it shows
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && let Some(open) = scene.as_mut().filter(|s| s.ticks(m.wParam.0)) {
                open.tick(&painter)?; // the next beat of the film
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && let Some(open) = latest.as_mut().filter(|s| s.ticks(m.wParam.0)) {
                open.tick(&painter)?; // the next of what is new
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == waiting && waiting != 0 {
                // The pointer has stayed: what it asked for, in place of what is over any icon.
                _ = KillTimer(None, waiting);
                waiting = 0;
                let to = wanted.take().and_then(|(h, n)| Some((h, n?)));
                // Windows that are out stay out for the next app; else its name comes first.
                let out = bars.iter().any(|b| b.peeked().is_some_and(|p| !p.1.is_empty()));
                for (i, bar) in bars.iter_mut().enumerate() {
                    let h = bar.screen.input();
                    // An app: its name, and its windows. The rest: what it is, in words.
                    let (words, app) = match to.filter(|to| to.0 == h).map(|to| to.1) {
                        Some(at @ (Hit::App(_) | Hit::Inside(_))) => match apps.under(bar, i, at) {
                            // (A folder: only its name.)
                            Some(app) => (folders::called(app), Some(app).filter(|app| !folders::is(&app.app))),
                            None => (String::new(), None),
                        },
                        Some(Hit::Tray(n) | Hit::Choice(n)) => (tray_keys.get(n).map(|t| t.tip.clone()).unwrap_or_default(), None),
                        Some(Hit::Arrow) => (say("More icons", "Más iconos").to_string(), None),
                        Some(on @ (Hit::System | Hit::Sign(_))) => (system_says(on).unwrap_or_default(), None),
                        Some(Hit::Notes) => (say("Notifications", "Notificaciones").to_string(), None),
                        Some(Hit::Desktop) => (say("Show desktop", "Mostrar escritorio").to_string(), None),
                        Some(Hit::Switch) => (say("Switch between windows", "Cambiar de ventana").to_string(), None),
                        Some(Hit::Clock) => (today(), None),
                        Some(on @ Hit::Widget(Widget::Lumbi)) if bar.tells(on) => (Bar::lumbi_says(&lumbi), None),
                        // (Its panel may have gone meanwhile.)
                        Some(on @ (Hit::Tasks | Hit::Again | Hit::Bluetooth)) if bar.tells(on) => (Bar::panel_button_says(on).unwrap_or_default().to_string(), None),
                        Some(on) if Bar::day_of(on).is_some() => (Bar::day_of(on).and_then(plan::says).unwrap_or_default(), None),
                        Some(on) if let Some(address) = bar.mailbox_said(on) => (address, None),
                        Some(on @ (Hit::Quick(..) | Hit::Found(_) | Hit::Choose(_) | Hit::Home(Spot::Plan(_) | Spot::Daily))) => (bar.sign_says(on).unwrap_or_default().to_string(), None),
                        Some(on @ Hit::Talk(key)) if bar.tells(on) => (talks.name(key), None),
                        Some(Hit::Lumbi(key)) => (bar.lumbi_tip(key, &lumbi).unwrap_or_default().to_string(), None),
                        Some(on @ Hit::Home(Spot::Own)) if bar.tells(on) => (mind.own.as_ref().map(|own| own.1.tip.clone()).unwrap_or_default(), None),
                        Some(on @ Hit::Home(spot)) if bar.tells(on) => (bar.said_of(spot).unwrap_or_default().to_string(), None),
                        Some(Hit::Start) => (say("Start", "Inicio").to_string(), None),
                        Some(Hit::Seek) => (say("Search", "Buscar").to_string(), None),
                        _ => (String::new(), None),
                    };
                    let Some((_, on)) = to.filter(|_| !words.is_empty()) else {
                        if bar.peeked().is_some() {
                            bar.peek(&engine, &painter, None, &[])?;
                        }
                        continue;
                    };
                    let named = bar.peeked().is_some_and(|p| p.0 == on);
                    let open = app.map_or(&[][..], |a| &a.windows[..]);
                    let windows: Vec<(isize, &str)> = open.iter().filter(|_| out || named).map(|w| (w.hwnd, &w.title[..])).collect();
                    bar.peek(&engine, &painter, Some((on, &words)), &windows)?;
                    // Its name is up: its windows when the pointer has stayed some more.
                    ask(&mut wanted, &mut waiting, Some((h, on, !windows.is_empty())), h, Some((on, !open.is_empty())));
                }
                icons.fetch(icons_came);
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == gazing && gazing != 0 {
                // It has rested on a live picture: that window, whole.
                _ = KillTimer(None, gazing);
                gazing = 0;
                gaze(&mut bars, &engine, &painter, gazed)?;
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == mind.passing && mind.passing != 0 {
                // What the pill said has passed: it says what comes next.
                again.look(&mut mind.state, &mut apps);
                mind.speak(&painter, &mut bars, &mut icons)?;
            } else if m.hwnd.is_invalid() && m.message == WM_LOAD {
                loads.came(m.wParam.0, &mut chosen, &mut bars, &painter)?;
                // (A step of the trial changes the settings.)
                if let Some(open) = sheet.as_mut().filter(|_| m.wParam.0 > 0) {
                    open.tell(&painter, &chosen)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_OVERFLOW {
                if overflow::step(m.wParam.0, &mut chosen, &bars) {
                    give(&mut bars, &painter, &mut start, &chosen)?;
                    if let Some(open) = &mut sheet {
                        open.tell(&painter, &chosen)?;
                    }
                }
            } else if m.hwnd.is_invalid() && m.message == WM_AI {
                // (True: somebody has signed in to another account.)
                if ais.came(m.wParam.0, &mut chosen, &mut bars, sheet.as_mut(), &painter)? { mails_kept(&chosen, keep, sheet.as_mut(), &painter)?; }
            } else if m.hwnd.is_invalid() && m.message == WM_MAIL {
                let asked = mails.lock().1.is_some();
                if mails.came(m.wParam.0, &mut chosen) {
                    mails_kept(&chosen, keep, sheet.as_mut(), &painter)?;
                }
                mail_view::pasted(&mut bars);
                if let Some(what) = mail::sees(m.wParam.0) {
                    mail_view::plays(&mut bars, &mut mails, &mut chosen, what)?;
                }
                bars.iter_mut().for_each(|bar| bar.mail(&mails));
                tune(&mut bars, &painter, heard, &tuned, leaving)?;
                // (Windows Hello had the keyboard, and the panel goes when that is elsewhere.)
                if asked && mails.lock().1.is_none() {
                    post(WM_KEYBOARD);
                }
            } else if m.hwnd.is_invalid() && (m.message == WM_VAULT || m.message == WM_TIMER && vaults.rings(m.wParam.0)) {
                vaults.came();
                bars.iter_mut().chain(mind.pinned.bar_mut()).for_each(|bar| bar.vaults(&*vaults));
                tune(&mut bars, &painter, heard, &tuned, leaving)?;
                pinned::tell(&mut pinned_room!())?;
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && vault_seen.ticks(m.wParam.0) {
                // (Seen to at the end of this turn.)
            } else if m.hwnd.is_invalid() && m.message == lumbi::MODELS {
                if thinks::came() && let Some(open) = &mut sheet {
                    open.tell(&painter, &chosen)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_DEVICES {
                let others = devices.came(m.wParam.0, &mut chosen, &mut bars, &painter)?;
                if let Some(open) = sheet.as_mut().filter(|_| others) {
                    open.tell(&painter, &chosen)?;
                }
            } else if m.hwnd.is_invalid() && (matches!(m.message, WM_TALK | WM_PLAY_TALK) || m.message == WM_TIMER && m.wParam.0 == talks.timer && talks.timer != 0) {
                let (keep, step) = ((!trial || has("--data")).then_some(&*data), if m.message == WM_PLAY_TALK { m.wParam.0 } else { 0 });
                let room = &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons };
                if step > 0 { talks.play(step, &chosen, room, &mut pins)? } else { talks.show(&chosen, room, &mut pins, keep)? }
            } else if m.hwnd.is_invalid() && m.message == WM_PASTED {
                if let Some(open) = &mut sheet {
                    open.pasted(&painter, &chosen)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_LEVELS {
                // (One posted before they were told to lie down is late.)
                let steps = levels::take();
                if listening {
                    sound.play(&steps, levels::STEP)?;
                }
                continue; // (fifteen times a second, and nothing in it for anybody else)
            } else if m.hwnd.is_invalid() && m.message == WM_SOUNDS {
                cards.came(&mut bars, &painter)?;
                if let Some((app, volume)) = turned.came() {
                    mind.state.app_changed(app, volume, Instant::now());
                    mind.speak(&painter, &mut bars, &mut icons)?;
                }
                if mixer::came(bars.iter().chain(mind.float.bar())) {
                    tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    if player::SHOWS.load(Relaxed) {
                        mind.speak(&painter, &mut bars, &mut icons)?;
                    }
                }
            } else if m.hwnd.is_invalid() && m.message == WM_QUICK {
                if bars.iter().any(tuned_to) {
                    tuning.changed();
                }
            } else if m.hwnd.is_invalid() && m.message == WM_QUICK_READ {
                tuning.came();
                if let (true, Some(bar)) = (made_up && m.lParam.0 > 0, bars.first_mut()) {
                    quick::play(m.lParam.0 as usize, quick::Stage { bar, tuned: &mut tuned, leaving: &mut leaving, chosen: &mut chosen })?;
                    if let Some(open) = &mut sheet {
                        open.tell(&painter, &chosen)?;
                    }
                } else {
                    tuned = TUNED.lock().unwrap().clone().unwrap_or_default();
                }
                if !tuning.reading {
                    shortcuts.read();
                }
                tune(&mut bars, &painter, heard, &tuned, leaving)?;
            } else if m.hwnd.is_invalid() && m.message == WM_PICKED {
                if let Some(says) = quick::picked() {
                    mind.state.note(says, Instant::now());
                    mind.speak(&painter, &mut bars, &mut icons)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_KEYBOARD {
                if let Some((h, _)) = opened {
                    keyboard(h);
                }
            } else if m.hwnd.is_invalid() && m.message == WM_START && m.wParam.0 > 0 {
                // A step of the trial of its options: the settings are these, and the menu may go or come.
                if let (Some(step), false) = (bar::start_steps(chosen.start_menu).get(m.wParam.0 - 1), bars.is_empty()) {
                    if m.wParam.0 == 1 {
                        start.pretend_used();
                    }
                    (step.change)(&mut chosen);
                    give(&mut bars, &painter, &mut start, &chosen)?;
                    mind.speak(&painter, &mut bars, &mut icons)?;
                    let i = bar::with_apps(&bars, |_| true);
                    if step.turns && start_asked(&mut bars, i, &mut opened)? {
                        start_menu(&mut bars[i], &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?;
                    }
                    eprintln!("  the Windows key would be {}", if wants(&chosen).start { "ours" } else { "Windows'" });
                    if let Some(open) = &mut sheet {
                        open.tell(&painter, &chosen)?;
                    }
                }
            } else if m.hwnd.is_invalid() && m.message == WM_START {
                // On the monitor the pointer is on, or away from wherever it is open.
                let mut at = POINT::default();
                _ = GetCursorPos(&mut at);
                let on = |r: RECT| at.x >= r.left && at.x < r.right && at.y >= r.top && at.y < r.bottom;
                let i = bars.iter().position(Bar::starting).unwrap_or_else(|| bar::with_apps(&bars, |b| on(b.screen.rect)));
                dismiss(&mut bars, &mut opened)?;
                if !bars.is_empty() {
                    let i = if bars[i].start_in_pill() { hooks::of(&bars, i, Part::Pill) } else { i };
                    // It opens where the name and the pictures of an app are.
                    ask(&mut wanted, &mut waiting, None, bars[i].screen.input(), None);
                    rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                    if bars[i].peeked().is_some() {
                        bars[i].peek(&engine, &painter, None, &[])?;
                    }
                    if start_asked(&mut bars, i, &mut opened)? {
                        // (Before it is painted: what is typed meanwhile waits for it, and not in the window that was in front.)
                        keyboard(bars[i].screen.input());
                        keys::type_first();
                        start_menu(&mut bars[i], &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?;
                    }
                    post(WM_KEYBOARD);
                }
            } else if m.hwnd.is_invalid() && m.message == WM_VOLUME_KEY {
                // What Windows does with it: a step is 2 %, and it is heard again. (Mute alone is heard of when it is done.)
                let steps = m.wParam.0 as isize as f32;
                let was_muted = heard.is_some_and(|s| s.muted);
                if let (Some(s), true) = (heard, steps != 0.0) {
                    let to = (s.volume + steps * 0.02).clamp(0.0, 1.0);
                    heard = Some(status::Sound { volume: to, muted: false });
                    mind.state.volume_changed(pill::Volume { level: (to * 100.0).round() as u8, muted: false }, Instant::now());
                    mind.speak(&painter, &mut bars, &mut icons)?;
                    tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    volume(to);
                }
                if steps == 0.0 || heard.is_some() && was_muted {
                    really("mute, or not", status::toggle_mute);
                }
            } else if m.hwnd.is_invalid() && m.message == WM_NOTES_KEY {
                // As the Windows key: on the monitor the pointer is on, or away from wherever it is open. The flat looks
                // have panels of their own for them, out of the main monitor's bar.
                let mut at = POINT::default();
                _ = GetCursorPos(&mut at);
                let on = |r: RECT| at.x >= r.left && at.x < r.right && at.y >= r.top && at.y < r.bottom;
                dismiss(&mut bars, &mut opened)?;
                let flat = is_flat(&chosen);
                let i = bars.iter().position(|b| if flat { b.screen.rect.left == 0 && b.screen.rect.top == 0 } else { on(b.screen.rect) }).unwrap_or(0);
                if let Some(bar) = bars.get(i) {
                    let panel = match (m.wParam.0, flat) {
                        // (With none, their own pill isn't there: the main one's, as always.)
                        (0, _) if bar.news_panel() == Panel::Widget(Widget::Notes) && mind.held.as_ref().is_none_or(Vec::is_empty) => Panel::Home,
                        (0, _) => bar.news_panel(),
                        // (Windows 7's and 8.1's signs open what those had in its place.)
                        _ => (0..8).filter_map(|n| bar.flyout_of(Hit::Sign(n))).find(|p| *p != Panel::Volume).unwrap_or(Panel::Quick),
                    };
                    if let Some(open) = bars.iter().position(|b| b.opened() == Some(panel)) {
                        start_away(&mut bars, open, &mut opened, true)?;
                    } else {
                        let i = hooks::of_panel(&bars, i, panel);
                        clear(&mut bars, i, &mut opened)?;
                        match panel {
                            Panel::Home => {
                                bars[i].plain = true; // (it was asked for to see them)
                                home(&mut bars[i], &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?;
                            }
                            Panel::Quick => {
                                leaving = false;
                                open_quick(&mut bars[i], &painter, &mut mind, heard, &tuned)?;
                                tuning.changed();
                            }
                            _ => {
                                mind.month = None;
                                mind.home(|home| bars[i].aside(&painter, panel, home, &mut icons))?;
                                bars[i].open(Some(panel))?;
                                mind.speak(&painter, &mut bars, &mut icons)?;
                                tune_one(&mut bars[i], &painter, heard, &tuned, leaving)?;
                                tuning.changed();
                                // (Windows doesn't always say that one went: they are read again.)
                                post(WM_NOTES);
                            }
                        }
                        post(WM_KEYBOARD);
                    }
                }
            } else if m.hwnd.is_invalid() && m.message == WM_START_READ {
                let other = start.came();
                if let Some(theirs) = start.windows_came().filter(|_| chosen.start_windows)
                    && pins.windows_has(theirs)
                {
                    let keep = (!trial || has("--data")).then_some(&*data);
                    if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| pins.save(dir))) {
                        eprintln!("lumbak: the pins weren't saved: {e}");
                    }
                    if start_has(&mut bars, &painter, &mut start, &pins)? {
                        mind.speak(&painter, &mut bars, &mut icons)?;
                    }
                }
                if let Some(i) = bars.iter().position(Bar::starting)
                    && let Some(ask) = bars[i].start_read(&painter, &mut start, other)?
                {
                    start_does(&mut bars, i, &mut start, &mut opened, ask, trial)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_START_RAISE {
                if let (true, Some(i)) = (trial, bars.iter().position(Bar::starting))
                    && let Some(ask) = bars[i].start_raise(&painter, &mut start)?
                {
                    start_does(&mut bars, i, &mut start, &mut opened, ask, trial)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_START_SIDE {
                if let Some(bar) = bars.iter_mut().find(|b| b.starting()) {
                    bar.start_side(&painter, &mut start)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_START_ICON {
                match bars.iter_mut().find(|b| b.starting()) {
                    Some(bar) => bar.start_icons(&painter, &mut start)?,
                    None => start.rest(),
                }
            } else if m.hwnd.is_invalid() && m.message == WM_REPLY {
                for word in reply::words() {
                    if let Some(bar) = bars.iter_mut().find(|b| b.answering()) {
                        bar.answer_told(&painter, &word)?;
                    } else if let (reply::Word::Pasted(text), Some(bar)) = (&word, bars.iter_mut().find(|b| b.naming())) {
                        bar.name_typed(text.encode_utf16())?;
                    }
                }
            } else if m.hwnd.is_invalid() && m.message == WM_PAD {
                for said in pad::said() {
                    if let Some(bar) = bars.iter_mut().find(|b| b.calculating()) {
                        bar.calc_said(&painter, &said)?;
                    } else if let Some(bar) = bars.iter_mut().find(|b| b.noting()) {
                        bar.notes_said(&painter, &said)?;
                    }
                }
                if desk::went() {
                    bars.iter_mut().try_for_each(|bar| bar.notes_again(&painter))?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_SONGS {
                match (m.wParam.0, bars.first_mut()) {
                    (songs::OPEN, Some(bar)) => home(bar, &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?,
                    (songs::SHUT, Some(bar)) => bar.open(None)?,
                    (songs::DROP, _) => _ = let_go(&mut bars, 0, &painter, &mut mind, &mut icons, true, true)?,
                    (at, Some(bar)) => bar.song_hold(at as f32 / 100.0)?,
                    _ => {}
                }
            } else if m.hwnd.is_invalid() && m.message == blocks::WM_BLOCKS {
                bars.first().into_iter().for_each(blocks::tell);
            } else if m.hwnd.is_invalid() && m.message == WM_PLAYER {
                match (m.wParam.0, bars.first_mut()) {
                    (fake_player::OPEN, Some(bar)) => home(bar, &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?,
                    (fake_player::SHUT, Some(bar)) => bar.open(None)?,
                    (fake_player::DROP, _) => _ = let_go(&mut bars, 0, &painter, &mut mind, &mut icons, true, true)?,
                    (at @ fake_player::CARD.., Some(bar)) => bar.card_hold(fake_player::CARD as f32 / 100.0 + 1.0 - at as f32 / 100.0)?,
                    (at @ fake_player::HOLD.., Some(bar)) => bar.song_hold((at - fake_player::HOLD) as f32 / 100.0)?,
                    (n, Some(bar)) => {
                        if let Some((x, y)) = bar.middle_of(fake_player::SPOTS[n - fake_player::CLICKS]) {
                            EVENTS.with_borrow_mut(|events| events.push(Event::Click(bar.screen.input(), x, y)));
                        }
                    }
                    _ => {}
                }
            } else if m.hwnd.is_invalid() && m.message == WM_PLACES {
                bars.first().into_iter().for_each(|bar| {
                    hand::tell(bar);
                    folders::tell(bar);
                    bar::flat::tell(bar);
                });
                if let (true, Some(bar)) = (start_play, bars.first_mut()) {
                    bar::start_tell(bar);
                }
            } else if m.hwnd.is_invalid() && (m.message == WM_DROP || m.message == WM_TIMER && m.wParam.0 == dropped.timer && dropped.timer != 0) {
                let keep = (!trial || has("--data")).then_some(&*data);
                let mut room = hand::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons, apps: &mut apps, pins: &mut pins, chosen: &mut chosen, data: keep, trial };
                if m.message == WM_DROP { dropped.come(&mut room)? } else { dropped.bring(&mut room)? }
            } else if m.hwnd.is_invalid() && m.message == WM_KEY {
                let i = apps.pointed();
                if apps.on(i).get(m.wParam.0).is_some_and(|b| folders::is(&b.app)) {
                    folders::toggle_there(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons }, i, m.wParam.0, &apps, &mut opened)?;
                    post(WM_KEYBOARD);
                }
                apps.press(i, m.wParam.0);
            } else if m.hwnd.is_invalid() && m.message == WM_HOTKEY && m.wParam.0 == cards::SPACE as usize {
                cards.space(&mut bars, &painter)?;
            } else if let (true, WM_HOTKEY, Some(tile)) = (m.hwnd.is_invalid(), m.message, shortcuts::tile(m.wParam.0)) {
                shortcuts.press(tile, &mut tuning);
            } else if m.hwnd.is_invalid() && m.message == WM_HOTKEY {
                pull.escape();
                hand::escape(&bars);
            } else if m.hwnd.is_invalid() && m.message == WM_UPDATE {
                match m.wParam.0 {
                    update::RESTART if trial => eprintln!("would restart"),
                    update::RESTART => if update::again(&data) { PostQuitMessage(0) },
                    what => if updater.heard(what, &chosen, &mut pins) { PostQuitMessage(0) },
                }
                if let Some(open) = &mut sheet {
                    open.tell(&painter, &chosen)?;
                }
                tune(&mut bars, &painter, heard, &tuned, leaving)?;
            } else if m.hwnd.is_invalid() && m.message == WM_FAKE_WINDOWS {
                if fake_windows::answer(m.wParam.0, &bars, &apps, &mut chosen, &mut pins) {
                    bars.iter_mut().try_for_each(|bar| bar.set(&chosen))?;
                    wins_changed();
                }
            } else if m.hwnd.is_invalid() && m.message == WM_VIEW {
                if let Some(asked) = m.wParam.0.checked_sub(1).and_then(lumbak_core::switch::Ask::of) {
                    view.ask(asked, &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                    continue;
                }
                if !view.shows() {
                    // Whatever is out of the bars goes back, and the keyboard to who had it, who will have it again after this.
                    switcher.close(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                    dismiss(&mut bars, &mut opened)?;
                    bars.iter().for_each(|bar| ask(&mut wanted, &mut waiting, None, bar.screen.input(), None));
                    rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                    if let Some(i) = opened.and_then(|(of, _)| bars.iter().position(|b| b.screen.input() == of)) {
                        start_away(&mut bars, i, &mut opened, true)?;
                    }
                }
                let now = || wins::list_windows(&mut apps.keys).windows;
                view.turn(now, &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == view.timer && view.timer != 0 {
                view.tick(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
            } else if m.hwnd.is_invalid() && m.message == WM_CHARMS {
                if !charms.shows() {
                    // (As for the task view.)
                    switcher.close(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                    dismiss(&mut bars, &mut opened)?;
                    bars.iter().for_each(|bar| ask(&mut wanted, &mut waiting, None, bar.screen.input(), None));
                    rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                    if let Some(i) = opened.and_then(|(of, _)| bars.iter().position(|b| b.screen.input() == of)) {
                        start_away(&mut bars, i, &mut opened, true)?;
                    }
                }
                charms.turn(own_start(&chosen), &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == charms.timer && charms.timer != 0 {
                charms.end(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
            } else if m.hwnd.is_invalid() && m.message == WM_SWITCH {
                if let Some(ask) = lumbak_core::switch::Ask::of(m.wParam.0) {
                    let now = || wins::list_windows(&mut apps.keys).windows;
                    switcher.ask(ask, &chosen, now, &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == switcher.timer && switcher.timer != 0 {
                switcher.tick(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                // Docked, it is in the place of what was out of its bar: no name or picture comes over it, and a panel
                // that had the keyboard gives it back.
                // ponytail: an Alt whose release nobody heard then puts it away, in place of going to the one chosen.
                if let Some(i) = bars.iter().position(Bar::docked) {
                    let h = bars[i].screen.input();
                    ask(&mut wanted, &mut waiting, None, h, None);
                    rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                    if opened.is_some_and(|(of, _)| of == h) {
                        start_away(&mut bars, i, &mut opened, true)?;
                    }
                }
            } else if m.hwnd.is_invalid() && m.message == WM_STATUS {
                system.changed();
            } else if m.hwnd.is_invalid() && m.message == WM_NOTES {
                noted.changed();
            } else if m.hwnd.is_invalid() && m.message == WM_MEDIA {
                playing.changed();
            } else if m.hwnd.is_invalid() && (m.message == WM_NOTES_READ || m.message == WM_MAIL_NEWS && mind.held.is_some()) {
                if m.message == WM_NOTES_READ {
                    noted.came();
                }
                let mut list = NOTES.lock().unwrap().clone().unwrap_or_default();
                // (Those of new mail are ours, among the others by when they came.)
                if mails.notes().next().is_some() {
                    list.extend(mails.notes().cloned());
                    list.line_up_by_key(|n| std::cmp::Reverse(n.when));
                }
                calls::notes(list.iter().map(|n| (n.id, &n.app[..])));
                if !fake {
                    mind.quieted(notes::quieted());
                    mind.over(&bars);
                }
                // Those that weren't there before go to the pill, the oldest first. (Before the first read
                // nothing was: those are old.)
                let now = Instant::now();
                // (Of a call no number is a code.)
                let code = |new: &notes::Note| lumbak_core::code::of(&new.title, &new.text).filter(|_| chosen.code_notices && !new.extra.call);
                let told = |new: &notes::Note| pill::Notification { id: new.id, title: new.title.clone(), text: new.text.clone(), sender: new.app.clone(), call: new.extra.call, code: code(new) };
                // (But one of who is being answered, which takes the place of theirs, there and on the pill.)
                let mut goes_on = None;
                if let (Some(held), Some((bar, (was, typed)))) = (&mind.held, bars.iter_mut().find_map(|bar| bar.typing_to().map(|to| (bar, to))))
                    && let Some(is) = reply::goes_on(&mut list, held, was, typed)
                {
                    bar.answer_goes_on(is);
                    goes_on = list.iter().find(|n| n.id == is).filter(|new| mind.state.goes_on(was, told(new), now)).map(|n| n.id);
                }
                let new: Vec<&notes::Note> = mind.held.iter().flat_map(|held| list.iter().rev().filter(|n| goes_on != Some(n.id) && !held.iter().any(|h| h.id == n.id))).collect();
                for new in new.iter().filter(|n| !mail::is(n.id)) {
                    mind.state.note(told(new), now);
                }
                // (Of new mail one card at most, for all that is told there and what has just come; but each code has its own.)
                let codes = mails.codes();
                let mut new: Vec<u32> = new.iter().map(|n| n.id).filter(|id| mail::is(*id)).collect();
                let codes: Vec<_> = codes.into_iter().filter(|code| new.contains(&code.id)).collect();
                new.retain(|id| !codes.iter().any(|code| code.id == *id));
                if !new.is_empty() {
                    new.extend(list.iter().map(|n| n.id).filter(|id| mail::is(*id) && !new.contains(id) && mind.state.tells(*id) && !mind.state.brings_code(*id)).collect::<Vec<_>>());
                    if let Some(one) = mails.on_pill(&new) {
                        let coded: Vec<u32> = list.iter().map(|n| n.id).filter(|id| mind.state.brings_code(*id)).collect();
                        mind.state.keep(|id| !mail::is(id) || id == one.id || coded.contains(&id), now);
                        mind.state.note(one, now);
                    }
                }
                for code in codes {
                    mind.state.note(code, now);
                }
                list.iter().filter(|n| n.extra.call).for_each(|n| mind.state.rings(n.id, now));
                // One put away elsewhere leaves the pill too.
                mind.state.keep(|id| id == OURS || list.iter().any(|n| n.id == id || id == mail::MANY && mail::is(n.id)), now);
                if talks.notes(&list) {
                    post(WM_TALK);
                }
                mind.held = Some(list);
                mind.speak(&painter, &mut bars, &mut icons)?;
                if !made_up && tuned.read {
                    tuned.quiet = notes::quieted();
                    tune(&mut bars, &painter, heard, &tuned, leaving)?;
                }
                hush(&explorer, &data, &chosen, real && !fake, &mut hushed);
            } else if m.hwnd.is_invalid() && m.message == WM_LYRICS {
                mind.speak(&painter, &mut bars, &mut icons)?;
            } else if m.hwnd.is_invalid() && m.message == WM_MEDIA_READ {
                playing.came();
                if mind.hears() {
                    bars.iter_mut().for_each(Bar::stale); // the picture may be another, or have come late
                    mind.speak(&painter, &mut bars, &mut icons)?;
                }
            } else if m.hwnd.is_invalid() && (m.message == WM_STATUS_READ || m.message == WM_TRAY) {
                if m.message == WM_TRAY {
                    talks.tray(&bars)?;
                    if calls::tray() {
                        post(WM_CALLS);
                    }
                }
                if m.message == WM_STATUS_READ {
                    system.came();
                    // The volume moved (not the first time it is read): the pill says so for a moment,
                    // unless the quick settings are open, which show it themselves.
                    let now = SYSTEM.lock().unwrap().1;
                    let seen = bars.iter().any(tuned_to);
                    if let (Some(_), Some(s), true) = (heard, now, now != heard && !seen) {
                        mind.state.volume_changed(pill::Volume { level: (s.volume * 100.0).round() as u8, muted: s.muted }, Instant::now());
                    }
                    // While the volume's slider is held the pointer says how loud: what was read is a moment old.
                    let held = bars.iter().any(|b| b.holds(Spot::Volume));
                    let through = quick::AROUND.lock().unwrap_or_else(PoisonError::into_inner).0.clone();
                    mails.moved(through.internet.then_some(through.name));
                    heard = match (heard, now) {
                        (Some(shown), Some(s)) if held => Some(status::Sound { volume: shown.volume, ..s }),
                        _ => now,
                    };
                    mind.speak(&painter, &mut bars, &mut icons)?;
                    tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    // (The words over the signs, if they are up: the wheel moves the volume under them.)
                    for bar in &mut bars {
                        if let Some(words) = bar.peeked().and_then(|p| system_says(p.0)) {
                            bar.reword(&words)?;
                        }
                    }
                }
                tray_keys = signs::sign(&mut bars, &painter, &SYSTEM.lock().unwrap().0, &mut pins)?;
            } else if m.hwnd.is_invalid() && m.message == WM_PLAY_STYLE {
                let style = m.wParam.0.checked_sub(1).and_then(|n| lumbak_core::blocks::Style::ALL.get(n));
                chosen.start_blocks = style.map(|style| style.menu()).unwrap_or_default();
                give(&mut bars, &painter, &mut start, &chosen)?;
                mind.speak(&painter, &mut bars, &mut icons)?;
            } else if m.hwnd.is_invalid() && m.message == WM_FAKE_PILL {
                if let Some(bar) = bars.first_mut() {
                    fake_pill::play(m.wParam.0, bar, &painter, &mut mind)?;
                    mind.speak(&painter, &mut bars, &mut icons)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_RESUME {
                again.came(&mut mind.state, &mut apps);
                mind.speak(&painter, &mut bars, &mut icons)?;
            } else if m.hwnd.is_invalid() && m.message == WM_PLAY_RESUME {
                if let Some(bar) = bars.first_mut() {
                    again.play(m.wParam.0, bar, &mut mind.state, &mut apps)?;
                    mind.speak(&painter, &mut bars, &mut icons)?;
                }
            } else if m.hwnd.is_invalid() && m.message == lumbak_platform::admin::WM_KEY {
                // (Over an administrator's window it is the helper that hears it.)
                if let Some(action) = lumbak_core::admin::heard(m.wParam.0) {
                    key_pressed(action);
                }
            } else if m.hwnd.is_invalid() && m.message == WM_ADMIN {
                administrators.heard(&chosen, &mut pins, &mut mind.state);
                mind.speak(&painter, &mut bars, &mut icons)?;
                if let Some(open) = &mut sheet {
                    open.tell(&painter, &chosen)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_PLAY_ADMIN {
                if let Some(bar) = bars.first_mut() {
                    administrators.play(m.wParam.0, bar, &mut pins, &mut mind.state)?;
                    post(WM_ADMIN);
                }
            } else if m.hwnd.is_invalid() && m.message == WM_FAKE_MESSAGES {
                fake_messages::play(m.wParam.0, &mut chosen, &mut bars, &painter, &mut start, &mut mind, &mut icons)?;
                mind.speak(&painter, &mut bars, &mut icons)?;
            } else if m.hwnd.is_invalid() && m.message == WM_FAKE_STACKS {
                fake_stacks::play(m.wParam.0, &mut chosen, &mut bars, &painter, &mut start, &mut mind, &mut icons)?;
                mind.speak(&painter, &mut bars, &mut icons)?;
            } else if m.hwnd.is_invalid() && m.message == WM_FAKE_FULL {
                fake_full::play(m.wParam.0, &mut bars, &mut mind)?;
                mind.speak(&painter, &mut bars, &mut icons)?;
            } else if m.hwnd.is_invalid() && m.message == WM_FAKE_JOINED {
                if m.wParam.0 == 0
                    && let Some(bar) = bars.first_mut()
                {
                    quick::play(0, quick::Stage { bar, tuned: &mut tuned, leaving: &mut leaving, chosen: &mut chosen })?; // (a made-up laptop)
                }
                fake_joined::play(m.wParam.0, &mut chosen, &mut bars, &painter, &mut start, &mut mind, (heard, &tuned))?;
                mind.speak(&painter, &mut bars, &mut icons)?;
            } else if m.hwnd.is_invalid() && m.message == WM_COPIED {
                bars.iter_mut().for_each(|bar| bar.copied(m.lParam.0 as u32));
                mind.state.copied(m.lParam.0 as u32, Instant::now());
                mind.speak(&painter, &mut bars, &mut icons)?;
            } else if m.hwnd.is_invalid() && m.message == WM_CALLS {
                calls::heard();
                for (i, bar) in bars.iter_mut().enumerate() {
                    bar.show(&painter, &mut icons, apps.on(i), apps.front)?;
                }
                folders::check(&mut bars, &apps, &mut opened)?;
                if mind.own != mind.offers() {
                    mind.speak(&painter, &mut bars, &mut icons)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == posing && posing != 0 {
                _ = KillTimer(None, posing);
                posing = 0;
                bars.iter().for_each(Bar::peek_again);
            } else if m.hwnd.is_invalid() && m.message == WM_WINS {
                // (One may be coming back or going away, with its picture out: another once Windows' animation is over.)
                if bars.iter().any(|bar| bar.peeked().is_some_and(|p| !p.1.is_empty())) {
                    _ = KillTimer(None, posing);
                    posing = SetTimer(None, 0, 350, None);
                }
                let front = apps.front;
                calls::heard(); // (what they say is read again here too: a word of it that was lost blocks nothing)
                apps.look(&pins, &chosen);
                if apps.front != front {
                    calls::look(); // (messages are read in a window that came to the front)
                }
                resume::saw(&apps.all);
                if again.look(&mut mind.state, &mut apps) | administrators.saw(&chosen, &pins, &mut mind.state) {
                    mind.speak(&painter, &mut bars, &mut icons)?;
                }
                pull.look(&mut bars, &apps.all)?;
                switcher.heard(&apps.all, &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                view.heard(&apps.all, &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                switcher.prepare(&chosen, &apps.all, &bars, &mut icons);
                for (i, bar) in bars.iter_mut().enumerate() {
                    bar.check();
                    bar.screen.keep_over();
                    bar.show(&painter, &mut icons, apps.on(i), apps.front)?;
                    // What is over an icon whose app is no more, or whose windows are others, goes.
                    if let Some((at @ (Hit::App(_) | Hit::Inside(_)), windows)) = bar.peeked() {
                        let now = apps.under(bar, i, at).map(|b| &b.windows[..]);
                        let still = now.is_some_and(|now| windows.is_empty() || now.iter().map(|w| w.hwnd).eq(windows.iter().copied()));
                        if !still {
                            // But if some only closed, the cards of the rest close in.
                            let left: Vec<isize> = windows.iter().copied().filter(|w| now.is_some_and(|now| now.iter().any(|n| n.hwnd == *w))).collect();
                            if !left.is_empty() && now.is_some_and(|now| now.len() == left.len()) {
                                bar.close_in(&left)?;
                            } else {
                                // (One more opened: they are out for all there are.)
                                let app = apps.under(bar, i, at).filter(|app| !windows.is_empty() && !app.windows.is_empty() && !folders::is(&app.app)).cloned();
                                let all: Vec<(isize, &str)> = app.iter().flat_map(|app| &app.windows).map(|w| (w.hwnd, &w.title[..])).collect();
                                let name = app.as_ref().map(folders::called);
                                bar.peek(&engine, &painter, name.as_ref().map(|name| (at, &name[..])), &all)?;
                            }
                            gone = true;
                        }
                    }
                }
                folders::check(&mut bars, &apps, &mut opened)?;
                if std::mem::take(&mut gone) {
                    rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                }
                icons.fetch(icons_came);
                // Nothing tells of a program that died with its icon in the tray: this drops it.
                tray_keys = signs::sign(&mut bars, &painter, &SYSTEM.lock().unwrap().0, &mut pins)?;
                // The menu of an icon in the drawer may have gone: then so does the drawer.
                if clicks.lingers(opened) {
                    clicks.lapse(&mut bars, &mut opened)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_OWN_ICONS {
                bar::own_icons::apply(&mut pins, &mut chosen, (!trial || has("--data")).then_some(&*data), &mut icons, &mut start);
                give(&mut bars, &painter, &mut start, &chosen)?; // (the mark of Start's tile is the settings')
                wins_changed();
                if let Some(sheet) = &mut sheet {
                    sheet.tell(&painter, &chosen)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_BAR_PINS {
                if bar_pins::come(&mut pins, (!trial || has("--data")).then_some(&*data)) {
                    start_has(&mut bars, &painter, &mut start, &pins)?;
                    wins_changed(); // (which puts them on the bars)
                }
                if let Some(open) = &mut sheet {
                    open.tell(&painter, &chosen)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_CARRY {
                // (With no window there is nobody to go by: it was asked from there.)
                if let Some(h) = sheet.as_ref().map(Sheet::hwnd) {
                    if let Some(now) = carry::bring(&chosen, &mut pins, (!trial || has("--data")).then_some(&*data)) {
                        // As with what comes from the old lumbak: first who has a copy of something of the state, and then the settings
                        // go the way of those chosen by hand, as the window's next word.
                        apps.reorder(&[], &pins);
                        bar::own_icons::anew(&pins, &now, &mut icons, &mut start);
                        start_has(&mut bars, &painter, &mut start, &pins)?;
                        carried = Some(now);
                        EVENTS.with_borrow_mut(|q| q.push(Event::Asked(h)));
                    }
                    if let Some(open) = &mut sheet {
                        open.tell(&painter, &chosen)?;
                    }
                }
            } else if m.hwnd.is_invalid() && m.message == WM_PLAY_ICONS {
                if let Some(open) = &mut sheet {
                    open.play()?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_PLAY_LANGUAGES {
                if let Some(open) = &mut sheet {
                    open.play_languages();
                }
            } else if m.hwnd.is_invalid() && m.message == WM_PLAY_WELCOME {
                if fake!("--fake-welcome") && m.wParam.0 == usize::MAX {
                    PostQuitMessage(0);
                } else if let Some(open) = &welcome {
                    open.play(m.wParam.0, &chosen);
                }
            } else if m.hwnd.is_invalid() && m.message == WM_PLAY_MOVED {
                match (bar::moved::hand(m.wParam.0), &scene, main(&bars)) {
                    (bar::moved::Hand::End, ..) => PostQuitMessage(0),
                    (bar::moved::Hand::Shut, ..) => welcome.iter().for_each(Welcome::shut),
                    (bar::moved::Hand::See, None, Some(on)) => Scene::open(&mut scene, &engine, &painter, Old::default(), None, on)?,
                    (hand, Some(open), _) => open.play(hand),
                    _ => eprintln!("  there is nothing to do that in"),
                }
            } else if m.hwnd.is_invalid() && m.message == WM_PLAY_ACCENT {
                match (accent::asked(m.wParam.0, m.lParam.0), bars.first_mut()) {
                    (accent::Ask::Panel(true), Some(bar)) => {
                        quick::play(0, quick::Stage { bar, tuned: &mut tuned, leaving: &mut leaving, chosen: &mut chosen })?;
                        tune_one(bar, &painter, heard, &tuned, leaving)?;
                        bar.open(Some(Panel::Quick))?;
                        opened = Some((bar.screen.input(), GetForegroundWindow()));
                    }
                    (accent::Ask::Panel(false), Some(bar)) => bar.open(None)?,
                    // (Let go, all goes the way it does when Windows' colours change.)
                    (accent::Ask::Is(to, last), Some(bar)) => {
                        chosen.accent = to;
                        if last {
                            EVENTS.with_borrow_mut(|q| q.push(Event::Colours(bar.screen.input())));
                        } else {
                            accent::tell(&painter, &chosen, false)?;
                            if let Some(open) = &mut sheet {
                                open.tell(&painter, &chosen)?;
                            }
                        }
                    }
                    _ => {}
                }
            } else if m.hwnd.is_invalid() && m.message == WM_BIN {
                icons.again(|key| lumbak_core::offers::is_bin(&key.0), icons_came);
            } else if m.hwnd.is_invalid() && m.message == WM_SHEET_ICONS {
                if let Some(open) = &mut sheet {
                    open.icons_came(&painter, &chosen)?;
                }
            } else if m.hwnd.is_invalid() && m.message == WM_ICONS && icons.arrived() {
                for (i, bar) in bars.iter_mut().enumerate() {
                    bar.freshen(&painter, &mut icons, apps.on(i), apps.front)?;
                    bar.stale(); // a notification's sender may be the one that came
                }
                switcher.refresh(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                view.refresh(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })?;
                post(WM_TALK); // (or the call's)
                mind.speak(&painter, &mut bars, &mut icons)?;
            }
            // Enter held down to skip the film must never answer the offer too, nor go through the tour that comes after it.
            if m.message == WM_KEYDOWN && m.wParam.0 == 0x0D && m.lParam.0 & (1 << 30) != 0 && (scene.as_ref().is_some_and(|s| s.is(m.hwnd)) || welcome.as_ref().is_some_and(|w| w.is(m.hwnd))) {
                continue;
            }
            // (What a key types comes as a message of its own, for a panel that has the keyboard.)
            _ = TranslateMessage(&m);
            DispatchMessageW(&m);
            for e in EVENTS.take() {
                // The window switcher, while it shows, has the pointer on its monitor; and the task view on all of them.
                if charms.point(&e, &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })? {
                    continue;
                }
                if view.point(&e, &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })? || switcher.point(&e, &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons })? {
                    continue;
                }
                let (Event::Move(h, ..) | Event::Out(h) | Event::Press(h, ..) | Event::Click(h, ..) | Event::Middle(h, ..) | Event::Wheel(h, ..) | Event::Sideways(h, ..) | Event::Key(h, _) | Event::Char(h, _) | Event::Away(h) | Event::Lost(h) | Event::Menu(h, ..) | Event::Asked(h) | Event::Display(h) | Event::Colours(h) | Event::Areas(h) | Event::Explorer(h)) = e;
                if pinned::hear(&e, &mut pinned_room!())? {
                    continue;
                }
                // The free player. (Where the sound goes is a subview of the quick settings'.)
                if let Some(asks) = float::hear(&e, &mut mind, &mut room!())? {
                    if let Some(i) = asks {
                        let i = hooks::of(&bars, i, Part::Status);
                        clear(&mut bars, i, &mut opened)?;
                        leaving = false;
                        bars[i].quick_view(lumbak_core::quick::Tile::Sound);
                        tune_one(&mut bars[i], &painter, heard, &tuned, leaving)?;
                        bars[i].open(Some(Panel::Quick))?;
                        tuning.changed();
                        if !trial {
                            post(WM_KEYBOARD);
                        }
                    }
                    continue;
                }
                // What is new: it is only to be seen, and a page of the settings may come in its place.
                if let Some(open) = latest.as_mut().filter(|o| o.is(h)) {
                    let said = open.hear(&e, &painter)?;
                    match said {
                        Said::Page(page) if trial => eprintln!("would open {page}"),
                        Said::Page(page) => wins::launch(page),
                        Said::Close | Said::Look(_) => if let Some(mut gone) = latest.take() {
                            gone.leave();
                            if let Some(bar) = bars.first_mut() {
                                bar.bin(gone);
                            }
                        },
                        _ => {}
                    }
                    if let (Said::Look(page), Some(on)) = (said, main(&bars)) {
                        Sheet::open(&mut sheet, &engine, &painter, &chosen, on, page)?;
                        if let Some(open) = &mut sheet {
                            open.look(&painter, &chosen, page)?;
                        }
                    }
                    continue;
                }
                // The settings window, and the tour: what is chosen in them is done and written down at once.
                let touring = welcome.as_ref().is_some_and(|w| w.is(h));
                // What the film's window had to say, when it is that one; and whether the tour comes after it.
                // (Or a configuration that came from a file, in the settings' place.)
                let mut film = carried.take_if(|_| sheet.as_ref().is_some_and(|s| s.is(h))).map(|now| Said::Chosen(now, true));
                let mut tours = false;
                if let Some(open) = scene.as_mut().filter(|s| s.is(h)) {
                    film = Some(Said::Nothing);
                    let said = open.hear(&e, &painter)?;
                    if matches!(said, Said::Close | Said::Scene(_)) && let Some(mut gone) = scene.take() {
                        gone.leave();
                        if let Some(bar) = bars.first_mut() {
                            bar.bin(gone);
                        }
                    }
                    // (Closed without an answer nothing is written nor deleted: it is asked the next time lumbak starts.)
                    // The tour comes after it, whatever was chosen; but not if it couldn't be brought: then both come the next time.
                    if let Said::Scene(ask) = said {
                        tours = tour || fake!("--fake-moved");
                        let old = if fake!("--fake-moved") { migrate::pretend(&data, &made_up_pins()) } else { lumbak_platform::migrate::old_folder() };
                        if ask != bar::moved::Ask::Bring {
                            moved(&mut pins, (!trial || has("--data")).then_some(&*data));
                            old.into_iter().for_each(|old| migrate::done_with(old, placed));
                        } else if let Some((old, now)) = old.and_then(|old| migrate::answer(&old, &data, &chosen, &mut pins).map(|now| (old, now))) {
                            migrate::done_with(old, placed);
                            // What has a copy of something of the state: the icons, the apps' order (with nothing of the one they had, as at
                            // the start), and the Start menu while it is open. The bars show it, their folders and the tray's icons once the
                            // windows are looked at again, which the settings ask for: they go the way of those chosen by hand.
                            apps.reorder(&[], &pins);
                            bar::own_icons::anew(&pins, &now, &mut icons, &mut start);
                            start_has(&mut bars, &painter, &mut start, &pins)?;
                            film = Some(Said::Chosen(now, true));
                        } else {
                            tours = false;
                        }
                    }
                }
                let said = if film.is_some() {
                    film
                } else if let Some(open) = welcome.as_mut().filter(|_| touring) {
                    Some(open.hear(&e, &painter, &chosen)?)
                } else if let Some(open) = sheet.as_mut().filter(|s| s.is(h)) {
                    Some(open.hear(&e, &painter, &chosen)?)
                } else {
                    None
                };
                if let Some(said) = said {
                    match said {
                        // (The film's answer was seen to already.)
                        Said::Nothing | Said::Scene(_) | Said::Look(_) => {}
                        // (On the bar of the window's monitor, and with the keyboard, as a click on its pill.)
                        Said::Themes => if let Some(n) = (!bars.is_empty()).then(|| bars.iter().position(|bar| Some(bar.screen.rect) == main(&bars)).unwrap_or(0)) {
                            dismiss(&mut bars, &mut opened)?;
                            let n = hooks::of(&bars, n, Part::Status);
                            open_quick(&mut bars[n], &painter, &mut mind, heard, &tuned)?;
                            bars[n].quick_view(lumbak_core::quick::Tile::Theme);
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                            opened = Some((bars[n].screen.input(), GetForegroundWindow()));
                            post(WM_KEYBOARD);
                        },
                        Said::Latest => if let Some(on) = main(&bars) {
                            show_news(&mut latest, &engine, &painter, on, &mut pins, (!trial || has("--data")).then_some(&*data))?;
                        },
                        Said::Close | Said::Settings if touring => {
                            welcomed(&mut pins, (!trial || has("--data")).then_some(&*data));
                            if let Some(mut gone) = welcome.take() {
                                if let Some(bar) = bars.first_mut() {
                                    gone.finish(&painter, bar)?;
                                }
                                gone.leave();
                                if let Some(bar) = bars.first_mut() {
                                    bar.bin(gone);
                                }
                            }
                            if let (Said::Settings, Some(on)) = (said, main(&bars)) {
                                Sheet::open(&mut sheet, &engine, &painter, &chosen, on, tab)?;
                            }
                        }
                        Said::Carry(carry::Ask::Pins) => bar_pins::ask(trial),
                        Said::Carry(carry::Ask::Report) => if let Some(open) = &mut sheet {
                            carry::report(open.hwnd(), &chosen, &data, trial.then(|| data.join("report.txt")));
                            open.tell(&painter, &chosen)?;
                        },
                        Said::Carry(ask) => if let Some(open) = &mut sheet {
                            carry::press(ask, open.hwnd(), &chosen, &pins, trial.then(|| data.join("carried.toml")));
                            open.tell(&painter, &chosen)?;
                        },
                        Said::Settings => {}
                        Said::Page(page) if trial => eprintln!("would open {page}"),
                        Said::Page(page) => wins::launch(page),
                        Said::Close => {
                            if let Some(gone) = sheet.take() {
                                tab = gone.page();
                                gone.leave();
                                if let Some(bar) = bars.first_mut() {
                                    bar.bin(gone);
                                }
                            }
                        }
                        Said::Chosen(now, last) => {
                            let was = std::mem::replace(&mut chosen, now);
                            if was != chosen {
                                proof.of(&was);
                            }
                            if placed && was.start_with_windows != chosen.start_with_windows {
                                with_windows(chosen.start_with_windows);
                            } else if trial && was.start_with_windows != chosen.start_with_windows {
                                eprintln!("would {} with Windows", if chosen.start_with_windows { "start" } else { "no longer start" });
                            }
                            if was.islands_glass != chosen.islands_glass {
                                for bar in &mut bars {
                                    bar.look(look(&chosen))?;
                                }
                            }
                            let tabs = switch::wants(real, &chosen);
                            if switch::wants(real, &was) != tabs {
                                keys::switcher(tabs.0, switch_asked);
                                switcher.prepare(&chosen, &apps.all, &bars, &mut icons);
                                icons.fetch(icons_came);
                            }
                            // The strip is given back, or taken: windows reach the edge or stop at the bar.
                            if (was.hide_automatically, was.hide_only_covered) != (chosen.hide_automatically, chosen.hide_only_covered) {
                                bars.iter_mut().for_each(|b| b.hides(chosen.hide_automatically, chosen.hide_only_covered));
                                if take && was.hide_automatically != chosen.hide_automatically {
                                    let strips = strips(&bars);
                                    explorer.ask(move || reserve(strips));
                                }
                            }
                            if !chosen.start_windows {
                                pins.windows.clear();
                                start.windows_forgotten();
                            }
                            if was.vault_lock != chosen.vault_lock {
                                vaults.choose(chosen.vault_lock);
                            }
                            if was.update_channel != chosen.update_channel {
                                updater.turned(&chosen, &mut pins);
                            }
                            // Other bars: as when a monitor comes or goes.
                            if was.screens != chosen.screens && settling == 0 {
                                settling = SetTimer(None, 0, 10, None);
                            }
                            // And a bar is of one look, one language and at one edge for life: these go, and others come in their place.
                            let reworded = was.language != chosen.language && lang::choose(chosen.language);
                            lang::count(chosen.hours); // (the clock is told below, and the rest as it opens)
                            if reworded {
                                system.changed(); // (what the signs say is kept in `SYSTEM`)
                            }
                            // (So is what is written with another typeface: all of it again.)
                            let reworded = painter.write_with(chosen.font == settings::Font::Inter) || reworded;
                            if reworded || was.look != chosen.look || was.edge() != chosen.edge() {
                                bars.iter_mut().filter(|b| reworded || !b.suits(&chosen)).try_for_each(Bar::sink)?;
                                if settling != 0 {
                                    _ = KillTimer(None, settling);
                                }
                                settling = SetTimer(None, 0, 260, None);
                            }
                            if last {
                                _ = std::fs::create_dir_all(&data);
                                if let Err(e) = chosen.save(&data) {
                                    eprintln!("lumbak: the settings weren't saved: {e}");
                                }
                                again.want(&chosen, &mut mind.state);
                            }
                            accent::tell(&painter, &chosen, last)?;
                            if last {
                                bars.iter_mut().try_for_each(Bar::recolour)?;
                            }
                            if let Some(all) = bar::own_icons::follow(&chosen, last, &mut icons) && (all || chosen.icons_in_start) {
                                start.icons_again(None);
                            }
                            lumbak_compose::move_lightly(chosen.light_motion);
                            give(&mut bars, &painter, &mut start, &chosen)?;
                            // The pill and the clock say what the options have them say now.
                            mind.speak(&painter, &mut bars, &mut icons)?;
                            if (was.quiet_banners, was.pill_notifications, was.look) != (chosen.quiet_banners, chosen.pill_notifications, chosen.look) {
                                hush(&explorer, &data, &chosen, real && !fake, &mut hushed);
                            }
                            let (time, next) = bar_clock(&chosen);
                            _ = KillTimer(None, minute);
                            minute = SetTimer(None, 0, next, None);
                            for bar in &mut bars {
                                bar.tell(&time)?;
                            }
                            wins_changed(); // the marks under the apps follow an option
                            if real && wanting != wants(&chosen) {
                                wanting = wants(&chosen);
                                take_keys(wanting);
                            }
                            loads.want(&chosen);
                            ais.want(&chosen);
                            devices.want(&chosen);
                            talks.want(&chosen, &pins);
                            if let Some(open) = &mut sheet {
                                if reworded { open.reword(&painter, &chosen)? } else { open.tell(&painter, &chosen)? }
                            }
                            if let Some(open) = &mut welcome {
                                if reworded { open.renew(&painter, &chosen)? } else { open.tell(&painter, &chosen)? }
                            }
                            if let (true, Some(open)) = (reworded, &mut scene) {
                                open.renew(&painter)?;
                            }
                            if let (true, Some(open)) = (reworded, &mut latest) {
                                open.renew(&painter)?;
                            }
                        }
                    }
                    if let (true, Some(on)) = (tours, main(&bars)) {
                        Welcome::open(&mut welcome, &engine, &painter, &chosen, on)?;
                    }
                    continue;
                }
                let Some(i) = bars.iter().position(|b| b.screen.input() == h) else { continue };
                // What is on a window's card has the pointer first; then a live picture pulled out of the previews, until it
                // is let go.
                let left = match cards.point(&e, i, &mut bars, &painter)? {
                    pull::Left::All => pull.point(&e, i, &mut bars, &engine)?,
                    left => left,
                };
                let e = match left {
                    pull::Left::All => e,
                    pull::Left::This(e) => e,
                    pull::Left::Nothing => {
                        if let Some((window, heard)) = cards.turned.take()
                            && let Some(app) = apps.all.iter().find(|b| b.windows.iter().any(|w| w.hwnd == window))
                        {
                            mind.state.app_changed(&app.app, pill::Volume { level: (heard.level * 100.0).round() as u8, muted: heard.muted }, Instant::now());
                            mind.speak(&painter, &mut bars, &mut icons)?;
                        }
                        rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                        continue;
                    }
                    pull::Left::Done => {
                        ask(&mut wanted, &mut waiting, None, h, None);
                        rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                        bars[i].peek(&engine, &painter, None, &[])?;
                        continue;
                    }
                };
                // The menus of a menu bar: one opens as the button goes down on its word, and then any other as the pointer, or an arrow, gets to its.
                let word = match e {
                    Event::Press(_, x, y) | Event::Click(_, x, y) | Event::Move(_, x, y) => bars[i].word_at(x, y),
                    Event::Key(_, key @ (0x25 | 0x27)) => bars[i].word_beside(key == 0x27),
                    _ => None,
                };
                if let Some(word) = word {
                    match (&e, bars[i].word_open()) {
                        (Event::Click(..), _) => continue,
                        (Event::Press(..), Some(open)) if open == word => {
                            dismiss(&mut bars, &mut opened)?;
                            continue;
                        }
                        (Event::Move(..), open) if open.is_none_or(|open| open == word) => {}
                        _ => {
                            ask(&mut wanted, &mut waiting, None, h, None);
                            rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                            about = word_opens(&mut bars, i, (&engine, &painter), word, &apps, &mut opened)?;
                            if !trial {
                                post(WM_KEYBOARD);
                            }
                            continue;
                        }
                    }
                }
                // A menu that shows hears of a click on it and of the keys first.
                let act = match e {
                    Event::Click(_, x, y) if bars[i].on_menu(x, y) => {
                        bars[i].press(None)?;
                        let Some(act) = bars[i].act_at(x, y) else { continue };
                        Some(act)
                    }
                    Event::Key(_, 0x1B /* Esc */) if bars[i].menu_shown() => {
                        dismiss(&mut bars, &mut opened)?;
                        continue;
                    }
                    Event::Key(_, key) if bars[i].menu_shown() => {
                        let Some(act) = bars[i].menu_key(key)? else { continue };
                        Some(act)
                    }
                    _ => None,
                };
                // Where the pins are written down. None in a trial with no folder of its own.
                let keep = (!trial || has("--data")).then_some(&*data);
                if let Some(Act::Word(words::Do::Ask(action))) = act {
                    bars[i].word_asks(&engine, &painter, action)?;
                    continue;
                }
                if let Some(act) = act {
                    dismiss(&mut bars, &mut opened)?;
                    match (act, about.take()) {
                        (Act::Window(w), _) if trial && !wins::ours(w) => eprintln!("would go to a window"),
                        (Act::Window(w), _) => wins::activate(w),
                        (Act::New | Act::Minimize | Act::Close | Act::End | Act::Tasks | Act::Quit, _) if trial => eprintln!("would do: {act:?}"),
                        (Act::Quit, _) => PostQuitMessage(0),
                        // A window of its own: open already, it comes to the front.
                        // Of a notification.
                        (Act::Clear(spot), _) => silence::clear(spot, &mind.held, (fake, trial)),
                        (Act::Hush(id), _) => {
                            mind.hush(id, bars[i].noticed(), (fake, trial));
                            if mail::is(id) {
                                chosen.mail_notices = false;
                                mails_kept(&chosen, keep, sheet.as_mut(), &painter)?;
                            }
                        }
                        (Act::Notices, _) if trial => eprintln!("would do: {act:?}"),
                        (Act::Notices, _) => wins::launch("ms-settings:notifications"),
                        (Act::Settings, _) => Sheet::open(&mut sheet, &engine, &painter, &chosen, bars[i].screen.rect, tab)?,
                        (Act::Update, _) => update::press(),
                        (Act::Word(what), app) => word_does(what, app.as_ref(), &apps),
                        (Act::Lock, _) => {
                            chosen.lock_bar ^= true;
                            if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| chosen.save(dir))) {
                                eprintln!("lumbak: the settings weren't saved: {e}");
                            }
                            bars.iter_mut().try_for_each(|bar| bar.set(&chosen))?;
                            if let Some(open) = &mut sheet {
                                open.tell(&painter, &chosen)?;
                            }
                        }
                        (Act::Rename, Some(b)) => {
                            let room = &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons };
                            folders::rename(room, i, &b.app, &apps, &mut opened)?;
                            if !trial {
                                post(WM_KEYBOARD);
                            }
                        }
                        (Act::New, Some(b)) => wins::launch(&b.app),
                        (Act::Minimize, Some(b)) => b.windows.iter().for_each(|w| wins::minimize(w.hwnd)),
                        (Act::Close, Some(b)) => b.windows.iter().for_each(|w| wins::close_window(w.hwnd)),
                        (Act::End, Some(b)) => wins::end_task(&b.windows.iter().map(|w| w.hwnd).collect::<Vec<_>>()),
                        (Act::Tasks, _) => wins::launch("taskmgr.exe"),
                        (Act::Vault(act), _) => {
                            vault_does(&mut bars, i, act, &mut *vaults, &mut opened)?;
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                        }
                        (Act::Tray(tile, on), _) => {
                            signs::pin(&mut pins, tile, on, (!trial || has("--data")).then_some(&*data));
                            tray_keys = signs::sign(&mut bars, &painter, &SYSTEM.lock().unwrap().0, &mut pins)?;
                        }
                        (Act::Keys(tile), _) => {
                            bars[i].keys_open(tile);
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                        }
                        (Act::Mail(act), _) => {
                            if let mail_view::Asked::Web(page) = bars[i].mail_does(act, &mut mails, &mut chosen) {
                                start_away(&mut bars, i, &mut opened, false)?;
                                really(act, move || wins::launch(page));
                            }
                            bars[i].mail(&mails);
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                        }
                        (Act::Icon, Some(b)) => {
                            Sheet::open(&mut sheet, &engine, &painter, &chosen, bars[i].screen.rect, Sheet::ICONS)?;
                            if let Some(open) = &mut sheet {
                                open.pick(&painter, &chosen, &b.app)?;
                            }
                        }
                        (Act::Configure(widget), _) => {
                            Sheet::open(&mut sheet, &engine, &painter, &chosen, bars[i].screen.rect, Sheet::WIDGETS)?;
                            if let Some(open) = &mut sheet {
                                open.widget(&painter, &chosen, widget)?;
                            }
                        }
                        (Act::Wake, _) => lumbi.turn(),
                        (Act::Unhook(part), _) => {
                            chosen.hook(part, None, None);
                            if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| chosen.save(dir))) {
                                eprintln!("lumbak: the settings weren't saved: {e}");
                            }
                            bars.iter_mut().try_for_each(|bar| bar.set(&chosen))?;
                            if let Some(open) = &mut sheet {
                                open.tell(&painter, &chosen)?;
                            }
                        }
                        (Act::Far(on), _) => far(on, &mut chosen, keep, &mut bars, &mut sheet, &painter)?,
                        (Act::Hide(widget), _) => {
                            chosen.turn(widget);
                            if let Some(Err(e)) = keep.map(|dir| chosen.save(dir)) {
                                eprintln!("lumbak: the settings weren't saved: {e}");
                            }
                            bars.iter_mut().try_for_each(|bar| bar.set(&chosen))?;
                            loads.want(&chosen);
                            ais.want(&chosen);
                            devices.want(&chosen);
                            talks.want(&chosen, &pins);
                            if let Some(open) = &mut sheet {
                                open.tell(&painter, &chosen)?;
                            }
                        }
                        (choice @ (Act::Pin | Act::Unpin | Act::Undo), Some(b)) => {
                            match choice {
                                // It stays where it is: after the pins there are before it.
                                Act::Pin => {
                                    let before = apps.list.iter().take_while(|a| !wins::same_key(&a.app, &b.app)).flat_map(|a| folding::inside(&a.app)).filter(|a| state::is_pinned(&pins, a)).count();
                                    state::pin(&mut pins, &b.app, Some(before))
                                }
                                Act::Undo => folding::undo(&mut pins, &b.app),
                                _ => state::unpin(&mut pins, &b.app),
                            }
                            if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| pins.save(dir))) {
                                eprintln!("lumbak: the pins weren't saved: {e}");
                            }
                            wins_changed(); // the bar shows them
                        }
                        // Of the Start menu: it goes with what is asked of the PC, and shows the rest.
                        (Act::Thing(what), Some(b)) => {
                            if let Some(ask) = bar::start_asks(what, &b.app) {
                                start_does(&mut bars, i, &mut start, &mut opened, ask, trial)?;
                                continue;
                            }
                            if start_keep(&mut bars, &painter, &mut start, (&mut pins, keep), what, &b.app, trial)? {
                                mind.speak(&painter, &mut bars, &mut icons)?; // (its panel may be of another height)
                            }
                        }
                        _ => {}
                    }
                    if let Act::Clear(_) | Act::Hush(_) = act {
                        if let (true, Act::Clear(Spot::Dismiss(id))) = (bars[i].noticed(), act) {
                            mind.state.away(id, Instant::now());
                        }
                        mind.speak(&painter, &mut bars, &mut icons)?;
                    }
                    continue;
                }
                if lumbi.takes_keys(&e, &bars[i]) {
                    opened = Some((h, GetForegroundWindow()));
                    post(WM_KEYBOARD);
                }
                if lumbi.event(&e, &bars[i], &m, &apps) {
                    if matches!(e, Event::Click(..)) { bars[i].press(None)?; _ = ReleaseCapture(); }
                    continue;
                }
                // A folder's name that was being written is kept by a press anywhere else, and by the keyboard's going.
                if bars[i].naming() && match e {
                    Event::Press(_, x, y) => bars[i].hit(x, y) != Some(Hit::Head),
                    Event::Away(_) | Event::Menu(..) => true,
                    _ => false,
                } {
                    folders::named(&mut bars[i], &painter, &mut start, &mut pins, keep, true)?;
                }
                // What is dragged along the bar has the pointer before the rest.
                let order = (chosen.order, chosen.order_cuts, chosen.start_side, chosen.hooks.clone());
                if hand::point(&e, i, &mut hand::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons, apps: &mut apps, pins: &mut pins, chosen: &mut chosen, data: keep, trial })? {
                    folders::done(&e, &mut bars, i, &mut opened)?;
                    // The settings, if open, hold what every choice in them would leave: with this order now.
                    if let Some(open) = sheet.as_mut().filter(|_| (chosen.order, chosen.order_cuts, chosen.start_side, chosen.hooks.clone()) != order) {
                        open.tell(&painter, &chosen)?;
                    }
                    continue;
                }
                match e {
                    Event::Move(h, x, y) => {
                        bars[i].screen.light(chosen.pointer_light.then_some((x, y)));
                        // (In a trial the clicks are posted: Windows knows of no button down.)
                        if GetKeyState(0x01 /* the left button */) >= 0 && !trial {
                            if bars[i].drop_slider()? {
                                tune(&mut bars, &painter, heard, &tuned, leaving)?; // (a tile goes back)
                            }
                            start_ordered(&mut bars[i], &painter, &mut start, &mut pins, keep)?;
                            bars[i].tray_lost();
                        } else if bars[i].drag_pin(&painter, &mut start, (x, y))? {
                            continue;
                        } else if let Some((spot, part)) = bars[i].drag(x, y)? {
                            // A slider held follows the pointer wherever it goes.
                            slide(spot, part, &mut heard, &mut tuned);
                            if spot == Spot::Black {
                                quick::dress(spot, part, &mut chosen, &mut bars, sheet.as_mut(), &painter, None)?;
                            }
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                            continue;
                        } else if bars[i].notes_drag(&painter, x, y)? {
                            continue;
                        }
                        bars[i].notes_beam(Some((x, y)));
                        // A tray icon in the hand. Taken with the drawer closed, that opens by itself.
                        let moved = bars[i].tray_move(&painter, x, y)?;
                        if moved == Moved::Taken {
                            ask(&mut wanted, &mut waiting, None, h, None);
                            if bars[i].peeked().is_some() {
                                bars[i].peek(&engine, &painter, None, &[])?;
                            }
                            if bars[i].is_menu() {
                                if !bars[i].tray_spread() {
                                    bars[i].spread_tray(&painter)?;
                                }
                            } else if bars[i].opened() != Some(Panel::Drawer) {
                                signs::open(&mut bars, i, &engine, &painter, &mut opened)?;
                            }
                        }
                        // (Nor does what came under the pointer that opened it light up, till that goes somewhere.)
                        if moved != Moved::Not || opener.rests(h, (x, y), bars[i].screen.scale, bars[i].opened()) {
                            continue;
                        }
                        bars[i].point(Some((x, y)))?;
                        // Resting on an app shows its name, then its windows; on those, keeps them.
                        // On the rest (no panel out): what it is, in words.
                        let hit = bars[i].hit(x, y);
                        devices::near(hit == Some(Hit::Widget(Widget::Devices)));
                        let on = match hit.map(Bar::tip_of) {
                            Some(at @ (Hit::Quick(..) | Hit::Found(_) | Hit::Home(Spot::Plan(_) | Spot::Daily))) => bars[i].tells(at).then_some((at, false)),
                            // (The Start menu is where they would be; or an open folder, whose own apps have them.)
                            _ if bars[i].opened() == Some(Panel::Start) => None,
                            Some(at @ Hit::Lumbi(key)) => bars[i].lumbi_tip(key, &lumbi).map(|_| (at, false)),
                            Some(Hit::Peek(_)) => bars[i].peeked().map(|p| (p.0, true)),
                            _ if bars[i].opened() == Some(Panel::Folder) && !matches!(hit, Some(Hit::Inside(_))) => None,
                            Some(at @ (Hit::App(_) | Hit::Inside(_))) => apps.under(&bars[i], i, at).map(|b| (at, !b.windows.is_empty() && !folders::is(&b.app))),
                            Some(at @ (Hit::Tray(_) | Hit::Choice(_) | Hit::Choose(_) | Hit::Arrow | Hit::System | Hit::Seek | Hit::Clock | Hit::Start | Hit::Sign(_) | Hit::Notes | Hit::Desktop | Hit::Tasks | Hit::Again | Hit::Bluetooth | Hit::Talk(_) | Hit::Home(_) | Hit::Widget(Widget::Lumbi))) if bars[i].tells(at) => Some((at, false)),
                            _ => None,
                        };
                        ask(&mut wanted, &mut waiting, shown(&bars), h, on);
                        let card = match hit {
                            // (Not from its cross: the dark would cover what the app asks before it closes.)
                            Some(Hit::Peek(_)) if bars[i].control_at(x, y).is_some_and(|c| c.1 == bar::Control::Close) => None,
                            Some(Hit::Peek(n)) => bars[i].peeked().and_then(|p| p.1.get(n).copied()),
                            _ => None,
                        };
                        rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, card)?;
                    }
                    // (Moves posted by a trial have no pointer behind them: Windows says at once that it left.)
                    Event::Out(_) if trial => {}
                    Event::Out(h) => {
                        bars[i].screen.light(None);
                        if GetKeyState(0x01) >= 0 {
                            bars[i].tray_lost(); // the button came up where we do not hear of it
                        }
                        bars[i].press(None)?;
                        bars[i].point(None)?;
                        bars[i].notes_beam(None);
                        devices::near(false);
                        ask(&mut wanted, &mut waiting, shown(&bars), h, None);
                        rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                    }
                    // Over the pill or the status: the volume, 2 % a notch. The pill shows it at once;
                    // Windows is told off the loop (its sound service may take its time).
                    Event::Wheel(h, x, y, notches) | Event::Sideways(h, x, y, notches) => {
                        let at = (x - bars[i].screen.rect.left as f32, y - bars[i].screen.rect.top as f32);
                        // It is still an app's, whatever is there now.
                        if let Some(app) = turned.goes_on((x, y)).and_then(|of| apps.all.iter().find(|b| b.app == of)).filter(|_| bars[i].peeked().is_none()).cloned() {
                            if let Some(volume) = turned.wheel(&app, notches) {
                                mind.state.app_changed(&app.app, volume, Instant::now());
                                mind.speak(&painter, &mut bars, &mut icons)?;
                            }
                            continue;
                        }
                        // The AI's panel turns its pages.
                        if bars[i].pages_at(at.0, at.1) {
                            ais.roll(&mut bars[i], &painter, notches)?;
                            continue;
                        }
                        // And the month under the quick settings turns, by itself.
                        if let Some(turns) = bars[i].month_rolls(at, notches) {
                            if let Some(spot) = turns {
                                mind.turn_month(spot);
                                mind.speak(&painter, &mut bars, &mut icons)?;
                            }
                            continue;
                        }
                        // The card of what is playing goes to another that has something to play.
                        if mind.has_sources() && bars[i].on_card(at) {
                            if let Some(to) = mind.rolls(if matches!(e, Event::Sideways(..)) { notches } else { -notches }) {
                                mind.goes_to(to, &mut bars, &painter, &mut icons)?;
                            }
                            continue;
                        }
                        // A subview of the status pill's rolls, if it is longer than its place.
                        if bars[i].notes_rolls(&painter, at, notches)? || bars[i].quick_rolls(&painter, at, notches)? || bars[i].lumbi_rolls(&painter, &lumbi, at, notches)? {
                            continue;
                        }
                        // And so does the status pill's, where its small tiles are in several.
                        if bars[i].quick_turns(at, notches) {
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                            continue;
                        }
                        // Along a row that is wider than the screen: the sideways one, and the other with Shift or
                        // where it has nothing else to do.
                        let side = matches!(e, Event::Sideways(..));
                        // (On a flat bar, from one row of apps to another, over them alone.)
                        let along = if bars[i].flat() { bars[i].on_rows(at.0, at.1) } else { side || GetKeyState(0x10 /* Shift */) < 0 || matches!(bars[i].hit(at.0, at.1).map(|hit| bars[i].meant(hit)), None | Some(Hit::App(_) | Hit::Start | Hit::Widget(_) | Hit::Clock)) };
                        if along && bars[i].travel(if side { notches } else { -notches })? {
                            // What was over an app went by with it; and another thing is under the pointer.
                            ask(&mut wanted, &mut waiting, None, h, None);
                            rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                            if bars[i].peeked().is_some() {
                                bars[i].peek(&engine, &painter, None, &[])?;
                            }
                            bars[i].point(Some(at))?;
                            // (An app in the hand goes into the row that came.)
                            if bars[i].carrying() {
                                hand::point(&Event::Move(h, at.0, at.1), i, &mut hand::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons, apps: &mut apps, pins: &mut pins, chosen: &mut chosen, data: keep, trial })?;
                            }
                            continue;
                        }
                        if side {
                            continue;
                        }
                        // How loud an app is, wherever its line is: the status panel, a block of the Start menu, the big player.
                        if let Some(Hit::Quick(spot @ Spot::App(id), _) | Hit::Home(spot @ Spot::App(id))) = bars[i].hit(at.0, at.1) {
                            if let Some(now) = mixer::level(id) {
                                slide(spot, (now + notches * 0.02).clamp(0.0, 1.0), &mut heard, &mut tuned);
                                tune(&mut bars, &painter, heard, &tuned, leaving)?;
                                if bars.iter().any(Bar::playing) {
                                    mind.speak(&painter, &mut bars, &mut icons)?;
                                }
                            }
                            continue;
                        }
                        // (What else is in a block has no use for it: the menu's.)
                        if let Some(Hit::Found(_) | Hit::Quick(..) | Hit::Home(_)) = bars[i].hit(at.0, at.1).filter(|hit| matches!(hit, Hit::Found(_)) || bars[i].on_blocks(at.0, at.1)) {
                            bars[i].start_wheel(&painter, &mut start, at, notches)?;
                            continue;
                        }
                        if bars[i].roll(&painter, &mut icons, at, notches)? {
                            icons.fetch(icons_came);
                            continue;
                        }
                        // Over an app: how loud that one is, on the main pill. (A flat bar has none to show it.)
                        if let Some(on @ (Hit::App(_) | Hit::Inside(_))) = bars[i].hit(at.0, at.1)
                            && !bars[i].flat()
                            && matches!(bars[i].opened(), None | Some(Panel::Folder))
                        {
                            if let Some(app) = apps.under(&bars[i], i, on).filter(|b| !b.windows.is_empty() && !folders::is(&b.app))
                                && let Some(volume) = turned.wheel(app, notches)
                            {
                                mind.state.app_changed(&app.app, volume, Instant::now());
                                mind.speak(&painter, &mut bars, &mut icons)?;
                            }
                            continue;
                        }
                        // With the status panel open the wheel moves the slider it is over, and nothing anywhere else.
                        if bars[i].opened() == Some(Panel::Quick) {
                            // (Among the themes: how dark it is, or the next one.)
                            if bars[i].choosing() {
                                let (spot, part) = if let Some(Hit::Quick(Spot::Black, _)) = bars[i].hit(at.0, at.1) {
                                    (Spot::Black, (f32::from(chosen.quick_black) / 100.0 + notches.signum() * 0.05).clamp(0.0, 1.0))
                                } else {
                                    (Spot::Theme(bars[i].next_theme(notches < 0.0)), 0.0)
                                };
                                quick::dress(spot, part, &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?;
                                tune(&mut bars, &painter, heard, &tuned, leaving)?;
                                continue;
                            }
                            let (spot, now) = match bars[i].hit(at.0, at.1) {
                                Some(Hit::Quick(Spot::Volume, _)) => (Spot::Volume, heard.map(|s| s.volume)),
                                Some(Hit::Quick(Spot::Bright(n), _)) => (Spot::Bright(n), tuned.screens.get(n).and_then(|s| s.percent).map(|p| p as f32 / 100.0)),
                                _ => continue,
                            };
                            if let Some(now) = now {
                                slide(spot, (now + notches * 0.02).clamp(0.0, 1.0), &mut heard, &mut tuned);
                                tune(&mut bars, &painter, heard, &tuned, leaving)?;
                            }
                            continue;
                        }
                        if let Some(Hit::Home(Spot::Verses)) = bars[i].hit(at.0, at.1) {
                            bars[i].roll_lyrics(&painter, notches)?;
                            continue;
                        }
                        // Over the pill while it tells of what an app plays: that app's.
                        if bars[i].opened().is_none()
                            && matches!(bars[i].hit(at.0, at.1), Some(Hit::Pill | Hit::Home(_)))
                            && let Some(app) = pill::plays(&mind.state, Instant::now()).and_then(|key| apps.all.iter().find(|b| wins::same_key(&b.app, &key) && !b.windows.is_empty())).filter(|b| !turned.is_silent(&b.app))
                        {
                            if let Some(volume) = turned.wheel(app, notches) {
                                mind.state.app_changed(&app.app, volume, Instant::now());
                                mind.speak(&painter, &mut bars, &mut icons)?;
                            }
                            continue;
                        }
                        if let (Some(Hit::Pill | Hit::System | Hit::Sign(_) | Hit::Tray(_) | Hit::Arrow | Hit::Quick(..) | Hit::Flyout), Some(s)) = (bars[i].hit(at.0, at.1).map(|hit| if hit == Hit::Notes && bars[i].joined() && bars[i].opened().is_none() { Hit::System } else { bars[i].meant(hit) }), heard) {
                            let to = (s.volume + notches * 0.02).clamp(0.0, 1.0);
                            heard = Some(status::Sound { volume: to, ..s });
                            if !bars.iter().any(tuned_to) {
                                mind.state.volume_changed(pill::Volume { level: (to * 100.0).round() as u8, muted: s.muted }, Instant::now());
                                mind.speak(&painter, &mut bars, &mut icons)?;
                            }
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                            volume(to);
                        }
                    }
                    // A flyout of Windows' that is open closes, and its own button won't open it again.
                    Event::Press(h, x, y) => {
                        flyouts::press();
                        // A menu goes as soon as the button is down anywhere else.
                        shut = bars[i].menu_shown() && match bars[i].beneath(x, y) {
                            Some(Hit::Found(_)) => true,
                            Some(Hit::App(n)) => bars[i].together(n) && apps.on(i).get(n).zip(about.as_ref()).is_some_and(|(a, b)| a.app == b.app),
                            _ => false,
                        };
                        if !bars[i].on_menu(x, y) {
                            dismiss(&mut bars, &mut opened)?;
                        }
                        // (The panel stayed while the user was on a mail provider's page: the keyboard comes back to it.)
                        if (bars[i].mail_waits() || bars[i].vault_waits()) && matches!(bars[i].hit(x, y), Some(Hit::Quick(..))) {
                            post(WM_KEYBOARD);
                        }
                        // (So does the keyboard from a notification's box.)
                        unboxed = bars[i].answering() && !matches!(bars[i].hit(x, y), Some(Hit::Home(Spot::Answer(_) | Spot::Send(_))));
                        if unboxed {
                            bars[i].answer_left(&painter)?;
                        }
                        bars[i].press(Some((x, y)))?;
                        // And a tray icon, which may be on its way elsewhere. (A trial's button isn't down.)
                        if bars[i].tray_down(x, y) && !trial {
                            SetCapture(h);
                        }
                        // So is a slider, which goes to the pointer.
                        if let Some((spot, part)) = bars[i].grab(x, y)? {
                            SetCapture(h);
                            slide(spot, part, &mut heard, &mut tuned);
                            if spot == Spot::Black {
                                quick::dress(spot, part, &mut chosen, &mut bars, sheet.as_mut(), &painter, None)?;
                            }
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                        } else if bars[i].take_pin(&start, x, y) || bars[i].notes_press(&painter, x, y)? {
                            SetCapture(h);
                        }
                    }
                    // The keys of a tile are being chosen: every one is for that.
                    Event::Key(_, key) if bars[i].keys_of().is_some() => {
                        shortcuts.key((key, i), &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?;
                        tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    }
                    // A notification's box to answer in, open, comes before anything else.
                    Event::Key(_, key) if bars[i].answers(key) => {
                        if let Some(id) = bars[i].answer_key(&painter, key)? {
                            send_answer(&mut bars[i], &painter, &mut mind, id, fake)?;
                            mind.speak(&painter, &mut bars, &mut icons)?;
                        }
                    }
                    Event::Char(_, unit) if bars[i].answering() || bars[i].answer_ready(unit) => match unit {
                        // Ctrl+V. (What the user has copied isn't read in a trial.)
                        0x16 if { bars[i].answer_begins(); fake || trial } => reply::tell(reply::Word::Pasted("and this was pasted, from two lines\r\nthat nobody had copied".into())),
                        0x16 => _ = std::thread::spawn(|| {
                            if let Some(text) = clipboard::text(reply::LONG) {
                                reply::tell(reply::Word::Pasted(text));
                            }
                        }),
                        _ => bars[i].answer_typed(&painter, [unit].into_iter())?,
                    },
                    // The open folder's name, while it is written.
                    Event::Key(_, key) if bars[i].naming() => {
                        if let 0x0D | 0x1B /* Enter, Esc */ = key {
                            folders::named(&mut bars[i], &painter, &mut start, &mut pins, keep, key == 0x0D)?;
                        }
                    }
                    Event::Char(_, unit) if bars[i].naming() => match unit {
                        0x16 if trial => reply::tell(reply::Word::Pasted("a name nobody had copied".into())),
                        0x16 => _ = std::thread::spawn(|| {
                            if let Some(text) = clipboard::text(folding::NAME) {
                                reply::tell(reply::Word::Pasted(text));
                            }
                        }),
                        _ => bars[i].name_typed([unit].into_iter())?,
                    },
                    // A mailbox that is being added. (Esc and the mouse's back button leave it, as any other page.)
                    Event::Key(_, key) if !matches!(key, 0x1B | BACK) && bars[i].mail_writes() => {
                        if let Some(act) = bars[i].mail_key(key, GetKeyState(0x11 /* Ctrl */) < 0, GetKeyState(0x10 /* Shift */) < 0) {
                            _ = bars[i].mail_does(act, &mut mails, &mut chosen);
                        }
                        bars[i].mail(&mails);
                        tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    }
                    Event::Char(_, unit) if bars[i].mail_writes() => {
                        // (Ctrl+V. What the user has copied isn't read in a trial.)
                        if unit == 0x16 { bars[i].mail_paste(fake || trial) } else { bars[i].mail_typed(unit) }
                        tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    }
                    // The passwords have the keyboard while their subview is open: the search, or what is to be written.
                    Event::Key(_, key) if !matches!(key, 0x1B | BACK) && bars[i].vaulting() => {
                        vaults.used();
                        if let Some(act) = bars[i].vault_key(key, GetKeyState(0x11 /* Ctrl */) < 0, GetKeyState(0x10 /* Shift */) < 0) {
                            _ = bars[i].vault_does(act, &mut *vaults);
                            bars[i].vaults(&*vaults);
                        }
                        tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    }
                    Event::Char(_, unit) if bars[i].vaulting() => {
                        vaults.used();
                        // (Ctrl+V. What the user has copied isn't read in a trial.)
                        if unit == 0x16 {
                            bars[i].vault_paste(fake || trial);
                        } else if let Some(act) = bars[i].vault_typed(unit) {
                            _ = bars[i].vault_does(act, &mut *vaults);
                            bars[i].vaults(&*vaults);
                        }
                        tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    }
                    // The calculator has what is typed: only Esc and the mouse's back button leave it. (Delete is its C.)
                    Event::Key(_, key) if bars[i].calculating() && !matches!(key, 0x1B | BACK) => {
                        if key == 0x2E {
                            bars[i].calc_press(&painter, lumbak_core::calc::Key::Clear)?;
                        }
                    }
                    Event::Char(_, unit) if bars[i].calculating() => bars[i].calc_typed(&painter, unit)?,
                    // And so have the notes. (Esc and that button leave one thing at a time: a box, the note, and then the subview.)
                    Event::Key(_, 0x1B | BACK) if bars[i].notes_back(&painter)? => {}
                    Event::Key(_, key) if bars[i].noting() && !matches!(key, 0x1B | BACK) => bars[i].notes_key(&painter, key)?,
                    Event::Char(_, unit) if bars[i].noting() => bars[i].notes_typed(&painter, unit)?,
                    // The arrows go from one theme to another.
                    Event::Key(_, key @ (0x25 | 0x27)) if bars[i].choosing() => {
                        let to = Spot::Theme(bars[i].next_theme(key == 0x27));
                        quick::dress(to, 0.0, &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?;
                        tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    }
                    // Esc, Backspace and the mouse's back button leave a subview of the status panel for the first one.
                    Event::Key(_, 0x1B | 0x08 | BACK) if bars[i].viewing() => {
                        bars[i].quick_back();
                        tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    }
                    // And the one of the tray's drawer.
                    Event::Key(_, 0x1B) if bars[i].sorting() => bars[i].sort_icons(&painter, false)?,
                    // Esc ends the edit mode of the status panel's tiles, and the next one the panel.
                    Event::Key(_, 0x1B) if bars[i].editing() => {
                        bars[i].quick_edit(false);
                        tune(&mut bars, &painter, heard, &tuned, leaving)?;
                    }
                    // The Start menu's keys and what is typed in it. (With our menu over it, that one's.)
                    Event::Key(_, key) if bars[i].starting() => {
                        // (Shift+Enter, and Windows' own Ctrl+Shift+Enter: as administrator.)
                        let raised = key == 0x0D && GetKeyState(0x10 /* Shift */) < 0;
                        match if raised { bars[i].start_raise(&painter, &mut start)? } else { bars[i].start_key(&painter, &mut start, key)? } {
                            Some(Ask::Keep(what, key)) => {
                                if start_keep(&mut bars, &painter, &mut start, (&mut pins, keep), what, &key, trial)? {
                                    mind.speak(&painter, &mut bars, &mut icons)?;
                                }
                            }
                            Some(ask) => start_does(&mut bars, i, &mut start, &mut opened, ask, trial)?,
                            None => {}
                        }
                    }
                    Event::Char(_, unit) => {
                        if !bars[i].menu_shown() {
                            start.has_ours(&painter, &chosen)?;
                            bars[i].start_typed(&painter, &mut start, unit)?;
                        }
                    }
                    // (Not from under a second click on an icon in the drawer, nor its program's menu.)
                    Event::Away(_) if clicks.waits != 0 => {}
                    // (Nor while the user is on the page where the password of a mailbox is made.)
                    Event::Away(_) if bars[i].mail_waits() || bars[i].vault_waits() => {}
                    // A panel goes when the keyboard does (a click elsewhere), and at Esc, which gives
                    // the keyboard back to whoever had it.
                    Event::Away(_) | Event::Key(..) => {
                        if matches!(e, Event::Away(_) | Event::Key(_, 0x1B /* Esc */)) && opened.is_some_and(|(of, _)| of == h) {
                            bars[i].answer_left(&painter)?;
                            bars[i].open(None)?;
                            if let (Event::Key(..), Some((_, before))) = (&e, opened.take()) {
                                _ = SetForegroundWindow(before);
                            }
                            opened = None;
                        }
                    }
                    Event::Click(h, x, y) => {
                        bars[i].press(None)?;
                        _ = ReleaseCapture();
                        // A tile of the user's was only pressed, in the edit mode of the status panel: its keys.
                        if let Some(tile) = bars[i].tile_pressed() {
                            bars[i].keys_open(tile);
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                            continue;
                        }
                        // A tile of the status panel was in the hand, or down there: it is no click.
                        if let Some(change) = bars[i].tile_dropped() {
                            quick::edit(&change, &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?;
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                            continue;
                        }
                        // (How dark the panel is, is written down when it is let go.)
                        if bars[i].holds(Spot::Black) {
                            let is = f32::from(chosen.quick_black) / 100.0;
                            quick::dress(Spot::Black, is, &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?;
                        }
                        if start_ordered(&mut bars[i], &painter, &mut start, &mut pins, keep)? {
                            continue;
                        }
                        // A slider was held: the button coming up is no click.
                        if let_go(&mut bars, i, &painter, &mut mind, &mut icons, fake, trial)? {
                            continue;
                        }
                        // Nor what is written, if it was being selected.
                        if bars[i].notes_drop() {
                            continue;
                        }
                        // Nor was it if a tray icon was dragged: it stays where it was let go.
                        if let Some((key, dropped)) = bars[i].tray_up() {
                            if let Some(dropped) = dropped {
                                signs::moved(&mut pins, &tray_keys, &dropped, &data);
                            }
                            tray_keys = signs::sign(&mut bars, &painter, &SYSTEM.lock().unwrap().0, &mut pins)?;
                            if bars[i].drawer_done(&key) {
                                start_away(&mut bars, i, &mut opened, true)?;
                            } else if bars[i].opened() == Some(Panel::Drawer) && !trial {
                                post(WM_KEYBOARD); // to know when to go: a drag that opened it left it where it was
                            }
                            continue;
                        }
                        // (Which of the signs it was is only for their names.)
                        let hit = bars[i].hit(x, y).map(|hit| if matches!(hit, Hit::Sign(_)) && bars[i].flyout_of(hit).is_none() { Hit::System } else { bars[i].meant(hit) });
                        let hit = opener.click(h, (x, y), bars[i].screen.scale, hit, bars[i].opened());
                        let flyout = hit.and_then(|hit| bars[i].flyout_of(hit));
                        // (On the desktop, which this looks like, the panel would hear of it by losing the keyboard.)
                        if hit.is_none() && bars[i].in_air(x, y) {
                            if let Some(open) = opened.and_then(|(of, _)| bars.iter().position(|b| b.screen.input() == of)) {
                                start_away(&mut bars, open, &mut opened, true)?;
                            }
                            continue;
                        }
                        // A click on a live picture brings that window; any click puts them away.
                        if let (Some(Hit::Peek(n)), Some((_, windows))) = (hit, bars[i].peeked()) {
                            let window = windows[n];
                            // (The folder it is of an app of goes with them, and the keyboard to the window.)
                            if bars[i].opened() == Some(Panel::Folder) {
                                start_away(&mut bars, i, &mut opened, false)?;
                            }
                            if !trial || wins::ours(window) {
                                wins::activate(window);
                            } else {
                                eprintln!("would go to a window");
                            }
                        }
                        // (But one on the very icon whose windows are out: the pointer is still there, and so are they.)
                        let stays = bars[i].peeked().filter(|(on, windows)| hit == Some(*on) && !windows.is_empty()).map(|(on, _)| (on, true));
                        ask(&mut wanted, &mut waiting, stays.and_then(|_| shown(&bars)), h, stays);
                        rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                        if stays.is_none() && bars[i].peeked().is_some() {
                            bars[i].peek(&engine, &painter, None, &[])?;
                        }
                        // With Ctrl on an app: it is muted, or heard again, and the pill says so. (A flat bar has none to say it.)
                        if let Some(on @ (Hit::App(_) | Hit::Inside(_))) = hit
                            && GetKeyState(0x11 /* Ctrl */) < 0
                            && !bars[i].flat()
                            && matches!(bars[i].opened(), None | Some(Panel::Folder))
                            && let Some(app) = apps.under(&bars[i], i, on).filter(|b| !b.windows.is_empty() && !folders::is(&b.app))
                        {
                            if let Some(volume) = turned.mute(app) {
                                mind.state.app_changed(&app.app, volume, Instant::now());
                                mind.speak(&painter, &mut bars, &mut icons)?;
                            }
                            continue;
                        }
                        // In the open panel: a button does its thing, and the rest of it nothing.
                        match hit {
                            // The Start menu's tile (Windows' own is opened further down), and what is in the menu.
                            Some(Hit::Start) if own_start(&chosen) => {
                                if start_asked(&mut bars, i, &mut opened)? {
                                    start_menu(&mut bars[i], &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?;
                                }
                                // In a turn of its own, after the compositor has heard of it.
                                if !trial {
                                    post(WM_KEYBOARD);
                                }
                                clicks.dismiss();
                                continue;
                            }
                            // The magnifier: the Dock of its monitor has the search. (In the place of the apps, if those are what is open.)
                            Some(Hit::Seek) => {
                                let on = bar::with_apps(&bars, |bar| bar.beside_bar(&bars[i]));
                                let apps = bars[on].starting() && !bars[on].seeking();
                                if start_asked(&mut bars, on, &mut opened)? || apps && start_asked(&mut bars, on, &mut opened)? {
                                    bars[on].seeks();
                                    start_menu(&mut bars[on], &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?;
                                }
                                if !trial {
                                    post(WM_KEYBOARD);
                                }
                                clicks.dismiss();
                                continue;
                            }
                            // The tray's arrow, and what is in its drawer, which stays for a second click.
                            Some(Hit::Arrow) if bars[i].is_menu() => {
                                if opened.is_some() {
                                    start_away(&mut bars, i, &mut opened, true)?;
                                }
                                bars[i].spread_tray(&painter)?;
                                clicks.dismiss();
                                continue;
                            }
                            Some(Hit::Arrow) => {
                                signs::open(&mut bars, i, &engine, &painter, &mut opened)?;
                                if !trial {
                                    post(WM_KEYBOARD);
                                }
                                clicks.dismiss();
                                continue;
                            }
                            Some(Hit::Choose(on)) => {
                                clicks.stop();
                                bars[i].sort_icons(&painter, on)?;
                                if !trial {
                                    post(WM_KEYBOARD); // (a program clicked in it may have it)
                                }
                                clicks.dismiss();
                                continue;
                            }
                            // (While that is chosen, on the bar too: no program hears of it.)
                            Some(Hit::Tray(n) | Hit::Choice(n)) if bars[i].sorting() => {
                                if let Some(there) = bars[i].to_the_other(n) {
                                    signs::moved(&mut pins, &tray_keys, &there, &data);
                                    tray_keys = signs::sign(&mut bars, &painter, &SYSTEM.lock().unwrap().0, &mut pins)?;
                                }
                                continue;
                            }
                            // (One of the quick settings' tiles: as with its keys. Again, and what it opened goes.)
                            Some(Hit::Tray(n)) if let Some(tile) = signs::tile(&tray_keys, n) => {
                                clicks.dismiss();
                                shortcuts.press(tile, &mut tuning);
                                continue;
                            }
                            Some(Hit::Tray(n)) if bars[i].in_drawer(n) => {
                                clicks.click(&bars[i], &tray_keys, n, false, trial);
                                continue;
                            }
                            // The windows that are in one button: which. Again, and it goes.
                            Some(at @ Hit::App(n)) if bars[i].together(n) && let Some(app) = apps.on(i).get(n) => {
                                if std::mem::take(&mut shut) {
                                    continue;
                                }
                                bars[i].menu(&engine, &painter, (x, y), Some(&About { on: at, name: "", of: Of::Windows(app) }))?;
                                about = Some(app.clone());
                                opened = Some((h, opened.map_or_else(|| GetForegroundWindow(), |o| o.1)));
                                if !trial {
                                    post(WM_KEYBOARD);
                                }
                                clicks.dismiss();
                                continue;
                            }
                            // A folder among the apps, and an app of the open one.
                            Some(Hit::App(n)) if apps.on(i).get(n).is_some_and(|b| folders::is(&b.app)) => {
                                folders::toggle(&mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons }, i, n, &apps, &mut opened)?;
                                if !trial {
                                    post(WM_KEYBOARD);
                                }
                                clicks.dismiss();
                                continue;
                            }
                            Some(Hit::Inside(n)) => {
                                folders::pick(&mut bars, i, n, &mut apps, &mut opened, trial)?;
                                clicks.dismiss();
                                continue;
                            }
                            // Its name, to write another.
                            Some(Hit::Head) => {
                                bars[i].name_folder(&painter)?;
                                continue;
                            }
                            Some(Hit::Drawer | Hit::Folder | Hit::Flyout) => continue,
                            Some(Hit::Found(_)) if std::mem::take(&mut shut) => continue,
                            Some(Hit::Found(pick)) => {
                                if let Some(pick) = pick
                                    && let Some(ask) = bars[i].start_pick(&painter, &mut start, pick)?
                                {
                                    // (Ctrl+Shift+click: as administrator.)
                                    if let Ask::Keep(what, key) = &ask {
                                        if start_keep(&mut bars, &painter, &mut start, (&mut pins, keep), *what, key, trial)? {
                                            mind.speak(&painter, &mut bars, &mut icons)?;
                                        }
                                        continue;
                                    }
                                    let raised = [0x10, 0x11].iter().all(|key| GetKeyState(*key) < 0);
                                    let ask = if raised { start.raised(ask) } else { ask };
                                    start_does(&mut bars, i, &mut start, &mut opened, ask, trial)?;
                                }
                                continue;
                            }
                            Some(Hit::Home(spot)) => {
                                let now = Instant::now();
                                match spot {
                                    // The music opens the big player (a flat bar has none, nor has the Start menu: there its app comes, below).
                                    // (Free on the screen it is there already, and shows where.)
                                    Spot::Player if !bars[i].flat() && bars[i].opened() == Some(Panel::Home) && float::here(&mind.float)? => {}
                                    Spot::Player if !bars[i].flat() && bars[i].opened() == Some(Panel::Home) => {
                                        mind.home(|home| bars[i].play_big(&painter, home, mind.more(false), &mut icons))?;
                                        if !fake {
                                            playing.changed(); // (for its picture, bigger)
                                        }
                                        tuning.changed(); // (for where the sound can go, one click from there)
                                    }
                                    Spot::Source(n) => mind.goes_to(n, &mut bars, &painter, &mut icons)?,
                                    // What is done to the music itself, in the big player or in the panel.
                                    Spot::Lyrics | Spot::Verses | Spot::Hush(_) | Spot::Shuffle | Spot::Repeat | Spot::Player | Spot::Bring | Spot::Previous | Spot::Play | Spot::Next | Spot::Own => song_does(spot, &mut bars[i], y, &mut mind, &mut apps, (fake, trial)),
                                    Spot::Back if bars[i].sings() => song_does(spot, &mut bars[i], y, &mut mind, &mut apps, (fake, trial)),
                                    Spot::Pin => {
                                        float::off(i, &mut mind, &mut room!())?;
                                        continue;
                                    }
                                    Spot::Back => {
                                        bars[i].shrink()?;
                                        home(&mut bars[i], &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?;
                                    }
                                    // Where the sound goes is a subview of the quick settings'.
                                    Spot::Outputs => {
                                        leaving = false;
                                        let i = hooks::quick(&mut bars, i, &mut opened)?;
                                        bars[i].quick_view(lumbak_core::quick::Tile::Sound);
                                        open_quick(&mut bars[i], &painter, &mut mind, heard, &tuned)?;
                                        tuning.changed();
                                    }
                                    Spot::Tile(lumbak_core::quick::Tile::Mail) => {
                                        leaving = false;
                                        let i = hooks::quick(&mut bars, i, &mut opened)?;
                                        bars[i].quick_view(lumbak_core::quick::Tile::Mail);
                                        open_quick(&mut bars[i], &painter, &mut mind, heard, &tuned)?;
                                    }
                                    Spot::Fold => fold_month(&mut bars[i], &mut pins, keep),
                                    // What it shows is made up, or this is a trial: Windows must not hear of it.
                                    // From its card, or from its menu.
                                    Spot::Dismiss(_) | Spot::Forget(_) => silence::clear(spot, &mind.held, (fake, trial)),
                                    Spot::Allow | Spot::Act(OURS, _) => {
                                        if mind.mail_off() {
                                            chosen.mail_notices = true;
                                            mails_kept(&chosen, keep, sheet.as_mut(), &painter)?;
                                        }
                                        mind.unhush();
                                    }
                                    Spot::Tile(lumbak_core::quick::Tile::Quiet) => mind.turn_quiet(&mut tuned),
                                    Spot::Clear if mail::clear(&mind.held) => {}
                                    Spot::Clear | Spot::Manage if fake || trial => {
                                        eprintln!("would do: {spot:?}");
                                        if fake {
                                            pretend_away(spot);
                                        }
                                    }
                                    Spot::Manage => wins::launch("ms-settings:notifications"),
                                    Spot::Seek => {} // held, not clicked
                                    Spot::Timer(minutes, focus) => {
                                        mind.state.timer = Some(Timer::start(if focus { Kind::Focus } else { Kind::Timer }, Duration::from_secs(minutes * 60), now));
                                    }
                                    Spot::Pause => {
                                        if let Some(timer) = &mut mind.state.timer {
                                            if timer.state(now) == Status::Paused { timer.resume(now) } else { timer.pause(now) }
                                        }
                                    }
                                    Spot::End => mind.state.timer = None,
                                    // (If its program comes forward, the panel goes as the keyboard does.)
                                    Spot::Note(id) if mail::is(id) => {
                                        mail_opens(&mut bars, i, &painter, &mut opened, (&mut mails, id), (&mut mind, heard, &tuned))?;
                                        leaving = false;
                                        tuning.changed();
                                    }
                                    Spot::Act(id, n) if mail::is(id) => mails.pressed(id, n),
                                    // (Told again below.)
                                    Spot::Note(id) if unboxed && bars[i].note_opens(id) => {}
                                    Spot::Note(id) => press(&mind.held, id, notes::Part::Body, fake),
                                    Spot::Act(id, n) => press(&mind.held, id, notes::Part::Button(n), fake),
                                    Spot::Answer(id) => {
                                        bars[i].answer(&painter, id)?;
                                        // (On its card, which nobody asked for, the keyboard is another's until now.)
                                        if bars[i].noticed() && opened.is_none() {
                                            opened = Some((h, GetForegroundWindow()));
                                            replying = true;
                                            if !trial {
                                                post(WM_KEYBOARD);
                                            }
                                        }
                                    }
                                    Spot::Send(id) => {
                                        if !send_answer(&mut bars[i], &painter, &mut mind, id, fake)? {
                                            bars[i].answer(&painter, id)?;
                                        }
                                    }
                                    Spot::Copy(id) => {
                                        if let Some(code) = bars[i].code(id) {
                                            copy(id, code, fake || trial);
                                        }
                                    }
                                    Spot::Group(id) => bars[i].unfold_app(id),
                                    Spot::Whole(id) => bars[i].turn_note(id),
                                    Spot::Settings => {
                                        Sheet::open(&mut sheet, &engine, &painter, &chosen, bars[i].screen.rect, Sheet::NOTICES)?;
                                        // (The window may be there, on another page.)
                                        if let Some(open) = &mut sheet {
                                            open.look(&painter, &chosen, Sheet::NOTICES)?;
                                        }
                                        continue;
                                    }
                                    Spot::Resume(yes) if pill::behind(&mind.state, now) == Face::Resume(pill::Resume::Admin) => administrators.answer(yes, &mut pins, &mut mind.state),
                                    Spot::Resume(yes) if pill::behind(&mind.state, now) == Face::Resume(pill::Resume::Update) => {
                                        mind.state.update = None;
                                        if yes { update::press() }
                                    }
                                    Spot::Resume(yes) => again.answer(yes, &mut mind.state, &mut apps),
                                    Spot::Code => vault_seen.takes(&*vaults),
                                    // A day of any month opens the calendar, and there it does what it says.
                                    Spot::Plan(does) => if bars[i].plan_does(does) {
                                        leaving = false;
                                        let to = hooks::quick(&mut bars, i, &mut opened)?;
                                        if to != i {
                                            bars[to].quick_view(if matches!(does, plan::Does::Note(_)) { lumbak_core::quick::Tile::Notes } else { lumbak_core::quick::Tile::Agenda });
                                        }
                                        open_quick(&mut bars[to], &painter, &mut mind, heard, &tuned)?;
                                        tuning.changed();
                                    }
                                    Spot::Did(id) => mind.do_this(|todo| todo.turn(id)),
                                    Spot::Undo(id) => mind.do_this(|todo| todo.drop(id)),
                                    Spot::Clear => {
                                        std::thread::spawn(|| {
                                            notes::clear();
                                            post(WM_NOTES);
                                        });
                                    }
                                    Spot::Cards => bars[i].choose_cards(),
                                    Spot::Card(card) => quick::card(card, &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?,
                                    Spot::Earlier | Spot::Later => mind.turn_month(spot),
                                    Spot::Today => mind.month = None,
                                    Spot::Daily => bars[i].turn_day(),
                                    _ => {} // (the quick settings' own)
                                }
                                // From its card, a notification that was opened or put away gives its place to the next.
                                if let (true, Spot::Note(id) | Spot::Act(id, _) | Spot::Dismiss(id)) = (bars[i].noticed(), spot) {
                                    mind.state.away(id, now);
                                }
                                mind.speak(&painter, &mut bars, &mut icons)?;
                                continue;
                            }
                            // What opens something: the panel goes first, and leaves the keyboard for it. (Taking a colour
                            // needs none: it goes back to who had it.)
                            Some(Hit::Quick(Spot::Tile(tile), _)) => {
                                let Some(does) = quick::press(tile, &mut bars[i], &mut tuned, heard.is_some()) else {
                                    if tile == lumbak_core::quick::Tile::Quiet {
                                        mind.quieted(tuned.quiet);
                                    }
                                    tune(&mut bars, &painter, heard, &tuned, leaving)?;
                                    continue;
                                };
                                start_away(&mut bars, i, &mut opened, does == lumbak_core::quick::Does::Pick)?;
                                quick::open(tile, does);
                                continue;
                            }
                            Some(Hit::Quick(Spot::Calc(key), _)) => {
                                bars[i].calc_press(&painter, key)?;
                                continue;
                            }
                            Some(Hit::Quick(Spot::Desk(does), _)) => {
                                bars[i].notes_does(&painter, does, (x, y))?;
                                continue;
                            }
                            Some(Hit::Quick(Spot::Go(page), _)) => {
                                start_away(&mut bars, i, &mut opened, false)?;
                                really(page, move || wins::launch(page));
                                continue;
                            }

                            // The mail: only its mailbox on the web takes the panel's place.
                            Some(Hit::Quick(Spot::Mail(act), _)) => {
                                match bars[i].mail_does(act, &mut mails, &mut chosen) {
                                    mail_view::Asked::Nothing => {}
                                    mail_view::Asked::Page(page) => really(act, move || wins::launch(page)),
                                    mail_view::Asked::Web(page) => {
                                        start_away(&mut bars, i, &mut opened, false)?;
                                        really(act, move || wins::launch(page));
                                        continue;
                                    }
                                    mail_view::Asked::Others => mails_kept(&chosen, keep, sheet.as_mut(), &painter)?,
                                }
                                bars[i].mail(&mails);
                                tune(&mut bars, &painter, heard, &tuned, leaving)?;
                                continue;
                            }
                            Some(Hit::Quick(Spot::Vault(vault_view::Act::Free(_)), _)) => {
                                pinned::off(i, &mut pinned_room!())?;
                                continue;
                            }
                            // The passwords: only the website of one takes the panel's place.
                            Some(Hit::Quick(Spot::Vault(act), _)) => {
                                vault_does(&mut bars, i, act, &mut *vaults, &mut opened)?;
                                tune(&mut bars, &painter, heard, &tuned, leaving)?;
                                continue;
                            }
                            // The quick settings: all of these leave the panel open.
                            Some(Hit::Quick(spot, _)) if !quick::closes(spot) => {
                                match spot {
                                    Spot::Mute => {
                                        if let Some(sound) = &mut heard {
                                            sound.muted = !sound.muted;
                                        }
                                        really(spot, status::toggle_mute);
                                    }
                                    Spot::Outputs => bars[i].unfold()?,
                                    Spot::Previous | Spot::Play | Spot::Next => song_does(spot, &mut bars[i], y, &mut mind, &mut apps, (fake, trial)),
                                    Spot::Over(one) => bars[i].stand_over(one),
                                    Spot::View(tile) => bars[i].quick_view(tile),
                                    Spot::Back => if !bars[i].notes_back(&painter)? { bars[i].quick_back() },
                                    Spot::Hush(id) => mixer::hush(id),
                                    Spot::Edit(on) => bars[i].quick_edit(on),
                                    Spot::Shelf(n) => bars[i].quick_shelf(n),
                                    Spot::Unkey => quick::give(i, None, &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?,
                                    Spot::Away(tile) => quick::edit(&Change::Away(tile), &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?,
                                    Spot::Page(n) => bars[i].quick_page(n),
                                    Spot::Turn(on) => quick::dress(Spot::Theme(bars[i].next_theme(on)), 0.0, &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?,
                                    Spot::Theme(_) | Spot::Hue(_) => quick::dress(spot, 0.0, &mut chosen, &mut bars, sheet.as_mut(), &painter, keep)?,
                                    Spot::Mode(mode) => quick::work(mode, &mut tuned),
                                    // (Shown at once; the list is read again when Windows has done it.)
                                    Spot::Output(n) => {
                                        if let Some(id) = tuned.outputs.get(n).map(|o| o.id.clone()) {
                                            tuned.outputs.iter_mut().enumerate().for_each(|(k, o)| o.is_default = k == n);
                                            really(spot, move || {
                                                outputs::set_default(&id);
                                                post(WM_QUICK);
                                            });
                                        }
                                    }
                                    Spot::Fold => {
                                        // (The month under the quick settings, or the rows of Windows 10's quick actions.)
                                        if bars[i].joined() {
                                            fold_month(&mut bars[i], &mut pins, keep);
                                        } else {
                                            pins.tiles_unfolded = !bar::flyout::UNFOLDED.fetch_xor(true, Relaxed);
                                            keep_folds(&pins, keep);
                                        }
                                    }
                                    Spot::Leaving => leaving = !leaving,
                                    Spot::Update => update::press(),
                                    _ => {} // (a slider is done with when the button comes up)
                                }
                                tune(&mut bars, &painter, heard, &tuned, leaving)?;
                                continue;
                            }
                            // (Not its foot, which is where the pill was: a click there puts the
                            // panel away, as a click on the pill brought it.)
                            Some(Hit::Pill) if bars[i].opened() == Some(Panel::Home) && !bars[i].on_row((x, y)) => continue,
                            Some(Hit::System) if bars[i].opened() == Some(Panel::Quick) && !bars[i].on_row((x, y)) => continue,
                            Some(Hit::Widget(widget)) if bars[i].opened() == Some(Panel::Widget(widget)) && !bars[i].on_row((x, y)) => continue,
                            Some(Hit::Clock | Hit::Notes) if bars[i].opened() == Some(Panel::Month) && !bars[i].on_row((x, y)) => continue,
                            // (A key of the call: an open panel stays, as it may be its own.)
                            Some(Hit::Talk(key @ (Key::Microphone | Key::Sound | Key::Button(_)))) => {
                                talks.click(key, &mut pins, (!trial || has("--data")).then_some(&*data)).done(&mut apps, &mind.held);
                                continue;
                            }
                            Some(Hit::Again) => {
                                ais.again(&mut bars[i], &painter)?;
                                continue;
                            }
                            Some(Hit::Far) => {
                                far(true, &mut chosen, keep, &mut bars, &mut sheet, &painter)?;
                                continue;
                            }
                            Some(Hit::Page(next)) => {
                                ais.turn(&mut bars[i], &painter, next)?;
                                continue;
                            }
                            _ => {}
                        }
                        // Any other click on the bar puts an open panel away. One that opens another
                        // keeps the keyboard, and remembers who had it before the first.
                        let (was, shown) = (opened.take(), bars[i].opened());
                        if let Some(bar) = was.and_then(|(of, _)| bars.iter_mut().find(|b| b.screen.input() == of)) {
                            bar.open(None)?;
                        }
                        let noted = !bars[i].noticed() && mind.state.notified(Instant::now()).is_some();
                        let opens = match hit {
                            _ if flyout.is_some() => shown != flyout,
                            // (A click on the clock with its panel open only puts it away.)
                            Some(Hit::Clock) => !(shown == Some(Panel::Home) && was.is_some_and(|(of, _)| of == h)),
                            Some(Hit::Pill) => !noted && shown != Some(Panel::Home),
                            Some(Hit::System) => shown != Some(Panel::Quick),
                            Some(Hit::Widget(widget)) => (widget != Widget::Load || chosen.load_history) && widget != Widget::Talk && shown != Some(Panel::Widget(widget)),
                            _ => false,
                        };
                        let before = was.map(|(_, before)| before);
                        // (Nor before Task Manager, which comes to the front by itself: see `start_does`.)
                        if let (Some(before), false) = (before, opens || matches!(hit, Some(Hit::Tasks | Hit::Bluetooth | Hit::Talk(_) | Hit::Widget(Widget::Talk)))) {
                            _ = SetForegroundWindow(before);
                        }
                        // A program's menu doesn't go away at a click on the bar, which takes no focus.
                        if !matches!(hit, Some(Hit::Tray(_))) {
                            clicks.dismiss();
                        }
                        // Windows 10's own: the volume, the calendar, the notifications. And the month of our own clock.
                        if let Some(panel) = flyout {
                            if opens {
                                opened = Some((h, before.unwrap_or_else(|| GetForegroundWindow())));
                                mind.month = None;
                                mind.home(|home| bars[i].aside(&painter, panel, home, &mut icons))?; // (a pill grows to what it holds)
                                bars[i].open(Some(panel))?;
                                if panel != Panel::Volume {
                                    mind.speak(&painter, &mut bars, &mut icons)?;
                                }
                                if tuned_to(&bars[i]) {
                                    tune_one(&mut bars[i], &painter, heard, &tuned, leaving)?;
                                    tuning.changed();
                                }
                                // (Windows doesn't always say that one went: they are read again.)
                                if panel == bars[i].news_panel() && !fake {
                                    post(WM_NOTES);
                                }
                                if !trial {
                                    post(WM_KEYBOARD);
                                }
                            }
                            continue;
                        }
                        match hit {
                            // A notification on the pill: a click does what it is for, and it has been seen.
                            Some(Hit::Pill) if noted && shown != Some(Panel::Home) => {
                                let now = Instant::now();
                                if let Some(seen) = mind.state.notified(now).map(|n| n.id) {
                                    if mail::is(seen) {
                                        mail_opens(&mut bars, i, &painter, &mut opened, (&mut mails, seen), (&mut mind, heard, &tuned))?;
                                        leaving = false;
                                        tuning.changed();
                                    } else {
                                        press(&mind.held, seen, notes::Part::Body, fake);
                                    }
                                    mind.state.away(seen, now);
                                }
                                mind.speak(&painter, &mut bars, &mut icons)?;
                            }
                            // The pill grows into its panel, which takes the keyboard to know when
                            // to go.
                            Some(Hit::Pill | Hit::Clock) if opens => {
                                opened = Some((h, before.unwrap_or_else(|| GetForegroundWindow())));
                                bars[i].plain = hit == Some(Hit::Clock); // (that one, to see the day)
                                home(&mut bars[i], &engine, &painter, &mut start, &pins, &mut mind, &mut icons)?;
                                // In a turn of its own, after the compositor has heard of it: Windows may take 60 ms to give it.
                                if !trial {
                                    post(WM_KEYBOARD);
                                }
                            }
                            Some(Hit::Word(_) | Hit::Seek) => {} // (its menu opened as the button went down; and the search is further up)
                            Some(Hit::Pill | Hit::Clock) => {}
                            // The status pill grows into the quick settings, the same way. What they
                            // show is as last read until the new read comes.
                            Some(Hit::System) if opens => {
                                opened = Some((h, before.unwrap_or_else(|| GetForegroundWindow())));
                                leaving = false;
                                open_quick(&mut bars[i], &painter, &mut mind, heard, &tuned)?;
                                tuning.changed();
                                if !trial {
                                    post(WM_KEYBOARD);
                                }
                            }
                            Some(Hit::System) => {}
                            // From the quick settings, with their panel already away: lumbak's settings, locking, and
                            // leaving (asked for twice: its button, then which).
                            // (The panel's own settings: its card, unfolded.)
                            Some(Hit::Quick(Spot::Settings, _)) => {
                                Sheet::open(&mut sheet, &engine, &painter, &chosen, bars[i].screen.rect, Sheet::CLOCK)?;
                                if let Some(open) = &mut sheet {
                                    open.quick(&painter, &chosen)?;
                                }
                            }
                            Some(Hit::Quick(Spot::Updates, _)) => {
                                Sheet::open(&mut sheet, &engine, &painter, &chosen, bars[i].screen.rect, Sheet::SYSTEM)?;
                                if let Some(open) = &mut sheet {
                                    open.look(&painter, &chosen, Sheet::SYSTEM)?;
                                }
                            }
                            Some(Hit::Quick(Spot::Connect, _)) => {
                                Sheet::open(&mut sheet, &engine, &painter, &chosen, bars[i].screen.rect, Sheet::ACCOUNTS)?;
                                if let Some(open) = &mut sheet {
                                    open.look(&painter, &chosen, Sheet::ACCOUNTS)?;
                                }
                            }
                            Some(Hit::Quick(Spot::Lock, _)) => really(Spot::Lock, || _ = power::run(power::Action::Lock)),
                            Some(Hit::Quick(Spot::Leave(n), _)) => {
                                if let Some(action) = [power::Action::Sleep, power::Action::Restart, power::Action::ShutDown].get(n).copied() {
                                    really(action, move || _ = power::run(action));
                                }
                            }
                            Some(Hit::Quick(..)) => {}
                            // A widget's pill grows into its panel.
                            Some(Hit::Widget(widget)) if opens => {
                                opened = Some((h, before.unwrap_or_else(|| GetForegroundWindow())));
                                match widget {
                                    Widget::Load => bars[i].history(&painter, &loads.history)?,
                                    Widget::Ai => ais.opens(&mut bars[i], &painter)?,
                                    Widget::Devices => devices.opens(&mut bars[i], &painter)?,
                                    Widget::Lumbi => lumbi.open(&mut bars[i], &painter)?,
                                    Widget::Talk | Widget::Notes => {} // (the one has none, and the other's is one of the flyouts, above)
                                }
                                bars[i].open(Some(Panel::Widget(widget)))?;
                                if !trial {
                                    post(WM_KEYBOARD);
                                }
                            }
                            Some(Hit::Widget(Widget::Talk)) => talks.click(Key::App, &mut pins, None).done(&mut apps, &mind.held),
                            Some(Hit::Widget(widget)) if widget != Widget::Load || chosen.load_history => {}
                            // (A trial starts nothing and brings no window but its own.)
                            Some(Hit::App(n)) if trial && !apps.ours(i, n) => {
                                let closed = apps.on(i).get(n).filter(|app| app.windows.is_empty()).map(|app| app.app.clone());
                                apps.begun.extend(closed);
                            }
                            // Whose call it is: that app comes.
                            Some(Hit::Talk(key)) => talks.click(key, &mut pins, (!trial || has("--data")).then_some(&*data)).done(&mut apps, &mind.held),
                            Some(Hit::Bluetooth) if trial => eprintln!("would open Windows' settings of the devices"),
                            Some(Hit::Bluetooth) => wins::launch("ms-settings:bluetooth"),
                            Some(Hit::Widget(_) | Hit::Tasks) if trial => eprintln!("would start Task Manager"),
                            // What is using the PC: Windows' own answer.
                            Some(Hit::Widget(_) | Hit::Tasks) => wins::launch("taskmgr.exe"),
                            Some(Hit::Start) if trial => eprintln!("would open Windows' Start"),
                            Some(Hit::Start) => flyouts::start(),
                            Some(Hit::Switch) => post(WM_VIEW),
                            Some(Hit::Desktop) if trial => eprintln!("would open: the desktop"),
                            Some(Hit::Desktop) => flyouts::desktop(),
                            Some(Hit::Lumbi(_) | Hit::Notes | Hit::Sign(_) | Hit::Peek(_) | Hit::Home(_) | Hit::Again | Hit::Page(_) | Hit::Found(_) | Hit::Arrow | Hit::Drawer | Hit::Choose(_) | Hit::Choice(_) | Hit::Inside(_) | Hit::Head | Hit::Folder | Hit::Flyout | Hit::Far) => {}
                            // Windows 10's arrows, to another row of apps.
                            Some(Hit::Turn(next)) => {
                                bars[i].travel(if next { 1.0 } else { -1.0 })?;
                                bars[i].point(Some((x, y)))?;
                            }
                            Some(Hit::App(n)) => apps.press(i, n),
                            Some(Hit::Tray(n)) => clicks.click(&bars[i], &tray_keys, n, false, trial),
                            None => {}
                        }
                    }
                    // Our menu, for the app there or for the bar. (A right click on it does nothing.)
                    Event::Menu(_, x, y) if bars[i].on_menu(x, y) => {}
                    Event::Menu(h, x, y) => {
                        let started = Instant::now();
                        let beneath = bars[i].beneath(x, y);
                        // (One of the quick settings' tiles, in their panel or among the tray's icons.)
                        let tile = match beneath {
                            Some(Hit::Tray(n)) if !bars[i].sorting() => signs::tile(&tray_keys, n),
                            _ => bars[i].tile_beneath(x, y),
                        };
                        let app = match beneath {
                            _ if tile.is_some() => None,
                            Some(on @ (Hit::App(_) | Hit::Inside(_))) => apps.under(&bars[i], i, on).map(|b| (on, b)),
                            // The program's own menu.
                            Some(Hit::Tray(n)) if !bars[i].sorting() => {
                                dismiss(&mut bars, &mut opened)?;
                                clicks.click(&bars[i], &tray_keys, n, true, trial);
                                continue;
                            }
                            // What the Start menu shows has its own, over it.
                            Some(Hit::Found(pick)) => {
                                match bars[i].start_asks(&engine, &painter, &start, &pins, pick, Some((x, y)))? {
                                    Some(app) => about = Some(wins::Button { app, windows: Vec::new(), recent: 0 }),
                                    None if bars[i].start_card() => {}
                                    None => dismiss(&mut bars, &mut opened)?,
                                }
                                continue;
                            }
                            // (While what is hidden is chosen: the left one does it, and this one nothing.)
                            Some(Hit::Tray(_) | Hit::Choice(_)) => continue,
                            // The drawer has none, nor an open folder between its apps.
                            Some(Hit::Drawer | Hit::Choose(_) | Hit::Folder | Hit::Head | Hit::Flyout) => {
                                dismiss(&mut bars, &mut opened)?;
                                continue;
                            }
                            _ => None,
                        };
                        // The live pictures make room for it.
                        ask(&mut wanted, &mut waiting, None, h, None);
                        rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
                        if bars[i].peeked().is_some() {
                            bars[i].peek(&engine, &painter, None, &[])?;
                        }
                        // It takes the keyboard, like a panel, to know when to go. A panel of this bar
                        // stays under it; what is open on another goes.
                        let before = match opened {
                            Some((of, before)) => {
                                if let Some(bar) = bars.iter_mut().find(|b| b.screen.input() == of && of != h) {
                                    bar.open(None)?;
                                }
                                before
                            }
                            None => GetForegroundWindow(),
                        };
                        opened = Some((h, before));
                        let name = app.map(|(_, b)| folders::called(b)).unwrap_or_default();
                        let over = app.map(|(on, app)| About { on, name: &name, of: Of::App(app, state::is_pinned(&pins, &app.app)) });
                        let over = over.or_else(|| match beneath {
                            Some(Hit::Widget(widget)) if widget != Widget::Notes => Some(About::widget(widget)),
                            Some(Hit::Tasks) => Some(About::widget(Widget::Load)),
                            Some(Hit::Again) => Some(About::widget(Widget::Ai)),
                            Some(Hit::Bluetooth) => Some(About::widget(Widget::Devices)),
                            Some(Hit::Talk(_)) => Some(About::widget(Widget::Talk)),
                            _ => bars[i].note_at_hand(beneath).and_then(|note| mind.menu_of(note)),
                        });
                        // (An entry of the passwords has its own, and a message.)
                        if over.is_some() || !bars[i].vault_menu(&engine, &painter, beneath, Some((x, y)))? && !bars[i].mail_menu(&engine, &painter, beneath, (x, y))? && !bars[i].tile_menu(&engine, &painter, beneath, tile, tile.is_some_and(|tile| signs::has(&pins, tile)), (x, y))? {
                            bars[i].menu(&engine, &painter, (x, y), over.as_ref())?;
                        }
                        about = app.map(|(_, b)| b.clone());
                        // In a turn of its own, after the compositor has heard of the menu: taking the
                        // keyboard may wait for the program that has it, and the menu would with it.
                        if !trial {
                            post(WM_KEYBOARD);
                        }
                        if has("--timing") {
                            eprintln!("menu {:.1} ms: {:?}", started.elapsed().as_secs_f64() * 1e3, bars[i].acts());
                        }
                    }
                    // (With the keys, only what is chosen in the Start menu has one, and in the passwords.)
                    Event::Asked(_) => {
                        if !bars[i].menu_shown() {
                            bars[i].vault_menu(&engine, &painter, None, None)?;
                        }
                        if bars[i].starting() && !bars[i].menu_shown()
                            && let Some(app) = bars[i].start_asks(&engine, &painter, &start, &pins, None, None)?
                        {
                            about = Some(wins::Button { app, windows: Vec::new(), recent: 0 });
                        }
                    }
                    // Every window hears it: once is enough. Changes come in bursts, and halfway
                    // through one the monitors are not what they will be: wait for them to stop.
                    Event::Display(_) if i == 0 => {
                        if settling == 0 {
                            taskbar::begin_display_change();
                        } else {
                            _ = KillTimer(None, settling);
                        }
                        settling = SetTimer(None, 0, 250, None);
                    }
                    Event::Display(_) | Event::Lost(_) | Event::Middle(..) => {}
                    Event::Colours(_) if i == 0 => {
                        let was = accent::all();
                        accent::tell(&painter, &chosen, true)?;
                        bars.iter_mut().try_for_each(Bar::recolour)?;
                        // What is painted with it is painted again, each when it is told what it says.
                        if accent::all() != was {
                            bar::own_icons::follow(&chosen, true, &mut icons);
                            mind.speak(&painter, &mut bars, &mut icons)?;
                            loads.want(&chosen);
                            ais.want(&chosen);
                            devices.want(&chosen);
                            tune(&mut bars, &painter, heard, &tuned, leaving)?;
                        }
                        if let Some(open) = &mut sheet {
                            open.tell(&painter, &chosen)?; // (Windows' own is among its swatches)
                        }
                        if let Some(open) = &mut welcome {
                            open.tell(&painter, &chosen)?; // (and the tour's)
                        }
                        // (Dark mode too, whoever changes it.)
                        if bars.iter().any(tuned_to) {
                            tuning.changed();
                        }
                    }
                    Event::Colours(_) => {}
                    Event::Areas(_) => explorer.ask(taskbar::keep_work_areas),
                    // Every window hears it: once is enough.
                    Event::Explorer(_) if i == 0 => {
                        let now = taskbar::explorer_tray().map(|h| h.0 as isize);
                        let (recreated, strips) = (now != tray, strips(&bars));
                        tray = now;
                        explorer.ask(move || {
                            // The first taskbar Explorer makes, if it had none when we started.
                            if let (false, Some(dir)) = (HIDDEN.load(Relaxed), TAKEN.get()) {
                                return take_over(dir, strips);
                            }
                            taskbar::sync_explorer(recreated);
                            if recreated {
                                reserve(strips);
                            }
                            tray::raise();
                        });
                    }
                    Event::Explorer(_) => {}
                }
            }
            // The app the previews are of. (With none out, no window is looked at whole: they may have gone with a folder.)
            let of = bars.iter().enumerate().find_map(|(i, b)| b.peeked().filter(|p| !p.1.is_empty()).map(|p| apps.under(b, i, p.0)));
            if of.is_none() && gazed.is_some() {
                rest(&mut bars, &engine, &painter, &mut gazed, &mut gazing, None)?;
            }
            cards.look(&mut bars, &painter, of.flatten())?;
            mixer::look(bars.iter().chain(mind.float.bar()), &tuned.outputs);
            if mail_view::look(&bars, &mut mails, &mut mail_seen) {
                bars.iter_mut().for_each(|bar| bar.mail(&mails));
                tune(&mut bars, &painter, heard, &tuned, leaving)?;
            }
            mails_heard(&mut mails, &chosen, &mind, &mut pins, (!trial || has("--data")).then_some(&*data));
            pinned::settle(&mut pinned_room!())?;
            // (Those free on the screen are as those of a panel: what hides, locks and keeps out of the captures is the same.)
            let vault = vault_seen.look(&mut bars.iter_mut().chain(mind.pinned.bar_mut()).collect::<Vec<_>>(), &mut *vaults);
            if vault.tell {
                bars.iter_mut().chain(mind.pinned.bar_mut()).for_each(|bar| bar.vaults(&*vaults));
                tune(&mut bars, &painter, heard, &tuned, leaving)?;
                pinned::tell(&mut pinned_room!())?;
            }
            if let Some(recipe) = vault.recipe {
                pins.vault_make = recipe;
                keep_seen(&pins, (!trial || has("--data")).then_some(&*data));
            }
            if let Some(code) = vault.code {
                mind.state.code = code;
                mind.speak(&painter, &mut bars, &mut icons)?;
            }
            let keep = (!trial || has("--data")).then_some(&*data);
            blocks::look(&mut bars, blocks::Room { painter: &painter, start: &mut start, icons: &mut icons, mind: &mut mind, loads: &mut loads, ais: &mut ais, devices: &mut devices, chosen: &mut chosen, keep })?;
            sources::look(&mut bars, &mut mind);
            shortcuts.act(shortcuts::Room { bars: &mut bars, painter: &painter, mind: &mut mind, opened: &mut opened, heard, tuned: &mut tuned, tuning: &mut tuning, leaving: &mut leaving, chosen: &chosen })?;
            if shortcuts.look(&mut bars, &chosen) {
                tune(&mut bars, &painter, heard, &tuned, leaving)?;
            }
            // (What a wide tile of the quick settings says under its name has changed.)
            for bar in bars.iter_mut() {
                if bar.brief_due() {
                    tune_one(bar, &painter, heard, &tuned, leaving)?;
                }
            }
            // (And the rings of the notification center.)
            for bar in bars.iter_mut().filter_map(|bar| bar.gauges_due().then_some(bar)) {
                mind.home(|home| bar.aside(&painter, Panel::Month, home, &mut icons))?;
            }
            for app in apps.begun.drain(..) {
                bars.iter_mut().try_for_each(|bar| bar.begin(&painter, &app))?;
            }
            // (A notification that is being read stays, and so does one that is being answered; then the keyboard goes back
            // to who had it. And something of a bar may have opened over its card, or left it room.)
            mind.settle_off(&bars, (fake, trial));
            let now = Instant::now();
            mind.state.answering = bars.iter().any(Bar::answering);
            let notified = mind.state.notified(now).is_some();
            if mind.state.point(bars.iter().any(Bar::on_notice), now) || !all_told(&bars, notified) {
                mind.speak(&painter, &mut bars, &mut icons)?;
            }
            if replying && !mind.state.answering {
                replying = false;
                if let Some(i) = opened.and_then(|(of, _)| bars.iter().position(|b| b.screen.input() == of && b.opened().is_none())) {
                    start_away(&mut bars, i, &mut opened, true)?;
                }
            }
            // (From its panel or its menu: the same option as in the settings, which show it.)
            if lumbi.settles(&mut chosen) {
                if let Some(Err(e)) = keep.map(|dir| chosen.save(dir)) {
                    eprintln!("lumbak: the settings weren't saved: {e}");
                }
                bars.iter_mut().try_for_each(|bar| bar.set(&chosen))?;
                if let Some(open) = &mut sheet {
                    open.tell(&painter, &chosen)?;
                }
            }
            lumbi.show(&mut bars, &painter, &chosen)?;
            if lumbi.takes_back() && !trial { post(WM_KEYBOARD); }
            if let Some(timer) = lumbi.run(&apps) {
                mind.state.timer = Some(timer);
                mind.speak(&painter, &mut bars, &mut icons)?;
            }
            settle(&mut bars, mind.free_mut(), &mut hiding)?;
            mind.over(&bars);
            // (One that was read over a full-screen app goes with the bar, or gives its place to the next.)
            if let Some(id) = bars.iter_mut().find_map(Bar::read) {
                mind.state.away(id, now);
                mind.state.point(bars.iter().any(Bar::on_notice), now);
                mind.speak(&painter, &mut bars, &mut icons)?;
            }
            mind.float.keep(&mut pins, (!trial || has("--data")).then_some(&*data));
            mind.pinned.keep(&mut pins, (!trial || has("--data")).then_some(&*data));
            // What was found in the Start menu may be of lumbak's own settings.
            if let Some((to, monitor)) = start.led() {
                Sheet::open(&mut sheet, &engine, &painter, &chosen, monitor, tab)?;
                sheet.iter_mut().try_for_each(|open| open.lead(&painter, &chosen, &to))?;
            }
            sheet.iter_mut().for_each(Sheet::watch);
            welcome.iter_mut().try_for_each(|open| open.watch(&painter, &chosen))?;
            scene.iter_mut().try_for_each(Scene::watch)?;
            latest.iter_mut().try_for_each(Latest::watch)?;
            // The waves move while they are there to be seen and something sounds. Asked here, as `settle`:
            // whatever changes it has nobody to tell.
            let heard = songs || !heard.is_some_and(|s| s.muted);
            let listen = waves && heard && awake::now() && bars.iter().any(Bar::sounding);
            if listen != std::mem::replace(&mut listening, listen) {
                levels::listen(listen.then_some(source), || post(WM_LEVELS));
                if !listen {
                    sound.rest()?;
                }
                if has("--timing") {
                    eprintln!("waves {}: told {} times, {} paints so far", if listen { "on" } else { "off" }, levels::BEATS.load(Relaxed), PAINTS.load(Relaxed));
                }
            }
            }
            if hooks::settle(&mut bars, (&engine, &painter, &sound))? {
                // (All that a new bar is told: nothing of it is painted again on those that know it.)
                let time = clock(chosen.clock_seconds, chosen.clock_date).0;
                bars.iter_mut().filter(|bar| bar.is_fresh()).try_for_each(|bar| bar.tell(&time))?;
                loads.came(0, &mut chosen, &mut bars, &painter)?;
                ais.show(&chosen, &mut bars, &painter)?;
                devices.came(0, &mut chosen, &mut bars, &painter)?;
                talks.show(&chosen, &mut switch::Room { engine: &engine, painter: &painter, bars: &mut bars, icons: &mut icons }, &mut pins, keep)?;
                lumbi.show(&mut bars, &painter, &chosen)?;
                tray_keys = signs::sign(&mut bars, &painter, &SYSTEM.lock().unwrap().0, &mut pins)?;
                mind.speak(&painter, &mut bars, &mut icons)?;
                hooks::come(&mut bars)?;
            }
            // The second bar has come, or is gone: windows stop at it, or reach the edge again.
            let far: Vec<Strip> = strips(&bars[hooks::whole(&bars)..]);
            if far != far_was {
                let old = std::mem::replace(&mut far_was, far.clone());
                if take {
                    explorer.ask(move || {
                        old.iter().filter(|old| far.iter().all(|new| new.0 != old.0)).for_each(|old| taskbar::unreserve(HWND(old.0 as _)));
                        reserve(far);
                    });
                }
            }
            if opened.is_some_and(|(of, _)| !bars.iter().any(|b| b.screen.input() == of)) {
                opened = None;
            }
            Ok(true) };
            let (turned, begun) = (turn(), begun);
            lumbak_core::spring::turn_ends();
            if let Some(took) = begun.map(|at| at.elapsed()).filter(|took| took.as_millis() >= 8) {
                eprintln!("a turn of {:.1} ms, for message {:#x}", took.as_secs_f32() * 1000.0, m.message);
            }
            match turned {
                Ok(true) => {}
                Ok(false) => break,
                // As a game changes the mode, Windows refuses for a while what it always does: a taskbar doesn't end for
                // that. All is made again in a moment, and if that fails too, later each time.
                Err(e) => {
                    eprintln!("lumbak: {e}, in message {:#x} [{}]", m.message, bars.iter().map(Bar::doing).collect::<Vec<_>>().join("; ")); // (never what came with it: it may be a key)
                    afresh = true;
                    if settling == 0 {
                        // (An option just chosen that makes it fail twice will go on doing so. The next one starts without it.)
                        let Some(wait) = patience(&mut failed, Instant::now()).filter(|_| failed.len() < 2 || !proof.on()) else { return Err(e) };
                        settling = SetTimer(None, 0, wait, None);
                    }
                }
            }
            if settling == 0 {
                settling = none(&bars);
            }
        }
        proof.over();
        // (Ended under the tour, it was closed too.)
        if welcome.is_some() {
            welcomed(&mut pins, (!trial || has("--data")).then_some(&*data));
        }
    }
    desk::end();
    lumbi::chat::flush();
    vaults::hears(Sign::ProgramEnds);
    drop(vaults);
    drop(cards); // (Space is everybody's before giving back the taskbar, which may take a while)
    keys::stop();
    talks.end(&mut pins, (!trial || has("--data")).then_some(&*data));
    give_back();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_fails_is_tried_later_each_time_and_not_for_ever() {
        let (mut failed, now) = (Vec::new(), Instant::now());
        let waits: Vec<_> = (0..11).map(|_| patience(&mut failed, now)).collect();
        assert_eq!(waits[..6], [250, 500, 1000, 2000, 4000, 4000].map(Some));
        assert_eq!(waits[10], None);
        assert_eq!(patience(&mut failed, now + Duration::from_secs(61)), Some(250));
    }
}
