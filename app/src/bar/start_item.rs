//! A thing of the Start menu that is asked about: by a right click, or with the menu key on the one chosen. What can be
//! done with it is `lumbak_core::offers`'; the menu it is offered in, the bar's own (menu.rs). Here is which thing it
//! is and where, what each of those says, and the Start menu after one was pinned, unpinned or taken off a list.
//!
//! And the light that stays on Start's tile while its menu is open.
use super::*;
use crate::Act;
use lumbak_core::files;
use lumbak_core::offers::{self, Do, Sort};
use lumbak_core::search::Kind;
use lumbak_core::state::{self, State};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CHAR, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP};

const ENTER: usize = 0x0D;
const DOWN: usize = 0x28;
/// What the path of a file or a folder has before it where an app's key would be: no key begins so.
const FILE: &str = "file|";
/// How far into a row its menu goes when no pointer says where.
const ASIDE: f32 = 120.0;

/// The page of Windows' settings where apps are uninstalled: none is by lumbak.
pub const INSTALLED: &str = "ms-settings:appsfeatures";

/// A thing of the menu that is asked about.
struct Asked {
    key: String,
    name: String,
    thing: offers::Thing,
    at: (f32, f32),
}

/// The sign and the words of what can be done with a thing.
pub(in crate::bar) fn told(what: Do) -> (&'static str, &'static str) {
    match what {
        Do::Open => ("\u{E8A7}", crate::say("Open", "Abrir")),
        Do::Elevate => ("\u{E7EF}", crate::say("Run as administrator", "Ejecutar como administrador")),
        Do::Place => ("\u{E838}", crate::say("Open file location", "Abrir ubicación de archivo")),
        Do::PinStart => ("\u{E718}", crate::say("Pin to Start", "Anclar a Inicio")),
        Do::UnpinStart => ("\u{E77A}", crate::say("Unpin from Start", "Desanclar de Inicio")),
        Do::PinBar => ("\u{E718}", crate::say("Pin to taskbar", "Anclar a la barra de tareas")),
        Do::UnpinBar => ("\u{E77A}", crate::say("Unpin from taskbar", "Desanclar de la barra de tareas")),
        Do::Unlist => ("\u{ED1A}", crate::say("Don't show in this list", "No mostrar en esta lista")),
        Do::Uninstall => ("\u{E74D}", crate::say("Uninstall", "Desinstalar")),
        Do::Empty => ("\u{E74D}", crate::say("Empty Recycle Bin", "Vaciar papelera de reciclaje")),
        Do::With => ("\u{E7AC}", crate::say("Open with…", "Abrir con…")),
        Do::Copy => ("\u{E8C8}", crate::say("Copy", "Copiar")),
        Do::CopyPath => ("\u{E71B}", crate::say("Copy as path", "Copiar como ruta de acceso")),
        Do::Details => ("\u{E946}", crate::say("Properties", "Propiedades")),
        Do::Rename => ("\u{E8AC}", crate::say("Rename", "Cambiar nombre")),
        Do::Undo => ("\u{E7A7}", crate::say("Undo folder", "Deshacer carpeta")),
    }
}

/// What that asks of the PC; none if it only changes what lumbak shows ([`keep`]).
pub fn asks(what: Do, key: &str) -> Option<Ask> {
    if let Some(path) = file(key) {
        return match what {
            Do::Open => Some(Ask::File(path.to_string())),
            Do::PinStart | Do::UnpinStart | Do::PinBar | Do::UnpinBar => None,
            _ => Some(Ask::With(what, path.to_string())),
        };
    }
    match what {
        Do::Open if folders::is(key) => None,
        Do::Open => Some(Ask::Start(key.to_string())),
        Do::Elevate => Some(Ask::Elevate(key.to_string())),
        Do::Place => Some(Ask::Place(key.to_string())),
        Do::Uninstall => Some(Ask::Open(INSTALLED)),
        Do::Empty => Some(Ask::Empty),
        _ => None,
    }
}

