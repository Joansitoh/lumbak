//! The menu of a right click: over an app or a widget, what can be done with it and nothing else; where there is
//! none nor a tray icon, the bar's own: locking it, the settings, and quitting. A sheet of glass that is born
//! small where the click was, grows to its size over the bar, and goes back there when it goes.
//!
//! It is painted once, when it opens. The light under the item pointed at is a [`Plate`]: the
//! compositor moves it, so the pointer and the keys paint nothing. A second menu asked for while one
//! shows is the same glass, gone to the new place, with what it says changed inside.
use crate::bar::*;
use lumbak_compose::{Piece, Stand, rise};
use lumbak_core::folders;
use lumbak_core::offers;
use lumbak_core::quick::Tile;
use lumbak_core::settings::Widget;
use std::borrow::Cow;
use std::time::{Duration, Instant};

/// Windows 7's, under this one for what is in a menu.
pub(in crate::bar) mod menu7;

/// Between a menu and the one beside it; and from where that one comes, in parts of its width.
const BESIDE: f32 = 4.0;
const BORN: f32 = 0.5;
/// How narrow and how wide it can be.
const WIDE: (f32, f32) = (208.0, 340.0);
const ROW: f32 = 34.0;
/// On a flat bar, where the light goes from side to side.
const FLAT_ROW: f32 = 32.0;
/// In macOS' look, where the light is the accent: how high an item is, and its corners; around the items; and how much of the accent there is,
/// for white words to be read on whatever it is.
const MAC: (f32, f32, f32) = (24.0, 8.0, 5.0);
const LIT: u8 = 168;
/// The app's name on top, and the room of the line between two groups.
const HEAD: f32 = 36.0;
const GAP: f32 = 11.0;
/// The arrow beside the name.
const RIGHT: &str = "\u{E76C}";
const LEFT: &str = "\u{E76B}";
/// Around the items; an item's corners; and the glass's, which run along with them.
const EDGE: f32 = 6.0;
const ROUND: f32 = 12.0;
/// From an item's side to its glyph, the glyph's room, and from there to its name.
const PAD: f32 = 12.0;
const SIGN: f32 = 16.0;
/// Between it and the sides of the screen.
const AIR: f32 = 8.0;
/// Darker than a pill's glass: it is there to be read.
const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
/// The light, as bright as it is under an item pressed; and how much of that it is before.
const LIGHT: u8 = 46;
const RESTING: f32 = 0.6;
/// The glyph of what can't be undone. Its name is as the others': told apart, not shouted.
pub(in crate::bar) const ENDS: Color = Color { A: 255, R: 255, G: 138, B: 138 };
/// An item that can't be done now.
const OFF: u8 = 84;
/// So many of an app's windows are in its menu on the Dock.
const WINDOWS: usize = 10;
/// How long the light takes to go out (`Plate::fade`): back before that, it glides from where it was.
const OUT: Duration = Duration::from_millis(160);

/// What an item does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Pin,
    Unpin,
    /// Start the app: another window of it, or the first.
    New,
    /// To that window, of those that are in one button.
    Window(isize),
    Minimize,
    Close,
    /// Cut its processes, with nothing asked of them: what was not saved is lost.
    End,
    /// What can be done with the program itself comes out beside its name, or goes.
    More,
    /// To its icon's place in the settings.
    Icon,
    /// The folder is no more: its apps are on the bar.
    Undo,
    /// Its name is written, in the open folder.
    Rename,
    /// To that widget's place in the settings; and off the bar with it.
    Configure(Widget),
    Hide(Widget),
    /// Back on the bar, from the edge of the screen it is hooked to.
    Unhook(Part),
    /// What is hooked at the edge that faces the bar's is on a bar too, or no longer.
    Far(bool),
    /// The bar's parts can't be dragged, or can again.
    Lock,
    Settings,
    /// The new version of lumbak that waits takes the place of this one.
    Update,
    /// Open Windows' Task Manager.
    Tasks,
    Quit,
    /// Something of the Start menu's.
    Thing(offers::Do),
    /// Of a notification: what its cross does; no more from the app that sent that one; and Windows' settings for them.
    Clear(Spot),
    Hush(u32),
    Notices,
    /// Of an entry of the user's passwords.
    Vault(crate::bar::vault_view::Act),
    /// Of a message of the mail.
    Mail(crate::bar::mail_view::Act),
    /// That tile goes among the tray's icons, or off them.
    Tray(Tile, bool),
    /// Its shortcut is chosen.
    Keys(Tile),
    /// What the user writes with from now on (`feeds::writing`); and Windows' settings for that.
    Write(usize),
    Languages,
    /// The page of the settings that is of the tray.
    TraySettings,
    /// And its sign goes off the bar.
    Unsaid,
    /// Of the menus of the menu bar.
    Word(crate::bar::looks::words::Do),
}

/// Something a menu offers that is told by who asks for it. (In its name, after a tab, its keys.)
pub struct Offer {
    pub act: Act,
    pub sign: &'static str,
    pub name: String,
}

/// (It may be of the passwords: a website, or what a field is called.)
impl Drop for Offer {
    fn drop(&mut self) {
        lumbak_core::vault::wipe(&mut std::mem::take(&mut self.name).into_bytes());
    }
}

struct Item<'a> {
    act: Act,
    sign: &'static str,
    name: Cow<'a, str>,
    /// It can be done now.
    able: bool,
}

/// What a menu is about.
pub struct About<'a> {
    /// Where it is: a place on the bar, or in the open folder.
    pub on: Hit,
    pub name: &'a str,
    pub of: Of<'a>,
}

#[derive(Clone, Copy)]
pub enum Of<'a> {
    /// An app or a folder, whether it is pinned, and what the shell can do with it.
    App(&'a Button, bool, offers::Can),
    /// The windows that are in one button of Windows Vista's bar.
    Windows(&'a Button),
    Widget(Widget),
    /// A thing of the Start menu.
    Thing(offers::Thing),
    /// A notification, or its stack: which, what clears it, and whether its app can be turned off.
    Note(u32, Spot, bool),
    /// What whoever asks for it says, in groups.
    Offers(&'a [Vec<Offer>]),
}

impl About<'_> {
    pub fn widget(widget: Widget) -> Self {
        About { on: Hit::Widget(widget), name: sheet::widgets::told(widget).1, of: Of::Widget(widget) }
    }
}

/// What can be done with the program itself, as Windows' jump lists have it behind the app's name: nothing of what
/// nobody knows how to start.
fn of_program(of: Of) -> Vec<Item<'static>> {
    let Of::App(b, _, can) = of else { return Vec::new() };
    if folders::is(&b.app) || ["proc:", "hwnd:"].iter().any(|p| b.app.starts_with(p)) {
        return Vec::new();
    }
    // (Where a document or a folder is, its menu says already.)
    let (can, placed) = if is_file(&b.app) { (offers::Can::of_file(&b.app, false), true) } else { (can, false) };
    [(can.elevate, offers::Do::Elevate), (can.place && !placed, offers::Do::Place), (can.place, offers::Do::Details)].into_iter().filter(|one| one.0).map(|(_, what)| {
        let (sign, name) = start::told(what);
        Item { act: Act::Thing(what), sign, name: name.into(), able: true }
    }).collect()
}

