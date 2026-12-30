//! The keys a taskbar owns: the Windows key alone (Start) and Win+1 to Win+0 (the bar's first ten
//! buttons), and those of the volume while the bar shows it. What to do with each key, decided from its press or release and from what Windows has
//! down; the hook that asks is `lumbak_platform::keys`.
//! Win+Tab is one more of them when the user wants our own task view.
//!
//! **A release goes where its press went.** Windows sees every Win press, so that Win+E and the rest
//! stay its own, and so it must see every Win release: when that would open its Start, the release is
//! swallowed and typed again after a key that means nothing, and Windows takes it for the end of a
//! shortcut. The number of a Win+number is swallowed whole: press, repeats and release.
//!
//! **Some events never come**: the lock screen, a UAC prompt and an administrator's window keep
//! them. So what is remembered here is compared with what Windows has at every key.

use crate::switch::TAB;

/// Which keys are the bar's. The others are Windows', as always.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Wants {
    /// The Windows key alone; and Win+S and Win+Q, Windows' search.
    pub start: bool,
    /// Win+1 to Win+0.
    pub numbers: bool,
    /// Win+N: the notifications.
    pub notes: bool,
    /// Win+A: the quick settings.
    pub quick: bool,
    /// Win+Tab: the task view.
    pub view: bool,
    /// Win+C: the charms. (Not over an administrator's window through the helper, which has never heard of it: by its hot key.)
    pub charms: bool,
    /// Alt+Tab, and with Shift: the switcher. Only for the helper of administrators' windows: `switch` has them for the bar.
    pub tabs: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// Open or close Start.
    Start,
    /// The bar's button was asked for: 0 is the first (Win+1), 9 the tenth (Win+0).
    Button(usize),
    /// The notifications were asked for (Win+N).
    Notes,
    /// The quick settings were asked for (Win+A).
    Quick,
    /// The task view was asked for (Win+Tab), or for it to go.
    View,
    /// The charms were asked for (Win+C), or for them to go.
    Charms,
    /// The switcher was asked for (Alt+Tab), or backwards (Shift+Alt+Tab).
    Tab { back: bool },
    /// So many steps up, or down; 0 is mute.
    Volume(i8),
}

/// A key's press (its repeats too) or release.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    /// The virtual key code.
    pub vk: u32,
    pub up: bool,
    /// lumbak typed it. Only that: any other injected key is somebody typing (a remote desktop, an
    /// on-screen keyboard, a key remapper), and their Win is as much a Win as a keyboard's.
    pub ours: bool,
    /// Milliseconds, wrapping.
    pub time: u32,
}

/// What to do with an event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Verdict {
    /// Nobody else gets it.
    pub swallow: bool,
    pub action: Option<Action>,
    /// Type these (key, released) in its place. If that can't be done, pass the event on and forget
    /// the action: Windows must see the release, and will open its own Start.
    pub send: Option<[(u32, bool); 3]>,
}

const PASS: Verdict = Verdict { swallow: false, action: None, send: None };
const SWALLOW: Verdict = Verdict { swallow: true, ..PASS };

const WINS: [u32; 2] = [0x5B, 0x5C];
/// Shift, Ctrl, Alt: either one of each.
const MODIFIERS: [u32; 3] = [0x10, 0x11, 0x12];
/// Assigned to nothing.
const DUMMY: u32 = 0xE8;
/// A held key repeats sooner than this; its slowest first repeat, in Windows' settings, is 1 s.
pub(crate) const REPEAT_MS: u32 = 1_500;

/// What has happened since Win went down.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
enum Hold {
    /// Nothing: released now, it is a tap.
    #[default]
    Alone,
    /// No tap, but Windows doesn't know: it never saw the other key. Its release has to be hidden.
    Hidden,
    /// Windows saw another key, or we missed the press and can't tell.
    Used,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Keys {
    wants: Wants,
    /// The Win keys that are down.
    win: [bool; 2],
    hold: Hold,
    /// The numbers we swallowed and are still down, with the time of their last press or repeat.
    taken: [Option<u32>; 16],
    /// The keys of the volume are ours now; and those of them whose press was.
    volume: bool,
    turning: [bool; 3],
}

impl Keys {
    pub fn new(wants: Wants) -> Self {
        Keys { wants, ..Default::default() }
    }

    /// Which keys are the bar's.
    pub fn wants(&self) -> Wants {
        self.wants
    }

    /// The keys of the volume are ours from now on, or Windows'. (Mute, down and up: it shows a sign of its own for them.)
    pub fn takes_volume(&mut self, on: bool) {
        self.volume = on;
    }

    /// They are heard from now on. A Win key that is down already was somebody else's press: its release is no tap, and Windows
    /// may not know it. (An administrator's window that Win and a number brought.)
    pub fn join(&mut self, down: impl Fn(u32) -> bool) {
        self.win = WINS.map(down);
        if self.win != [false; 2] {
            self.hold = Hold::Hidden;
        }
    }

