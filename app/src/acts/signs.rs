//! What the loop does with the tray's icons: which there are, who keeps them where (`lumbak_core::drawer`, in
//! `state.toml`), what a click on one tells its program, and the drawer's coming and going. How they look and
//! are dragged is `bar/row/drawer.rs`.
use crate::*;
use bar::{Drawn, Stowed, Sign};
use lumbak_core::drawer;
use lumbak_core::quick::Tile;
use tray::{Button, Hover};

/// An icon as shown: what tells it from any other, what it says of itself, and what it is remembered by.
pub struct Known {
    pub key: String,
    pub tip: String,
    id: String,
}

/// What a tile of the quick settings is remembered by, when the user has it among the tray's icons: it is there if one of the three lists names it.
pub fn id_of(tile: Tile) -> String {
    let name = Tile::ALL.iter().find(|one| one.0 == tile).map_or("", |one| one.1);
    format!("lumbak:{name}")
}

/// One of the tray's icons, for the settings to have them all.
#[derive(Clone)]
pub struct Here {
    pub id: String,
    pub name: String,
    pub icon: Drawn,
    pub group: drawer::Group,
    /// Windows' looks have it where Windows does.
    pub fixed: bool,
}

thread_local! {
    static HERE: std::cell::RefCell<(Vec<Here>, bool)> = const { std::cell::RefCell::new((Vec::new(), false)) };
}

/// All there are, group by group, each in its order.
pub fn here() -> Vec<Here> {
    HERE.with_borrow(|here| here.0.clone())
}

/// Whether they are others since this was last asked.
pub fn changed() -> bool {
    HERE.with_borrow_mut(|here| std::mem::take(&mut here.1))
}

pub fn have(all: Vec<Here>) {
    HERE.with_borrow_mut(|here| {
        let same = |(a, b): (&Here, &Here)| (&a.id, &a.name, a.group, a.fixed) == (&b.id, &b.name, b.group, b.fixed) && a.icon.same(&b.icon);
        if all.len() != here.0.len() || !all.iter().zip(&here.0).all(same) { *here = (all, true) }
    })
}

/// What an icon is called there: the first line of what it says of itself, or its program.
fn called(id: &str, tip: &str) -> String {
    let program = || std::path::Path::new(id).file_stem().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    tip.lines().map(str::trim).find(|line| !line.is_empty()).map_or_else(program, str::to_string)
}

fn sign_called(sign: char) -> &'static str {
    match bar::flyout::kind(sign) {
        "language" => crate::say("Language", "Idioma"),
        "sound" => crate::say("Volume", "Volumen"),
        "battery" => crate::say("Battery", "Batería"),
        _ => crate::say("Network", "Red"),
    }
}

/// Where the settings have one go.
pub enum Goes {
    /// On the bar, where new ones go.
    On,
    Off,
    To(drawer::Group, Option<String>),
}

/// It is there from now on.
pub fn goes(state: &mut State, id: &str, to: &Goes, keep: Option<&std::path::Path>) {
    match to {
        Goes::On => drawer::add(state, id),
        Goes::Off if Tile::ALL.iter().any(|one| id_of(one.0) == id) => drawer::drop(state, id),
        Goes::Off => drawer::put(state, id, drawer::Group::Hidden, None),
        Goes::To(group, before) => drawer::put(state, id, *group, before.as_deref()),
    }
    super::keep(keep, "the tray's icons", |dir| state.save(dir));
}

/// Icon `n` is that tile, and no program's.
pub fn tile(known: &[Known], n: usize) -> Option<Tile> {
    let id = &known.get(n)?.id;
    Tile::ALL.iter().map(|one| one.0).find(|tile| id_of(*tile).eq_ignore_ascii_case(id))
}

pub fn has(state: &State, tile: Tile) -> bool {
    drawer::knows(state, &id_of(tile))
}