/// It is pinned by its path and is no program: a document, a folder.
fn is_file(app: &str) -> bool {
    std::path::Path::new(app).is_absolute() && !app.to_ascii_lowercase().ends_with(".exe")
}

/// What the menu offers, in groups: the things of what it is about, or the bar's, which may be `locked`. With `end`
/// (`Settings::end_task`), an app that has a window can be ended too.
fn groups(of: Option<Of>, locked: bool, end: bool, dock: bool) -> Vec<Vec<Item>> {
    let item = |act, sign, name: &str, able| Item { act, sign, name: name.to_string().into(), able };
    let Some(of) = of else {
        // (Over the rest, and only while one waits: the looks of Windows have no other sign of it on the bar.)
        let new = crate::program::update::waits().filter(|(_, placing)| !placing).map(|(version, _)| vec![item(Act::Update, "\u{E896}", &crate::program::update::to_menu(version), true)]);
        return new.into_iter().chain([vec![
            // (What it does, with its padlock: closed, or open.)
            item(Act::Lock, if locked { "\u{E785}" } else { "\u{E72E}" }, if locked { crate::say("Unlock the taskbar", "Desbloquear la barra de tareas") } else { crate::say("Lock the taskbar", "Bloquear la barra de tareas") }, true),
            item(Act::Settings, "\u{E713}", crate::say("Settings", "Ajustes"), true),
        ], vec![
            item(Act::Tasks, "\u{E9D9}", crate::say("Task Manager", "Administrador de tareas"), true),
        ], vec![
            item(Act::Quit, "\u{F3B1}", crate::say("Quit lumbak", "Salir de lumbak"), true),
        ]]).collect();
    };
    let (b, pinned) = match of {
        Of::App(b, pinned, _) => (b, pinned),
        Of::Windows(b) => return vec![b.windows.iter().map(|w| Item { act: Act::Window(w.hwnd), sign: "", name: (&w.title[..]).into(), able: true }).collect()],
        Of::Widget(widget) => return vec![
            vec![item(Act::Configure(widget), "\u{E713}", crate::say("Configure…", "Configurar…"), true)],
            vec![item(Act::Hide(widget), "\u{ED1A}", crate::say("Hide", "Ocultar"), true)],
        ],
        Of::Thing(thing) => return offers::groups(thing).into_iter().map(|group| group.into_iter().map(|what| {
            let (sign, name) = start::told(what);
            item(Act::Thing(what), sign, name, true)
        }).collect()).collect(),
        Of::Offers(all) => return all.iter().map(|group| group.iter().map(|one| Item { act: one.act, sign: one.sign, name: (&one.name[..]).into(), able: true }).collect()).collect(),
        // (Whose they are is over it all: Windows' words have no name in them either, as its help says them.)
        Of::Note(id, clear, able) => return vec![
            vec![item(Act::Clear(clear), "\u{E711}", if let Spot::Forget(_) = clear { crate::say("Clear all", "Borrar todas") } else { crate::say("Clear", "Borrar") }, true)],
            vec![
                item(Act::Hush(id), "\u{E708}", crate::say("Turn off all notifications", "Desactivar todas las notificaciones"), able),
                item(Act::Notices, "\u{E713}", crate::say("Go to notification settings", "Ir a la configuración de notificaciones"), true),
            ],
        ],
    };
    if folders::is(&b.app) {
        return vec![vec![
            item(Act::Rename, "\u{E8AC}", crate::say("Rename", "Cambiar nombre"), true),
            item(Act::Icon, "\u{E790}", crate::say("Customize…", "Personalizar…"), true),
        ], vec![
            item(Act::Undo, "\u{E7A7}", crate::say("Undo folder", "Deshacer carpeta"), true),
        ]];
    }
    // (The Dock's bin is no pin: it is always there.)
    if offers::is_bin(&b.app) && !pinned {
        let (sign, name) = start::told(offers::Do::Empty);
        return vec![vec![item(Act::New, "\u{E8A7}", crate::say("Open", "Abrir"), true)], vec![item(Act::Thing(offers::Do::Empty), sign, name, true)]];
    }
    if dock {
        return docked(b, pinned, end);
    }
    // A key that names a running process says nothing of how to start it.
    let named = !b.app.starts_with("proc:") && !b.app.starts_with("hwnd:");
    let many = b.windows.len();
    let mut all = vec![vec![
        if pinned {
            item(Act::Unpin, "\u{E77A}", crate::say("Unpin from the bar", "Desanclar de la barra"), true)
        } else {
            item(Act::Pin, "\u{E718}", crate::say("Pin to the bar", "Anclar a la barra"), named)
        },
        if many == 0 {
            item(Act::New, "\u{E8A7}", crate::say("Open", "Abrir"), named)
        } else {
            item(Act::New, "\u{E78B}", crate::say("New window", "Nueva ventana"), named)
        },
    ]];
    // (A window that nobody can say whose it is has nothing to remember it by.)
    all[0].push(item(Act::Icon, "\u{E8B9}", crate::say("Customize icon…", "Personalizar icono…"), !b.app.starts_with("hwnd:")));
    if many > 1 {
        let close = crate::say(format!("Close all {many} windows"), format!("Cerrar las {many} ventanas"));
        all.push(vec![
            item(Act::Minimize, "\u{E921}", crate::say("Minimize all", "Minimizar todas"), b.windows.iter().any(|w| !w.minimized)),
            item(Act::Close, "\u{E711}", &close, true),
        ]);
    } else if many == 1 {
        all.push(vec![item(Act::Close, "\u{E711}", crate::say("Close window", "Cerrar ventana"), true)]);
    }
    // A document or a folder that is pinned: where it is.
    if is_file(&b.app) {
        let (sign, name) = start::told(offers::Do::Place);
        all[0].insert(2, item(Act::Thing(offers::Do::Place), sign, name, true));
    }
    if offers::is_bin(&b.app) {
        let (sign, name) = start::told(offers::Do::Empty);
        all.push(vec![item(Act::Thing(offers::Do::Empty), sign, name, true)]);
    }
    if end && many > 0 {
        all.last_mut().into_iter().for_each(|last| last.push(item(Act::End, "\u{E71A}", crate::say("End task", "Finalizar tarea"), true)));
    }
    all
}

