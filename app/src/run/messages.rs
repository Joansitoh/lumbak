//! What the loop is told by a message of its thread, from any other thread or from a callback inside `GetMessageW`: the number of each, and
//! how they are posted. And what those threads look at of the program.
use crate::*;

/// How long after the last thing left the bars what it needed is given back to Windows, ms.
pub const RESTS: u32 = 6_000;
/// Posted to the main thread when the open windows changed.
pub const WM_WINS: u32 = WM_APP + 1;
/// Posted to the main thread when the worker has read an icon.
pub const WM_ICONS: u32 = WM_APP + 2;
/// Posted to the main thread by the keys' hook: Win and the number of the button in wParam.
pub const WM_KEY: u32 = WM_APP + 3;
/// Posted to the main thread when a program changed its tray icon.
pub const WM_TRAY: u32 = WM_APP + 4;
/// Posted to the main thread when the network, the sound or the battery changed, and when a
/// worker has read them into `SYSTEM`.
pub const WM_STATUS: u32 = WM_APP + 5;
pub const WM_STATUS_READ: u32 = WM_APP + 6;
/// The same two for the notifications Windows holds, and for what is playing.
pub const WM_NOTES: u32 = WM_APP + 7;
pub const WM_NOTES_READ: u32 = WM_APP + 8;
pub const WM_MEDIA: u32 = WM_APP + 9;
pub const WM_MEDIA_READ: u32 = WM_APP + 10;
/// Posted to the main thread when how busy the PC is has been read (see `load`), with a trial's step or 0.
pub const WM_LOAD: u32 = WM_APP + 11;
/// Posted when an AI program's provider has answered (see `ai`), with a trial's step or 0.
pub const WM_AI: u32 = WM_APP + 35;
/// Posted when a mailbox has been read or tried (see `mail`), with a trial's step or 0.
pub const WM_MAIL: u32 = WM_APP + 95;
/// Posted when there are other notifications of new mail (see `mail::Mail::has_news`).
pub const WM_MAIL_NEWS: u32 = WM_APP + 101;
/// Posted when the devices have been asked for their battery (see `devices`), with a trial's step or 0.
pub const WM_DEVICES: u32 = WM_APP + 59;
/// Posted when Windows says something else of the call going on (see `talk`); and by its trial, with its step.
pub const WM_TALK: u32 = WM_APP + 71;
pub const WM_PLAY_TALK: u32 = WM_APP + 72;
/// What the user copied has been read, for the settings window's line (`Sheet::pasted`).
pub const WM_PASTED: u32 = WM_APP + 36;
/// The same for what is typed in the calculator (see `pad`).
pub const WM_PAD: u32 = WM_APP + 96;
/// Posted when the sound's outputs or the radios changed, and when a worker has read what the
/// quick settings show into `TUNED`.
pub const WM_QUICK: u32 = WM_APP + 12;
pub const WM_QUICK_READ: u32 = WM_APP + 13;
/// The colour picker has something to say on the pill (see `quick::picked`).
pub const WM_PICKED: u32 = WM_APP + 47;
/// Posted to itself by the main thread when a menu opens: take the keyboard for it.
pub const WM_KEYBOARD: u32 = WM_APP + 14;
/// Posted when a full-screen app may have taken a monitor, or let go of one.
pub const WM_FULL: u32 = WM_APP + 15;
/// Posted by the keys' hook (or a trial's made-up keys): what the window switcher is asked, by its number.
pub const WM_SWITCH: u32 = WM_APP + 20;
/// Posted when there are new steps for the waves in `levels`, and when the screen or the session's lock may
/// have changed whether anybody sees them.
pub const WM_LEVELS: u32 = WM_APP + 16;
pub const WM_AWAKE: u32 = WM_APP + 17;
/// Posted by the keys' hook: the Windows key, alone. And when a worker has read what the Start menu
/// finds, or an icon of its.
pub const WM_START: u32 = WM_APP + 21;
pub const WM_START_READ: u32 = WM_APP + 22;
pub const WM_START_ICON: u32 = WM_APP + 23;
/// Posted when what is chosen in the Start menu has been so for a moment: it is told of beside the list.
pub const WM_START_SIDE: u32 = WM_APP + 97;
/// Posted by the trial of the Start menu: Enter, as administrator. (Only a trial hears of it: it is said, and nothing runs.)
pub const WM_START_RAISE: u32 = WM_APP + 51;
/// Posted by the trial that drags things: where are they?
pub const WM_PLACES: u32 = WM_APP + 24;
/// Posted when something dragged from another program is over a bar, goes or is let go (`drops`).
pub const WM_DROP: u32 = WM_APP + 57;
/// Posted when a look for updates is over (0), and by the button in the settings (1), and by the one that restarts (2).
pub const WM_UPDATE: u32 = WM_APP + 32;
/// Posted when a worker has something to say of a notification's box to answer in (`bar::reply::words`).
pub const WM_REPLY: u32 = WM_APP + 34;
/// Posted by the trial of a bar that is too wide, with its step (see `overflow`).
pub const WM_OVERFLOW: u32 = WM_APP + 38;
/// Posted by the made-up songs: what they ask of the pill's panel (see `songs`).
pub const WM_SONGS: u32 = WM_APP + 49;
/// Posted by `fake_windows`: what it asks of the loop.
pub const WM_FAKE_WINDOWS: u32 = WM_APP + 25;
/// Posted when an app says something else on its button: a badge, how far something is (`calls`).
pub const WM_CALLS: u32 = WM_APP + 63;
/// Posted by the trial of the main pill, with its step (see `fake_pill`).
pub const WM_FAKE_PILL: u32 = WM_APP + 67;
/// And by that of the notifications out of it (`fake_messages`).
pub const WM_FAKE_MESSAGES: u32 = WM_APP + 73;
/// And by that of their stacks (`fake_stacks`).
pub const WM_FAKE_STACKS: u32 = WM_APP + 85;
/// And by that of the notifications over a full-screen app (`fake_full`).
pub const WM_FAKE_FULL: u32 = WM_APP + 93;
/// And by that of the clock in the status pill (`fake_joined`).
pub const WM_FAKE_JOINED: u32 = WM_APP + 80;
/// Posted when what the last session left open has been read; and by its trial, with its step (see `resume`).
pub const WM_RESUME: u32 = WM_APP + 75;
pub const WM_PLAY_RESUME: u32 = WM_APP + 76;
/// Posted when there is something about working with administrators' windows; and by its trial, with its step (see `admin`).
/// (A number is said elsewhere: `WM_APP + 81`, a key the helper posts, `lumbak_platform::admin::WM_KEY`.)
pub const WM_ADMIN: u32 = WM_APP + 82;
pub const WM_PLAY_ADMIN: u32 = WM_APP + 83;
/// Posted when the code of a notification is in the clipboard; the notification is its `LPARAM`.
pub const WM_COPIED: u32 = WM_APP + 68;
/// Posted when something of the user's own icons is to change (`bar::own_icons`).
pub const WM_OWN_ICONS: u32 = WM_APP + 30;
/// Posted when a worker has read the icons the settings' page of them shows, or the bar's apps are others.
pub const WM_SHEET_ICONS: u32 = WM_APP + 33;
/// Posted when the recycle bin is full, or empty, and wasn't.
pub const WM_BIN: u32 = WM_APP + 114;
/// Posted by that page's trial: its made-up hand does something there.
pub const WM_PLAY_ICONS: u32 = WM_APP + 39;
/// And on the list of the languages (`--fake-languages`).
pub const WM_PLAY_LANGUAGES: u32 = WM_APP + 42;
/// Posted by `accent::pretend`: the accent is another, or the status pill's panel opens or shuts.
pub const WM_PLAY_ACCENT: u32 = WM_APP + 55;
/// Posted by the welcome tour's trial: its made-up hand clicks there, by its number.
pub const WM_PLAY_WELCOME: u32 = WM_APP + 54;
/// And by that of the film for who comes from the old lumbak (`--fake-moved`).
pub const WM_PLAY_MOVED: u32 = WM_APP + 60;
/// Win+N: the pill's panel, where the notifications are, comes or goes. With 1, Win+A: the quick settings.
pub const WM_NOTES_KEY: u32 = WM_APP + 61;
/// Win+Tab: the task view comes, or goes. With more than 0, what is asked of it by its trial: 1 and the number of an `Ask`.
pub const WM_VIEW: u32 = WM_APP + 99;
/// The charms are asked for (Win+C).
pub const WM_CHARMS: u32 = WM_APP + 113;
/// The user's vaults have something new, or what was copied for one of the lines of their page is here.
pub const WM_VAULT: u32 = WM_APP + 100;
/// A configuration was written in a file, or one has come (`carry`).
pub const WM_CARRY: u32 = WM_APP + 110;
/// Posted when what is pinned to Windows' taskbar has been read (see `bar_pins`).
pub const WM_BAR_PINS: u32 = WM_APP + 111;
/// The Start menu is arranged as the ready-made one of that number says, or as it is with no blocks for 0: a trial's (`hand::pace`).
pub const WM_PLAY_STYLE: u32 = WM_APP + 112;
/// A volume key, taken for the main pill to show it: how many steps up (wParam, as a signed number), or 0 to mute.
pub const WM_VOLUME_KEY: u32 = WM_APP + 84;
/// The windows of the desktop have another order: ours must be over them. One at a time (`ORDER`).
pub const WM_ORDER: u32 = WM_APP + 62;
/// One of those is on its way.
pub static ORDER: AtomicBool = AtomicBool::new(false);
/// A step of `--fake-player`.
pub const WM_PLAYER: u32 = WM_APP + 69;
/// The big player is to be free on the screen and isn't there (`float`); and a step of `--fake-float`.
pub const WM_FLOAT: u32 = WM_APP + 77;
pub const WM_FAKE_FLOAT: u32 = WM_APP + 78;
/// The lyrics of what is playing have come, or it is known that they won't.
pub const WM_LYRICS: u32 = WM_APP + 70;
/// What the user writes with is another (`feeds::writing`).
pub const WM_WRITES: u32 = WM_APP + 115;
/// Posted when there is something new to know of the sound of the windows in the previews (see `cards`).
pub const WM_SOUNDS: u32 = WM_APP + 31;