/// That tile goes among the tray's icons, next to the system's signs, or off them.
pub fn pin(state: &mut State, tile: Tile, on: bool, keep: Option<&std::path::Path>) {
    let id = id_of(tile);
    if on { drawer::add(state, &id) } else { drawer::drop(state, &id) }
    super::keep(keep, "the tray's icons", |dir| state.save(dir));
}

/// The tiles the user has there, as icons. (Those only our own panel has aren't on a bar of Windows' looks: a click would open nothing.)
fn tiles(state: &State, px: u32, flat: bool) -> Vec<tray::Item> {
    // (The same picture as last time, for it not to be painted again.)
    static MADE: Mutex<Vec<(Tile, u32, Arc<Icon>)>> = Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    let mut picture = |tile| {
        if let Some(one) = made.iter().find(|one| (one.0, one.1) == (tile, px)) {
            return Some(one.2.clone());
        }
        let icon = Arc::new(lumbak_platform::icons::sign(bar::tile_told(tile).0.chars().next()?, px)?);
        made.push((tile, px, icon.clone()));
        Some(icon)
    };
    let mine = Tile::ALL.iter().map(|one| one.0).filter(|tile| has(state, *tile) && !(flat && tile.is_ours()));
    mine.filter_map(|tile| Some(tray::Item { key: id_of(tile), id: id_of(tile), tip: bar::tile_told(tile).1.into(), icon: picture(tile)?, hidden: false, hwnd: 0, callback: 0 })).collect()
}

/// The status pill of every bar: the tray's icons (ours only while we are the taskbar), those kept away, and the
/// glyphs. It answers the icons in the order `Hit::Tray` counts them. One never seen is given its place.
pub fn sign(bars: &mut [Bar], painter: &Painter, system: &str, state: &mut State) -> Result<Vec<Known>> {
    let (mut known, mut here) = (Vec::new(), Vec::new());
    let flat = bars.first().is_some_and(Bar::flat);
    for bar in bars {
        // Each monitor asks for its own size. Those their program hides show nowhere, as in Windows.
        let theirs = items(bar.small()).into_iter().chain(tiles(state, bar.small(), flat)).filter(|i| !i.hidden);
        let theirs = theirs.map(|i| (Known { key: i.key, tip: i.tip, id: i.id }, Drawn::Icon(i.icon)));
        // (Its panel is opened from one of them: with none left on the bar, they are all back.)
        let own = bar.own_signs(system);
        let opens = |s: &Sign| s.key != drawer::LANGUAGE;
        if !own.iter().any(|s| opens(s) && !drawer::hides(state, &s.key)) {
            own.iter().filter(|s| opens(s)).for_each(|s| drawer::add(state, &s.key));
        }
        let system: String = system.chars().filter(|c| !bar.mixed() || !drawer::hides(state, &format!("{}{}", drawer::SIGN, bar::flyout::kind(*c)))).collect();
        let own = own.into_iter().map(|s| (Known { key: s.key.clone(), tip: String::new(), id: s.key }, s.icon));
        let mut items: Vec<Option<(Known, Drawn)>> = theirs.chain(own).map(Some).collect();
        let ids: Vec<String> = items.iter().flatten().map(|i| i.0.id.clone()).collect();
        // (Not written down yet: that is for when the user moves one. Until then the same rule says the same.)
        if ids.iter().any(|id| !drawer::knows(state, id)) {
            let promoted = if faked() { vec!["made-up:1".into(), "made-up:2".into(), "made-up:3".into()] } else { tray::promoted() };
            ids.iter().for_each(|id| drawer::meet(state, id, promoted.iter().any(|p| p.eq_ignore_ascii_case(id))));
        }
        let groups = drawer::sort(state, &ids.iter().map(String::as_str).collect::<Vec<_>>());
        known.clear();
        here.clear();
        let mut of = drawer::Group::ALL.into_iter();
        let signs = groups.map(|group| {
            let (mut signs, group_is) = (Vec::new(), of.next().expect("as many as there are"));
            for (one, icon) in group.into_iter().filter_map(|n| items[n].take()) {
                let name = if let Drawn::Glyph(c) = icon { sign_called(c).to_string() } else { called(&one.id, &one.tip) };
                here.push(Here { id: one.id.clone(), name, icon: icon.clone(), group: group_is, fixed: false });
                // (One of the system's that is off is nowhere: the drawer is of what has a program.)
                if group_is == drawer::Group::Hidden && matches!(icon, Drawn::Glyph(_)) { continue }
                signs.push(Sign { key: one.key.clone(), icon });
                known.push(one);
            }
            signs
        });
        if !bar.mixed() {
            here.extend(system.chars().map(|c| Here { id: format!("{}{}", drawer::SIGN, bar::flyout::kind(c)), name: sign_called(c).into(), icon: Drawn::Glyph(c), group: drawer::Group::Bar, fixed: true }));
        }
        bar.sign(painter, signs, &system)?;
    }
    have(here);
    Ok(known)
}