    /// `down`: whether Windows has a key down, not counting this event yet.
    pub fn key(&mut self, e: Event, down: impl Fn(u32) -> bool) -> Verdict {
        if e.ours {
            return PASS;
        }
        let win = WINS.iter().position(|&vk| vk == e.vk);
        if let (Some(i), true) = (win, e.up) {
            let held = std::mem::take(&mut self.win[i]);
            if !held || self.hold == Hold::Used || (self.hold == Hold::Alone && !self.wants.start) {
                return PASS;
            }
            return Verdict {
                action: (self.hold == Hold::Alone).then_some(Action::Start),
                send: Some([(DUMMY, false), (DUMMY, true), (e.vk, true)]),
                ..SWALLOW
            };
        }

        self.compare(&down);
        let held = self.win != [false; 2];
        if let Some(i) = win {
            // Down already: a repeat.
            if !self.win[i] {
                self.win[i] = true;
                // Both at once is no tap of either.
                self.hold = if held { Hold::Hidden } else { Hold::Alone };
            }
            return PASS;
        }
        if let Some(n) = VOLUME.iter().position(|(vk, _)| *vk == e.vk) {
            if e.up {
                return if std::mem::take(&mut self.turning[n]) { SWALLOW } else { PASS };
            }
            // (One Windows has down went to it, and the rest follows.)
            if self.volume && !down(e.vk) {
                self.turning[n] = true;
                if self.hold == Hold::Alone {
                    self.hold = Hold::Hidden;
                }
                return Verdict { action: Some(Action::Volume(VOLUME[n].1)), ..SWALLOW };
            }
        }
        // (Win+N is taken as one more of them: the same press, repeats and release.)
        if let Some(n) = number(e.vk).or(match e.vk {
            N => Some(NOTES),
            A => Some(QUICK),
            TAB => Some(VIEW),
            S => Some(SEARCHES[0]),
            Q => Some(SEARCHES[1]),
            C => Some(CHARMS),
            _ => None,
        }) {
            let last = self.taken[n].take();
            // Windows has it down: that press went to it, and the rest follows.
            if !down(e.vk) {
                if e.up {
                    return if last.is_some() { SWALLOW } else { PASS };
                }
                // Win may be up by now: its repeats are still ours, or they would type "1" in the
                // app. Older than a repeat can be, its release never came and this is a new press.
                let repeat = last.is_some_and(|t| e.time.wrapping_sub(t) < REPEAT_MS);
                let wanted = match n {
                    NOTES => self.wants.notes,
                    QUICK => self.wants.quick,
                    VIEW => self.wants.view,
                    CHARMS => self.wants.charms,
                    _ if SEARCHES.contains(&n) => self.wants.start,
                    _ => self.wants.numbers,
                };
                let action = match n {
                    NOTES => Action::Notes,
                    QUICK => Action::Quick,
                    VIEW => Action::View,
                    CHARMS => Action::Charms,
                    _ if SEARCHES.contains(&n) => Action::Start,
                    _ => Action::Button(n),
                };
                let [shift, ctrl, alt] = MODIFIERS.map(&down);
                let tabs = n == VIEW && self.wants.tabs && alt && !ctrl && !held;
                let action = if tabs { Action::Tab { back: shift } } else { action };
                if repeat || tabs || (wanted && held && !(shift || ctrl || alt)) {
                    self.taken[n] = Some(e.time);
                    self.hold = Hold::Hidden;
                    return Verdict { action: (!repeat).then_some(action), ..SWALLOW };
                }
            }
        }
        if !e.up && self.hold == Hold::Alone {
            self.hold = Hold::Used;
        }
        PASS
    }

    /// The press of `vk` was passed on, and a hook after ours swallowed it: a remote desktop or a
    /// virtual machine that has the keyboard, a program that turns the key off. Its release is no
    /// tap of ours: Start would open over the remote one.
    pub fn refused(&mut self, vk: u32) {
        if let Some(i) = WINS.iter().position(|&w| w == vk) {
            self.win[i] = false;
        }
    }

    /// Takes the Win keys for what Windows says they are. A release that never came (Win+L: it goes
    /// to the lock screen) would make the next tap a shortcut; a press that never came would make a
    /// Win+1 type "1".
    fn compare(&mut self, down: impl Fn(u32) -> bool) {
        let real = WINS.map(down);
        let known = (0..2).any(|i| self.win[i] && real[i]);
        let missed = (0..2).any(|i| real[i] && !self.win[i]);
        if missed && (!known || self.hold == Hold::Alone) {
            self.hold = Hold::Used;
        }
        self.win = real;
    }
}

/// The key of the notifications with Win, and its place among those taken.
const N: u32 = 0x4E;
const NOTES: usize = 10;
/// And the same for the quick settings.
const A: u32 = 0x41;
const QUICK: usize = 11;
/// And for the task view.
const VIEW: usize = 12;
/// And for the search, by its two keys.
const S: u32 = 0x53;
const Q: u32 = 0x51;
const SEARCHES: [usize; 2] = [13, 14];
/// And for the charms.
pub const C: u32 = 0x43;
const CHARMS: usize = 15;

/// The keys of the volume, and what each does.
const VOLUME: [(u32, i8); 3] = [(0xAD, 0), (0xAE, -1), (0xAF, 1)];

/// Which of the bar's buttons a number key is, from 0.
fn number(vk: u32) -> Option<usize> {
    match vk {
        0x31..=0x39 => Some(vk as usize - 0x31),
        0x30 => Some(9),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
