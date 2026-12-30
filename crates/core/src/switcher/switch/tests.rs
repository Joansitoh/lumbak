use super::*;

/// Alt+Tab alone, as it is with every option off; and with all of them.
const PLAIN: Takes = Takes { on: true, search: false };
const WHOLE: Takes = Takes { on: true, search: true };

fn event(vk: u32, up: bool, time: u32) -> Event {
    Event { vk, up, ours: false, time }
}

fn types(vk: u32) -> Option<char> {
    char::from_u32(vk).filter(char::is_ascii_alphanumeric)
}
const LALT: u32 = 0xA4;
const RALT: u32 = 0xA5;
const ESC: u32 = 0x1B;
const X: u32 = 0x58;
const LWIN: u32 = 0x5B;

/// The keyboard and Windows around the machine.
#[derive(Clone, Default)]
struct World {
    switch: Switch,
    takes: Takes,
    time: u32,
    /// Down under the fingers; down for Windows; went down taken.
    pressed: Vec<u32>,
    seen: Vec<u32>,
    hidden: Vec<u32>,
    /// Taken, and let go unheard: pressed again soon, it can't be told from a repeat, and is taken as one.
    /// The most that is ever lost: one press, for as long as a repeat can take.
    doubted: Vec<u32>,
    /// All it was asked, by the hook and by the hot keys.
    asked: Vec<Ask>,
}

impl World {
    /// One key event as the hook handles it, checked against what must always hold.
    fn event(&mut self, vk: u32, up: bool) -> Answer {
        self.time = self.time.wrapping_add(100);
        let (seen, fresh) = (self.seen.clone(), !self.pressed.contains(&vk));
        let down = |k: u32| seen.iter().any(|&s| s == k || (k == ALT && ALTS.contains(&s)));
        let a = self.switch.key(event(vk, up, self.time), self.takes, down, types);
        let found = self.takes.search && (vk == BACKSPACE || types(vk).is_some());
        assert!(!a.swallow || KEYS.iter().any(|k| k.0 == vk) || found, "only the switcher's keys are taken");
        assert!(!a.swallow || a.ask.is_some() || up || !fresh || self.doubted.contains(&vk), "a press taken and not acted on");
        self.doubted.retain(|&k| k != vk);
        if !up && fresh {
            self.pressed.push(vk);
            if a.swallow {
                self.hidden.push(vk);
            }
        }
        assert_eq!(a.swallow, self.hidden.contains(&vk), "it goes where its press went");
        if up {
            self.pressed.retain(|&k| k != vk);
            self.hidden.retain(|&k| k != vk);
        }
        self.asked.extend(a.ask);
        if !a.swallow {
            self.windows_sees(vk, up);
        }
        assert!(!a.cover || a.swallow, "covered, but Windows got the key itself");
        // (One Alt's release unheard and the other's heard: known at the next key.)
        assert!(!self.switch.open || down(ALT), "open with Alt up");
        self.check();
        a
    }

    /// The same with a window in front that keeps the hook from hearing it.
    fn missed(&mut self, vk: u32) {
        let up = self.pressed.contains(&vk);
        if self.hidden.contains(&vk) {
            self.doubted.push(vk);
        }
        self.pressed.retain(|&k| k != vk);
        self.hidden.retain(|&k| k != vk);
        if !up {
            self.pressed.push(vk);
        }
        self.windows_sees(vk, up);
        self.check();
    }

    /// The lock screen: everything let go there.
    fn lock(&mut self) {
        (self.pressed, self.seen, self.hidden) = Default::default();
        self.time = self.time.wrapping_add(5_000);
    }

    /// The key gets to Windows: a hot key, if it is one, or the window in front's.
    fn windows_sees(&mut self, vk: u32, up: bool) {
        self.seen.retain(|&k| k != vk);
        if up {
            return;
        }
        self.seen.push(vk);
        let down = |keys: &[u32]| keys.iter().any(|k| self.seen.contains(k));
        if self.takes.on && vk == TAB && down(&ALTS) && !down(&[CTRL, LWIN]) {
            let ask = if down(&[SHIFT]) { Ask::Back } else { Ask::Next };
            self.asked.extend(self.switch.hot(vk, ask, self.takes).ask);
            assert!(self.switch.open, "Alt+Tab, and the switcher isn't there");
        }
    }