/// An app's on the Dock of macOS' look, in that order and with those words: its windows, another one, what the Dock does with it, and
/// what puts it away.
fn docked(b: &Button, pinned: bool, end: bool) -> Vec<Vec<Item<'_>>> {
    let item = |act, sign, name: &'static str, able| Item { act, sign, name: name.into(), able };
    let (named, none) = (!b.app.starts_with("proc:") && !b.app.starts_with("hwnd:"), b.windows.is_empty());
    let mut all: Vec<Vec<Item>> = vec![b.windows.iter().take(WINDOWS).map(|w| Item { act: Act::Window(w.hwnd), sign: "", name: w.title.replace('\t', " ").into(), able: true }).collect()];
    all.push(vec![if none { item(Act::New, "\u{E8A7}", crate::say("Open", "Abrir"), named) } else { item(Act::New, "\u{E78B}", crate::say("New window", "Nueva ventana"), named) }]);
    let mut own = vec![if pinned { item(Act::Unpin, "\u{E77A}", crate::say("Remove from the Dock", "Eliminar del Dock"), true) } else { item(Act::Pin, "\u{E718}", crate::say("Keep in the Dock", "Mantener en el Dock"), named) }];
    own.push(item(Act::Icon, "\u{E8B9}", crate::say("Customize icon…", "Personalizar icono…"), !b.app.starts_with("hwnd:")));
    if is_file(&b.app) {
        let (sign, name) = start::told(offers::Do::Place);
        own.push(item(Act::Thing(offers::Do::Place), sign, name, true));
    }
    all.push(own);
    if !none {
        let mut ends = vec![item(Act::Minimize, "\u{ED1A}", crate::say("Hide", "Ocultar"), b.windows.iter().any(|w| !w.minimized)), item(Act::Close, "\u{E711}", crate::say("Quit", "Salir"), true)];
        if end {
            ends.push(item(Act::End, "\u{E71A}", crate::say("Force quit", "Forzar salida"), true));
        }
        all.push(ends);
    }
    all.retain(|group| !group.is_empty());
    all
}

/// What an item is called, and its keys if it says them.
fn parted(name: &str) -> (&str, &str) {
    name.split_once('\t').unwrap_or((name, ""))
}

/// The top left corner of a menu of that size asked for at `x`, `y`: its middle over the point, its
/// foot there or, down on the bar, over it (`over`); and all of it on the screen, `air` from its sides.
fn place((w, h): (f32, f32), (x, y): (f32, f32), over: f32, (wide, high): (f32, f32), air: f32) -> (f32, f32) {
    let fit = |v: f32, size: f32, all: f32| v.clamp(air, (all - size - air).max(air)).round();
    (fit(x - w / 2.0, w, wide), fit(y.min(over) - h, h, high))
}

/// The item the keys go to from `hot`: the next one down, or up, that can be done, and around.
fn step(rows: &[Row], hot: Option<usize>, down: bool) -> Option<usize> {
    let n = rows.len();
    let from = hot.unwrap_or(if down { n.saturating_sub(1) } else { 0 });
    (1..=n).map(|k| if down { (from + k) % n } else { (from + n - k) % n }).find(|i| rows[*i].2)
}

/// An item: its box in the menu, what it does, and whether it can be done.
type Row = (Shape, Act, bool);

/// What the glass holds: one picture, standing on its foot so that it doesn't move while the glass
/// grows around it, and the light on it.
struct List {
    /// Each item: its box in the picture, what it does, and whether it can be done.
    rows: Vec<Row>,
    /// What comes out beside the name on top, which is then an item too ([`Act::More`]).
    more: Vec<Item<'static>>,
    // In the order they go.
    light: Lamp,
    _page: Piece,
    /// What is under the words, if that is apart.
    _ground: Option<Piece>,
    stand: Stand,
}

/// The light on an item: one that glides, or Windows 7's, which comes up in one place as it goes out in another.
enum Lamp {
    /// And how bright it is until it is pressed.
    One(Plate, f32),
    Two(start::Light),
}

/// The menu while it shows.
pub(in crate::bar) struct Menu {
    pub at: Shape,
    /// Where it came out of, and goes back to.
    from: Shape,
    /// The item the light is under, whether it is pressed, and when the light last went out.
    hot: Option<usize>,
    pressed: bool,
    out: Option<Instant>,
    list: List,
    glass: Glass,
    /// The one beside it, with what there is behind its name.
    side: Option<Box<Menu>>,
}

impl Menu {
    pub fn look(&self, screen: &Screen, look: Look) -> Result<()> {
        self.side.as_ref().map_or(Ok(()), |side| side.look(screen, look))?;
        self.glass.look(screen, look)
    }

    /// It and the one beside it.
    pub fn both(&self) -> impl Iterator<Item = &Menu> {
        std::iter::once(self).chain(self.side.as_deref())
    }

    /// The place of its name, if something is behind it.
    fn name(&self) -> Option<usize> {
        self.list.rows.iter().position(|row| row.1 == Act::More)
    }

    /// It goes back to where it came from, fading.
    fn leave(&self) -> Result<()> {
        self.glass.go(self.from)?;
        self.glass.fade(0.0)
    }

    fn on(&self, x: f32, y: f32) -> bool {
        x >= self.at.x && x < self.at.x + self.at.w && y >= self.at.y && y < self.at.y + self.at.h
    }

    /// The item at that point, if it can be done.
    fn item(&self, x: f32, y: f32) -> Option<usize> {
        let (x, y) = (x - self.at.x, y - self.at.y);
        self.list.rows.iter().position(|(s, _, able)| *able && x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h)
    }