/// The thread of the loop.
pub static MAIN: AtomicU32 = AtomicU32::new(0);
/// A trial: nothing done in the quick settings may reach the PC (sound, screens, radios, locking, leaving).
pub static TRIAL: AtomicBool = AtomicBool::new(false);

/// A note for the loop, from any thread.
pub fn post(message: u32) {
    post_with(message, 0, 0)
}

/// The same with something in it.
pub fn post_with(message: u32, w: usize, l: isize) {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), message, WPARAM(w), LPARAM(l)) };
}

/// What `wins::watch` calls, inside `GetMessageW`: it only leaves a note for the loop.
pub fn wins_changed() {
    post(WM_WINS)
}

pub fn icons_came() {
    post(WM_ICONS)
}

pub fn sheet_icons_came() {
    post(WM_SHEET_ICONS)
}

pub fn tray_changed() {
    post(WM_TRAY)
}

pub fn play_welcome(n: usize) {
    post_with(WM_PLAY_WELCOME, n, 0)
}

pub fn play_moved(n: usize) {
    post_with(WM_PLAY_MOVED, n, 0)
}

/// What the keys' hook calls, on its thread and inside the hook.
pub fn key_pressed(action: Action) {
    match action {
        Action::Button(n) => post_with(WM_KEY, n, 0),
        Action::Start => post(WM_START),
        Action::Volume(steps) => post_with(WM_VOLUME_KEY, steps as isize as usize, 0),
        Action::Notes => post(WM_NOTES_KEY),
        Action::View => post(WM_VIEW),
        Action::Charms => post(WM_CHARMS),
        Action::Tab { back } => keys::tabbed(back),
        Action::Quick => post_with(WM_NOTES_KEY, 1, 0),
    }
}