/// The user let an icon go somewhere: from now on it is there.
pub fn moved(state: &mut State, known: &[Known], dropped: &Stowed, keep: Option<&std::path::Path>) {
    let id = |key: &str| known.iter().find(|k| k.key == key).map(|k| &k.id[..]);
    let Some(one) = id(&dropped.key) else { return };
    drawer::put(state, one, dropped.group, dropped.before.as_deref().and_then(id));
    if faked() {
        return eprintln!("  kept: on the bar {:?}, in the drawer {:?}, hidden {:?}", state.tray_shown, state.tray_hidden, state.tray_gone);
    }
    write_down(keep, "the tray's order wasn't saved", |dir| state.save(dir));
}

/// The tray's icon the pointer is on. Its program hears of it as it does from Windows' own taskbar: some show a window of
/// theirs there, and some write what they say only then.
#[derive(Default)]
pub struct Near {
    on: Option<(String, RECT)>,
    /// When its program last heard that the pointer moves over it.
    told: Option<Instant>,
    /// It has heard that the pointer rests there: whether it shows something of its own, and whether that was put away.
    rests: Option<bool>,
    gone: bool,
}

impl Near {
    /// The pointer moves over that icon, whose box on the screen is that one; or over none.
    pub fn over(&mut self, on: Option<(&str, RECT)>, tell: impl Fn(&str, Hover, RECT) -> bool) {
        if self.on.as_ref().map(|on| &on.0[..]) != on.map(|on| on.0) {
            self.leave(&tell);
            *self = Near { on: on.map(|(key, at)| (key.to_string(), at)), ..Near::default() };
        }
        if let Some((key, at)) = &self.on
            && self.told.is_none_or(|told| told.elapsed() >= Duration::from_millis(50))
        {
            self.told = Some(Instant::now());
            tell(key, Hover::Over, *at);
        }
    }

    /// It has stayed there: whether the program shows something of its own, in place of our words. (It hears it once.)
    pub fn rest(&mut self, tell: impl Fn(&str, Hover, RECT) -> bool) -> bool {
        let Some((key, at)) = &self.on else { return false };
        *self.rests.get_or_insert_with(|| tell(key, Hover::Rest, *at))
    }

    /// The pointer left it, or the button went down: what the program shows goes.
    pub fn leave(&mut self, tell: impl Fn(&str, Hover, RECT) -> bool) {
        if let (Some((key, at)), Some(true), false) = (&self.on, self.rests, self.gone) {
            tell(key, Hover::Leave, *at);
            self.gone = true;
        }
    }
}

/// To its program.
pub fn tell(key: &str, what: Hover, at: RECT) -> bool {
    tray::hover(key, what, Some(at))
}

/// The last icon clicked and when, whether its program's menu may be up, and the timer (0: none) of the drawer
/// that waits after a click in it.
pub struct Clicks {
    last: (String, Instant),
    pub menu: bool,
    pub waits: usize,
}

impl Clicks {
    pub fn new() -> Self {
        Clicks { last: (String::new(), Instant::now()), menu: false, waits: 0 }
    }