/// The path, if that is a file or a folder: it is the user's, and not to be said.
pub fn file(key: &str) -> Option<&str> {
    key.strip_prefix(FILE)
}

/// That is kept among the pins. From here the Start menu's are its own: what is done to the bar's leaves them as they were.
pub fn keep(what: Do, key: &str, pins: &mut State) {
    let key = file(key).unwrap_or(key);
    match what {
        Do::PinStart | Do::UnpinStart => state::pin_to_start(pins, key, what == Do::PinStart),
        Do::PinBar => {
            pins.own_start();
            state::pin(pins, key, None);
        }
        Do::UnpinBar => {
            pins.own_start();
            state::unpin(pins, key);
        }
        Do::Undo => state::on_start(pins, |own| folders::undo(own, key)),
        _ => {}
    }
}

impl Start {
    /// What the shell can do with that app.
    fn can(&self, key: &str) -> offers::Can {
        self.index.find(key).map_or_else(|| programs::can(key), |i| self.index.entries()[i].can)
    }

    /// What is in that place of a list: how the loop knows it, its name, and what can be asked of it.
    pub(super) fn thing_of(&self, is: Key) -> Option<(String, String, offers::Thing)> {
        let of_file = |path: &str, name: &str, folder| (path.to_string(), name.to_string(), offers::Thing::of_file(path, folder));
        let (key, name, thing) = match is {
            Key::Pin(_) | Key::In(_) => {
                let (key, name) = self.pin(is)?;
                if folders::is(key) {
                    (key.clone(), name.clone(), offers::Thing { sort: Sort::Kept, ..Default::default() })
                } else if programs::is_folder(key) {
                    of_file(key, name, true)
                } else {
                    (key.clone(), name.clone(), offers::Thing { can: self.can(key), used: matches!(is, Key::Pin(i) if i >= self.pinned) && !self.lent, ..Default::default() })
                }
            }
            Key::Thing(i) | Key::Often(i) => {
                let entry = self.entry(i);
                if entry.file() {
                    of_file(&entry.key, &entry.name, entry.kind == Kind::Folder)
                } else {
                    let sort = if entry.page() { Sort::Page } else { Sort::App };
                    (entry.key.to_string(), entry.name.to_string(), offers::Thing { sort, can: self.can(&entry.key), used: matches!(is, Key::Often(_)), ..Default::default() })
                }
            }
            Key::Near(kind, i) => {
                let near = self.near.of(kind).get(i)?;
                of_file(&near.path, &near.name, kind == blocks::Kind::Places)
            }
            _ => return None,
        };
        let on_start = self.pins[..self.pinned].iter().flat_map(|pin| folders::inside(&pin.0)).any(|pin| pin.eq_ignore_ascii_case(&key));
        let thing = offers::Thing { on_start, on_bar: self.on_bar.iter().any(|pin| pin.eq_ignore_ascii_case(&key)), ..thing };
        let key = if matches!(thing.sort, Sort::File | Sort::Folder) { format!("{FILE}{key}") } else { key };
        Some((key, name, thing))
    }

    /// The same, but as administrator, if that is starting something that can be; else as it was.
    pub fn raised(&self, ask: Ask) -> Ask {
        match ask {
            Ask::File(path) if files::program(&path) => Ask::With(Do::Elevate, path),
            Ask::Start(key) if !key.starts_with(lumbak_core::search::PAGE) && self.can(&key).elevate => Ask::Elevate(key),
            other => other,
        }
    }

    /// That app is never again among the most used; written down with `write`.
    pub fn unlist(&mut self, key: &str, write: bool) {
        self.started.unlist(key);
        if write {
            self.save();
        }
    }
}