    /// The light goes under that item, or out. Pressed, it is brighter and gives a little.
    fn light(&mut self, hot: Option<usize>, pressed: bool) -> Result<()> {
        if (hot, pressed) == (self.hot, self.pressed) {
            return Ok(());
        }
        let (light, resting) = match &mut self.list.light {
            Lamp::One(light, resting) => (light, *resting),
            Lamp::Two(light) => {
                (self.hot, self.pressed) = (hot, pressed);
                return light.go(hot.map(|n| self.list.rows[n].0));
            }
        };
        if let Some(n) = hot {
            let row = self.list.rows[n].0;
            let give = if pressed { (row.h * 0.0225).ceil() } else { 0.0 };
            let to = Shape { x: row.x + give, y: row.y + give, w: row.w - 2.0 * give, h: row.h - 2.0 * give, r: row.r - give };
            if self.hot.is_some() || self.out.is_some_and(|out| out.elapsed() < OUT) {
                light.go(to)?;
            } else {
                light.put(to)?; // it was out: it appears there
            }
        } else {
            self.out = Some(Instant::now());
        }
        let bright = |hot: Option<usize>, pressed| if hot.is_none() { 0.0 } else if pressed { 1.0 } else { resting };
        if bright(hot, pressed) != bright(self.hot, self.pressed) {
            light.fade(bright(hot, pressed))?;
        }
        (self.hot, self.pressed) = (hot, pressed);
        Ok(())
    }
}

impl Bar {
    /// The menu asked for at that point: the one of an app or a widget, over it, or the bar's. It grows out
    /// of there; with another one showing, that one goes there and says this instead.
    pub fn menu(&mut self, engine: &Engine, painter: &Painter, (x, y): (f32, f32), about: Option<&About>) -> Result<()> {
        let mut groups = groups(about.map(|a| a.of), self.chosen.lock_bar, self.chosen.end_task, self.is_dock());
        // (Asked for on the tray, its own are by the settings.)
        if about.is_none() && matches!(self.beneath(x, y), Some(Hit::System | Hit::Sign(_) | Hit::Arrow)) {
            let after = groups.iter_mut().find_map(|g| g.iter().position(|item| item.act == Act::Settings).map(|n| (g, n + 1)));
            after.into_iter().for_each(|(g, n)| g.insert(n, Item { act: Act::TraySettings, sign: "\u{E9E9}", name: crate::say("Tray settings", "Ajustes de la bandeja").into(), able: true }));
        }
        if let Some((edge, whole)) = self.tab_edge() {
            let part = self.part_at(x, y).filter(|_| about.is_some());
            let back = part.map(|part| Item { act: Act::Unhook(part), sign: "\u{E72B}", name: crate::say("Back to the taskbar", "Volver a la barra de tareas").into(), able: true });
            let far = (whole || self.offers_bar()).then(|| Item { act: Act::Far(!whole), sign: if whole { "\u{E711}" } else { "\u{E710}" }, name: if whole { crate::say("Remove this bar", "Quitar esta barra") } else { far::makes(edge) }.into(), able: true });
            groups.insert(0, back.into_iter().chain(far).collect());
            self.offer_away()?;
        }
        // (A flat bar has one order: Windows'.)
        groups.iter_mut().filter(|_| self.flat()).for_each(|g| g.retain(|item| item.act != Act::Lock));
        // (Without that the settings would be alone between two lines: the Task Manager is with them.)
        if self.flat() && about.is_none() {
            let next = groups.remove(1);
            groups[0].extend(next);
        }
        // (The Dock says no name, and Windows Vista's menus neither: there, as there, they are among the rest.)
        let mut more = about.filter(|a| !a.name.is_empty() && !self.is_dock()).map(|a| of_program(a.of)).unwrap_or_default();
        if self.titled() && !more.is_empty() {
            groups.push(std::mem::take(&mut more));
        }
        if self.aero() {
            let (list, (at, from), kind) = self.menu7(painter, (x, y), about, &groups, more)?;
            return self.menu_comes(about, (at, from), list, |bar, at| match &bar.flat {
                Some(f) if kind.is_none() => f.dye().jump(&f.ground, &bar.screen, at),
                _ => bar.pane(engine, at, PANE, kind.unwrap_or(Kind::Menu)),
            });
        }
        let (list, size) = self.menu_list(painter, (x, y), about, &groups, more)?;
        let to = self.menu_at((x, y), about, size);
        self.menu_comes(about, to, list, |bar, from| bar.pane(engine, from, PANE, Kind::Menu))
    }

    /// How wide what an item says is.
    fn said(&self, item: &Item) -> Result<f32> {
        let (name, keys) = parted(&item.name);
        let keys = if keys.is_empty() { 0.0 } else { self.px(28.0) + self.dim.measure(keys)?.0 };
        Ok(self.dim.measure(name)?.0 + keys)
    }