    /// Icon `n` was clicked, on `bar`: its program hears of it. In a trial it is only said.
    pub fn click(&mut self, bar: &Bar, known: &[Known], n: usize, right: bool, trial: bool) {
        let Some(key) = known.get(n).map(|k| k.key.clone()) else { return };
        let (now, double) = (Instant::now(), Duration::from_millis(unsafe { GetDoubleClickTime() } as u64));
        let button = match right {
            true => Button::Right,
            false if self.last.0 == key && now - self.last.1 < double => Button::Double,
            false => Button::Left,
        };
        self.last = (key.clone(), now);
        // The program takes the keyboard, which would put the drawer away under the second click of two, and
        // from under its menu. It stays for as long as a double click may take, and then goes (`lapse`).
        if bar.in_drawer(n) {
            self.wait(if button == Button::Double { 1 } else { double.as_millis() as u32 + 50 });
        }
        let at = bar.tray_box(n);
        if trial {
            return eprintln!("  would click: {button:?} on {key} at {at:?}");
        }
        self.menu = true;
        // It may wait on the program the icon belongs to.
        lumbak_core::aside::spawn(move || tray::click(&key, button, Some(at)));
    }

    fn wait(&mut self, ms: u32) {
        self.stop();
        self.waits = unsafe { SetTimer(None, 0, ms, None) };
    }

    /// The drawer stays, whatever was clicked in it.
    pub fn stop(&mut self) {
        if self.waits != 0 {
            _ = unsafe { KillTimer(None, std::mem::take(&mut self.waits)) };
        }
    }

    /// The program's menu, if one may be up, goes: a click on the bar takes no focus, so it wouldn't by itself.
    pub fn dismiss(&mut self) {
        if std::mem::take(&mut self.menu) {
            lumbak_core::aside::spawn(tray::dismiss_menu);
        }
    }

    /// The time for a second click is over, or the window in front is another: the drawer an icon was clicked in
    /// goes, unless its program's menu is up. (Then it is asked again when that has gone, which changes the
    /// window in front.)
    pub fn lapse(&mut self, bars: &mut [Bar], opened: &mut Option<(HWND, HWND)>) -> Result<()> {
        self.stop();
        let Some(i) = bars.iter().position(|b| b.opened() == Some(Panel::Drawer)) else { return Ok(()) };
        if tray::menu_open() { Ok(()) } else { start_away(bars, i, opened, true) }
    }

    /// Whether the drawer only stays for a menu that may have gone.
    pub fn lingers(&self, opened: Option<(HWND, HWND)>) -> bool {
        self.menu && self.waits == 0 && opened.is_some_and(|(of, _)| of != unsafe { GetForegroundWindow() })
    }
}

/// The drawer opens on bar `i`, in place of whatever is out on any; or, open there already, goes.
/// (`WM_KEYBOARD` gives it the keyboard, to know when to go.)
pub fn open(bars: &mut [Bar], i: usize, engine: &Engine, painter: &Painter, opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    if bars[i].opened() == Some(Panel::Drawer) {
        return start_away(bars, i, opened, true);
    }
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
    bars[i].drawer(engine, painter)
}

// ---- `--fake-tray`

/// Where each thing of the tray is on the trial's bar (its window), for what has to point at it. None: no trial.
static PLACES: Mutex<Option<(isize, Vec<Spotted>)>> = Mutex::new(None);
type Spotted = (String, (f32, f32));

pub fn faked() -> bool {
    PLACES.lock().unwrap().is_some()
}

/// The things of the tray are at these places of that bar now.
pub fn placed(bar: HWND, places: impl FnOnce() -> Vec<Spotted>) {
    if let Some((of, spots)) = &mut *PLACES.lock().unwrap()
        && *of == bar.0 as isize
    {
        *spots = places();
    }
}