impl Bar {
    /// The place of the list `pick` is, or that of what Enter is for: what is there, and its box on the screen.
    pub(super) fn start_place(&mut self, pick: Option<Pick>) -> Option<(Key, Shape)> {
        if self.start_card() {
            return self.card_spot(pick);
        }
        if self.ten.is_some() {
            return match pick {
                Some(Pick::Ten(spot)) => self.ten_place(Some(spot)),
                Some(_) => None,
                None => self.ten_place(None),
            };
        }
        if self.eight.is_some() {
            return match pick {
                Some(Pick::Eight(spot)) => self.eight_place(Some(spot)),
                Some(_) => None,
                None => self.eight_place(None),
            };
        }
        if self.pad.is_some() {
            return match pick {
                Some(Pick::Pad(spot)) => self.pad_place(Some(spot)),
                Some(_) => None,
                None => self.pad_place(None),
            };
        }
        if self.seven.is_some() {
            return match pick {
                Some(Pick::Seven(spot)) => self.seven_place(Some(spot)),
                Some(_) => None,
                None => self.seven_place(None),
            };
        }
        let glass = self.start_at()?;
        let open = self.start.as_ref()?;
        if let Some(grid) = open.grid() {
            let place = match pick {
                Some(Pick::Grid(Touch::Thing(kind, i))) => grid.thing((kind, i))?,
                Some(_) => return None,
                None => grid.picked().filter(|_| !open.keyed)?,
            };
            let (left, top) = (glass.x + (glass.w - open.room.wide) / 2.0, glass.y + open.top - grid.roll.to());
            return Some((place.key, Shape { x: left + place.at.x, y: top + place.at.y, ..place.at }));
        }
        let i = match pick {
            Some(Pick::Thing(i)) => i,
            // (Beside what is found: what is told of there.)
            Some(Pick::Do(_)) => open.page.chosen?,
            Some(_) => return None,
            None => open.page.chosen.filter(|_| !open.keyed)?,
        };
        let place = open.page.places.get(i)?;
        let (left, top) = (glass.x + (glass.w - open.room.wide) / 2.0, glass.y + open.top - open.page.roll.to());
        Some((place.key, Shape { x: left + place.at.x, y: top + place.at.y, ..place.at }))
    }

    /// The menu of a thing of the Start menu opens: of `pick`, at the point clicked, or, from the keys (`at`: none), of
    /// the one chosen, on it. The key of what it is about; none if there is nothing there to ask about.
    pub fn start_asks(&mut self, engine: &Engine, painter: &Painter, start: &Start, pins: &State, pick: Option<Pick>, at: Option<(f32, f32)>) -> Result<Option<String>> {
        if at.is_some() && pick.is_none() {
            return Ok(None);
        }
        let Some(asked) = self.start_asked(start, pins, pick, at) else { return Ok(None) };
        if at.is_some() {
            self.point_start(at)?; // the light goes under it, and stays
        }
        self.menu(engine, painter, asked.at, Some(&About { on: Hit::Found(None), name: &asked.name, of: Of::Thing(asked.thing) }))?;
        if at.is_none() {
            self.menu_key(DOWN)?; // (as Windows': from the keys, its first is chosen)
        }
        Ok(Some(asked.key))
    }

    fn start_asked(&mut self, start: &Start, pins: &State, pick: Option<Pick>, at: Option<(f32, f32)>) -> Option<Asked> {
        let (is, place) = self.start_place(pick)?;
        let (key, name, thing) = start.thing_of(is)?;
        let on = (place.x + (place.w / 2.0).min(self.px(ASIDE)), place.y + (place.h / 2.0).round());
        let app = file(&key).unwrap_or(&key);
        let thing = offers::Thing { on_start: state::is_on_start(pins, app), on_bar: state::is_pinned(pins, app), ..thing };
        Some(Asked { key, name, thing, at: at.unwrap_or(on) })
    }

    /// Enter, asked for as administrator. Nothing is left waiting: what the apps, once read, turn out to have is not
    /// what the user was looking at.
    pub fn start_raise(&mut self, painter: &Painter, start: &mut Start) -> Result<Option<Ask>> {
        if let Some(open) = &mut self.start {
            open.side_out()?; // (it is for the thing, whatever row of what can be done with it the keys are on)
        }
        let ask = self.start_key(painter, start, ENTER)?;
        if let Some(open) = &mut self.start {
            open.hurry = false;
        }
        self.ten_calm();
        self.eight_calm();
        self.pad_calm();
        self.seven_calm();
        Ok(ask.map(|ask| start.raised(ask)))
    }