    /// What a menu asked for at that point holds, painted, with its width, its height and its corners. `more` is what comes
    /// out beside the name.
    fn menu_list(&self, painter: &Painter, point: (f32, f32), about: Option<&About>, groups: &[Vec<Item>], more: Vec<Item<'static>>) -> Result<(List, (f32, f32, f32))> {
        let px = |v: f32| self.px(v);
        let mac = self.mac.is_some();
        let (curve, edge) = if mac { (MAC.1, MAC.2) } else { (ROUND, EDGE) };
        let (side, tall) = if self.flat() { (0.0, px(if self.windows81() { marks81::ITEM } else { FLAT_ROW })) } else { (px(edge), px(if mac { MAC.0 } else { ROW })) };
        let ink = self.ink(Kind::Menu);
        let (label, head) = (self.dim.tinted(ink), self.face.tinted(ink));

        // (The Dock's of an app doesn't say whose it is.)
        let headed = about.is_some_and(|a| !a.name.is_empty() && !(self.is_dock() && matches!(a.of, Of::App(..))));

        // As wide as its widest name, within limits.
        let start = px(EDGE + PAD);
        let width = |items: &mut dyn Iterator<Item = &Item>, least: f32| -> Result<f32> {
            let mut wide = least;
            for item in items {
                wide = wide.max(self.said(item)?);
            }
            Ok((start + px(SIGN + PAD) + wide + px(EDGE + PAD + 4.0)).clamp(px(WIDE.0), px(WIDE.1)))
        };
        let least = match about {
            // (It starts where the glyphs do, and the arrow has the end.)
            Some(a) if headed => self.face.measure(a.name)?.0 - if more.is_empty() { px(SIGN + PAD) } else { 0.0 },
            _ => 0.0,
        };
        let w = width(&mut groups.iter().flatten(), least)?;
        let (mut rows, mut lines, mut down) = (Vec::new(), Vec::new(), px(edge));
        let row = |y: f32, h: f32| Shape { x: side, y, w: w - 2.0 * side, h, r: self.round(curve) };
        if headed {
            if !more.is_empty() {
                rows.push((row(down, px(HEAD)), Act::More, true));
            }
            down += px(HEAD);
        }
        for (n, group) in groups.iter().enumerate() {
            if n > 0 || headed {
                lines.push(down + (px(GAP) / 2.0).floor());
                down += px(GAP);
            }
            for item in group {
                rows.push((row(down, tall), item.act, item.able));
                down += tall;
            }
        }
        let h = down + px(edge);
        let size = (w, h, self.round(edge + curve));
        // (The arrow points to where they come out.)
        let arrow = if more.is_empty() { None } else {
            let aside = width(&mut more.iter(), 0.0)?;
            Some(if self.leftwards(self.menu_at(point, about, size).0, aside) { LEFT } else { RIGHT })
        };

        let stand = Stand::new(painter, w)?;
        // (The accent is under the words.)
        let ground = if mac { Some(stand.piece(1, 1)?) } else { None };
        ground.as_ref().map_or(Ok(()), |ground| ground.put(0.0, h))?;
        let page = stand.piece(w as u32, h as u32)?;
        page.put(0.0, h)?;
        stand.tall(h, None)?;
        page.surface.paint(|dc| {
            if let Some(about) = about.filter(|_| headed) {
                let th = self.face.measure(about.name)?.1;
                let room = if arrow.is_some() { px(SIGN + 4.0) } else { 0.0 };
                head.draw(dc, about.name, start, px(EDGE) + ((px(HEAD) - th) / 2.0).round(), w - 2.0 * start - room)?;
                if let Some(arrow) = arrow {
                    let sign = self.glyph.tinted(Color { A: 170, ..ink });
                    let (gw, gh) = sign.measure(arrow)?;
                    sign.draw(dc, arrow, w - start - gw, px(EDGE) + ((px(HEAD) - gh) / 2.0).round(), f32::MAX)?;
                }
            }
            for y in &lines {
                fill(dc, Shape { x: start, y: *y, w: w - 2.0 * start, h: 1.0, r: 0.0 }, Color { A: 26, ..ink })?;
            }
            for (item, (at, ..)) in groups.iter().flatten().zip(rows.iter().filter(|row| row.1 != Act::More)) {
                let ends = !mac && matches!(item.act, Act::Close | Act::End | Act::Quit);
                let (what, keys) = parted(&item.name);
                let (sign, name) = match (item.able, ends) {
                    (false, _) => (self.glyph.tinted(Color { A: OFF, ..ink }), &label.tinted(Color { A: OFF, ..ink })),
                    // (On white the red of the dark ones would hardly be seen.)
                    (true, true) if ink == WHITE => (self.glyph.tinted(ENDS), &label),
                    (true, _) => (self.glyph.tinted(Color { A: 210, ..ink }), &label),
                };
                let ((gw, gh), (_, th)) = (sign.measure(item.sign)?, name.measure(what)?);
                sign.draw(dc, item.sign, start + ((px(SIGN) - gw) / 2.0).round(), at.y + ((at.h - gh) / 2.0).round(), f32::MAX)?;
                let x = start + px(SIGN + PAD);
                let y = at.y + ((at.h - th) / 2.0).round();
                name.draw(dc, what, x, y, w - x - px(EDGE + 4.0))?;
                if !keys.is_empty() {
                    let keyed = label.tinted(Color { A: 130, ..ink });
                    keyed.draw(dc, keys, (w - px(EDGE + PAD) - keyed.measure(keys)?.0).round(), y, f32::MAX)?;
                }
            }
            Ok(())
        })?;
        let light = Plate::new(painter, rows[0].0, if mac { Tint::Live(lumbak_compose::Accent::Own, LIT) } else { Color { A: LIGHT, ..ink }.into() })?;
        light.visual().SetOpacity(0.0)?;
        ground.as_ref().unwrap_or(&page).surface.visual().hold(light.visual())?;
        let list = List { rows, more, light: Lamp::One(light, if mac { 1.0 } else { RESTING }), _page: page, _ground: ground, stand };
        Ok((list, size))
    }

    /// Whether what is beside a menu, `w` px wide, is at its left: there is no room at its right.
    fn leftwards(&self, at: Shape, w: f32) -> bool {
        at.x + at.w + self.px(BESIDE) + w > self.screen.size().0 - self.px(AIR)
    }

    /// What can be done with the program itself comes out beside its name, as a menu within another does; or goes back.
    pub fn menu_more(&mut self, engine: &Engine, painter: &Painter) -> Result<()> {
        let Some(menu) = &mut self.menu else { return Ok(()) };
        if let Some(side) = menu.side.take() {
            side.leave()?;
            self.bin(side);
            return self.lay();
        }
        let Some(name) = menu.name().map(|n| menu.list.rows[n].0) else { return Ok(()) };
        let (by, groups) = (menu.at, [std::mem::take(&mut menu.list.more)]);
        let (list, (w, h, r)) = if self.aero() {
            let (list, (at, _), _) = self.menu7(painter, (0.0, 0.0), None, &groups, Vec::new())?;
            (list, (at.w, at.h, at.r))
        } else {
            self.menu_list(painter, (0.0, 0.0), None, &groups, Vec::new())?
        };
        // (Its first item is at the height of the name.)
        let (left, [more]) = (self.leftwards(by, w), groups);
        let y = (by.y + name.y + ((name.h - list.rows[0].0.h) / 2.0).round() - list.rows[0].0.y).clamp(0.0, (self.screen.size().1 - h).max(0.0));
        let at = Shape { x: if left { by.x - self.px(BESIDE) - w } else { by.x + by.w + self.px(BESIDE) }, y, w, h, r };
        // It slides out of the menu's side; on a flat bar, as all there, up a little.
        let born = (w * BORN).round();
        let from = if self.flat() { self.low(at, flat::UP_LITTLE) } else { Shape { x: if left { at.x + w - born } else { at.x }, w: born, ..at } };
        let glass = self.pane(engine, from, PANE, Kind::Menu)?;
        glass.appear()?;
        list.stand.on(&glass)?;
        if self.aero() { rise(list.stand.visual(), 0.0)? } else { arrive(list.stand.visual())? }
        glass.go(at)?;
        if let Some(menu) = &mut self.menu {
            menu.list.more = more;
            menu.side = Some(Box::new(Menu { at, from, hot: None, pressed: false, out: None, list, glass, side: None }));
        }
        self.lay()
    }