    fn check(&self) {
        for k in &self.pressed {
            assert_ne!(self.seen.contains(k), self.hidden.contains(k), "{k:#x} left up, or down, for Windows");
        }
        assert!(self.seen.iter().all(|k| self.pressed.contains(k)), "a key left down for Windows");
    }
}

/// Every sequence of `left` things that can happen to these keys.
fn go(w: &World, keys: &[u32], left: u32) {
    if left == 0 {
        return;
    }
    for &vk in keys {
        let is = w.pressed.contains(&vk);
        let mut next = w.clone();
        next.event(vk, is);
        go(&next, keys, left - 1);
        let mut next = w.clone();
        next.missed(vk);
        go(&next, keys, left - 1);
        if is {
            let mut next = w.clone();
            next.event(vk, false);
            go(&next, keys, left - 1);
        }
    }
    let mut next = w.clone();
    next.lock();
    go(&next, keys, left - 1);
}

#[test]
fn whatever_is_typed_no_key_is_left_down_nor_lost() {
    // (Its clock wraps on the way.)
    go(&World { time: u32::MAX - 300, takes: PLAIN, ..Default::default() }, &[LALT, TAB, SHIFT, ESC, X], 6);
}

/// With the letters too.
#[test]
fn nor_with_every_key_the_options_take() {
    go(&World { time: u32::MAX - 300, takes: WHOLE, ..Default::default() }, &[LALT, TAB, SHIFT, X], 5);
    go(&World { time: u32::MAX - 300, takes: WHOLE, ..Default::default() }, &[LALT, TAB, X, SPACE, BACKSPACE], 5);
}

enum Step {
    Down(u32),
    Up(u32),
    Missed(u32),
    Lock,
}
use Step::{Down, Lock, Missed, Up};

/// What it is asked, and the keys Windows got.
fn play(steps: &[Step]) -> (Vec<Ask>, Vec<(u32, bool)>) {
    play_with(PLAIN, steps)
}

fn play_with(takes: Takes, steps: &[Step]) -> (Vec<Ask>, Vec<(u32, bool)>) {
    let (mut w, mut got) = (World { takes, ..World::default() }, Vec::new());
    for step in steps {
        let (vk, up) = match *step {
            Down(vk) => (vk, false),
            Up(vk) => (vk, true),
            Missed(vk) => {
                w.missed(vk);
                continue;
            }
            Lock => {
                w.lock();
                continue;
            }
        };
        let a = w.event(vk, up);
        if !a.swallow {
            got.push((vk, up));
        }
    }
    (w.asked, got)
}

