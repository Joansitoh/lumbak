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
mod tests {
    use super::*;

    const LWIN: u32 = 0x5B;
    const RWIN: u32 = 0x5C;
    const CTRL: u32 = 0xA2;
    const ONE: u32 = 0x31;
    const E: u32 = 0x45;
    const ALL: [u32; 10] = [LWIN, RWIN, CTRL, ONE, E, N, A, C, TAB, S];
    const BOTH: Wants = Wants { start: true, numbers: true, notes: false, quick: false, view: false, charms: false, tabs: false };
    const ALT: u32 = 0x12;

    /// The hook comes in with Win down: its release is hidden from Windows, and it is no tap. The next one is.
    #[test]
    fn a_win_that_was_down_before_is_not_a_tap() {
        let (mut keys, e) = (Keys::new(BOTH), |vk, up| Event { vk, up, ours: false, time: 0 });
        keys.join(|vk| vk == LWIN);
        let let_go = keys.key(e(LWIN, true), |vk| vk == LWIN);
        assert!(let_go.swallow && let_go.action.is_none() && let_go.send.is_some());
        keys.key(e(LWIN, false), |_| false);
        assert_eq!(keys.key(e(LWIN, true), |vk| vk == LWIN).action, Some(Action::Start));
    }

    /// The keyboard and Windows around the machine. Keys are bits, by their place in `ALL`.
    #[derive(Clone, Copy)]
    struct World {
        keys: Keys,
        time: u32,
        /// Down under the fingers.
        pressed: u16,
        /// Down for Windows.
        seen: u16,
        /// Went down swallowed.
        hidden: u16,
        /// Windows has seen Win go down and nothing since: its release would open its Start.
        lone: bool,
        /// The machine has been told of a Win press and of no other since.
        tap: bool,
        /// Something happened behind the machine's back, and some key is still down.
        blind: bool,
        /// Windows' own Start opened.
        leaked: bool,
    }

    fn bit(vk: u32) -> u16 {
        ALL.iter().position(|&k| k == vk).map_or(0, |i| 1 << i)
    }

    impl World {
        fn new(wants: Wants) -> Self {
            World {
                keys: Keys::new(wants),
                time: u32::MAX - 300, // it wraps on the way
                pressed: 0,
                seen: 0,
                hidden: 0,
                lone: false,
                tap: false,
                blind: false,
                leaked: false,
            }
        }

        fn windows_sees(&mut self, vk: u32, up: bool) {
            let win = WINS.contains(&vk);
            if up {
                self.leaked |= win && self.lone;
                self.lone &= !win;
                self.seen &= !bit(vk);
            } else {
                self.lone = win && (self.lone || self.seen & bit(vk) == 0);
                self.seen |= bit(vk);
            }
        }

        /// One key event, as the hook handles it, checked against everything that must always hold.
        fn event(&mut self, vk: u32, up: bool) -> Verdict {
            self.time = self.time.wrapping_add(100);
            let (seen, fresh) = (self.seen, self.pressed & bit(vk) == 0);
            let down = |k: u32| seen & bit(if k == 0x11 { CTRL } else { k }) != 0;
            let v = self.keys.key(Event { vk, up, ours: false, time: self.time }, down);

            if !up {
                self.pressed |= bit(vk);
                self.tap = if WINS.contains(&vk) { self.tap || fresh } else { false };
                if fresh && v.swallow {
                    self.hidden |= bit(vk);
                }
            }
            assert!(!v.swallow || v.send.is_some() || [ONE, N, A, C, TAB, S].contains(&vk), "only numbers, N, A, C, Tab and the search's are swallowed whole");
            assert!(v.send.is_none() || (v.swallow && up), "keys are typed only in place of a release");
            if v.send.is_none() {
                assert_eq!(v.swallow, self.hidden & bit(vk) != 0, "it goes where its press went");
            }
            if v.action == Some(Action::Start) && up {
                assert!(self.tap, "Start without a tap");
                self.tap = false;
            }
            if up {
                self.pressed &= !bit(vk);
                self.hidden &= !bit(vk);
            }
            if !v.swallow {
                self.windows_sees(vk, up);
            }
            for (vk, up) in v.send.into_iter().flatten() {
                self.windows_sees(vk, up);
            }
            self.after();
            v
        }

        /// The same with a window in front that keeps the hook from hearing it.
        fn missed(&mut self, vk: u32) {
            let up = self.pressed & bit(vk) != 0;
            self.pressed ^= bit(vk);
            self.hidden &= !bit(vk);
            self.windows_sees(vk, up);
            (self.blind, self.leaked) = (true, false);
            self.after();
        }

        /// The lock screen: everything let go there.
        fn lock(&mut self) {
            (self.pressed, self.seen, self.hidden, self.lone) = (0, 0, 0, false);
            self.time = self.time.wrapping_add(5_000);
        }