    /// The pins are these, or what is most used is other, with the menu open: what is no longer there leaves, what
    /// comes, comes, and the rest makes room. (In the pill, the panel is told after this: `head`.)
    pub fn start_pinned(&mut self, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        if self.ten.is_some() {
            self.ten_pinned(painter, start, pins)?;
        } else if self.eight.is_some() {
            self.eight_pinned(painter, start, pins)?;
        } else if self.pad.is_some() {
            self.pad_pinned(painter, start, pins)?;
        } else if self.seven.is_some() {
            self.seven_pinned(painter, start, pins)?;
        } else {
            self.start_shows(painter, start, pins)?;
        }
        self.start_turned(painter, start)
    }

    /// The tile's light stays on it while its menu is open, whatever the pointer does, and goes out as the menu goes. It
    /// is the light that was there: under the pointer from then on there is another like it. (On a flat bar what a panel
    /// came out of is lit already: `turn_boards`.)
    pub(in crate::bar) fn hold_start(&mut self, on: bool) -> Result<()> {
        if self.flat() || self.is_dock() || on == self.holds.is_some() {
            return Ok(());
        }
        let over = self.holds.unwrap_or(self.hot == Some(0));
        if over {
            std::mem::swap(&mut self.light, &mut self.held);
            self.hot = if on { None } else { Some(0) };
        } else if on {
            let (x, y) = self.pair((self.light_at(0), self.px(4.0)));
            self.held.place(x, y)?;
            self.held.fade(1.0)?;
        } else {
            self.held.fade(0.0)?;
        }
        self.holds = on.then_some(over);
        Ok(())
    }

    /// Of what the pointer is on, what the light that goes about is for: not the tile, while it has its own.
    pub(in crate::bar) fn besides(&mut self, hot: Option<usize>) -> Option<usize> {
        let Some(over) = &mut self.holds else { return hot };
        *over = hot == Some(0);
        hot.filter(|i| *i != 0)
    }
}

// ---- The trial

/// Where things are on the first bar, for [`pretend`]: where a click opens Start, the first thing of each kind that
/// shows, and what the menu over it offers.
struct Seen {
    door: (f32, f32),
    /// The first pins, by their place.
    pins: Vec<(f32, f32)>,
    pin: Option<(f32, f32)>,
    app: Option<(f32, f32)>,
    acts: Vec<(Act, Shape)>,
}

static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

/// [`pretend`] asked for them.
pub fn tell(bar: &mut Bar) {
    let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
    let door = middle(if bar.start_in_pill() { bar.shapes()[1] } else { bar.start_tile() });
    let (mut pin, mut app) = (None, None);
    let pins = bar.lane().map_or(Vec::new(), |lane| (0..3).filter_map(|i| lane.place(Key::Pin(i))).map(|at| (lane.from().0 + at.x + at.w / 2.0, lane.from().1 + at.y + at.h / 2.0)).collect());
    let picks = (0..40).map(Pick::Thing).chain((0..40).map(|i| Pick::Ten(start10::Spot::Tile(i)))).chain((0..40).map(|i| Pick::Ten(start10::Spot::App(i))))
        .chain((0..40).flat_map(|i| [start81::Spot::Tile(i), start81::Spot::Found(i)].map(Pick::Eight)))
        .chain((0..40).map(|i| Pick::Seven(start10::start7::Spot::App(i))));
    for pick in picks {
        let Some((key, at)) = bar.start_place(Some(pick)) else { continue };
        let at = (at.x + (at.w / 2.0).min(bar.px(ASIDE)), at.y + at.h / 2.0);
        // (Not one that is rolled out of sight.)
        if !matches!(bar.beneath(at.0, at.1), Some(Hit::Found(Some(there))) if there == pick) {
            continue;
        }
        match key {
            Key::Pin(_) => _ = pin.get_or_insert(at),
            Key::Thing(_) => _ = app.get_or_insert(at),
            _ => {}
        }
    }
    let seen = Seen { door, pins, pin, app, acts: bar.acts() };
    *SEEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(seen);
}