#[test]
fn what_each_sequence_asks_for() {
    use Ask::{Back, Cancel, Lost, Next, Pick, Right};
    let table: &[(&str, &[Step], &[Ask])] = &[
        ("a quick one", &[Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[Next, Pick]),
        ("Alt up before Tab", &[Down(LALT), Down(TAB), Up(LALT), Up(TAB)], &[Next, Pick]),
        ("on and back", &[Down(LALT), Down(TAB), Up(TAB), Down(TAB), Up(TAB), Down(SHIFT), Down(TAB), Up(TAB), Up(SHIFT), Up(LALT)], &[Next, Next, Back, Pick]),
        ("backwards from the start", &[Down(LALT), Down(SHIFT), Down(TAB), Up(LALT)], &[Back, Pick]),
        ("Tab held goes on", &[Down(LALT), Down(TAB), Down(TAB), Down(TAB), Up(TAB), Up(LALT)], &[Next, Next, Next, Pick]),
        ("the arrows", &[Down(LALT), Down(TAB), Down(0x27), Up(0x27), Down(0x28), Up(LALT)], &[Next, Right, Ask::Down, Pick]),
        ("put away", &[Down(LALT), Down(TAB), Up(TAB), Down(ESC), Up(ESC), Up(LALT)], &[Next, Cancel]),
        ("put away and again", &[Down(LALT), Down(TAB), Up(TAB), Down(ESC), Up(ESC), Down(TAB), Up(LALT)], &[Next, Cancel, Next, Pick]),
        ("Alt+F4 closes the switcher", &[Down(LALT), Down(TAB), Down(0x73), Up(0x73), Up(LALT)], &[Next, Cancel]),
        ("Enter, then Alt up", &[Down(LALT), Down(TAB), Down(0x0D), Up(0x0D), Up(LALT)], &[Next, Pick]),
        ("the right Alt", &[Down(RALT), Down(TAB), Up(RALT)], &[Next, Pick]),
        ("two Alts: the last one up", &[Down(LALT), Down(RALT), Down(TAB), Up(LALT), Up(RALT)], &[Next, Pick]),
        ("Tab alone, and Alt alone", &[Down(TAB), Up(TAB), Down(LALT), Up(LALT)], &[]),
        ("Tab was down before Alt: the hook leaves it, the hot key has it", &[Down(TAB), Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[Next, Pick]),
        ("Ctrl+Alt+Tab is Windows'", &[Down(CTRL), Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[]),
        ("Win+Alt+Tab is Windows'", &[Down(LWIN), Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[]),
        ("the Windows key puts it away", &[Down(LALT), Down(TAB), Up(TAB), Down(LWIN), Up(LWIN), Up(LALT)], &[Next, Cancel]),
        ("Alt let go on the lock screen", &[Down(LALT), Down(TAB), Lock, Down(X)], &[Next, Lost]),
        ("and Alt+Tab after it", &[Down(LALT), Down(TAB), Lock, Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[Next, Lost, Next, Pick]),
        ("Alt's release unheard, then a key", &[Down(LALT), Down(TAB), Up(TAB), Missed(LALT), Down(X)], &[Next, Lost]),
        ("Alt's release unheard, then Tab", &[Down(LALT), Down(TAB), Up(TAB), Missed(LALT), Down(TAB), Up(TAB)], &[Next, Lost]),
        ("Alt's release unheard, then Tab's", &[Down(LALT), Down(TAB), Missed(LALT), Up(TAB)], &[Next, Lost]),
        ("Alt's press unheard", &[Missed(LALT), Down(TAB), Up(TAB), Up(LALT)], &[Next, Pick]),
    ];
    for (name, steps, asked) in table {
        assert_eq!(play(steps).0, *asked, "{name}");
    }
}

/// An administrator's window is in front as it begins, and the hook hears nothing until one of ours is.
#[test]
fn what_the_hot_key_opens_ends_as_any_other() {
    use Ask::{Back, Cancel, Lost, Next, Pick};
    let table: &[(&str, &[Step], &[Ask])] = &[
        ("Alt's release heard", &[Missed(LALT), Missed(TAB), Up(TAB), Up(LALT)], &[Next, Pick]),
        ("Alt's release late: other keys first", &[Missed(LALT), Missed(TAB), Up(TAB), Down(X), Up(X), Up(LALT)], &[Next, Pick]),
        ("Alt's release never heard", &[Missed(LALT), Missed(TAB), Missed(TAB), Missed(LALT), Down(X)], &[Next, Lost]),
        ("the next Tab heard", &[Missed(LALT), Missed(TAB), Up(TAB), Down(TAB), Up(TAB), Up(LALT)], &[Next, Next, Pick]),
        ("the next Tab a hot key too", &[Missed(LALT), Missed(TAB), Missed(TAB), Missed(TAB), Up(TAB), Up(LALT)], &[Next, Next, Pick]),
        ("Tab held", &[Missed(LALT), Missed(TAB), Down(TAB), Down(TAB), Up(TAB), Up(LALT)], &[Next, Next, Next, Pick]),
        ("backwards", &[Missed(LALT), Missed(SHIFT), Missed(TAB), Up(TAB), Up(LALT)], &[Back, Pick]),
        ("put away, and again", &[Missed(LALT), Missed(TAB), Up(TAB), Down(ESC), Up(ESC), Missed(TAB), Up(LALT)], &[Next, Cancel, Next, Pick]),
        ("after a Tab whose release was missed", &[Down(LALT), Down(TAB), Up(LALT), Missed(TAB), Missed(LALT), Missed(TAB), Up(LALT)], &[Next, Pick, Next, Pick]),
    ];
    for (name, steps, asked) in table {
        assert_eq!(play(steps).0, *asked, "{name}");
    }
}

#[test]
fn a_hot_key_that_comes_after_the_option_went_off_does_nothing() {
    let mut s = Switch::default();
    assert_eq!((s.hot(TAB, Ask::Next, Takes::default()), s.open), (Answer::default(), false));
}

#[test]
fn what_is_left_of_a_key_after_it_closes_is_nobodys() {
    // Tab still down when Alt goes up: it would type tabs in the window just brought.
    let (_, got) = play(&[Down(LALT), Down(TAB), Up(LALT), Down(TAB), Down(TAB), Up(TAB), Down(TAB)]);
    assert_eq!(got, [(LALT, false), (LALT, true), (TAB, false)], "but the next Tab is the window's");
    // Esc still down: with Alt it is Windows' own shortcut to another window.
    let (_, got) = play(&[Down(LALT), Down(TAB), Up(TAB), Down(ESC), Down(ESC), Up(ESC), Up(LALT)]);
    assert_eq!(got, [(LALT, false), (LALT, true)]);
}

#[test]
fn a_key_that_means_nothing_here_goes_on() {
    let (asked, got) = play(&[Down(LALT), Down(TAB), Up(TAB), Down(X), Up(X), Up(LALT)]);
    assert_eq!((asked, got), (vec![Ask::Next, Ask::Pick], vec![(LALT, false), (X, false), (X, true), (LALT, true)]));
}

#[test]
fn what_the_search_asks_for() {
    use Ask::{Cancel, Erase, Next, Pick, Type};
    let table: &[(&str, &[Step], &[Ask])] = &[
        ("letters, and Tab among what they find", &[Down(LALT), Down(TAB), Up(TAB), Down(X), Up(X), Down(TAB), Up(LALT)], &[Next, Type('X'), Next, Pick]),
        ("one held is typed again", &[Down(LALT), Down(TAB), Down(X), Down(X), Up(X), Down(BACKSPACE), Up(LALT)], &[Next, Type('X'), Type('X'), Erase, Pick]),
        ("the space bar goes to the window", &[Down(LALT), Down(TAB), Down(SPACE)], &[Next, Pick]),
        ("but is a space after a letter", &[Down(LALT), Down(TAB), Down(X), Down(SPACE), Up(SPACE), Up(LALT)], &[Next, Type('X'), Type(' '), Pick]),
        ("until the letter is taken off", &[Down(LALT), Down(TAB), Down(X), Down(BACKSPACE), Up(BACKSPACE), Down(SPACE)], &[Next, Type('X'), Erase, Pick]),
        ("each time from nothing", &[Down(LALT), Down(TAB), Up(TAB), Down(X), Down(ESC), Down(TAB), Up(TAB), Down(TAB), Down(SPACE)], &[Next, Type('X'), Cancel, Next, Next, Pick]),
        ("letters are nobody's without it", &[Down(LALT), Down(X), Up(X), Up(LALT)], &[]),
        ("with Ctrl they are somebody's shortcut", &[Down(LALT), Down(TAB), Up(TAB), Down(CTRL), Down(X), Up(X)], &[Next]),
    ];
    for (name, steps, asked) in table {
        assert_eq!(play_with(WHOLE, steps).0, *asked, "{name}");
    }
}

#[test]
fn a_letter_let_go_after_it_closes_is_nobodys() {
    let (_, got) = play_with(WHOLE, &[Down(LALT), Down(TAB), Up(TAB), Down(X), Up(LALT), Down(X), Up(X), Down(X)]);
    assert_eq!(got, [(LALT, false), (LALT, true), (X, false)], "but the next one is the window's");
}

#[test]
fn off_it_takes_nothing() {
    let mut s = Switch::default();
    let tab = event(TAB, false, 0);
    assert_eq!(s.key(tab, Takes::new(&Settings::default()), |k| k == ALT, types), Answer::default());
    assert_eq!(s.key(Event { ours: true, ..tab }, WHOLE, |k| k == ALT, types), Answer::default(), "nor what lumbak types");
}

/// A lone Alt opens the app's menu, and a lone Alt+Shift changes the keyboard's language.
#[test]
fn the_keys_windows_does_not_see_are_covered() {
    let mut w = World { takes: WHOLE, ..World::default() };
    w.event(LALT, false);
    assert!(w.event(TAB, false).cover);
    w.event(TAB, true);
    assert!(!w.event(TAB, false).cover, "covered already");
    w.event(TAB, true);
    w.event(SHIFT, false);
    assert!(w.event(TAB, false).cover);
    assert!(w.event(X, false).cover, "a capital letter for the search");
}

/// A remote desktop in full screen has the keyboard: Alt+Tab is the other machine's.
#[test]
fn a_press_another_hook_wants_is_not_ours() {
    let mut s = Switch::default();
    assert!(s.key(event(TAB, false, 0), PLAIN, |k| k == ALT, types).opened);
    s.refused();
    assert_eq!(s.key(event(TAB, true, 0), PLAIN, |k| k == ALT, types), Answer::default());
    assert_eq!(s.key(event(LALT, true, 0), PLAIN, |k| k == ALT || k == LALT, types), Answer::default());
}

#[test]
fn an_ask_travels_as_a_number() {
    assert!(Ask::PLAIN.into_iter().chain(['a', 'Ñ', '界'].map(Ask::Type)).all(|a| Ask::of(a.number()) == Some(a)));
}

#[test]
fn in_a_band_all_have_the_same_room_under_the_title() {
    let l = lay(How { band: true, ..bare(AltTab::Pictures) }, &[0.5, 1.6, 3.0], (1574.0, 864.0), 1.0);
    let told = l.told.unwrap();
    assert!(l.cells.iter().all(|c| (c.w, c.h, c.y) == (l.cells[0].w, l.cells[0].h, told.y + told.h)), "{l:?}");
    assert!(l.cells.last().unwrap().y + l.cells[0].h < l.h);
}

#[test]
fn the_last_used_first_whatever_is_on_top() {
    let mut used = Used::default();
    for w in [3, 9, 2, 1] {
        used.front(Some(w), |w| w != 9); // (9 has closed)
    }
    // 7 is always on top and never used; 8 has just opened behind.
    let mut windows = [7, 1, 2, 3, 8];
    used.sort(&mut windows, Some(1), |w| *w);
    assert_eq!(windows, [1, 2, 3, 7, 8]);
    // The front as it is now counts before what was last heard.
    used.sort(&mut windows, Some(3), |w| *w);
    assert_eq!(windows, [3, 1, 2, 7, 8]);
    assert_eq!((step(0, -1, 5), step(4, 1, 5), step(0, 1, 1)), (4, 0, 0));
}

/// One of ours, medium, with nothing else on it.
fn bare(style: AltTab) -> How {
    How { style, ..How::default() }
}

fn everything_fits(size: AltTabSize, more: bool) {
    for style in [AltTab::Pictures, AltTab::Icons, AltTab::List] {
        for (room, scale) in [((1574.0, 864.0), 1.0), ((1050.0, 600.0), 1.25), ((2100.0, 1152.0), 1.5), ((590.0, 1100.0), 1.0)] {
            for n in 1..160usize {
                let proportions: Vec<f32> = (0..n).map(|i| [1.78, 0.5, 1.3, 4.0][i % 4]).collect();
                let l = lay(How { style, size, keys: more, typed: more, ..How::default() }, &proportions, room, scale);
                let name = format!("{style:?} {size:?} {room:?} {n}");
                assert_eq!(l.w % 2.0, 0.0, "{name}: an odd width");
                assert!(l.w <= room.0 + 1.0 && l.h <= room.1 + 1.0, "{name}: {} x {}", l.w, l.h);
                assert!(l.cells.len() == n || l.cells.len() >= 12, "{name}: only {}", l.cells.len());
                for (i, a) in l.cells.iter().chain(&l.told).enumerate() {
                    assert!(a.x >= EDGE && a.y >= EDGE && a.x + a.w <= l.w - EDGE + 1.0 && a.y + a.h <= l.h - EDGE + 1.0, "{name}: {a:?} out of {} x {}", l.w, l.h);
                    assert!(l.cells[..i.min(l.cells.len())].iter().all(|b| a.x >= b.x + b.w || b.x >= a.x + a.w || a.y >= b.y + b.h || b.y >= a.y + a.h), "{name}: {i} over another");
                }
            }
        }
    }
}

/// Those of macOS are as wide as any, and only a little higher.
#[test]
fn a_picture_has_its_icon_and_title_under_it() {
    let [plain, mac] = [false, true].map(|mac| lay(How { mac, ..bare(AltTab::Pictures) }, &[1.6; 5], (1574.0, 864.0), 1.0));
    assert!(mac.w == plain.w && mac.told.is_none() && mac.cells.iter().zip(&plain.cells).all(|(a, b)| a.w == b.w && a.h == b.h + FOOT - NAME));
}

#[test]
fn everything_fits_and_nothing_overlaps() {
    everything_fits(AltTabSize::Medium, false);
}

#[test]
fn small_too() {
    everything_fits(AltTabSize::Small, true);
}

#[test]
fn and_large() {
    everything_fits(AltTabSize::Large, true);
}

#[test]
fn with_no_windows_there_is_only_what_is_typed() {
    let room = (1000.0, 800.0);
    assert_eq!(lay(bare(AltTab::Icons), &[], room, 1.0), Lay::default());
    let l = lay(How { typed: true, ..bare(AltTab::Icons) }, &[], room, 1.0);
    assert_eq!((l.w, l.h, l.cells.len()), (LEAST + 2.0 * EDGE, NONE + FIND + 2.0 * EDGE, 0));
}

/// What is typed goes over the windows and the keys under them; neither moves them about.
#[test]
fn the_two_lines_only_make_room() {
    let (plain, both) = (bare(AltTab::Pictures), How { keys: true, typed: true, ..bare(AltTab::Pictures) });
    let [a, b] = [plain, both].map(|how| lay(how, &[1.6; 3], (1574.0, 864.0), 1.0));
    assert_eq!((b.w, b.h), (a.w, a.h + FIND + KEYS_LINE));
    assert!(a.cells.iter().zip(&b.cells).all(|(a, b)| *b == Cell { y: a.y + FIND, ..*a }));
}

#[test]
fn each_size_is_bigger_than_the_one_before() {
    for style in [AltTab::Pictures, AltTab::Icons, AltTab::List] {
        let high = |size| lay(How { size, ..bare(style) }, &[1.6; 3], (1574.0, 864.0), 1.0).cells[0].h;
        assert!(high(AltTabSize::Small) < high(AltTabSize::Medium) && high(AltTabSize::Medium) < high(AltTabSize::Large), "{style:?}");
    }
    assert_eq!([AltTabSize::Small, AltTabSize::Medium, AltTabSize::Large].map(|s| icon(AltTab::List, s, false)), [20.0, 24.0, 30.0]);
}

#[test]
fn a_windows_x_is_inside_its_cell_at_the_right_of_its_strip() {
    for (wide, band, scale) in [(300.0, 36.0, 1.0), (300.0, 36.0, 1.5), (64.0, 24.0, 1.0), (20.0, 12.0, 2.0)] {
        let (x, y, side) = close_box(wide, band, scale);
        assert!(x >= 0.0 && y >= 0.0 && x + side <= wide && y + side <= band && side > 0.0, "{wide} {band} {scale}");
        assert!(x + side >= wide / 2.0, "at the right: {wide} {band} {scale}");
    }
    assert_eq!(close_box(300.0, 36.0, 1.0), (271.0, 6.0, 24.0));
}

#[test]
fn the_keys_told_are_those_there_are_and_fit() {
    use Hint::{Cancel, Close, Find, Go, Move};
    let cells = |n: usize, style| lay(bare(style), &vec![1.6; n], (1574.0, 864.0), 1.0).cells;
    let row = cells(3, AltTab::Pictures);
    let told = |takes, room| hints(&row, takes, room, 10.0, |_| 90.0);
    assert_eq!(told(WHOLE, 1000.0), [Move(Ways::Across), Go, Find, Cancel, Close]);
    assert_eq!(told(PLAIN, 1000.0), [Move(Ways::Across), Go, Cancel, Close]);
    // Out they go (490 px take all five): Delete first, then Esc.
    assert_eq!(told(WHOLE, 489.0), [Move(Ways::Across), Go, Find, Cancel]);
    assert_eq!(told(WHOLE, 300.0), [Move(Ways::Across), Go, Find]);
    assert_eq!(told(WHOLE, 10.0).len(), 1);
    let first = |cells: &[Cell]| hints(cells, PLAIN, 1000.0, 0.0, |_| 1.0)[0];
    assert_eq!((first(&cells(8, AltTab::Pictures)), first(&cells(4, AltTab::List)), first(&[])), (Move(Ways::All), Move(Ways::Along), Move(Ways::Across)));
}

#[test]
fn arrows_follow_the_rows() {
    // Eight pictures: two rows of four, not seven over one.
    let l = lay(bare(AltTab::Pictures), &[1.6; 8], (1574.0, 864.0), 1.0);
    let to = |at, way| toward(&l.cells, at, way);
    assert_eq!((to(1, (1, 0)), to(1, (0, 1)), to(5, (0, -1))), (Some(2), Some(5), Some(1)));
    assert_eq!((to(3, (1, 0)), to(1, (0, -1))), (None, None));
}