        fn after(&mut self) {
            assert_eq!(self.seen, self.pressed & !self.hidden, "a key left down, or up, for Windows");
            assert!(self.blind || !self.leaked, "Windows' Start opened");
            self.leaked = false;
            self.blind &= self.pressed != 0;
        }
    }

    /// Every sequence of six things that can happen to five keys.
    #[test]
    fn whatever_is_typed_no_key_is_left_down() {
        fn go(w: World, keys: &[u32], left: u32) {
            if left == 0 {
                return;
            }
            for &vk in keys {
                let mut next = w;
                next.event(vk, w.pressed & bit(vk) != 0);
                go(next, keys, left - 1);
                let mut next = w;
                next.missed(vk);
                go(next, keys, left - 1);
                if w.pressed & bit(vk) != 0 {
                    let mut next = w;
                    next.event(vk, false);
                    go(next, keys, left - 1);
                }
            }
            let mut next = w;
            next.lock();
            go(next, keys, left - 1);
        }
        go(World::new(BOTH), &ALL[..7], 6);
        go(World::new(Wants { view: true, ..BOTH }), &[LWIN, CTRL, E, TAB], 6);
        go(World::new(BOTH), &[LWIN, CTRL, E, S], 6);
    }

    /// Once however long it is held, and never with Ctrl or Win: those are Windows'.
    #[test]
    fn alt_tab_is_heard_for_the_bar_only_if_it_is_asked_for() {
        const SHIFT: u32 = 0x10;
        let press = |wants, held: &[u32]| {
            let (mut keys, mut time) = (Keys::new(wants), 0);
            let mut key = |up| {
                time += 30;
                keys.key(Event { vk: TAB, up, ours: false, time }, |vk| held.contains(&vk))
            };
            let all = [key(false), key(false), key(true)];
            (all[0].action, all.map(|v| v.swallow), all[1].action.or(all[2].action))
        };
        let tabs = Wants { tabs: true, ..BOTH };
        assert_eq!(press(tabs, &[ALT]), (Some(Action::Tab { back: false }), [true; 3], None));
        assert_eq!(press(tabs, &[ALT, SHIFT]), (Some(Action::Tab { back: true }), [true; 3], None));
        for (wants, held) in [(BOTH, &[ALT][..]), (tabs, &[]), (tabs, &[ALT, 0x11]), (tabs, &[ALT, LWIN])] {
            assert_eq!(press(wants, held), (None, [false; 3], None), "{held:?}");
        }
    }

    /// Held, it goes on turning; a press goes whole to whoever had it, and with Win it is no tap.
    #[test]
    fn the_volume_is_ours_only_while_the_bar_shows_it() {
        const UP: u32 = 0xAF;
        let mut keys = Keys::new(BOTH);
        let key = |keys: &mut Keys, vk, up, has: &[u32]| {
            let v = keys.key(Event { vk, up, ours: false, time: 0 }, |k| has.contains(&k));
            (v.swallow, v.action)
        };
        assert_eq!([key(&mut keys, UP, false, &[]), key(&mut keys, UP, true, &[UP])], [(false, None); 2]);
        keys.takes_volume(true);
        assert_eq!([key(&mut keys, UP, false, &[]), key(&mut keys, UP, false, &[])], [(true, Some(Action::Volume(1))); 2]);
        keys.takes_volume(false);
        assert_eq!(key(&mut keys, UP, true, &[]), (true, None));
        assert_eq!(key(&mut keys, UP, false, &[]), (false, None));
        keys.takes_volume(true);
        assert_eq!([key(&mut keys, UP, false, &[UP]), key(&mut keys, UP, true, &[UP])], [(false, None); 2]);
        assert_eq!((key(&mut keys, 0xAD, false, &[]).1, key(&mut keys, 0xAE, false, &[]).1), (Some(Action::Volume(0)), Some(Action::Volume(-1))));
        key(&mut keys, LWIN, false, &[]);
        key(&mut keys, UP, false, &[LWIN]);
        assert_eq!(key(&mut keys, LWIN, true, &[LWIN]), (true, None));
    }

    enum Step {
        Down(u32),
        Up(u32),
        /// Unheard by the hook: pressed if it was up, released if it was down.
        Missed(u32),
        Lock,
    }
    use Step::*;

    fn play(wants: Wants, steps: &[Step]) -> Vec<Action> {
        let mut w = World::new(wants);
        w.blind = !wants.start; // Windows' Start is welcome.
        let mut did = Vec::new();
        for s in steps {
            match *s {
                Down(vk) => did.extend(w.event(vk, false).action),
                Up(vk) => did.extend(w.event(vk, true).action),
                Missed(vk) => w.missed(vk),
                Lock => w.lock(),
            }
            w.blind |= !wants.start;
        }
        did
    }