/// From here on the tray's icons are made up: seven, each a disc of its own colour, three of them on the bar; and `bar` is the one
/// they are played with on.
pub fn fake(bar: HWND) {
    *PLACES.lock().unwrap() = Some((bar.0 as isize, Vec::new()));
}

/// The tray's icons, or the made-up ones.
fn items(px: u32) -> Vec<tray::Item> {
    static MADE: Mutex<Vec<(u32, Vec<Arc<Icon>>)>> = Mutex::new(Vec::new());
    if !faked() {
        return tray::items(px);
    }
    let mut made = MADE.lock().unwrap();
    if !made.iter().any(|m| m.0 == px) {
        let colours: [[u8; 3]; 7] = [[235, 235, 235], [90, 200, 120], [240, 130, 60], [90, 150, 250], [230, 80, 110], [250, 210, 70], [170, 120, 240]];
        let disc = |c: [u8; 3]| {
            let half = px as f32 / 2.0;
            let bgra = (0..px * px).flat_map(|i| {
                let far = ((i % px) as f32 + 0.5 - half).hypot((i / px) as f32 + 0.5 - half);
                let a = (half - far).clamp(0.0, 1.0);
                [c[2], c[1], c[0], 255].map(|v| (v as f32 * a) as u8)
            });
            Arc::new(Icon { w: px, h: px, bgra: bgra.collect() })
        };
        made.push((px, colours.map(disc).to_vec()));
    }
    let icons = made.iter().find(|m| m.0 == px).map(|m| m.1.clone()).unwrap_or_default();
    icons.into_iter().zip(1..).map(|(icon, n)| tray::Item { key: format!("icon {n}"), id: format!("made-up:{n}"), tip: if n == 2 { "Made-up icon 2, with a longer name\nAnd a second line, as some have".into() } else { format!("Made-up icon {n}") }, icon, hidden: false, hwnd: 0, callback: 0 }).collect()
}