/// The first part of `--fake-start`: with the menu open, two pins made a folder, which opens, closes and is undone; a right click on a pin, on an app of the list and on something
/// found, each with its menu seen for a second; an entry of the first chosen, the last asked for as administrator; and
/// the menu opened again, for the rest. All by messages to the bar's own window, and each step said with its time.
/// `ask` has the loop call [`tell`], and `raise` is that Enter: which keys are down can't be posted, and only a trial
/// hears of it.
pub fn pretend(bar: HWND, [ask, raise]: [fn(); 2]) {
    let post = |message, what: usize, (x, y): (f32, f32)| {
        unsafe { _ = PostMessageW(Some(bar), message, WPARAM(what), LPARAM(((y as i32) << 16 | x as i32 & 0xFFFF) as isize)) };
    };
    let begun = Instant::now();
    let wait = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
    let step = |what: &str| eprintln!("step {:.1} s: {what}", begun.elapsed().as_secs_f32());
    let look = |of: fn(&Seen) -> Option<(f32, f32)>| {
        ask();
        wait(120);
        SEEN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(of)
    };
    let right = |what: &str, at: Option<(f32, f32)>| {
        match at {
            Some(at) => {
                step(what);
                post(WM_MOUSEMOVE, 0, at);
                wait(250);
                post(WM_RBUTTONUP, 0, at);
                wait(1200);
            }
            None => step(&format!("{what}: there is none to be seen")),
        }
        at.is_some()
    };
    step("the Start menu is open, and its button lit");
    wait(2200);
    if let (Some(from), Some(to)) = (look(|s| s.pins.first().copied()), look(|s| s.pins.get(1).copied())) {
        step("the first pin is held over the second: they are a folder");
        post(WM_LBUTTONDOWN, 0, from);
        for n in 1..=20 {
            wait(20);
            let on = |a: f32, b: f32| a + (b - a) * n as f32 / 20.0;
            post(WM_MOUSEMOVE, 0, (on(from.0, to.0), on(from.1, to.1)));
        }
        wait(700);
        post(WM_LBUTTONUP, 0, to);
        wait(900);
        for what in ["a click opens it", "and another closes it, from the same spot"] {
            step(what);
            post(WM_LBUTTONUP, 0, from);
            wait(1300);
        }
        if right("a right click on it", Some(from)) && let Some(at) = look(|s| s.acts.iter().find(|a| a.0 == Act::Thing(Do::Undo)).map(|a| (a.1.x + a.1.w / 2.0, a.1.y + a.1.h / 2.0))) {
            step("Undo folder: its apps are pins again");
            post(WM_MOUSEMOVE, 0, at);
            wait(350);
            post(WM_LBUTTONUP, 0, at);
            wait(1000);
        }
    }
    right("a right click on a pin", look(|s| s.pin));
    // (`look` also tells what the menu over it offers.)
    let entry = look(|s| s.acts.iter().find(|a| a.0 == Act::Thing(Do::UnpinStart)).map(|a| (a.1.x + a.1.w / 2.0, a.1.y + a.1.h / 2.0)));
    if let Some(at) = entry {
        step("Unpin from Start is chosen: the menu stays, without it");
        post(WM_MOUSEMOVE, 0, at);
        wait(350);
        post(WM_LBUTTONUP, 0, at);
        wait(1300);
    }
    // (In Windows 8.1's the list is on another page. An Esc with no menu there would be for Start itself.)
    if right("a right click on an app of the list", look(|s| s.app)) {
        step("Esc: only the menu over it goes");
        post(WM_KEYDOWN, 0x1B, (0.0, 0.0));
        wait(700);
    }
    step("something found, and a right click on it");
    for unit in "cmd".encode_utf16() {
        post(WM_CHAR, unit.into(), (0.0, 0.0));
        wait(90);
    }
    wait(700);
    right("the right click", look(|s| s.app));
    post(WM_KEYDOWN, 0x1B, (0.0, 0.0));
    wait(700);
    step("Shift+Enter: as administrator; the menu goes, and its button is let go");
    raise();
    wait(1500);
    if let Some(at) = look(|s| Some(s.door)) {
        step("a click opens it again: the button is lit");
        post(WM_LBUTTONUP, 0, at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_reaches_the_pc_is_asked_and_the_rest_is_only_kept() {
        let all = [Do::Open, Do::Elevate, Do::Place, Do::PinStart, Do::UnpinStart, Do::PinBar, Do::UnpinBar, Do::Unlist, Do::Uninstall, Do::Empty, Do::Rename, Do::Undo];
        let asked: Vec<Ask> = all.into_iter().filter_map(|what| asks(what, "a.exe")).collect();
        assert!(all.iter().filter(|what| matches!(what, Do::Open | Do::Rename | Do::Undo)).all(|what| asks(*what, "folder:1\na\nb").is_none()), "a folder is lumbak's own");
        assert_eq!(asked, [Ask::Start("a.exe".into()), Ask::Elevate("a.exe".into()), Ask::Place("a.exe".into()), Ask::Open("ms-settings:appsfeatures"), Ask::Empty]);
    }

    #[test]
    fn a_file_is_asked_for_as_one_and_is_only_said_to_be_one() {
        let key = format!(r"{FILE}D:\Made up\Notes.txt");
        let path = || r"D:\Made up\Notes.txt".to_string();
        assert_eq!(asks(Do::Open, &key), Some(Ask::File(path())));
        for what in [Do::Elevate, Do::With, Do::Place, Do::Copy, Do::CopyPath, Do::Details] {
            assert_eq!(asks(what, &key), Some(Ask::With(what, path())));
        }
        // What is kept of a program found, or of a folder, is its path as an app's.
        let mut pins = State::default();
        assert_eq!(asks(Do::PinStart, &key), None);
        keep(Do::PinStart, &key, &mut pins);
        assert_eq!(pins.start_pins(), [path()]);
        keep(Do::UnpinStart, &key, &mut pins);
        assert!(pins.start_pins().is_empty());
    }

    #[test]
    fn unpinning_from_the_bar_leaves_starts_pins() {
        let mut pins = State { pins: vec!["a.exe".into(), "b.exe".into()], ..State::default() };
        keep(Do::UnpinBar, "a.exe", &mut pins);
        assert_eq!((pins.start_pins(), &pins.pins[..]), (vec!["a.exe".to_string(), "b.exe".into()], &["b.exe".to_string()][..]));
    }

    #[test]
    fn pinning_to_the_bar_leaves_start_without_it() {
        let mut pins = State { pins: vec!["a.exe".into()], ..State::default() };
        keep(Do::PinBar, "b.exe", &mut pins);
        assert!(state::is_pinned(&pins, "b.exe") && !state::is_on_start(&pins, "b.exe"));
    }

    /// A menu that knows no app yet, with these pinned.
    fn start(pins: &[&str]) -> Start {
        let mut start = Start::new(PathBuf::new(), [|| {}, || {}], false);
        start.pins = pins.iter().map(|p| (p.to_string(), p.to_string())).collect();
        start.pinned = pins.len();
        start
    }


    #[test]
    fn only_starting_what_can_be_elevated_is_asked_as_administrator() {
        let start = start(&[]);
        let raised = |key: &str| start.raised(Ask::Start(key.into()));
        assert_eq!(raised(r"C:\a.exe"), Ask::Elevate(r"C:\a.exe".into()));
        for other in ["page:SettingsPageDisplay", r"shell:AppsFolder\Some.App_x!App"] {
            assert_eq!(raised(other), Ask::Start(other.into()));
        }
        assert_eq!(start.raised(Ask::Account), Ask::Account);
        assert_eq!(start.raised(Ask::File(r"D:\a.cmd".into())), Ask::With(Do::Elevate, r"D:\a.cmd".into()));
        assert_eq!(start.raised(Ask::File(r"D:\a.txt".into())), Ask::File(r"D:\a.txt".into()));
    }
}