    #[test]
    fn what_each_sequence_asks_for() {
        use Action::*;
        let table: &[(&str, &[Step], &[Action])] = &[
            ("a tap", &[Down(LWIN), Up(LWIN)], &[Start]),
            ("the right one", &[Down(RWIN), Up(RWIN)], &[Start]),
            ("two taps", &[Down(LWIN), Up(LWIN), Down(LWIN), Up(LWIN)], &[Start, Start]),
            ("held, it repeats", &[Down(LWIN), Down(LWIN), Down(LWIN), Up(LWIN)], &[Start]),
            ("Win+E", &[Down(LWIN), Down(E), Up(E), Up(LWIN)], &[]),
            ("Win+E, Win up first", &[Down(LWIN), Down(E), Up(LWIN), Up(E)], &[]),
            ("Win+E, Win repeating after", &[Down(LWIN), Down(E), Up(E), Down(LWIN), Up(LWIN)], &[]),
            ("a tap after Win+E", &[Down(LWIN), Down(E), Up(E), Up(LWIN), Down(LWIN), Up(LWIN)], &[Start]),
            ("E let go during a tap", &[Down(E), Down(LWIN), Up(E), Up(LWIN)], &[Start]),
            ("both Win keys", &[Down(LWIN), Down(RWIN), Up(LWIN), Up(RWIN)], &[]),
            ("Win+1", &[Down(LWIN), Down(ONE), Up(ONE), Up(LWIN)], &[Button(0)]),
            ("Win+1, Win up first", &[Down(LWIN), Down(ONE), Up(LWIN), Down(ONE), Up(ONE)], &[Button(0)]),
            ("Win+1 held", &[Down(LWIN), Down(ONE), Down(ONE), Up(ONE), Up(LWIN)], &[Button(0)]),
            ("Win+1 twice", &[Down(LWIN), Down(ONE), Up(ONE), Down(ONE), Up(ONE), Up(LWIN)], &[Button(0), Button(0)]),
            ("1 alone", &[Down(ONE), Up(ONE)], &[]),
            ("1 was down before Win", &[Down(ONE), Down(LWIN), Down(ONE), Up(ONE), Up(LWIN)], &[]),
            ("Win+Ctrl+1 is Windows'", &[Down(LWIN), Down(CTRL), Down(ONE), Up(ONE), Up(CTRL), Up(LWIN)], &[]),
            ("a tap after Win+L", &[Down(LWIN), Down(E), Lock, Down(LWIN), Up(LWIN)], &[Start]),
            ("typing after Win+L", &[Down(LWIN), Lock, Down(ONE), Up(ONE)], &[]),
            ("1 let go on the lock screen", &[Down(LWIN), Down(ONE), Lock, Down(LWIN), Down(ONE)], &[Button(0), Button(0)]),
            ("Win's press missed, then 1", &[Missed(LWIN), Down(ONE), Up(ONE), Up(LWIN)], &[Button(0)]),
            ("Win's press missed, its repeats not", &[Missed(LWIN), Down(LWIN), Up(LWIN)], &[]),
            ("a tap after a missed release", &[Down(LWIN), Down(E), Up(E), Missed(LWIN), Down(LWIN), Up(LWIN)], &[Start]),
        ];
        for (name, steps, asked) in table {
            assert_eq!(play(BOTH, steps), *asked, "{name}");
        }
        let tap = [Down(LWIN), Up(LWIN)];
        let one = [Down(LWIN), Down(ONE), Up(ONE), Up(LWIN)];
        // Win+N is Windows' unless asked for, and then no Start comes of letting Win go.
        let n = [Down(LWIN), Down(N), Down(N), Up(N), Up(LWIN)];
        assert_eq!(play(BOTH, &n), []);
        assert_eq!(play(Wants { notes: true, ..BOTH }, &n), [Notes]);
        assert_eq!(play(Wants { notes: true, numbers: false, ..BOTH }, &one), []);
        // Windows' search is our Start, if that is ours.
        let s = [Down(LWIN), Down(S), Down(S), Up(S), Up(LWIN)];
        assert_eq!((play(BOTH, &s), play(Wants { start: false, ..BOTH }, &s)), (vec![Start], vec![]));
        // The same for Win+A, each by its own option.
        let a = [Down(LWIN), Down(A), Down(A), Up(A), Up(LWIN)];
        assert_eq!(play(Wants { notes: true, ..BOTH }, &a), []);
        assert_eq!(play(Wants { quick: true, ..BOTH }, &a), [Quick]);
        assert_eq!(play(Wants { quick: true, ..BOTH }, &n), []);
        // Win+C, by its own; and Ctrl+C is never ours.
        let (c, charms) = ([Down(LWIN), Down(C), Down(C), Up(C), Up(LWIN)], Wants { charms: true, ..BOTH });
        assert_eq!((play(BOTH, &c), play(charms, &c)), (vec![], vec![Charms]));
        assert_eq!(play(charms, &[Down(CTRL), Down(C), Up(C), Up(CTRL)]), []);
        // Win+Tab: once however long it is held, whichever is let go first; and Start never comes of it.
        let view = Wants { view: true, ..BOTH };
        assert_eq!(play(BOTH, &[Down(LWIN), Down(TAB), Up(TAB), Up(LWIN)]), []);
        assert_eq!(play(view, &[Down(LWIN), Down(TAB), Down(TAB), Down(TAB), Up(TAB), Up(LWIN)]), [View]);
        assert_eq!(play(view, &[Down(LWIN), Down(TAB), Up(LWIN), Down(TAB), Up(TAB), Down(LWIN), Up(LWIN)]), [View, Start]);
        assert_eq!(play(view, &[Down(LWIN), Down(TAB), Up(TAB), Down(TAB), Up(TAB), Up(LWIN)]), [View, View]);
        assert_eq!(play(Wants { start: false, ..view }, &[Down(LWIN), Down(TAB), Up(TAB), Up(LWIN)]), [View]);
        assert_eq!(play(view, &[Down(TAB), Up(TAB), Down(LWIN), Down(CTRL), Down(TAB), Up(TAB), Up(CTRL), Up(LWIN)]), [], "alone, and with Ctrl, it is not ours");
        assert_eq!(play(view, &[Down(LWIN), Down(TAB), Lock, Down(TAB), Up(TAB), Down(LWIN), Down(TAB)]), [View, View], "let go on the lock screen");
        assert_eq!(play(view, &[Missed(LWIN), Missed(TAB), Missed(TAB), Up(LWIN)]), [], "over an administrator's window it is Windows'");
        assert_eq!(play(Wants { start: false, ..BOTH }, &tap), []);
        assert_eq!(play(Wants { start: false, ..BOTH }, &one), [Button(0)]);
        assert_eq!(play(Wants { numbers: false, ..BOTH }, &tap), [Start]);
        assert_eq!(play(Wants { numbers: false, ..BOTH }, &one), []);
    }