    /// Where the menu asked for at that point goes, `w` x `h` px with such corners; and where it comes out of.
    fn menu_at(&self, (x, y): (f32, f32), about: Option<&About>, (w, h, round): (f32, f32, f32)) -> (Shape, Shape) {
        let px = |v: f32| self.px(v);
        // Over an app it is over the middle of its icon, wherever in it the click was. A widget's is on the click, as
        // the bar's: a widget is wide, and its middle may be far from the pointer. So is one of the Start menu's things.
        let apps = if self.is_dock() { self.dock_box(0.0) } else { self.shapes()[2] };
        // (Worked out for a bar at the bottom, the point too, and turned to its edge.)
        let (along, deep) = self.screen.point((x, y));
        let along = about.filter(|a| matches!(a.of, Of::App(..))).map_or(along, |a| self.middle(a.on));
        let (long, high) = self.pair((w, h));
        // (A list of windows begins where their button does.)
        let along = about.filter(|a| matches!(a.of, Of::Windows(_))).and_then(|a| self.span(a.on)).map_or(along, |at| at.x + long / 2.0);
        // (And one of the menu bar's where its word does.)
        let word = about.and_then(|a| self.word_box(a.on));
        let (along, deep) = word.map_or((along, deep), |at| (at.x + long / 2.0, self.screen.lay(at).y));
        let corner = place((long, high), (along, deep), self.screen.lay(apps).y - self.above(), (self.screen.long(), self.screen.deep()), if self.aero() { px(AIR) } else { self.apart_by(AIR) });
        let at = self.screen.turn(Shape { x: corner.0, y: corner.1, w: long, h: high, r: round });
        let from = if self.flat() { self.low(at, flat::UP_LITTLE) } else { self.screen.turn(Shape { x: along - px(self.slot() / 2.0), y: deep - px(12.0), w: px(self.slot()), h: px(24.0), r: px(12.0) }) };
        (at, word.map_or(from, |word| Shape { y: at.y - px(6.0), w: at.w, h: px(24.0), r: round, x: at.x.min(word.x) }))
    }

    /// It comes there, on what `glass` makes; or the one that shows goes there and says this.
    fn menu_comes(&mut self, about: Option<&About>, (at, from): (Shape, Shape), list: List, glass: impl FnOnce(&Bar, Shape) -> Result<Glass>) -> Result<()> {
        if let Some(side) = self.menu.as_mut().and_then(|menu| menu.side.take()) {
            side.leave()?;
            self.bin(side);
        }

        // (Windows 7's doesn't go about: another comes in its place.)
        let seven = self.aero();
        if let Some(old) = self.menu.take_if(|_| seven) {
            old.glass.fade(0.0)?;
            self.bin(old);
        }
        let menu = match self.menu.take() {
            // The same glass: what it said leaves as the new comes.
            Some(mut menu) => {
                list.stand.on(&menu.glass)?;
                let old = std::mem::replace(&mut menu.list, list);
                leave(old.stand.visual())?;
                self.bin(old);
                Menu { at, from, hot: None, pressed: false, out: None, ..menu }
            }
            None => {
                let glass = glass(self, from)?;
                glass.appear()?;
                list.stand.on(&glass)?;
                Menu { at, from, hot: None, pressed: false, out: None, list, glass, side: None }
            }
        };
        if seven { rise(menu.list.stand.visual(), 0.0)? } else { arrive(menu.list.stand.visual())? }
        menu.glass.go(at)?;
        self.menu = Some(menu);
        // The light in the bar stays under the app this is about, and under no other.
        self.shine(about.and_then(|a| if let Hit::App(n) = a.on { Some(n + 1) } else { None }))?;
        self.lay()
    }

    pub fn menu_shown(&self) -> bool {
        self.menu.is_some()
    }

    /// The menu, if one shows, goes back to where it came from, fading.
    pub fn menu_away(&mut self) -> Result<()> {
        let Some(menu) = self.menu.take() else { return Ok(()) };
        menu.both().try_for_each(Menu::leave)?;
        self.bin(menu);
        self.word_shut();
        self.shine(None)?;
        self.point_base(None)?;
        self.lay()
    }

    /// That point is on the menu.
    pub fn on_menu(&self, x: f32, y: f32) -> bool {
        self.menu.iter().flat_map(Menu::both).any(|m| m.on(x, y))
    }

    /// What the menu's item at that point does: nothing, if there is none or it can't be done now.
    pub fn act_at(&self, x: f32, y: f32) -> Option<Act> {
        self.menu.iter().flat_map(Menu::both).find_map(|m| m.item(x, y).map(|n| m.list.rows[n].1))
    }

    /// The menu's items that can be done and where they are in the window: for trials (`--timing`).
    pub fn acts(&self) -> Vec<(Act, Shape)> {
        self.menu.iter().flat_map(Menu::both).flat_map(|m| m.list.rows.iter().filter(|r| r.2).map(|(s, act, _)| (*act, Shape { x: s.x + m.at.x, y: s.y + m.at.y, ..*s }))).collect()
    }

    /// A key, with the menu showing: the arrows move the light, and Enter or the space bar does the
    /// item it is under, which is the answer.
    pub fn menu_key(&mut self, key: usize) -> Result<Option<Act>> {
        let Some(menu) = &mut self.menu else { return Ok(None) };
        // (Across: into what is behind the name, and out of it.)
        if let 0x25 | 0x27 = key {
            let goes = menu.side.is_some() || menu.hot.is_some() && menu.hot == menu.name();
            return Ok(goes.then_some(Act::More));
        }
        let menu = match &mut menu.side {
            Some(side) => side,
            None => menu,
        };
        let to = match key {
            0x0D | 0x20 /* Enter, the space bar */ => return Ok(menu.hot.map(|n| menu.list.rows[n].1)),
            0x26 | 0x28 /* up, down */ => step(&menu.list.rows, menu.hot, key == 0x28),
            0x24 | 0x23 /* Home, End */ => step(&menu.list.rows, None, key == 0x24),
            _ => return Ok(None),
        };
        menu.light(to, false)?;
        Ok(None)
    }

    /// The pointer moved with the menu showing: the light goes under that item.
    pub(in crate::bar) fn point_menu(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let Some(menu) = &mut self.menu else { return Ok(()) };
        // (Its name stays lit while what is behind it is out and the pointer is on nothing else of it.)
        let name = menu.name();
        if let Some(side) = &mut menu.side {
            let hot = at.and_then(|(x, y)| side.item(x, y));
            side.light(hot, side.pressed && hot == side.hot)?;
        }
        let hot = at.and_then(|(x, y)| menu.item(x, y)).or(name.filter(|_| menu.side.is_some()));
        // (Held down, it is pressed only over the item it went down on.)
        menu.light(hot, menu.pressed && hot == menu.hot)
    }