/// What the trial does with the pointer, by messages to the bar's own window.
enum Step {
    Point(&'static str),
    Click(&'static str),
    Right(&'static str),
    /// From one thing to another, held that much to its right; and let go there.
    Drag(&'static str, &'static str, f32),
    /// The same, with Esc on the way.
    Esc(&'static str, &'static str),
    /// Over each of those in one go, with no time between: several moves in one frame. A name there is not is away
    /// from them all.
    Rush(&'static [&'static str]),
}

/// A made-up run of the tray (each step is said on stderr, a drag with how much was painted from its first px to its
/// last): the drawer opened, one of its icons hidden and brought back by a click in its mode, an icon in it pointed at and clicked once, twice and with the other button; one dragged
/// to the bar and another within it; one dragged from the bar with the drawer closed, which opens by itself; one let go
/// nowhere; one dropped by Esc; and all but one put on the bar, and that one too.
pub fn pretend(bar: HWND) {
    let bar = bar.0 as isize;
    lumbak_core::aside::spawn(move || {
        use Step::*;
        let steps = [
            // (A tile of the user's, if the trial's folder has it there, and the system's signs.)
            (Drag("lumbak:calculator", "icon 2", 0.0), 700),
            (Drag("lumbak:sign:sound", "icon 1", 0.0), 700),
            (Drag("icon 1", "lumbak:sign:network", 14.0), 700),
            (Click("arrow"), 1100),
            (Click("pencil"), 1100),
            (Click("icon 7"), 1100),
            (Click("icon 7"), 1100),
            (Click("pencil"), 1100),
            (Point("icon 5"), 1200),
            // (The light under the icon has to end under the last one, though it was sent and stopped in one frame.)
            (Rush(&["icon 6", "away", "icon 4", "icon 7", "away", "icon 6"]), 1200),
            (Click("icon 5"), 120),
            (Click("icon 5"), 1000),
            (Click("arrow"), 1000),
            (Right("icon 6"), 1200),
            (Click("arrow"), 900),
            (Drag("icon 5", "icon 2", 0.0), 900),
            (Drag("icon 4", "icon 7", 14.0), 900),
            (Click("arrow"), 1000),
            (Drag("icon 1", "icon 3", 14.0), 900),
            (Drag("icon 3", "drawer", 0.0), 1500),
            (Click("arrow"), 900),
            (Drag("icon 2", "nowhere", 0.0), 1200),
            (Esc("icon 2", "drawer"), 1200),
            (Click("arrow"), 900),
            (Drag("icon 3", "icon 1", 0.0), 700),
            (Drag("icon 4", "icon 1", 0.0), 700),
            (Drag("icon 6", "icon 1", 0.0), 700),
            (Drag("icon 7", "icon 1", 0.0), 1500),
            (Drag("icon 7", "drawer", 0.0), 1500),
        ];
        let post = |message, (x, y): (f32, f32)| unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(0), LPARAM((x as i32 & 0xFFFF | (y as i32) << 16) as isize)) };
        let find = |name: &str| PLACES.lock().unwrap().iter().flat_map(|p| &p.1).find(|p| p.0 == name).map(|p| p.1);
        let nap = |ms| std::thread::sleep(Duration::from_millis(ms));
        nap(2600);
        for (n, (step, wait)) in steps.into_iter().enumerate() {
            let (from, to, more, esc) = match step {
                Point(at) => (at, None, 0.0, false),
                Click(at) | Right(at) => (at, None, 0.0, false),
                Drag(from, to, more) => (from, Some(to), more, false),
                Esc(from, to) => (from, Some(to), 0.0, true),
                Rush(over) => (over[0], None, 0.0, false),
            };
            let Some(start) = find(from) else {
                eprintln!("step {n}: there is no {from}");
                continue;
            };
            eprintln!("step {n}: {from}{}{}", if matches!(step, Right(_)) { ", the other button" } else { "" }, to.map(|to| format!(" to {to}")).unwrap_or_default());
            post(WM_MOUSEMOVE, start);
            nap(60);
            match (&step, to) {
                (Point(_), _) => {}
                (Rush(over), _) => over.iter().for_each(|at| post(WM_MOUSEMOVE, find(at).unwrap_or((start.0 - 260.0, start.1 - 240.0)))),
                (Right(_), _) => post(WM_RBUTTONUP, start),
                (_, None) => {
                    post(WM_LBUTTONDOWN, start);
                    nap(60);
                    post(WM_LBUTTONUP, start);
                }
                (_, Some(to)) => {
                    post(WM_LBUTTONDOWN, start);
                    post(WM_MOUSEMOVE, (start.0, start.1 - 12.0));
                    nap(450); // the drawer comes, and the icons there find their places
                    // Where that is changes on the way, as the others make room: it is asked at each px.
                    let (mut at, painted, moves) = (start, PAINTS.load(Relaxed), 60);
                    for k in 1..=moves {
                        let end = find(to).unwrap_or((start.0 - 260.0, start.1 - 240.0));
                        let t = k as f32 / moves as f32;
                        let t = t * t * (3.0 - 2.0 * t);
                        at = (start.0 + (end.0 + more - start.0) * t, start.1 + (end.1 - start.1) * t);
                        post(WM_MOUSEMOVE, at);
                        nap(8);
                    }
                    nap(250);
                    eprintln!("  painted {} in {moves} moves", PAINTS.load(Relaxed) - painted);
                    if esc {
                        unsafe { _ = PostMessageW(Some(HWND(bar as _)), WM_KEYDOWN, WPARAM(0x1B), LPARAM(0)) };
                        nap(300);
                    }
                    post(WM_LBUTTONUP, at);
                }
            }
            nap(wait);
        }
        eprintln!("done: {} paints in all", PAINTS.load(Relaxed));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// A tile the user has there and the system's signs are moved by hand as any icon is, and kept where they are let go.
    #[test]
    fn all_there_is_among_them_is_dragged_as_any_icon() -> Result<()> {
        use crate::bar::seen::{Seen, looked_at};
        use lumbak_core::settings::{Look, Settings};
        for look in [Look::Islands, Look::Base] {
            let mut t = Seen::with(Settings { look, ..Settings::default() }, 1.0)?;
            let mut state = State::default();
            pin(&mut state, Tile::Calc, true, None);
            pin(&mut state, Tile::Notes, true, None);
            let system = "\u{E839}\u{E994}";
            let mut known = sign(std::slice::from_mut(&mut t.bar), &t.painter, system, &mut state)?;
            let short = |known: &[Known]| known.iter().map(|k| k.id.replace("lumbak:", "")).collect::<Vec<_>>().join(" ");
            assert_eq!(short(&known), "calculator notes sign:network sign:sound");
            for (from, to, order) in [(1, 0, "notes calculator sign:network sign:sound"), (3, 1, "notes sign:sound calculator sign:network"), (0, 3, "sign:sound calculator sign:network notes")] {
                known = sign(std::slice::from_mut(&mut t.bar), &t.painter, system, &mut state)?;
                let ((x, y), (to, _)) = (t.at(Hit::Tray(from)), t.at(Hit::Tray(to)));
                assert!(t.bar.tray_down(x, y), "{look:?}");
                assert!(t.bar.tray_move(&t.painter, x + 8.0 * (to - x).signum(), y)? == bar::Moved::Taken, "{look:?}");
                if !t.bar.drags_sign() {
                    t.bar.drawer(&t.engine, &t.painter)?;
                }
                t.bar.tray_move(&t.painter, to, y)?;
                looked_at(&t, &format!("tray-{look:?}-{from}"))?;
                let there = t.bar.tray_up().and_then(|up| up.1).expect("it goes there");
                moved(&mut state, &known, &there, None);
                t.bar.open(None)?;
                known = sign(std::slice::from_mut(&mut t.bar), &t.painter, system, &mut state)?;
                assert_eq!(short(&known), order, "{look:?}");
            }
            // A click on one is on what it is about, wherever it is.
            assert!(t.bar.hit(t.at(Hit::Tray(0)).0, t.at(Hit::Tray(0)).1) == Some(Hit::System) && t.bar.hit(t.at(Hit::Tray(3)).0, t.at(Hit::Tray(3)).1) == Some(Hit::Tray(3)));
            // Taken out of the pill, it is the pill that is in the hand.
            let (x, y) = t.at(Hit::Tray(0));
            assert!(t.bar.tray_down(x, y));
            t.bar.tray_move(&t.painter, x - 8.0, y)?;
            t.bar.tray_move(&t.painter, x - 200.0, y)?;
            assert!(!t.bar.drags_sign() && t.bar.tray_up().is_none());
            assert!(t.bar.haul_to(&t.painter, (x - 210.0, y))?.is_none() && t.bar.held_part() == Some(lumbak_core::settings::Part::Status), "{look:?}");
        }
        Ok(())
    }

    #[test]
    fn a_program_hears_once_that_the_pointer_rests_and_once_that_it_left() {
        let (said, shows) = (RefCell::new(Vec::new()), |key: &str| key == "a");
        let tell = |key: &str, what, _| {
            said.borrow_mut().push((key.to_string(), what));
            shows(key)
        };
        let (mut near, at) = (Near::default(), RECT::default());
        assert!(!near.rest(tell), "on none there is nobody to tell");
        near.over(Some(("a", at)), tell);
        near.over(Some(("a", at)), tell); // (too soon to be told again)
        assert!(near.rest(tell) && near.rest(tell));
        near.leave(tell); // the button went down
        near.over(Some(("b", at)), tell);
        assert!(!near.rest(tell), "it shows nothing: our words are for it");
        near.over(None, tell);
        let heard = [("a", Hover::Over), ("a", Hover::Rest), ("a", Hover::Leave), ("b", Hover::Over), ("b", Hover::Rest)];
        assert_eq!(*said.borrow(), heard.map(|(key, what)| (key.to_string(), what)));
    }
}