    /// What Windows gets, key by key: the Win release in place of the real one, after a dummy key.
    #[test]
    fn a_tap_is_hidden_from_windows() {
        let hidden = |action| Verdict { swallow: true, action, send: Some([(DUMMY, false), (DUMMY, true), (LWIN, true)]) };
        let mut w = World::new(BOTH);
        assert_eq!(w.event(LWIN, false), PASS);
        assert_eq!(w.event(LWIN, true), hidden(Some(Action::Start)));
        // Windows never saw the number: this release would open its Start just the same.
        w.event(LWIN, false);
        assert_eq!(w.event(ONE, false), Verdict { action: Some(Action::Button(0)), ..SWALLOW });
        assert_eq!(w.event(ONE, true), SWALLOW);
        assert_eq!(w.event(LWIN, true), hidden(None));
        // With Start left to Windows, its tap is untouched.
        let mut w = World::new(Wants { start: false, ..BOTH });
        w.blind = true;
        assert_eq!((w.event(LWIN, false), w.event(LWIN, true)), (PASS, PASS));
    }

    #[test]
    fn our_own_keys_pass_unread() {
        let mut k = Keys::new(BOTH);
        let ours = |vk, up| Event { vk, up, ours: true, time: 0 };
        assert_eq!((k.key(ours(LWIN, false), |_| false), k.key(ours(LWIN, true), |_| true)), (PASS, PASS));
        // Nor do they spoil a tap: the dummy key goes through the hook too.
        k.key(Event { ours: false, ..ours(LWIN, false) }, |_| false);
        k.key(ours(DUMMY, false), |vk| vk == LWIN);
        assert_eq!(k.key(Event { ours: false, ..ours(LWIN, true) }, |vk| vk == LWIN).action, Some(Action::Start));
    }

    /// A remote desktop in full screen took the press: Windows never has it down.
    #[test]
    fn a_press_another_hook_takes_is_not_ours() {
        let mut k = Keys::new(BOTH);
        let e = |vk, up| Event { vk, up, ours: false, time: 0 };
        k.key(e(LWIN, false), |_| false);
        k.refused(LWIN);
        assert_eq!(k.key(e(ONE, false), |_| false), PASS);
        assert_eq!(k.key(e(ONE, true), |vk| vk == ONE), PASS);
        assert_eq!(k.key(e(LWIN, true), |_| false), PASS);
    }

    #[test]
    fn ten_buttons_in_the_order_of_the_keyboard() {
        assert_eq!([0x31, 0x32, 0x39, 0x30].map(number), [Some(0), Some(1), Some(8), Some(9)]);
        assert_eq!([0x2F, 0x3A].map(number), [None, None]);
    }
}