    /// The button went down there, or came up. True if that was on the menu.
    pub(in crate::bar) fn press_menu(&mut self, at: Option<(f32, f32)>) -> Result<bool> {
        let Some(menu) = &mut self.menu else { return Ok(false) };
        if let Some(side) = &mut menu.side {
            let item = at.and_then(|(x, y)| side.item(x, y));
            side.light(if at.is_some() { item } else { side.hot }, item.is_some())?;
            if at.is_some_and(|(x, y)| side.on(x, y)) {
                return Ok(true);
            }
        }
        let on = at.is_some_and(|(x, y)| menu.on(x, y));
        let item = at.and_then(|(x, y)| menu.item(x, y));
        menu.light(if at.is_some() { item } else { menu.hot }, item.is_some())?;
        Ok(on)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_platform::wins::Win;

    fn button(app: &str, minimized: &[bool]) -> Button {
        let windows = minimized.iter().enumerate().map(|(n, m)| Win { hwnd: n as isize + 1, title: String::new(), app: app.into(), minimized: *m }).collect();
        Button { app: app.into(), windows, recent: 1 }
    }

    /// What can be done, in order.
    fn acts(app: Option<(&Button, bool)>) -> Vec<Act> {
        groups(app.map(|(b, pinned)| Of::App(b, pinned, offers::Can::default())), false, true, false).into_iter().flatten().filter(|i| i.able).map(|i| i.act).collect()
    }

    #[test]
    fn the_bar_offers_only_what_concerns_lumbak() {
        assert_eq!(acts(None), [Act::Lock, Act::Settings, Act::Tasks, Act::Quit]);
        let tick = |locked| groups(None, locked, true, false)[0][0].sign;
        assert_eq!([tick(false), tick(true)], ["\u{E72E}", "\u{E785}"]);
    }

    #[test]
    fn a_new_version_that_waits_is_over_the_rest_of_the_bars_menu() {
        crate::program::update::says(crate::program::update::Said::Ready);
        assert_eq!(acts(None), [Act::Update, Act::Lock, Act::Settings, Act::Tasks, Act::Quit]);
        crate::program::update::says(crate::program::update::Said::Placing);
        assert_eq!(acts(None)[0], Act::Lock);
    }

    #[test]
    fn a_widget_is_configured_or_hidden_a_group_for_each() {
        let bar: Vec<Vec<Act>> = groups(None, false, true, false).iter().map(|g| g.iter().map(|i| i.act).collect()).collect();
        assert_eq!(bar, [vec![Act::Lock, Act::Settings], vec![Act::Tasks], vec![Act::Quit]]);
        let groups: Vec<Vec<Act>> = groups(Some(Of::Widget(Widget::Load)), false, true, false).iter().map(|g| g.iter().map(|i| i.act).collect()).collect();
        assert_eq!(groups, [[Act::Configure(Widget::Load)], [Act::Hide(Widget::Load)]]);
    }

    #[test]
    fn a_thing_of_the_start_menu_has_what_core_offers_group_by_group() {
        let thing = offers::Thing { can: offers::Can { elevate: true, place: true, uninstall: true, ..Default::default() }, on_bar: true, ..Default::default() };
        let made: Vec<Vec<Act>> = groups(Some(Of::Thing(thing)), false, true, false).iter().map(|g| g.iter().map(|i| i.act).collect()).collect();
        let offered: Vec<Vec<Act>> = offers::groups(thing).iter().map(|g| g.iter().map(|what| Act::Thing(*what)).collect()).collect();
        assert_eq!(made, offered);
    }

    /// What the cross does by itself, and what stops the rest apart from it; of a sender with no settings in Windows, that can't be.
    #[test]
    fn a_notification_is_cleared_or_its_app_turned_off() {
        let acts = |clear, able| -> Vec<Vec<(Act, bool)>> { groups(Some(Of::Note(7, clear, able)), false, true, false).iter().map(|g| g.iter().map(|i| (i.act, i.able)).collect()).collect() };
        assert_eq!(acts(Spot::Dismiss(7), true), [vec![(Act::Clear(Spot::Dismiss(7)), true)], vec![(Act::Hush(7), true), (Act::Notices, true)]]);
        assert_eq!(acts(Spot::Forget(7), false), [vec![(Act::Clear(Spot::Forget(7)), true)], vec![(Act::Hush(7), false), (Act::Notices, true)]]);
    }

    #[test]
    fn a_closed_pin_can_be_opened_and_has_nothing_to_close() {
        assert_eq!(acts(Some((&button("a.exe", &[]), true))), [Act::Unpin, Act::New, Act::Icon]);
    }

    #[test]
    fn an_app_that_names_only_a_process_cannot_be_pinned_nor_started() {
        assert_eq!(acts(Some((&button("proc:a.exe", &[false]), false))), [Act::Icon, Act::Close, Act::End]);
    }

    #[test]
    fn a_window_that_nobody_knows_has_no_icon_to_customize() {
        assert_eq!(acts(Some((&button("hwnd:7", &[false]), false))), [Act::Close, Act::End]);
    }

    #[test]
    fn a_task_can_be_ended_only_with_a_window_and_if_the_user_wants_it() {
        let ends = |windows: &[bool], end| groups(Some(Of::App(&button("a.exe", windows), false, offers::Can::default())), false, end, false).into_iter().flatten().filter(|i| i.act == Act::End).count();
        assert_eq!([ends(&[], true), ends(&[false], true), ends(&[false, true], true), ends(&[false], false)], [0, 1, 1, 0]);
    }

    #[test]
    fn what_is_no_program_says_where_it_is() {
        for (app, yes) in [(r"C:\Made up\Notes.txt", true), (r"C:\Made up", true), (r"C:\Made up\a.EXE", false), (r"shell:AppsFolder\MSEdge", false), ("proc:a.txt", false)] {
            assert_eq!(acts(Some((&button(app, &[]), true))).contains(&Act::Thing(offers::Do::Place)), yes, "{app}");
        }
    }

    #[test]
    fn behind_the_name_is_what_can_be_done_with_the_program_itself() {
        use offers::{Can, Do};
        let of = |app: &str, can| of_program(Of::App(&button(app, &[]), true, can)).iter().map(|item| item.act).collect::<Vec<_>>();
        let whole = Can { elevate: true, place: true, uninstall: true, empty: false };
        assert_eq!(of(r"C:\Made up\a.exe", whole), [Do::Elevate, Do::Place, Do::Details].map(Act::Thing));
        // One from the Store is in no folder of the user's; and where a document is, its menu says already.
        assert_eq!(of(r"shell:AppsFolder\Made.Up_123!App", Can { place: false, ..whole }), [Act::Thing(Do::Elevate)]);
        assert_eq!(of(r"C:\Made up\Notes.txt", whole), [Act::Thing(Do::Details)]);
        for app in ["proc:a.exe", "hwnd:7", "folder:1\na.exe\nb.exe"] {
            assert!(of(app, whole).is_empty(), "{app}");
        }
    }

    /// In every look that says the name, at every edge: it comes out beside the name, with room for it or at the other side, and the
    /// menu stays as it was.
    #[test]
    fn what_is_behind_the_name_comes_out_beside_it() -> Result<()> {
        use crate::bar::seen::{SIZE, Seen, looked_at};
        use lumbak_core::settings::Look;
        let can = offers::Can { elevate: true, place: true, ..Default::default() };
        for look in [Look::Islands, Look::Base, Look::Windows10, Look::Windows81, Look::Windows7] {
            for (top, end) in [(false, false), (true, false), (false, true)] {
                let mut t = Seen::new(look, top, 1.0)?;
                let was = format!("menu-more-{look:?}{}{}", if top { "-top" } else { "" }, if end { "-end" } else { "" });
                let app = button(r"C:\Made up\1.exe", &[false]);
                // (At the end, as one over the last thing of a long bar.)
                let about = About { on: if end { Hit::System } else { Hit::App(1) }, name: "An app", of: Of::App(&app, true, can) };
                t.bar.menu(&t.engine, &t.painter, (150.0, if top { 20.0 } else { SIZE.1 as f32 - 20.0 }), Some(&about))?;
                let (at, folded) = (t.bar.menu.as_ref().unwrap().at, t.bar.acts());
                let name = folded.iter().find(|a| a.0 == Act::More).expect("it has a name").1;
                t.bar.point(Some((name.x + name.w - 14.0, name.y + name.h / 2.0)))?;
                looked_at(&t, &was)?;
                t.bar.menu_more(&t.engine, &t.painter)?;
                looked_at(&t, &format!("{was}-open"))?;
                let side = t.bar.menu.as_ref().unwrap().side.as_ref().expect("it came").at;
                assert!(side.x >= at.x + at.w || side.x + side.w <= at.x, "{was}");
                assert!(side.x >= 0.0 && side.x + side.w <= SIZE.0 as f32 && side.y >= 0.0 && side.y + side.h <= SIZE.1 as f32, "{was}");
                let all = t.bar.acts();
                assert!(all.iter().zip(&folded).all(|(a, b)| a.0 == b.0 && a.1.y == b.1.y), "{was}");
                assert_eq!(all[folded.len()..].iter().map(|a| a.0).collect::<Vec<_>>(), [offers::Do::Elevate, offers::Do::Place, offers::Do::Details].map(Act::Thing), "{was}");
                let last = all.last().unwrap().1;
                let point = (last.x + 20.0, last.y + last.h / 2.0);
                assert!(t.bar.on_menu(point.0, point.1) && t.bar.act_at(point.0, point.1) == Some(Act::Thing(offers::Do::Details)), "{was}");
                t.bar.point(Some(point))?;
                assert_eq!(t.bar.menu.as_ref().map(|menu| menu.hot), Some(Some(0)), "its name stays lit");
                // The keys are in it, and across is out of it.
                assert_eq!(t.bar.menu_key(0x0D)?, Some(Act::Thing(offers::Do::Details)));
                assert_eq!(t.bar.menu_key(0x25)?, Some(Act::More));
                t.bar.menu_more(&t.engine, &t.painter)?;
                assert_eq!(t.bar.acts().len(), folded.len(), "{was}");
            }
        }
        Ok(())
    }

    #[test]
    fn a_folder_is_named_and_made_ones_own_and_apart_from_that_undone() {
        let groups: Vec<Vec<Act>> = groups(Some(Of::App(&button("folder:1\na.exe\nb.exe", &[false, false]), false, offers::Can::default())), false, false, false).iter().map(|g| g.iter().map(|i| i.act).collect()).collect();
        assert_eq!(groups, [vec![Act::Rename, Act::Icon], vec![Act::Undo]]);
    }

    /// Its windows first, and Quit the last; one that isn't open has only what opens it and what the Dock does with it.
    #[test]
    fn the_docks_menu_has_a_macs_order() {
        let of = |windows: &[bool], pinned| groups(Some(Of::App(&button("a.exe", windows), pinned, offers::Can::default())), false, false, true).iter().map(|g| g.iter().map(|i| i.act).collect::<Vec<_>>()).collect::<Vec<_>>();
        let open = of(&[false, false], false);
        assert!(open[0].iter().all(|act| matches!(act, Act::Window(_))) && open[0].len() == 2);
        assert_eq!(open[1..], [vec![Act::New], vec![Act::Pin, Act::Icon], vec![Act::Minimize, Act::Close]]);
        assert_eq!(of(&[], true), [vec![Act::New], vec![Act::Unpin, Act::Icon]]);
    }

    #[test]
    fn several_windows_can_be_minimized_unless_all_are() {
        assert!(acts(Some((&button("a.exe", &[true, false]), false))).contains(&Act::Minimize));
        assert!(!acts(Some((&button("a.exe", &[true, true]), false))).contains(&Act::Minimize));
    }

    #[test]
    fn it_stands_over_the_bar_or_on_the_point_and_whole_on_the_screen() {
        let at = |x, y| place((200.0, 300.0), (x, y), 1000.0, (1920.0, 1080.0), 8.0);
        assert_eq!(at(960.0, 1050.0), (860.0, 700.0)); // on the bar: over it
        assert_eq!(at(960.0, 600.0), (860.0, 300.0)); // in a panel: on the point
        assert_eq!(at(5.0, 1050.0), (8.0, 700.0));
        assert_eq!(at(1915.0, 100.0), (1712.0, 8.0));
    }

    #[test]
    fn the_keys_go_around_and_past_what_cannot_be_done() {
        let row = |able| (Shape::of(1.0, 1.0, 0.0), Act::New, able);
        let rows = [row(false), row(true), row(false), row(true)];
        assert_eq!(step(&rows, None, true), Some(1));
        assert_eq!(step(&rows, Some(1), true), Some(3));
        assert_eq!(step(&rows, Some(3), true), Some(1));
        assert_eq!(step(&rows, None, false), Some(3));
        assert_eq!(step(&rows, Some(1), false), Some(3));
        assert_eq!(step(&[row(false)], None, true), None);
    }
}