/// The same for the window switcher.
pub fn switch_asked(ask: lumbak_core::switch::Ask) {
    post_with(WM_SWITCH, ask.number(), 0)
}

/// Nothing is really done to the PC: this copy is being tried, or it is a test.
pub fn only_said() -> bool {
    cfg!(test) || TRIAL.load(Relaxed)
}

/// Something of the quick settings' done to the PC, off the loop. In a trial it isn't, only said.
pub fn really(what: impl std::fmt::Debug, job: impl FnOnce() + Send + 'static) {
    if only_said() {
        eprintln!("would do: {what:?}");
    } else {
        lumbak_core::aside::spawn(job);
    }
}

/// A timer of the thread, told apart by the number Windows gives it: it comes as a `WM_TIMER`, over and over until it is stopped.
pub fn ring_in(ms: u32) -> usize {
    unsafe { SetTimer(None, 0, ms, None) }
}

pub fn stop_timer(timer: usize) {
    unsafe { _ = KillTimer(None, timer) };
}

/// The loop ends, with all that follows it.
pub fn leave() {
    unsafe { PostQuitMessage(0) };
}

pub fn is_down(key: i32) -> bool {
    unsafe { GetKeyState(key) < 0 }
}

pub fn in_front() -> HWND {
    unsafe { GetForegroundWindow() }
}

pub fn to_front(window: HWND) {
    unsafe { _ = SetForegroundWindow(window) };
}

/// The sound Windows has for what asks to be looked at.
pub fn beep() {
    #[link(name = "user32")]
    unsafe extern "system" {
        /// (Declared here: the one function wanted from a part of Windows' API nothing else needs.)
        fn MessageBeep(kind: u32) -> i32;
    }
    unsafe { MessageBeep(0x40 /* MB_ICONASTERISK */) };
}
