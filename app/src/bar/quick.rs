//! The status pill's panel: in the sections the user has chosen and in that order, the wide tiles, each with how it is
//! under its name; the sliders of the sound, with the button of the volume mixer, and of the screens; the small tiles, in pages
//! when there are too many; and the foot, with the battery, the settings, and leaving. Which tiles there are, what each
//! does and where everything goes is `lumbak_core::quick`'s. What a tile has more to say or to choose is a subview, which takes
//! the place of all of it (`quick/subview.rs`).
//!
//! Like the pill's, it is a stack of pieces standing on the glass's foot. Each is painted once, when it comes: all that
//! is painted on it is in its [`Key`], so what says something else is another piece. What changes with use (how full a
//! slider is and its number, which row of a subview is the one, whether a tile is on, what is under the pointer) is moved or
//! faded by the compositor. Only the sound's sign and what a wide tile says are painted again, alone, when they are
//! others.
//!
//! The pencil in its foot puts it in the edit mode: the user's tiles, each with a cross that takes it away, and under them
//! those there are to add. Any of them is dragged to where it is wanted, and is wide or small by that. The sliders wait outside. What
//! it does to the settings is the loop's (`crate::quick::edit`): here a tile that is dragged only shows where it would go.
//!
//! A tile is one piece whatever its shape ([`Form`]): its box grows or shrinks, its sign and its name go from one place to the
//! other, and only the rest is another ([`Dress`]).
mod subview;
pub use subview::notes::beam;

pub use subview::mail::{self, Act};
use super::home::{along, chip, sign};
use super::*;
use crate::mixer::{ICON, Playing};
use crate::desk::{self, Does as OnDesk};
use super::start::{Pick, Touch};
use lumbak_compose::{Piece, Stand, Swing, leave_in};
use lumbak_core::blocks::Kind;
use lumbak_core::calc::Calc;
use lumbak_core::order;
use lumbak_core::quick::{self as rules, Asked, Change, Does, Mode, Place, Section, Sizes, State, Tile, What};
use lumbak_platform::status::{self, Battery, Network, NetworkKind};
use std::time::{Duration, Instant};

const WIDE: f32 = 360.0;
const EDGE: f32 = 18.0;
/// A slider's row, a screen's name over its slider, the mixer's button (and a row of a subview), and the foot.
const ROW: f32 = 40.0;
const NAMED: f32 = 18.0;
const LISTED: f32 = 34.0;
const FOOT: f32 = 32.0;
/// A slider's bar.
const THICK: f32 = 26.0;
/// An app's row in the mixer (its name over its slider), its bar, and where its slider's row starts in it.
const MIXED: f32 = 56.0;
const THIN: f32 = 20.0;
const UNDER: f32 = 16.0;
/// A wide tile; the box of a small one, and what it takes with its name under it.
const CARD: f32 = 56.0;
const BOX: f32 = 48.0;
const SMALL: f32 = 68.0;
/// Between two tiles, and between two sections.
const GAP: f32 = 8.0;
const APART: f32 = 14.0;
/// The dots of the pages: how high their row is, and how wide what answers for each.
const PAGES: f32 = 24.0;
const DOT: f32 = 6.0;
/// What answers for the arrow of a wide tile with a subview, at its end.
const OPENS: f32 = 36.0;
/// Where what a wide tile says starts, after its glyph.
const SAYS: f32 = 44.0;
/// What its arrow leaves free at its end: what it says goes under what answers for the arrow, not under the arrow.
const ENDS: f32 = 31.0;
/// What stands out a little from the glass.
const RAISED: Color = Color { A: 17, ..WHITE };
/// The cross on a tile in the edit mode, how far out of the tile's corner it is, and how far around it a click still counts.
const CROSS: f32 = 20.0;
const OUT: f32 = 5.0;
const ROUND: f32 = 3.0;
/// A sign that is not to stand out.
const PALE: Color = Color { A: 168, ..WHITE };
/// How much is seen of the box and of the sign of a tile there is to add; and the ground of a section with none.
const FAINT: f32 = 0.6;
const DIMMED: f32 = 0.66;
const HOLLOW: Color = Color { A: 10, ..WHITE };
/// How far over or under the tiles of a section one in the hand is still theirs.
const REACH: f32 = 20.0;
/// The mark of what opens something of Windows'.
const AWAY: &str = "\u{E8A7}";
/// And of what opens a subview, and of what can be added.
const INTO: &str = "\u{E76C}";
const PLUS: &str = "\u{E710}";
/// The mark of the volume mixer.
const APPS: &str = "\u{E9E9}";
/// After the button goes down on a slider, how long the fill takes to get there on its spring. Only
/// then can it be put under the pointer without a jump.
pub const REACHES: Duration = Duration::from_millis(250);

/// What the panel shows.
pub struct Quick<'a> {
    /// The sound's glyph and its volume of 100; none without an output.
    pub sound: Option<(char, u8)>,
    /// Where the sound can go: Windows' id, its name, and whether it goes there.
    pub outputs: &'a [(&'a str, &'a str, bool)],
    /// The apps that have a sound, for the mixer. None: it isn't known yet.
    pub apps: Option<&'a [Playing]>,
    /// The screens whose brightness can be set: Windows' id, its name, and it, of 100.
    pub screens: &'a [(&'a str, &'a str, u8)],
    /// What the PC has of what the tiles are about, and how it is.
    pub state: State,
    pub network: &'a Network,
    /// The names of the Bluetooth devices connected.
    pub devices: &'a [String],
    pub battery: Option<Battery>,
    /// The PC has been asked: before that there is no telling what it has.
    pub known: bool,
    /// Whether the foot offers the ways of leaving (asked for with its power button).
    pub leaving: bool,
}

/// How a tile is told, by where it is: among the wide ones, among the small, or among those there are to add.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    Wide,
    Small,
    More,
}

/// What the panel is made of, with all that is painted on each.
#[derive(PartialEq)]
enum Key {
    Tile(Tile, Form),
    /// Of a subview: what is behind the row that is the one (it moves to another when that one is chosen); and a row,
    /// by its id and its name.
    Mark(Tile),
    /// What is under some rows of a subview: whose, what is said over them, and whether they go to Windows' own.
    Card(Tile, &'static str, bool),
    Row(Tile, String, String),
    Volume,
    /// The mixer's button; and an app in it: its key, its name, and whether it has an icon.
    Mixer,
    App(String, String, bool),
    Name(String, String),
    Bright(String),
    /// The dots, so many.
    Pages(usize),
    /// In the edit mode: the cross of a tile, what is in the place of the tiles of a section with none, what is said over those there
    /// are to add, and their dots; and its foot.
    Cross(Tile),
    Empty(Section),
    Add,
    Shelves(usize),
    Hint,
    Done,
    Battery(char, u8),
    Pencil,
    Gear,
    Lock,
    Power,
    Cancel,
    Way(usize),
    /// The head of a subview: the way back, the sign and the name of its tile, and at its end a switch or a button; and what holds the
    /// rest of it.
    Back,
    Sign(Tile, String),
    Title(Tile, String),
    Switch(Tile),
    Aside(Tile),
    Body(Tile),
    /// What is in the mail's.
    Mail(mail::Bit),
}

impl Key {
    /// The tile it is, or is the cross of.
    fn tile(&self) -> Option<Tile> {
        if let Key::Tile(tile, _) | Key::Cross(tile) = self { Some(*tile) } else { None }
    }
}

/// What a piece holds that changes without a paint.
enum Inside {
    Nothing,
    Slider(Slider),
    /// What a row says, and whether it is the one.
    Row(Surface, bool),
    Tile(Box<Dress>),
    /// A button's colour, and its words over it.
    Button { _lit: Plate, _words: Surface },
    /// Over the dot of the page that shows, or the list of the mail that does.
    Dots(Plate),
    /// The card under some rows of a subview, as high as they are.
    Card(Plate),
    /// A line to write in.
    Line(mail::Line),
    /// A switch's colour and its knob, and whether it is on.
    Switch(Plate, Plate, bool),
    /// The button at the end of a subview's head, while what it asks for is being done.
    Spins,
}

/// All there is of a tile.
struct Dress {
    /// Its box; its colour over it, and whether it is on; and where they go, from where the tile is held.
    ground: Plate,
    lit: Plate,
    on: bool,
    own: Shape,
    /// Its sign, its name, and the rest, each with what it says; and where those first two go, here and in the head of its subview.
    words: [(Piece, String); 3],
    signs: [Shape; 2],
}

impl Dress {
    /// All of it goes to its place, or is there.
    fn settle(&self, swing: Option<Swing>) -> Result<()> {
        let places = [self.signs[0], self.signs[1], self.own];
        for ((word, _), at) in self.words.iter().zip(places) {
            if let Some(swing) = swing { word.go(at.x, -at.y, swing)? } else { word.hold(at.x, -at.y)? }
        }
        for plate in [&self.ground, &self.lit] {
            if let Some(swing) = swing { plate.go_as(self.own, swing)? } else { plate.put(self.own)? }
        }
        Ok(())
    }
}

struct Slider {
    spot: Spot,
    /// What it is of. The sound's changes with it (and mutes).
    sign: Surface,
    what: char,
    bar: Shape,
    fill: Plate,
    count: Digits,
    /// Where the number ends, and its top.
    right: f32,
    top: f32,
}

/// `bar` filled up to `part` of it, 0 to 1. Empty, it is still a dot: its round end.
pub(super) fn filled(bar: Shape, part: f32) -> Shape {
    Shape { w: bar.h + (bar.w - bar.h) * part, ..bar }
}

/// How far along `bar` that point is, 0 to 1; up from its foot, if it is higher than wide.
fn part(bar: Shape, x: f32, y: f32) -> f32 {
    if bar.h <= bar.w {
        return along(bar, x);
    }
    1.0 - ((y - bar.y - bar.w / 2.0) / (bar.h - bar.w)).clamp(0.0, 1.0)
}

impl Slider {
    /// It shows `part`, 0 to 1: at once, or on its way there.
    fn show(&self, part: f32, at_once: bool) -> Result<()> {
        let (to, said) = (filled(self.bar, part), format!("{:.0}%", part * 100.0));
        if at_once { self.fill.put(to)? } else { self.fill.go(to)? }
        self.count.show(&said)?;
        self.count.place(self.right - self.count.wide(&said), self.top)
    }
}

struct Part {
    key: Key,
    piece: Piece,
    inside: Inside,
    /// Where it is in the panel.
    at: Shape,
    /// Where it was last told to stand, up from the foot.
    up: f32,
    new: bool,
}

/// A slider with the button down on it.
#[derive(Clone, Copy)]
struct Held {
    spot: Spot,
    /// Where its bar is in the screen's window.
    bar: Shape,
    since: Instant,
}

/// A tile with the button down on it, in the edit mode.
struct Taken {
    tile: Tile,
    /// Where in the screen's window the button went down, and where the pointer is now. (Not in the panel, which grows meanwhile.)
    from: (f32, f32),
    at: (f32, f32),
    /// How far from the tile's corner that was, in px and of its size, 0 to 1.
    off: (f32, f32),
    grip: (f32, f32),
    moves: bool,
    /// The user's tiles that show, wide and small, as they were.
    was: [Vec<Tile>; 2],
    /// In which of the two it was, and its place there; and the same if it were let go now. None: among those there are to add.
    home: Option<(usize, usize)>,
    to: Option<(usize, usize)>,
}

impl Taken {
    /// The user's tiles as they would be if it were let go now.
    fn lists(&self) -> [Vec<Tile>; 2] {
        let mut now = self.was.clone();
        if let Some((of, n)) = self.to {
            now.iter_mut().for_each(|all| all.retain(|tile| *tile != self.tile));
            let n = n.min(now[of].len());
            now[of].insert(n, self.tile);
        }
        now
    }
}

/// The panel: its pieces as last shown, standing on the status pill's foot.
pub(super) struct Pieces {
    pub stand: Stand,
    /// What a click can land on, as laid.
    pub spots: Vec<(Shape, Spot)>,
    parts: Vec<Part>,
    size: (f32, f32),
    held: Option<Held>,
    /// Over what is under the pointer.
    light: Plate,
    hot: Option<Spot>,
    /// The tile whose subview is open, and the one it was the last time the panel was laid. It lasts as long as the panel is open, as
    /// the page of the small ones does.
    view: Option<Tile>,
    viewed: Option<Tile>,
    /// When what shows took the place of another.
    came: Option<Instant>,
    body: Option<subview::Body>,
    mail: mail::Desk,
    /// What can be clicked in its head.
    heads: Vec<(Shape, Spot)>,
    /// It is to open where the volume of each app is; and a widget is telling its lines in it.
    to_apps: bool,
    telling: bool,
    /// What is in the calculator, which stays there while lumbak runs.
    calc: Calc,
    /// The edit mode is on; the page of the tiles there are to add, and the one that showed the last time the panel was laid.
    editing: bool,
    shelf: usize,
    racked: usize,
    taken: Option<Taken>,
    /// In it, the tiles that show, wide and small, and every place.
    mine: [Vec<Tile>; 2],
    cells: Vec<(What, Place)>,
    page: usize,
    /// The page that showed the last time it was told.
    shown: usize,
    /// In a trial: as if there were only so much room, in px at 100 %.
    low: Option<f32>,
    /// How the names under the small tiles are written, and the mark of those that open something.
    small: Text,
    mark: Text,
}

impl Pieces {
    pub fn new(painter: &Painter, scale: f32, [small, mark]: [Text; 2]) -> Result<Self> {
        let (stand, nowhere) = (Stand::new(painter, (WIDE * scale).round())?, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 });
        let light = Plate::new(painter, nowhere, Color { A: 22, ..WHITE })?;
        light.visual().SetOpacity(0.0)?;
        stand.visual().Children()?.InsertAtTop(light.visual())?;
        Ok(Pieces { stand, spots: Vec::new(), parts: Vec::new(), size: (1.0, 1.0), held: None, light, hot: None, view: None, viewed: None, came: None, body: None, mail: mail::Desk::default(), heads: Vec::new(), to_apps: false, telling: false, calc: Calc::default(), editing: false, shelf: 0, racked: 0, taken: None, mine: Default::default(), cells: Vec::new(), page: 0, shown: 0, low: None, small, mark })
    }

    /// A subview has just been opened, and what is in it is still to be seen: whatever is told of it now is there from the start.
    fn unseen(&self) -> bool {
        self.view.is_some() && self.came.is_some_and(|at| at.elapsed().as_millis() < subview::GOES.into())
    }

    /// The panel is going: nothing in it is held or under the pointer any more, and it will open as it is.
    pub fn let_all_go(&mut self) -> Result<()> {
        if self.view == Some(Tile::Notes) {
            crate::desk::leave();
        }
        (self.held, self.view, self.to_apps, self.page, self.shown) = (None, None, false, 0, 0);
        (self.editing, self.shelf, self.racked, self.taken) = (false, 0, 0, None);
        self.mail.shut();
        self.point(None)
    }

    /// Where the light goes for `spot`: the spots count from the panel's top, and it from its foot.
    fn lit(&self, spot: Spot) -> Option<Shape> {
        self.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| Shape { y: at.y - self.size.1, ..*at })
    }

    /// The pointer is on `spot`, or on none: the light goes there. (A slider shows by itself that it
    /// follows the pointer.)
    pub fn point(&mut self, spot: Option<Spot>) -> Result<()> {
        let spot = spot.filter(|s| self.held.is_none() && !matches!(s, Spot::Volume | Spot::Bright(_) | Spot::App(_) | Spot::Desk(OnDesk::Text | OnDesk::Search | OnDesk::Name)));
        if spot == self.hot {
            return Ok(());
        }
        if let Some(at) = spot.and_then(|s| self.lit(s)) {
            // (It was out: it appears there.)
            if self.hot.is_some() { self.light.go(at)? } else { self.light.put(at)? }
        }
        if spot.is_some() != self.hot.is_some() {
            self.light.fade(if spot.is_some() { 1.0 } else { 0.0 })?;
        }
        self.hot = spot;
        Ok(())
    }

    /// The light is over all there is, whatever has come since.
    pub(super) fn light_over(&self) -> Result<()> {
        let all = self.stand.visual().Children()?;
        all.Remove(self.light.visual())?;
        all.InsertAtTop(self.light.visual())
    }

    /// That tile is over the rest, and the light over all.
    fn raise(&self, tile: Tile) -> Result<()> {
        if let Some(part) = subview::tile(&self.parts, Some(tile)) {
            let all = self.stand.visual().Children()?;
            all.Remove(part.piece.surface.visual())?;
            all.InsertAtTop(part.piece.surface.visual())?;
        }
        self.light_over()
    }

    /// How the sign of a cross is written.
    pub fn cross(&self) -> Text {
        self.mark.tinted(Color { A: 255, R: 24, G: 24, B: 24 })
    }

    fn slider(&self, spot: Spot) -> Option<&Slider> {
        slider_of(&self.parts, spot).or_else(|| self.body.as_ref().and_then(|body| slider_of(body.parts(), spot)))
    }
}

/// Where a slider's row goes, and how wide it is; how far down in it its bar is, and how thick, px at 100 %. `shows`: it is seen, and
/// goes where it goes on its way.
#[derive(Clone, Copy)]
struct Line {
    x: f32,
    y: f32,
    wide: f32,
    bar: (f32, f32),
    shows: bool,
}

/// The mixer's sliders in a block of the Start menu, and what a click on them can land on, from the block's top.
pub(super) struct Sliders {
    pub stand: Stand,
    parts: Vec<Part>,
    pub spots: Vec<(Shape, Spot)>,
}

impl Sliders {
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        Ok(Sliders { stand: Stand::new(painter, wide)?, parts: Vec::new(), spots: Vec::new() })
    }

    /// The slider held goes to `part` of its way.
    pub fn show(&self, spot: Spot, part: f32, at_once: bool) -> Result<()> {
        slider_of(&self.parts, spot).map_or(Ok(()), |slider| slider.show(part, at_once))
    }
}

fn slider_of(parts: &[Part], spot: Spot) -> Option<&Slider> {
    parts.iter().find_map(|p| match &p.inside {
        Inside::Slider(slider) if slider.spot == spot => Some(slider),
        _ => None,
    })
}

/// The panel being laid out again: the pieces there were, and those there are now.
struct Laying<'a> {
    stand: &'a Stand,
    old: Vec<Part>,
    parts: Vec<Part>,
    /// Signs and words that gave their place to others.
    signs: Vec<Surface>,
    spots: Vec<(Shape, Spot)>,
}

impl Laying<'_> {
    /// The piece `key` at that place: the one there was, or a new one, painted now and never again.
    fn piece(&mut self, key: Key, at: Shape, draw: impl FnOnce(&Context) -> Result<()>) -> Result<&mut Part> {
        let part = match self.old.iter().position(|p| p.key == key) {
            Some(i) => Part { at, new: false, ..self.old.swap_remove(i) },
            None => {
                let piece = self.stand.piece(at.w as u32, at.h as u32)?;
                piece.surface.paint(draw)?;
                Part { key, piece, inside: Inside::Nothing, at, up: 0.0, new: true }
            }
        };
        let n = self.parts.len();
        self.parts.push(part);
        Ok(&mut self.parts[n])
    }
}

/// The panel as it is laid out again, for `Bar::quick_settle`: the pieces that go, those there are, and what gave its place to others; what can
/// be clicked; how high it is, without the month and with it; and how far to a side the small tiles and those there are to add have turned.
struct Told {
    old: Vec<Part>,
    parts: Vec<Part>,
    signs: Vec<Surface>,
    spots: Vec<(Shape, Spot)>,
    own: f32,
    high: f32,
    turned: f32,
    racked: f32,
    /// The foot has something else than the battery.
    busy: bool,
}

/// A tile's glyph and its name, for the panel and for the settings window.
pub(super) fn told(tile: Tile) -> (&'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match tile {
        Tile::Network => ("\u{E701}", say("Network", "Red")),
        Tile::Bluetooth => ("\u{E702}", "Bluetooth"),
        Tile::Sound => ("\u{E767}", say("Sound", "Sonido")),
        Tile::Power => ("\u{E945}", say("Power", "Energía")),
        Tile::Quiet => ("\u{E708}", say("Quiet", "No molestar")),
        Tile::Dark => ("\u{E793}", say("Dark", "Oscuro")),
        Tile::Awake => ("\u{EC32}", say("Keep awake", "Sin reposo")),
        Tile::Night => ("\u{F08C}", say("Night light", "Luz nocturna")),
        Tile::Saver => ("\u{EC0A}", say("Saver", "Ahorro")),
        Tile::Airplane => ("\u{E709}", say("Airplane", "Avión")),
        Tile::Hotspot => ("\u{E88A}", say("Hotspot", "Zona Wi-Fi")),
        Tile::Snip => ("\u{E7A8}", say("Screenshot", "Captura")),
        Tile::Picker => ("\u{EF3C}", say("Pick colour", "Color")),
        Tile::Cast => ("\u{E703}", say("Cast", "Transmitir")),
        Tile::Project => ("\u{E7F4}", say("Project", "Proyectar")),
        Tile::Access => ("\u{E776}", say("Accessibility", "Accesibilidad")),
        Tile::Captions => ("\u{E7F0}", say("Captions", "Subtítulos")),
        Tile::Sharing => ("\u{E72D}", say("Sharing", "Compartir")),
        Tile::Settings => ("\u{E713}", say("Settings", "Configuración")),
        // (As the widget they are of.)
        Tile::Load | Tile::Ai | Tile::Devices => tile.widget().map_or(("", ""), |widget| {
            let (glyph, name, _) = sheet::widgets::told(widget);
            (glyph, name)
        }),
        Tile::Mail => ("\u{E715}", say("Mail", "Correo")),
        Tile::Calc => ("\u{E8EF}", say("Calculator", "Calculadora")),
        Tile::Notes => ("\u{E70B}", say("Notes", "Notas")),
    }
}

pub(super) fn mode(mode: Mode) -> &'static str {
    let say = crate::say::<&'static str>;
    match mode {
        Mode::Efficiency => say("Efficiency", "Eficiencia"),
        Mode::Balanced => say("Balanced", "Equilibrado"),
        Mode::Performance => say("Performance", "Rendimiento"),
    }
}

/// What a tile says: its glyph, its name, and how things are, which a small one has no room for.
fn says(tile: Tile, q: &Quick) -> (String, String, String) {
    let (glyph, name) = told(tile);
    let say = |english: &str, spanish: &str| crate::say(english, spanish).to_string();
    let (off, on) = (say("Off", "Desactivado"), say("On", "Activado"));
    let wifi = matches!(q.network.kind, NetworkKind::Wifi { .. });
    match tile {
        // (With a radio the tile is of the Wi-Fi, whatever else is plugged in.)
        Tile::Network => match q.state.wifi {
            Some(true) if wifi => (status::network_glyph(q.network).into(), "Wi-Fi".into(), q.network.name.clone()),
            Some(true) => (glyph.into(), "Wi-Fi".into(), on),
            Some(false) => (glyph.into(), "Wi-Fi".into(), off),
            None if q.network.name.is_empty() => (status::network_glyph(q.network).into(), name.into(), say("Offline", "Sin conexión")),
            None => (status::network_glyph(q.network).into(), name.into(), q.network.name.clone()),
        },
        Tile::Bluetooth => (glyph.into(), name.into(), match (q.state.bluetooth, q.devices) {
            (Some(false), _) => off,
            (_, []) => on,
            (_, [one]) => one.clone(),
            (_, many) => format!("{} {}", many.len(), crate::say("devices", "dispositivos")),
        }),
        // (Windows says after it, in brackets, whose it is: its subview has it whole.)
        Tile::Sound => (glyph.into(), name.into(), q.outputs.iter().find(|o| o.2).map(|o| o.1.split(" (").next().unwrap_or(o.1).to_string()).unwrap_or_default()),
        Tile::Power => (glyph.into(), name.into(), q.state.mode.map_or_else(|| say("Settings", "Configuración"), |is| mode(is).into())),
        _ => (glyph.into(), name.into(), q.state.on(tile).map_or_else(String::new, |is| if is { on } else { off })),
    }
}

/// What the foot of the edit mode says; and a section with no tile, in it.
fn hint() -> &'static str {
    crate::say("Drag to move or resize", "Arrastra para mover o cambiar tamaño")
}

fn hollow(section: Section) -> &'static str {
    if section == Section::Wide { crate::say("Drag a button here to make it wide", "Arrastra aquí un botón para hacerlo ancho") } else { crate::say("Drag a button here to make it small", "Arrastra aquí un botón para hacerlo pequeño") }
}

fn called(playing: &Playing) -> &str {
    if playing.app.app.is_empty() { crate::say("System sounds", "Sonidos del sistema") } else { &playing.app.name }
}

impl Bar {
    pub(super) fn quick_size(&self) -> (f32, f32) {
        self.quick.size
    }

    /// Whether the volume mixer shows, or could with a click, for it to come whole; or the big player: only then are the apps' sounds followed.
    pub fn mixing(&self) -> bool {
        self.open == Some(Panel::Quick) || self.has_block(Kind::Mixer) || self.playing()
    }

    /// And that page of the small ones shows. (One that isn't there is the last there is.)
    pub fn quick_page(&mut self, page: usize) {
        self.quick.page = page;
    }

    /// The edit mode is on, or off, the next time the panel is told how things are. (A tile in the hand goes back.)
    pub fn quick_edit(&mut self, on: bool) {
        (self.quick.view, self.quick.shelf, self.quick.taken) = (None, 0, None);
        self.quick.editing = on;
    }

    pub fn editing(&self) -> bool {
        self.open == Some(Panel::Quick) && self.quick.editing
    }

    /// And that page of the tiles there are to add shows.
    pub fn quick_shelf(&mut self, page: usize) {
        self.quick.shelf = page;
    }

    /// The button came up with a tile in the hand: what that does to the user's. One there is to add that was only pressed is added.
    pub fn tile_dropped(&mut self) -> Option<Change> {
        let taken = self.quick.taken.take()?;
        let tile = taken.tile;
        Some(match taken.to {
            Some((of, _)) => Change::Put(tile, of == 0, std::mem::take(&mut taken.lists()[of])),
            None if taken.moves => Change::Away(tile),
            None => Change::Add(tile, tile.goes_wide(&self.chosen.quick_sections)),
        })
    }

    /// The button is down on that tile, with the pointer there in the screen's window.
    fn take_tile(&mut self, tile: Tile, (x, y): (f32, f32)) {
        let (panel, was) = (self.panel_at(Panel::Quick), self.quick.mine.clone());
        let home = was.iter().enumerate().find_map(|(of, all)| Some((of, all.iter().position(|one| *one == tile)?)));
        self.quick.taken = subview::tile(&self.quick.parts, Some(tile)).map(|p| {
            let off = (x - panel.x - p.at.x, y - panel.y - p.at.y);
            Taken { tile, from: (x, y), at: (x, y), off, grip: (off.0 / p.at.w, off.1 / p.at.h), moves: false, was, home, to: home }
        });
    }

    /// The pointer is there: the tile in the hand goes along, once it has gone far enough not to be a click, and the rest make
    /// room for it where it would go. Far from both sections it would go back to where it was.
    // ponytail: only among those of the page that shows. Turning it with one in the hand if that is missed.
    fn drag_tile(&mut self, (x, y): (f32, f32)) -> Result<()> {
        let (far, reach, panel) = (self.px(order::TRAVEL), self.px(REACH), self.panel_at(Panel::Quick));
        let Some(taken) = &mut self.quick.taken else { return Ok(()) };
        if !taken.moves {
            if (x - taken.from.0).hypot(y - taken.from.1) < far {
                return Ok(());
            }
            taken.moves = true;
            let tile = taken.tile;
            self.quick.raise(tile)?;
        }
        let Some(taken) = &mut self.quick.taken else { return Ok(()) };
        taken.at = (x, y);
        let places = self.quick.cells.iter().filter_map(|(what, at)| match what {
            What::Wide(n) => Some(((0, *n), *at)),
            What::Small(n) => Some(((1, *n), *at)),
            What::Empty(of) => Some(((usize::from(*of == Section::Small), 0), *at)),
            _ => None,
        });
        let within = (panel.x - reach..panel.x + panel.w + reach).contains(&x);
        taken.to = rules::nearest(places, (x - panel.x, y - panel.y), reach).filter(|_| within).or(taken.home);
        Ok(())
    }

    /// For a trial: the panel is laid as on a screen with only so much room.
    pub fn quick_low(&mut self, room: Option<f32>) {
        self.quick.low = room;
    }

    /// The wheel turned there: the small tiles of the status pill's panel go to another page, or those there are to add if it
    /// is over them. False if there is none that way.
    pub fn quick_turns(&mut self, (x, y): (f32, f32), notches: f32) -> bool {
        let more = match self.hit(x, y) {
            Some(Hit::Quick(Spot::Add(_) | Spot::Shelf(_), _)) => true,
            Some(Hit::System | Hit::Quick(Spot::Tile(_) | Spot::Page(_) | Spot::Hold(_) | Spot::Away(_), _)) => false,
            _ => return false,
        };
        let now = if more { self.quick.shelf } else { self.quick.page };
        let Some(to) = (if notches < 0.0 { Some(now + 1) } else { now.checked_sub(1) }) else { return false };
        let spot = if more { Spot::Shelf(to) } else { Spot::Page(to) };
        if self.open != Some(Panel::Quick) || self.on_row((x, y)) || !self.quick.spots.iter().any(|(_, s)| *s == spot) {
            return false;
        }
        if more { self.quick.shelf = to } else { self.quick.page = to }
        true
    }

    /// A slider, which goes to so many of 100 unless it is held: then it is already where the pointer is. (Its row starts so far down in
    /// its piece, with what is said `over` it.)
    fn slider(&self, painter: &Painter, laying: &mut Laying, key: Key, at: Line, (what, spot, percent): (char, Spot, u8), over: &dyn Fn(&Context) -> Result<()>) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (soft, accent, face, glyph) = (if self.flat() { 0.0 } else { 1.0 }, self.lit(false), &self.face, &self.glyph);
        let (inner, (down, thick)) = (at.wide, at.bar);
        let bar = Shape { x: px(34.0), y: px(down + (ROW - thick) / 2.0), w: inner - px(34.0 + 44.0), h: px(thick), r: px(thick / 2.0) * soft };
        laying.spots.push((Shape { x: at.x + bar.x, y: at.y + bar.y, ..bar }, spot));
        let written = || -> Result<Surface> {
            let surface = Surface::new(painter, px(34.0) as u32, px(32.0) as u32)?;
            surface.paint(|dc| sign(dc, glyph, scale, 0.0, 0.0, what.encode_utf8(&mut [0; 4])).map(drop))?;
            surface.place(-px(6.0), px(down + 4.0))?;
            Ok(surface)
        };
        let part = laying.piece(key, Shape { x: at.x, y: at.y, w: inner, h: px(down + ROW), r: 0.0 }, |dc| {
            over(dc)?;
            fill(dc, bar, Color { A: 31, ..WHITE })
        })?;
        if part.new {
            let (fill, count, sign) = (Plate::new(painter, bar, accent)?, Digits::new(painter, face, "0123456789%", 4)?, written()?);
            let inside = part.piece.surface.visual().Children()?;
            inside.InsertAtTop(sign.visual())?;
            inside.InsertAtTop(fill.visual())?;
            inside.InsertAtTop(count.visual())?;
            let top = px(down) + ((px(ROW) - count.high()) / 2.0).round();
            part.inside = Inside::Slider(Slider { spot, sign, what, bar, fill, count, right: inner, top });
        }
        let (Inside::Slider(slider), inside) = (&mut part.inside, part.piece.surface.visual()) else { return Ok(()) };
        slider.spot = spot;
        let mut gone = None;
        if slider.what != what {
            let new = written()?;
            inside.Children()?.InsertAtTop(new.visual())?;
            new.enter(0.0, 0.0)?;
            slider.what = what;
            let old = std::mem::replace(&mut slider.sign, new);
            old.leave()?;
            gone = Some(old);
        }
        if self.quick.held.is_none_or(|held| held.spot != spot) {
            slider.show(percent as f32 / 100.0, part.new || !at.shows)?;
        }
        laying.signs.extend(gone);
        Ok(())
    }

    /// An app of the mixer: its name over how loud it is, and its sign, which mutes it.
    fn app_slider(&self, painter: &Painter, laying: &mut Laying, playing: &Playing, at: Line) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (dim, glyph, name) = (&self.dim, &self.glyph, called(playing));
        let (app, percent) = (&playing.app, (playing.sound.level * 100.0).round() as u8);
        let sign = status::sound_glyph(&status::Sound { volume: playing.sound.level, muted: playing.sound.muted });
        self.slider(painter, laying, Key::App(app.app.clone(), name.to_string(), app.icon.is_some()), Line { bar: (UNDER, THIN), ..at }, (sign, Spot::App(playing.id), percent), &|dc| {
            // Its icon over the middle of its sign, and its name where its bar starts.
            let (side, high) = (px(ICON), dim.measure(name)?.1);
            let (x, y) = (px(11.0) - (side / 2.0).round(), px(2.0));
            if app.app.is_empty() {
                let (w, h) = glyph.measure("\u{E770}")?;
                glyph.draw(dc, "\u{E770}", x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round(), f32::MAX)?;
            } else {
                self.app_icon(dc, app.icon.as_ref(), &app.app, (x, y), side)?;
            }
            dim.draw(dc, name, px(34.0), y + ((side - high) / 2.0).round(), at.wide - px(34.0))
        })?;
        laying.spots.push((Shape { x: at.x - px(6.0), y: at.y + px(UNDER + 4.0), w: px(34.0), h: px(32.0), r: px(16.0) }, Spot::Hush(playing.id)));
        Ok(())
    }

    /// A block of the Start menu, so wide, has a slider for each of those apps, as the mixer has. How high that is.
    pub(super) fn mix_block(&mut self, painter: &Painter, held: &mut Sliders, wide: f32, apps: Option<&[Playing]>) -> Result<f32> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let shows = !held.parts.is_empty();
        let mut laying = Laying { stand: &held.stand, old: std::mem::take(&mut held.parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let line = |laying: &mut Laying, text: &Text, what: &str, y: f32| {
            let high = text.measure(what)?.1.ceil();
            laying.piece(Key::Name(String::new(), what.into()), Shape { x: 0.0, y, w: wide, h: high, r: 0.0 }, |dc| text.draw(dc, what, 0.0, 0.0, wide)).map(|_| ())
        };
        line(&mut laying, &self.face, crate::say("Volume mixer", "Mezclador de volumen"), 0.0)?;
        let mut y = px(28.0);
        for playing in apps.unwrap_or_default() {
            self.app_slider(painter, &mut laying, playing, Line { x: 0.0, y, wide, bar: (UNDER, THIN), shows })?;
            y += px(MIXED);
        }
        if apps.is_some_and(<[_]>::is_empty) {
            line(&mut laying, &self.dim, crate::say("No app is playing sound", "Ninguna aplicación está sonando"), y)?;
            y += px(MIXED);
        }
        let Laying { old, parts, signs, spots, .. } = laying;
        for p in &parts {
            if p.new { p.piece.put(p.at.x, -p.at.y)? } else { p.piece.go(p.at.x, -p.at.y, Swing::alone())? }
            if p.new && shows {
                p.piece.surface.enter(0.0, px(8.0))?;
            }
        }
        (held.parts, held.spots) = (parts, spots);
        // (One that is gone can't be held.)
        self.quick.held = self.quick.held.filter(|h| !matches!(h.spot, Spot::App(_)) || held.spots.iter().any(|s| s.1 == h.spot));
        for p in old {
            p.piece.surface.leave()?;
            self.bin(p);
        }
        signs.into_iter().for_each(|sign| self.bin(sign));
        Ok(y)
    }

    /// The panel shows this. Open, what is new comes in, what is gone fades out, and the rest slide as
    /// the glass takes the new height, on the glass's own springs.
    pub fn quick(&mut self, painter: &Painter, q: &Quick) -> Result<()> {
        // (One this PC no longer has what it is about of is left.)
        self.quick.view = self.quick.view.filter(|tile| !self.quick.editing && q.state.views(*tile));
        if self.quick.view != Some(Tile::Mail) {
            self.quick.mail.shut();
        }
        if let Some(tile) = self.quick.view {
            return self.subview(painter, q, tile);
        }
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (edge, wide) = (px(EDGE), px(WIDE));
        let inner = wide - 2.0 * edge;
        let (face, dim, glyph) = (&self.face, &self.dim, &self.glyph);
        // (On a flat bar every corner is square.)
        let soft = if self.flat() { 0.0 } else { 1.0 };
        // Closed, nobody sees it: everything is in its place at once.
        let shows = self.open == Some(Panel::Quick);

        // What there is, and where it all goes.
        let chosen = &self.chosen.quick_sections;
        let edits = chosen.contains(&Section::Wide) || chosen.contains(&Section::Small);
        let editing = self.quick.editing && edits;
        // (In the edit mode only the tiles; and the foot, for the way out.)
        let sections: Vec<Section> = if editing { chosen.iter().copied().filter(|s| matches!(s, Section::Wide | Section::Small)).chain([Section::Foot]).collect() } else { chosen.clone() };
        let mut mine = [&self.chosen.quick_wide, &self.chosen.quick_small].map(|all| q.state.there(all));
        // One in the hand has its place among the rest. (If they are others by now, it is let go.)
        _ = self.quick.taken.take_if(|taken| !editing || taken.was != mine);
        let mut more = if editing { q.state.spare(chosen, &self.chosen.quick_wide, &self.chosen.quick_small) } else { Vec::new() };
        let mut many = [mine[0].len(), mine[1].len(), more.len()];
        if let Some(taken) = &self.quick.taken {
            mine = taken.lists();
            more.retain(|tile| !mine.iter().any(|all| all.contains(tile)));
            // (What it leaves is as long as it was until it is let go: shorter, all would go from under the pointer.)
            for (many, now) in many.iter_mut().zip([&mine[0], &mine[1]]) {
                *many = if now.is_empty() { 0 } else { now.len().max(*many) };
            }
        }
        let hand = self.quick.taken.as_ref().filter(|taken| taken.moves).map(|taken| (taken.tile, taken.off, taken.grip));
        // In it a tile is as big as one of its kind (one alone in its row is as two), and held by the same point of it, whatever its
        // shape. `by`: how far that leaves its corner from where it was held. (Where it is goes by the panel: `quick_settle`.)
        let placed = |tile: Tile, at: Shape, across: usize| match hand {
            Some((of, off, grip)) if of == tile => {
                let w = ((inner + px(GAP)) / across as f32).round() - px(GAP);
                (Shape { x: 0.0, y: 0.0, w, ..at }, ((off.0 - grip.0 * w).round(), (off.1 - grip.1 * at.h).round()))
            }
            _ => (at, (0.0, 0.0)),
        };
        let [cards, small] = &mine;
        // (Screens are told apart by name when there are several.)
        let named = q.screens.len() > 1;
        let sliders: Vec<bool> = q.sound.iter().map(|_| false).chain(q.screens.iter().map(|_| named)).collect();
        let sizes = Sizes { panel: wide, edge, gap: px(GAP), apart: px(APART), wide: px(CARD), name: px(NAMED), slider: px(ROW), mixer: px(LISTED), small: px(SMALL), pages: px(PAGES), foot: px(FOOT) };
        let room = self.quick.low.map_or(f32::MAX, px).min(self.tallest());
        let asked = Asked {
            sections: &sections,
            wide: many[0],
            sliders: &sliders,
            mixer: q.sound.is_some() && !editing,
            small: many[1],
            page: self.quick.page,
            edits: editing,
            more: many[2],
            shelf: self.quick.shelf,
            most: room,
        };
        // (With the clock in the pill, the month is under it all.)
        // (How high they are at the least, and by themselves.)
        let own = |sections: &[Section]| [0.0, f32::MAX].map(|most| rules::lay(&sizes, &Asked { sections, most, ..asked }).high).into();
        // (In a screen too low for both the small tiles make room for it.)
        let short: Vec<Section> = sections.iter().copied().filter(|section| *section != Section::Small || editing).collect();
        let without = self.joint.fits([own(&sections), own(&short)], (self.month_rest(), room), shows, px);
        let (month, left) = self.month_under();
        let asked = if without && month > 0.0 && (self.screen.hangs() || !self.joint.folded()) { Asked { sections: &short, ..asked } } else { asked };
        let laid = rules::lay(&sizes, &Asked { most: room - left, ..asked });
        // The small ones of another page come from its side.
        let turned = if self.quick.parts.iter().any(|p| matches!(&p.key, Key::Tile(tile, Form::Small) if small.iter().skip(laid.page * laid.each).take(laid.each).any(|t| t == tile))) { 0.0 } else { laid.page as f32 - self.quick.shown as f32 };
        let turned = turned.clamp(-1.0, 1.0) * px(24.0);
        let racked = (laid.shelf as f32 - self.quick.racked as f32).clamp(-1.0, 1.0) * px(24.0);
        (self.quick.page, self.quick.shown) = (laid.page, laid.page);
        (self.quick.editing, self.quick.shelf, self.quick.racked) = (editing, laid.shelf, laid.shelf);

        let mut laying = Laying { stand: &self.quick.stand, old: std::mem::take(&mut self.quick.parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let shape = |at: Place, r: f32| Shape { x: at.x, y: at.y, w: at.w, h: at.h, r: px(r) * soft };

        let thick = |y: f32| Line { x: edge, y, wide: inner, bar: (0.0, THICK), shows };
        // A button with a glyph, and a word in a raised pill (it answers where the next one goes).
        let button = |laying: &mut Laying, key: Key, x: f32, y: f32, what: &str, spot: Spot| -> Result<()> {
            let at = Shape { x, y, w: px(34.0), h: px(32.0), r: px(16.0) };
            laying.spots.push((at, spot));
            laying.piece(key, at, |dc| sign(dc, glyph, scale, 0.0, 0.0, what).map(drop)).map(drop)
        };
        let word = |laying: &mut Laying, key: Key, x: f32, y: f32, what: &str, spot: Spot| -> Result<f32> {
            let at = Shape { x, y, w: face.measure(what)?.0 + px(26.0), h: px(32.0), r: px(16.0) };
            laying.spots.push((at, spot));
            laying.piece(key, at, |dc| chip(dc, face, scale, soft, 0.0, 0.0, what).map(drop))?;
            Ok(x + at.w + px(8.0))
        };
        // The cross at a tile's corner: dark on light, on whatever the tile is.
        let cross = |laying: &mut Laying, one: Tile, tile: Shape| -> Result<()> {
            let at = Shape { x: tile.x - px(OUT), y: tile.y - px(OUT), w: px(CROSS), h: px(CROSS), r: px(CROSS / 2.0) * soft };
            let round = px(ROUND);
            laying.spots.push((Shape { x: at.x - round, y: at.y - round, w: at.w + 2.0 * round, h: at.h + 2.0 * round, r: (at.w / 2.0 + round) * soft }, Spot::Away(one)));
            laying.piece(Key::Cross(one), at, |dc| {
                let mark = self.quick.cross();
                let (w, h) = mark.measure("\u{E711}")?;
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 235, ..WHITE })?;
                mark.draw(dc, "\u{E711}", ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
            })?;
            Ok(())
        };

        // (One in the hand is there even if its place is in a page that doesn't show.)
        let of = |what: What| match what {
            What::Wide(n) => cards.get(n).copied(),
            What::Small(n) => small.get(n).copied(),
            What::More(n) => more.get(n).copied(),
            _ => None,
        };
        let whats = (0..cards.len()).map(What::Wide).chain((0..small.len()).map(What::Small)).chain((0..more.len()).map(What::More));
        let away = hand.filter(|(tile, ..)| !laid.places.iter().any(|(what, _)| of(*what) == Some(*tile)));
        let away = whats.into_iter().find(|what| away.is_some_and(|(tile, ..)| of(*what) == Some(tile)));
        let away = away.map(|what| (what, Place { x: 0.0, y: 0.0, w: 0.0, h: if matches!(what, What::Wide(_)) { sizes.wide } else { sizes.small } }));
        for (what, at) in laid.places.iter().copied().chain(away) {
            let held = hand.is_some_and(|(tile, ..)| of(what) == Some(tile));
            match what {
                What::Wide(_) | What::Small(_) | What::More(_) if of(what).is_none() => {} // (the room it has left)
                What::Wide(n) => {
                    let one = cards[n];
                    let (at, by) = placed(one, shape(at, 16.0), rules::WIDE);
                    self.tile_as(painter, &mut laying, q, (one, Form::Wide), at, by)?;
                    if !held {
                        laying.spots.push((at, if editing { Spot::Hold(one) } else { Spot::Tile(one) }));
                        if editing {
                            cross(&mut laying, one, at)?;
                        } else if q.state.views(one) {
                            // (Over the tile, at its end.)
                            let side = Shape { x: at.x + at.w - px(OPENS + 4.0), y: at.y + px(4.0), w: px(OPENS), h: at.h - px(8.0), r: px(12.0) * soft };
                            laying.spots.push((side, Spot::View(one)));
                        }
                    }
                }
                What::Name(n) => {
                    let Some(&(id, name, _)) = n.checked_sub(q.sound.iter().len()).and_then(|n| q.screens.get(n)) else { continue };
                    // (It starts where the sun under it does.)
                    let sun = edge - px(6.0) + ((px(34.0) - glyph.measure("\u{E706}")?.0) / 2.0).round();
                    let at = Shape { x: sun, y: at.y, w: edge + inner - sun, h: px(NAMED + 2.0), r: 0.0 };
                    laying.piece(Key::Name(id.into(), name.into()), at, |dc| dim.draw(dc, name, 0.0, 0.0, at.w))?;
                }
                What::Slider(n) => match (q.sound, n.checked_sub(q.sound.iter().len())) {
                    (Some((what, level)), None) => {
                        self.slider(painter, &mut laying, Key::Volume, thick(at.y), (what, Spot::Volume, level), &|_| Ok(()))?;
                        laying.spots.push((Shape { x: edge - px(6.0), y: at.y + px(4.0), w: px(34.0), h: px(32.0), r: px(16.0) }, Spot::Mute));
                    }
                    (_, Some(n)) => {
                        if let Some(&(id, _, percent)) = q.screens.get(n) {
                            self.slider(painter, &mut laying, Key::Bright(id.into()), thick(at.y), ('\u{E706}', Spot::Bright(n), percent), &|_| Ok(()))?;
                        }
                    }
                    (None, None) => {}
                },
                // A button as long as the panel, which says what it opens: an arrow by itself went unseen.
                What::Mixer => {
                    let at = shape(at, 12.0);
                    laying.spots.push((at, Spot::Mixer));
                    laying.piece(Key::Mixer, at, |dc| {
                        fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                        let mark = &self.quick.mark;
                        let ((w, h), (aw, ah)) = (glyph.measure(APPS)?, mark.measure(INTO)?);
                        glyph.draw(dc, APPS, (px(17.0) - w / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)?;
                        mark.draw(dc, INTO, at.w - px(15.0) - aw, ((at.h - ah) / 2.0).round(), f32::MAX)?;
                        let says = subview::each();
                        face.draw(dc, says, px(34.0), ((at.h - face.measure(says)?.1) / 2.0).round(), at.w - px(34.0 + ENDS))
                    })?;
                }
                // One of the small, or of those there are to add.
                What::Small(n) | What::More(n) => {
                    let mine = matches!(what, What::Small(_));
                    let (one, form) = if mine { (small[n], Form::Small) } else { (more[n], Form::More) };
                    let (at, by) = placed(one, shape(at, 16.0), rules::SMALL);
                    self.tile_as(painter, &mut laying, q, (one, form), at, by)?;
                    if held {
                        continue;
                    }
                    let spot = match q.state.does(one) {
                        _ if !mine => Spot::Add(one),
                        _ if editing => Spot::Hold(one),
                        // (It has no room for an arrow: what switches it is in its subview.)
                        Does::Switch(_) if q.state.views(one) => Spot::View(one),
                        _ => Spot::Tile(one),
                    };
                    // (The light goes over its box, and its name answers too.)
                    laying.spots.push((Shape { h: px(BOX), ..at }, spot));
                    laying.spots.push((Shape { y: at.y + px(BOX), h: at.h - px(BOX), ..at }, spot));
                    if editing && mine {
                        cross(&mut laying, one, at)?;
                    }
                }
                What::Empty(section) => {
                    let at = shape(Place { h: at.h.min(px(CARD)), ..at }, 16.0);
                    let what = hollow(section);
                    let (w, h) = dim.measure(what)?;
                    laying.piece(Key::Empty(section), at, |dc| {
                        fill(dc, Shape { x: 0.0, y: 0.0, ..at }, HOLLOW)?;
                        dim.draw(dc, what, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
                    })?;
                }
                What::Add => {
                    let what = crate::say("Add", "Añadir");
                    laying.piece(Key::Add, Shape { h: px(NAMED + 2.0), ..shape(at, 0.0) }, |dc| dim.draw(dc, what, 0.0, 0.0, at.w))?;
                }
                What::Pages | What::Shelves => {
                    let small = what == What::Pages;
                    let (pages, page) = if small { (laid.pages, laid.page) } else { (laid.shelves, laid.shelf) };
                    let from = ((inner - px(PAGES) * pages as f32) / 2.0).round();
                    let (dot, gap) = (px(DOT), px(PAGES));
                    let of = |n: usize, w: f32| Shape { x: from + gap * n as f32 + ((gap - w) / 2.0).round(), y: ((gap - dot) / 2.0).round(), w, h: dot, r: dot / 2.0 * soft };
                    laying.spots.extend((0..pages).map(|n| (Shape { x: edge + from + gap * n as f32, y: at.y, w: gap, h: gap, r: gap / 2.0 * soft }, if small { Spot::Page(n) } else { Spot::Shelf(n) })));
                    let part = laying.piece(if small { Key::Pages(pages) } else { Key::Shelves(pages) }, shape(at, 0.0), |dc| (0..pages).try_for_each(|n| fill(dc, of(n, dot), Color { A: 70, ..WHITE })))?;
                    match &part.inside {
                        Inside::Dots(now) => now.go(of(page, 2.0 * dot))?,
                        _ => {
                            let now = Plate::new(painter, of(page, 2.0 * dot), Color { A: 230, ..WHITE })?;
                            part.piece.surface.visual().Children()?.InsertAtTop(now.visual())?;
                            part.inside = Inside::Dots(now);
                        }
                    }
                }
                // The battery, the pencil, lumbak's settings, locking, and (asked for) the ways of leaving. While the tiles are
                // edited, how that is done and its end.
                What::Foot => {
                    let (y, right) = (at.y, edge + inner - px(34.0));
                    if editing {
                        let (done, hint) = (crate::say("Done", "Listo"), hint());
                        let ((w, h), end) = (dim.measure(hint)?, face.measure(done)?.0 + px(26.0));
                        laying.piece(Key::Hint, Shape { x: edge, y, w: w + px(2.0), h: px(FOOT), r: 0.0 }, |dc| dim.draw(dc, hint, 0.0, ((px(FOOT) - h) / 2.0).round(), f32::MAX))?;
                        word(&mut laying, Key::Done, edge + inner - end, y, done, Spot::Edit(false))?;
                        continue;
                    }
                    if q.leaving {
                        let ways = [crate::say("Sleep", "Suspender"), crate::say("Restart", "Reiniciar"), crate::say("Shut down", "Apagar")];
                        let mut x = edge;
                        for (i, way) in ways.into_iter().enumerate() {
                            x = word(&mut laying, Key::Way(i), x, y, way, Spot::Leave(i))?;
                        }
                        button(&mut laying, Key::Cancel, right, y, "\u{E711}", Spot::Leaving)?;
                        continue;
                    }
                    if let Some(battery) = q.battery {
                        let (what, left) = (status::battery_glyph(&battery), format!("{}%", battery.percent));
                        let (what, mut buffer) = (what, [0; 4]);
                        let sign = &*what.encode_utf8(&mut buffer);
                        let ((gw, gh), (w, h)) = (glyph.measure(sign)?, dim.measure(&left)?);
                        let at = Shape { x: edge - px(6.0), y, w: px(10.0) + gw + px(8.0) + w + px(10.0), h: px(FOOT), r: px(16.0) * soft };
                        laying.spots.extend(Tile::Saver.page().map(|page| (at, Spot::Go(page))));
                        laying.piece(Key::Battery(what, battery.percent), at, |dc| {
                            glyph.draw(dc, sign, px(10.0), ((at.h - gh) / 2.0).round(), f32::MAX)?;
                            dim.draw(dc, &left, px(18.0) + gw, ((at.h - h) / 2.0).round(), f32::MAX)
                        })?;
                    }
                    if edits {
                        button(&mut laying, Key::Pencil, right - 3.0 * px(38.0), y, "\u{E70F}", Spot::Edit(true))?;
                    }
                    button(&mut laying, Key::Gear, right - 2.0 * px(38.0), y, "\u{E713}", Spot::Settings)?;
                    button(&mut laying, Key::Lock, right - px(38.0), y, "\u{E72E}", Spot::Lock)?;
                    button(&mut laying, Key::Power, right, y, "\u{E7E8}", Spot::Leaving)?;
                }
            }
        }
        let Laying { old, parts, signs, spots, .. } = laying;
        if editing {
            (self.quick.mine, self.quick.cells) = (mine, laid.places);
        }
        if let Some(body) = self.quick.body.take() {
            self.bin(body);
        }
        self.quick_settle(Told { old, parts, signs, spots, own: laid.high, high: laid.high + month, turned, racked, busy: q.leaving || editing })
    }

    /// A tile in that shape: the one there was, which goes to it on its way, or a new one. `by`: how far from where it is held its corner is.
    fn tile_as(&self, painter: &Painter, laying: &mut Laying, q: &Quick, (one, form): (Tile, Form), at: Shape, by: (f32, f32)) -> Result<()> {
        let px = |v: f32| self.px(v);
        // (On a flat bar every corner is square: `at` says it.)
        let (wide, added, editing) = (form == Form::Wide, form != Form::More, self.quick.editing);
        let on = added && q.state.on(one) == Some(true);
        // What is written on it: on a light accent, dark while it is on.
        let ink = accent::ink(self.accent(false), accent::WORDS);
        let inked = |text: &Text, on: bool| if on && ink != WHITE { text.tinted(ink) } else { text.clone() };
        let (names, dim, glyph, mark) = (if wide { inked(&self.face, on) } else { self.quick.small.clone() }, inked(&self.dim, on), inked(&self.glyph, on), inked(&self.quick.mark, on));
        let pen = if on { ink.R } else { WHITE.R };

        // What it says. Nothing is read for this: it is what is known already.
        let (what, name, state) = says(one, q);
        let unread = if one == Tile::Mail { self.quick.mail.count() } else { None };
        let state = match (one, &unread) {
            (Tile::Mail, Some(many)) => crate::say(format!("{many} unread"), format!("{many} sin leer")),
            (Tile::Notes, _) => desk::reminds().map(subview::notes::moment).unwrap_or_default(),
            _ => state,
        };
        let (state, badge) = if wide { (state, None) } else { (String::new(), unread.filter(|_| added)) };
        let views = q.state.views(one);
        let opens = match q.state.does(one) {
            _ if !added => Some(PLUS),
            Does::Open(_) => Some(AWAY),
            // (There is nothing to open while the tiles are edited.)
            _ if views && !(wide && editing) => Some(INTO),
            _ => None,
        };

        // Where it all goes, from its own corner.
        let own = Shape { x: by.0, y: by.1, h: if wide { at.h } else { px(BOX) }, ..at };
        let ((gw, gh), (nw, nh)) = (glyph.measure(&what)?, names.measure(&name)?);
        let sh = if state.is_empty() { 0.0 } else { dim.measure(&state)?.1 };
        let (left, room) = if wide { (px(SAYS), at.w - px(SAYS) - px(if views || opens.is_some() && !state.is_empty() { ENDS } else { 12.0 })) } else { (((at.w - nw.min(at.w)) / 2.0).round(), at.w) };
        let top = if wide { ((at.h - nh - sh) / 2.0).round() } else { own.h + px(3.0) };
        let across = if wide { ((left - gw) / 2.0).round() + px(1.0) } else { ((at.w - gw) / 2.0).round() };
        let signs = [Shape { x: by.0 + across, y: by.1 + ((own.h - gh) / 2.0).round(), w: gw, h: gh, r: 0.0 }, Shape { x: by.0 + left, y: by.1 + top, w: nw, h: nh, r: 0.0 }];
        let rest = |dc: &Context| -> Result<()> {
            dim.draw(dc, &state, left, top + nh, room)?;
            match (&badge, opens) {
                (Some(many), _) => self.mail_badge(dc, many, (at.w - px(5.0), px(5.0))),
                (_, Some(INTO)) if wide => {
                    let (w, h) = mark.measure(INTO)?;
                    mark.draw(dc, INTO, (at.w - px(4.0) - (px(OPENS) + w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
                }
                (_, Some(of)) => mark.draw(dc, of, at.w - px(8.0) - mark.measure(of)?.0, px(7.0), f32::MAX),
                _ => Ok(()),
            }
        };
        let said = [format!("{what}{pen}"), format!("{name}{pen}{wide}{}", if wide { room } else { 0.0 }), format!("{form:?}{state}{badge:?}{opens:?}{pen}{}", if wide { at.w } else { 0.0 })];

        // (It is the one there was in another shape, if it was in one.)
        let key = |form| Key::Tile(one, form);
        let mut other = false;
        if let Some(was) = laying.old.iter_mut().find(|p| matches!(p.key, Key::Tile(of, _) if of == one)) {
            other = was.key != key(form);
            was.key = key(form);
        }
        let stand = laying.stand;
        // (Nothing is painted on the piece itself, so it needs no room.)
        let part = laying.piece(key(form), Shape { w: 1.0, h: 1.0, ..at }, |_| Ok(()))?;
        part.at = Shape { x: at.x - by.0, y: at.y - by.1, ..at };
        let holder = &part.piece;
        let written = |n: usize| -> Result<Piece> {
            let (w, h) = [(gw + 1.0, gh), (nw.min(room) + 1.0, nh), (at.w, at.h)][n];
            let word = stand.within(holder, w.ceil() as u32, h.ceil() as u32)?;
            word.surface.paint(|dc| match n {
                0 => glyph.draw(dc, &what, 0.0, 0.0, f32::MAX),
                1 => names.draw(dc, &name, 0.0, 0.0, room),
                _ => rest(dc),
            })?;
            Ok(word)
        };
        let (faint, pale) = if added { (1.0, 1.0) } else { (FAINT, DIMMED) };
        let Inside::Tile(dress) = &mut part.inside else {
            let (ground, lit) = (Plate::new(painter, own, RAISED)?, Plate::new(painter, own, self.lit(false))?);
            ground.visual().SetOpacity(faint)?;
            lit.visual().SetOpacity(if on { 1.0 } else { 0.0 })?;
            let over = holder.surface.visual().Children()?;
            over.InsertAtBottom(lit.visual())?;
            over.InsertAtBottom(ground.visual())?;
            let [sign, name, more] = said;
            let words = [(written(0)?, sign), (written(1)?, name), (written(2)?, more)];
            words[0].0.surface.visual().SetOpacity(pale)?;
            let dress = Dress { ground, lit, on, own, words, signs };
            dress.settle(None)?;
            part.inside = Inside::Tile(Box::new(dress));
            return Ok(());
        };
        if dress.on != on {
            dress.lit.fade(if on { 1.0 } else { 0.0 })?;
            dress.on = on;
        }
        if other {
            dress.ground.fade(faint)?;
            dress.words[0].0.surface.fade(pale)?;
        }
        let mut gone = Vec::new();
        for (n, ((word, was), now)) in dress.words.iter_mut().zip(said).enumerate().filter(|(_, ((_, was), now))| was != now) {
            let new = written(n)?;
            match n {
                // Its name is written in another size: it goes on from the old one's, as big as that was, and nobody sees which is which.
                1 if other => {
                    new.takes(word, dress.signs[1].h / signs[1].h, Swing::alone())?;
                    word.surface.visual().SetOpacity(0.0)?;
                }
                0 | 1 => {
                    new.takes(word, 1.0, Swing::alone())?;
                    new.surface.visual().SetOpacity(0.0)?;
                    new.surface.fade(if n == 0 { pale } else { 1.0 })?;
                }
                _ => {
                    new.put(own.x, -own.y)?;
                    new.surface.enter_after(if other { 90 } else { 30 }, 0.0, 0.0)?;
                }
            }
            let old = std::mem::replace(word, new);
            if !(n == 1 && other) {
                old.surface.leave()?;
            }
            gone.push(old.surface);
            *was = now;
        }
        (dress.own, dress.signs) = (own, signs);
        laying.signs.extend(gone);
        Ok(())
    }

    /// All that was laid goes to its place, with the glass if it is another size.
    fn quick_settle(&mut self, told: Told) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let shows = self.open == Some(Panel::Quick);
        let Told { mut old, mut parts, signs, spots, own, high, turned, racked, busy } = told;
        let hand = self.quick.taken.as_ref().filter(|taken| taken.moves).map(|taken| (taken.tile, taken.at, taken.grip));
        let in_hand = |key: &Key| hand.is_some_and(|(tile, ..)| key.tile() == Some(tile));
        let was = self.quick.size.1;
        let (grows, wide) = (high > was, px(self.quick_wide()));
        let same = (wide, high) == self.quick.size;
        let moves = !same || parts.iter().any(|p| !p.new && !in_hand(&p.key) && p.up != high - p.at.y);
        self.quick.size = (wide, high);
        self.quick.spots = spots;
        // (Not at each step of a slider: it cuts the window's region again.)
        if shows && moves {
            self.lay()?;
        }
        // (One in the hand is held by the same point of it, never past the panel's sides: where that is now.)
        if let Some((_, (x, y), grip)) = hand {
            let panel = self.panel_at(Panel::Quick);
            for p in parts.iter_mut().filter(|p| in_hand(&p.key)) {
                let Inside::Tile(dress) = &p.inside else { continue };
                let along = |at: f32, from: f32, grip: f32, own: f32, most: f32| (at - from - grip * own).round().clamp(0.0, (most - own).max(0.0));
                p.at.x = along(x, panel.x, grip.0, p.at.w, wide) - dress.own.x;
                p.at.y = along(y, panel.y, grip.1, p.at.h, high) - dress.own.y;
            }
        }
        // (The glass's own when it moves too. When it doesn't, one of now: its last one is of another moment.)
        let (swing, way) = (if same { Swing::alone() } else { self.glass_of(Panel::Quick).swing() }, px(12.0));
        self.quick.stand.tall(high, shows.then_some(swing))?;
        self.quick.stand.widen(wide, shows.then_some(swing))?;
        let anew = self.lay_month(own, high, shows.then_some(swing))?;
        // Into a subview, or back: one leaves to a side as the other comes from the other.
        let from = std::mem::replace(&mut self.quick.viewed, self.quick.view);
        let aside = match self.quick.view {
            now if !shows || now == from => 0.0,
            Some(_) => px(subview::SLIDES),
            None => -px(subview::SLIDES),
        };
        // (What is in both, the sign and the name of its tile, goes from one to the other, if the tile is there.)
        let of = self.quick.view.or(from);
        let goes = aside != 0.0 && subview::tile(if aside > 0.0 { &old } else { &parts }, of).is_some();
        if aside != 0.0 {
            self.quick.came = Some(Instant::now());
        }
        let unseen = self.quick.unseen();
        for p in &mut parts {
            p.up = high - p.at.y;
            if !shows || p.new || unseen && !matches!(p.key, Key::Sign(..) | Key::Title(..)) {
                p.piece.put(p.at.x, p.up)?;
            } else if in_hand(&p.key) {
                // (Only at the top is it the panel's foot that moves as it grows.)
                self.quick.stand.hold(&p.piece, p.at.x, p.up, self.screen.edge == Edge::Top)?;
            } else {
                p.piece.go(p.at.x, p.up, swing)?;
            }
            if let Inside::Tile(dress) = &p.inside {
                dress.settle((shows && !p.new).then_some(swing))?;
            }
            if shows && p.new {
                let surface = &p.piece.surface;
                match p.key {
                    Key::Sign(..) | Key::Title(..) if goes => {}
                    _ if aside != 0.0 => surface.enter_after(subview::GOES, aside, 0.0)?,
                    // These take the place of another.
                    Key::Power | Key::Cancel | Key::Sign(..) | Key::Title(..) => surface.enter(0.0, 0.0)?,
                    // The ways of leaving come one after another out of their button's side, and what they
                    // took the place of comes back from its own.
                    Key::Way(i) => surface.enter_after(70 + 30 * i as u32, way, 0.0)?,
                    Key::Battery(..) | Key::Hint => surface.enter_after(70, -way, 0.0)?,
                    // (With its tile, wherever that comes from.)
                    Key::Cross(_) => surface.enter_after(140, 0.0, 0.0)?,
                    Key::Tile(_, Form::More) | Key::Add if racked != 0.0 => surface.enter_after(40, racked, 0.0)?,
                    Key::Lock | Key::Gear | Key::Pencil | Key::Done => surface.enter_after(70, way, 0.0)?,
                    // A page comes from its side.
                    Key::Tile(_, Form::Small) if turned != 0.0 => surface.enter_after(40, turned, 0.0)?,
                    // The rest need room: they wait until what is over them has mostly left it.
                    _ => surface.enter_after(140, 0.0, self.edgeward(if grows { px(10.0) } else { -px(10.0) }))?,
                }
            }
        }
        if aside != 0.0 {
            if self.screen.hangs() {
                // (They count from the foot, which is what moves here: they leave from where they are.)
                for p in &mut old {
                    p.up += high - was;
                    p.piece.go(p.at.x, p.up, swing)?;
                }
            }
            for p in old.iter().filter(|p| !(goes && matches!(p.key, Key::Sign(..) | Key::Title(..)))) {
                p.piece.surface.exit(-aside, 0.0)?;
                leave_in(p.piece.surface.visual(), subview::GOES)?;
            }
            if goes {
                subview::travel(&self.quick.stand, &old, &parts, of, swing)?;
            }
        }
        // The light is over everything; and it goes out if what it was on is no longer there.
        if anew || aside != 0.0 || parts.iter().any(|p| p.new) {
            self.quick.light_over()?;
        }
        if self.quick.hot.is_some_and(|spot| self.quick.lit(spot) != Some(self.quick.light.to())) {
            self.quick.point(None)?;
        }
        self.quick.held = self.quick.held.filter(|h| self.quick.spots.iter().any(|(_, spot)| *spot == h.spot));
        let anew = parts.iter().any(|p| p.new);
        self.quick.parts = parts;
        if let Some((tile, ..)) = hand.filter(|_| anew) {
            self.quick.raise(tile)?;
        }
        for sign in signs {
            self.bin(sign);
        }
        for p in old.into_iter().filter(|_| shows) {
            let surface = &p.piece.surface;
            match p.key {
                _ if aside != 0.0 => {}
                Key::Power | Key::Cancel | Key::Sign(..) | Key::Title(..) => surface.leave()?,
                Key::Way(_) | Key::Lock | Key::Gear | Key::Pencil | Key::Done => surface.exit(way, 0.0)?,
                Key::Cross(_) => surface.leave()?,
                Key::Tile(_, Form::More) if racked != 0.0 => surface.exit(-racked, 0.0)?,
                Key::Hint => surface.exit(-way, 0.0)?,
                Key::Battery(..) if busy => surface.exit(-way, 0.0)?,
                Key::Battery(..) => surface.leave()?,
                Key::Tile(_, Form::Small) if turned != 0.0 => surface.exit(-turned, 0.0)?,
                _ => surface.exit(0.0, self.edgeward(px(8.0)))?,
            }
            self.bin(p);
        }
        Ok(())
    }

    /// The button went down there. If that is a slider, it is held until the button comes up, and
    /// goes to the pointer. Which one, and how far along it, 0 to 1.
    pub fn grab(&mut self, x: f32, y: f32) -> Result<Option<(Spot, f32)>> {
        let (spot, bar) = match self.hit(x, y) {
            // (In the edit mode, a tile.)
            Some(Hit::Quick(spot @ (Spot::Hold(tile) | Spot::Add(tile)), _)) => {
                self.take_tile(tile, (x, y));
                self.quick.point(None)?;
                return Ok(Some((spot, 0.0)));
            }
            // (And in the Start menu's edition, a block.)
            Some(Hit::Found(Some(Pick::Grid(touch @ (Touch::Hold(_) | Touch::Corner(_) | Touch::Side(_)))))) => return Ok(self.take_block(touch, (x, y))?.then_some((Spot::Ground, 0.0))),
            Some(Hit::Quick(spot @ (Spot::Volume | Spot::Bright(_) | Spot::App(_)), _)) => {
                // (Windows 10's flyouts have the same ones, in another place.)
                let own = || self.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| Shape { x: self.panel_at(Panel::Quick).x + at.x, ..*at });
                (spot, self.slider_at().or_else(|| self.block_spot(spot)).or_else(own))
            }
            // (And the line of what is playing, in the pill's panel, and of how loud its app is.)
            Some(Hit::Home(spot @ (Spot::Seek | Spot::App(_)))) => (spot, self.line_of(spot)),
            _ => return Ok(None),
        };
        let Some(bar) = bar else { return Ok(None) };
        self.quick.held = Some(Held { spot, bar, since: Instant::now() });
        self.quick.point(None)?;
        self.drag(x, y)
    }

    /// The pointer is there: the slider held, if any, goes along, wherever the pointer is. Which one,
    /// and how far along it. Nothing is painted.
    pub fn drag(&mut self, x: f32, y: f32) -> Result<Option<(Spot, f32)>> {
        if let Some(tile) = self.quick.taken.as_ref().map(|taken| taken.tile) {
            self.drag_tile((x, y))?;
            return Ok(Some((Spot::Hold(tile), 0.0)));
        }
        if self.drag_block((x, y))? {
            return Ok(Some((Spot::Ground, 0.0)));
        }
        let Some(held) = self.quick.held else { return Ok(None) };
        let (part, there) = (part(held.bar, x, y), held.since.elapsed() > REACHES);
        if held.spot == Spot::Seek {
            self.song_drag(part, there)?;
            return Ok(Some((held.spot, part)));
        }
        self.slide_flyout(part, there)?;
        self.slide_block(held.spot, part, there)?;
        self.slide_player(part, there)?;
        if let Some(slider) = self.quick.slider(held.spot) {
            slider.show(part, there)?;
        }
        Ok(Some((held.spot, part)))
    }

    /// Whether the button is down on that slider.
    pub fn holds(&self, spot: Spot) -> bool {
        self.quick.held.is_some_and(|h| h.spot == spot)
    }

    /// The button came up (or was found up). True if it held a slider, or a tile, which goes back: then this was no click.
    pub fn drop_slider(&mut self) -> Result<bool> {
        self.song_let_go()?;
        let tile = self.quick.taken.take().is_some();
        let block = self.drop_block()?;
        Ok(self.quick.held.take().is_some() || tile || block)
    }
}

#[cfg(test)]
impl Bar {
    /// Everything that can be clicked is in the panel, and the panel on the screen.
    pub fn quick_is_sound(&self, when: &str) {
        let (w, h) = self.quick.size;
        assert!(h <= self.tallest(), "{when}: {h}");
        for (at, spot) in &self.quick.spots {
            assert!(at.x >= 0.0 && at.x + at.w <= w && at.y >= 0.0 && at.y + at.h <= h, "{when}: {spot:?} at {at:?}");
        }
        // (A subview has its way back; and the main view none.)
        assert_eq!(self.quick.spots.iter().any(|(_, spot)| *spot == Spot::Back), self.quick.view.is_some(), "{when}");
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use lumbak_compose::{Engine, Screen, Sound};
    use super::subview::tests::{open, tell};
    use crate::bar::seen::{Seen, looked_at};
    use lumbak_core::settings::{Font, Look, Settings};
    use lumbak_platform::sessions::App;

    /// A laptop with all of it, and on it a bar on a monitor that isn't there.
    pub fn told<T>(chosen: &Settings, with: impl FnOnce(&mut Bar, &mut dyn FnMut(&mut Bar) -> Result<()>) -> Result<T>) -> Result<T> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        painter.write_with(chosen.font == Font::Inter);
        let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, chosen)?;
        bar.set(chosen)?;
        let network = Network { kind: NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
        let state = State { wifi: Some(true), bluetooth: Some(false), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
        let outputs = [("a", "Speakers", true), ("b", "Headphones", false)];
        let battery = Some(Battery { percent: 80, charging: false, plugged: true });
        let apps = made_up();
        let q = Quick { sound: Some(('\u{E767}', 30)), outputs: &outputs, apps: Some(&apps), screens: &[("0", "Screen", 70)], state, network: &network, devices: &[], battery, known: true, leaving: false };
        let mut tell = |bar: &mut Bar| bar.quick(&painter, &q);
        tell(&mut bar)?;
        bar.open(Some(Panel::Quick))?;
        with(&mut bar, &mut tell)
    }

    fn made_up() -> Vec<Playing> {
        let app = |id, app: &str, name: &str| Playing { id, app: Arc::new(App { app: app.into(), name: name.into(), icon: None }), sound: lumbak_core::sounds::Sound { level: 0.5, muted: false } };
        vec![app(4, "a", "A player"), app(1, "b", "A game"), app(2, "", "")]
    }

    #[test]
    fn told_the_same_again_nothing_is_painted() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            let before = bar.quick.size;
            tell(bar)?;
            assert!(bar.quick.parts.iter().all(|p| !p.new) && bar.quick.size == before);
            Ok(())
        })
    }

    #[test]
    fn another_order_moves_the_tiles_and_paints_none() -> Result<()> {
        let mut chosen = Settings::default();
        told(&chosen.clone(), |bar, tell| {
            chosen.quick_small.reverse();
            chosen.quick_sections.reverse();
            bar.set(&chosen)?;
            tell(bar)?;
            assert!(bar.quick.parts.iter().all(|p| !p.new));
            Ok(())
        })
    }

    /// Where the middle of that spot is on the screen's window.
    fn middle(bar: &Bar, spot: Spot) -> (f32, f32) {
        let panel = bar.panel_at(Panel::Quick);
        bar.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| (panel.x + at.x + at.w / 2.0, panel.y + at.y + at.h / 2.0)).unwrap()
    }

    #[test]
    fn the_edit_mode_has_a_cross_on_each_tile_and_the_rest_to_add() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            let (before, had) = (bar.quick.size.1, bar.quick.spots.len());
            bar.quick_edit(true);
            tell(bar)?;
            bar.quick_is_sound("editing");
            let has = |bar: &Bar, spot: Spot| bar.quick.spots.iter().any(|(_, s)| *s == spot);
            for (tile, name) in Tile::ALL {
                let mine = Tile::WIDE.contains(&tile) || Tile::FIRST.contains(&tile);
                assert!(has(bar, Spot::Hold(tile)) == mine && has(bar, Spot::Away(tile)) == mine && has(bar, Spot::Add(tile)) != mine && !has(bar, Spot::Tile(tile)), "{name}");
            }
            // The user's own tiles are the ones there were: none is painted again.
            assert!(bar.quick.parts.iter().all(|p| !p.new || !matches!(p.key, Key::Tile(_, Form::Wide | Form::Small))));
            assert!(has(bar, Spot::Edit(false)) && !has(bar, Spot::Volume));
            bar.quick_edit(false);
            tell(bar)?;
            assert_eq!((bar.quick.size.1, bar.quick.spots.len()), (before, had));
            // The panel's going ends it.
            bar.quick_edit(true);
            tell(bar)?;
            bar.open(None)?;
            tell(bar)?;
            assert!(!bar.editing() && bar.quick.size.1 == before);
            Ok(())
        })
    }

    #[test]
    fn a_tile_dragged_changes_places_and_nothing_is_painted() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            bar.quick_edit(true);
            tell(bar)?;
            let ((x, y), to) = (middle(bar, Spot::Hold(Tile::Quiet)), middle(bar, Spot::Hold(Tile::Night)));
            // A press that hardly moves is no drag.
            bar.grab(x, y)?;
            bar.drag(x + 3.0, y)?;
            assert_eq!(bar.tile_dropped(), Some(Change::Put(Tile::Quiet, false, Tile::FIRST.into())));
            bar.grab(x, y)?;
            bar.drag(to.0, to.1)?;
            tell(bar)?;
            assert!(bar.quick.parts.iter().all(|p| !p.new));
            // It is in the hand, and the others have made room.
            let now = subview::tile(&bar.quick.parts, Some(Tile::Quiet)).unwrap().at;
            assert_eq!(now.x + now.w / 2.0, to.0 - bar.panel_at(Panel::Quick).x);
            let dropped = bar.tile_dropped();
            assert!(matches!(&dropped, Some(Change::Put(Tile::Quiet, false, order)) if order[..4] == [Tile::Dark, Tile::Night, Tile::Quiet, Tile::Awake]), "{dropped:?}");
            assert_eq!(bar.tile_dropped(), None);
            Ok(())
        })
    }

    /// The tile, its shape and where all of it is in the panel.
    fn seen(bar: &Bar, tile: Tile) -> (Form, Shape) {
        let part = subview::tile(&bar.quick.parts, Some(tile)).unwrap();
        let (Key::Tile(_, form), Inside::Tile(dress)) = (&part.key, &part.inside) else { panic!("{tile:?}") };
        (*form, Shape { x: part.at.x + dress.own.x, y: part.at.y + dress.own.y, ..part.at })
    }

    /// From one spot of the panel to another, in steps, with the button down. The pointer is on the tile all the way, and it is one
    /// piece whatever shape it takes.
    fn drags(t: &mut Seen, tile: Tile, from: Spot, to: (f32, f32)) -> Result<()> {
        let at = middle(&t.bar, from);
        t.bar.grab(at.0, at.1)?;
        for n in 1..=8 {
            let part = n as f32 / 8.0;
            let (x, y) = (at.0 + (to.0 - at.0) * part, at.1 + (to.1 - at.1) * part);
            t.bar.drag(x, y)?;
            tell(t, 3)?;
            let (panel, (_, is)) = (t.bar.panel_at(Panel::Quick), seen(&t.bar, tile));
            let (x, y) = (x - panel.x, y - panel.y);
            assert!(x >= is.x && x <= is.x + is.w && y >= is.y && y <= is.y + is.h, "{tile:?} {is:?} not under {x} {y}");
            // (With no pages no tile is painted anew.)
            assert!(t.bar.quick.parts.iter().all(|p| !p.new || !matches!(p.key, Key::Tile(of, _) if of == tile || t.bar.quick.low.is_none())), "{tile:?}");
            // Told again with the pointer still, it stays where it is: nothing trembles.
            let now = t.bar.quick.taken.as_ref().map(|taken| taken.lists());
            t.bar.drag(x + panel.x, y + panel.y)?;
            tell(t, 3)?;
            t.bar.drag(x + panel.x, y + panel.y)?;
            let after = t.bar.quick.taken.as_ref().map(|taken| taken.lists());
            tell(t, 3)?;
            assert!(now.map(|all| all.map(|one| one.contains(&tile))) == after.map(|all| all.map(|one| one.contains(&tile))), "{tile:?} trembles");
            t.bar.quick_is_sound("with a tile in the hand");
        }
        Ok(())
    }

    /// The button comes up: that is done to the settings, and the panel told again.
    fn drops(t: &mut Seen, chosen: &mut Settings) -> Result<Change> {
        let change = t.bar.tile_dropped().unwrap();
        change.done(&mut chosen.quick_wide, &mut chosen.quick_small);
        t.bar.set(chosen)?;
        tell(t, 3)?;
        assert!(t.bar.quick.parts.iter().all(|p| !p.new || matches!(p.key, Key::Cross(_) | Key::Shelves(_))));
        for (all, of) in [(&chosen.quick_wide, Form::Wide), (&chosen.quick_small, Form::Small)] {
            assert!(all.iter().all(|tile| seen(&t.bar, *tile).0 == of));
        }
        Ok(change)
    }

    #[test]
    fn a_tile_is_wide_or_small_by_where_it_is_put() -> Result<()> {
        for edge in Edge::ALL {
            for (scale, look) in [(1.0, Look::Islands), (1.5, Look::Base)] {
                let mut chosen = Settings { look, position: edge, ..Settings::default() };
                let mut t = open(chosen.clone(), scale, (1400, 1500))?;
                let name = |what: &str| format!("resize-{edge:?}-{}-{what}", scale * 100.0);
                t.bar.quick_edit(true);
                tell(&mut t, 3)?;
                looked_at(&t, &name("editing"))?;
                // From small to wide,
                let to = middle(&t.bar, Spot::Hold(Tile::Sound));
                drags(&mut t, Tile::Quiet, Spot::Hold(Tile::Quiet), to)?;
                assert_eq!(seen(&t.bar, Tile::Quiet).0, Form::Wide);
                looked_at(&t, &name("in-hand"))?;
                let change = drops(&mut t, &mut chosen)?;
                assert!(matches!(&change, Change::Put(Tile::Quiet, true, all) if all.len() == 5), "{change:?}");
                assert!(chosen.quick_small == Tile::FIRST[1..] && chosen.quick_wide.contains(&Tile::Quiet));
                looked_at(&t, &name("wide"))?;
                // and back.
                let to = middle(&t.bar, Spot::Hold(Tile::Awake));
                drags(&mut t, Tile::Quiet, Spot::Hold(Tile::Quiet), to)?;
                drops(&mut t, &mut chosen)?;
                assert!(chosen.quick_wide == Tile::WIDE && chosen.quick_small.contains(&Tile::Quiet) && chosen.quick_small.len() == Tile::FIRST.len());
                // From those there are to add to each.
                for (tile, over, wide) in [(Tile::Devices, Tile::Network, true), (Tile::Mail, Tile::Dark, false)] {
                    let to = middle(&t.bar, Spot::Hold(over));
                    drags(&mut t, tile, Spot::Add(tile), to)?;
                    let change = drops(&mut t, &mut chosen)?;
                    assert!(matches!(change, Change::Put(of, is, _) if (of, is) == (tile, wide)), "{change:?}");
                    looked_at(&t, &name(&format!("added-{tile:?}")))?;
                }
                assert!(chosen.quick_wide.contains(&Tile::Devices) && chosen.quick_small.contains(&Tile::Mail));
                // A sound that is small has its subview at a press, and so has the network, which would switch.
                for tile in [Tile::Sound, Tile::Network] {
                    let to = middle(&t.bar, Spot::Hold(Tile::Dark));
                    drags(&mut t, tile, Spot::Hold(tile), to)?;
                    drops(&mut t, &mut chosen)?;
                }
                t.bar.quick_edit(false);
                tell(&mut t, 3)?;
                assert!(t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::View(Tile::Network)) && !t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Tile(Tile::Network)));
                looked_at(&t, &name("done"))?;
                // The sign and the name go to the head of the subview from either.
                for tile in [Tile::Sound, Tile::Devices] {
                    t.bar.quick_view(tile);
                    tell(&mut t, 3)?;
                    t.bar.quick_back();
                    tell(&mut t, 3)?;
                    t.bar.quick_is_sound("back from a subview");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn let_go_far_from_both_sections_a_tile_goes_back() -> Result<()> {
        let mut chosen = Settings::default();
        let mut t = open(chosen.clone(), 1.0, (1400, 1500))?;
        t.bar.quick_edit(true);
        tell(&mut t, 3)?;
        let was = chosen.clone();
        // (By way of the wide ones, and over what there is to add.)
        let (over, away) = (middle(&t.bar, Spot::Hold(Tile::Sound)), middle(&t.bar, Spot::Add(Tile::Notes)));
        for (tile, from) in [(Tile::Quiet, Spot::Hold(Tile::Quiet)), (Tile::Sound, Spot::Hold(Tile::Sound)), (Tile::Mail, Spot::Add(Tile::Mail))] {
            drags(&mut t, tile, from, over)?;
            t.bar.drag(away.0, away.1)?;
            tell(&mut t, 3)?;
            drops(&mut t, &mut chosen)?;
            assert!(chosen == was, "{tile:?}");
        }
        // Only pressed, one there is to add is added where it was at first.
        for (tile, wide) in [(Tile::Mail, false), (Tile::Mail, false)] {
            Change::Away(tile).done(&mut chosen.quick_wide, &mut chosen.quick_small);
            t.bar.set(&chosen)?;
            tell(&mut t, 3)?;
            let (x, y) = middle(&t.bar, Spot::Add(tile));
            t.bar.grab(x, y)?;
            assert_eq!(drops(&mut t, &mut chosen)?, Change::Add(tile, wide));
        }
        Ok(())
    }

    #[test]
    fn an_empty_section_takes_a_tile() -> Result<()> {
        for wide in [true, false] {
            let mut chosen = Settings::default();
            let all: Vec<Tile> = if wide { std::mem::take(&mut chosen.quick_wide) } else { std::mem::take(&mut chosen.quick_small) };
            let mut t = open(chosen.clone(), 1.0, (1400, 1500))?;
            t.bar.quick_edit(true);
            tell(&mut t, 3)?;
            looked_at(&t, &format!("resize-empty-{wide}"))?;
            let of = What::Empty(if wide { Section::Wide } else { Section::Small });
            let to = |t: &Seen| {
                let (panel, at) = (t.bar.panel_at(Panel::Quick), t.bar.quick.cells.iter().find(|(what, _)| *what == of)?.1);
                Some((panel.x + at.x + at.w / 2.0, panel.y + at.y + at.h / 2.0))
            };
            let there = to(&t).unwrap();
            drags(&mut t, all[0], Spot::Add(all[0]), there)?;
            // (The small ones, on its way, have made a row for it: the empty one is that much further.)
            if let Some(there) = to(&t) {
                t.bar.drag(there.0, there.1)?;
                tell(&mut t, 3)?;
            }
            assert_eq!(drops(&mut t, &mut chosen)?, Change::Put(all[0], wide, vec![all[0]]));
        }
        Ok(())
    }

    /// On a low screen, where the small ones and those to add go in pages, the one in the hand is there all the same.
    #[test]
    fn with_pages_the_one_in_the_hand_is_never_lost() -> Result<()> {
        let mut chosen = Settings::default();
        let mut t = open(chosen.clone(), 1.0, (1400, 1500))?;
        t.bar.quick_low(Some(480.0));
        t.bar.quick_edit(true);
        tell(&mut t, 3)?;
        for (tile, from, to) in [(Tile::Dark, Spot::Hold(Tile::Dark), Tile::Network), (Tile::Sound, Spot::Hold(Tile::Sound), Tile::Quiet)] {
            let to = middle(&t.bar, Spot::Hold(to));
            drags(&mut t, tile, from, to)?;
            let change = t.bar.tile_dropped().unwrap();
            change.done(&mut chosen.quick_wide, &mut chosen.quick_small);
            t.bar.set(&chosen)?;
            tell(&mut t, 3)?;
        }
        assert!(chosen.quick_wide.contains(&Tile::Dark) && chosen.quick_small.contains(&Tile::Sound));
        Ok(())
    }

    #[test]
    fn out_of_the_panel_a_tile_stays_within_it() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            bar.quick_edit(true);
            tell(bar)?;
            let (x, y) = middle(bar, Spot::Hold(Tile::Network));
            for to in [(-900.0, -900.0), (9000.0, 9000.0)] {
                bar.grab(x, y)?;
                bar.drag(to.0, to.1)?;
                tell(bar)?;
                let at = subview::tile(&bar.quick.parts, Some(Tile::Network)).unwrap().at;
                assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= bar.quick.size.0 && at.y + at.h <= bar.quick.size.1, "{at:?}");
                assert!(bar.drop_slider()?);
                tell(bar)?;
            }
            Ok(())
        })
    }

    #[test]
    fn with_neither_kind_of_tile_there_is_no_pencil() -> Result<()> {
        told(&Settings { quick_sections: vec![Section::Sliders, Section::Foot], ..Settings::default() }, |bar, tell| {
            assert!(!bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Edit(true)));
            bar.quick_edit(true);
            tell(bar)?;
            assert!(!bar.editing());
            Ok(())
        })
    }

    #[test]
    fn a_press_finds_the_tile_and_the_way_into_its_subview() -> Result<()> {
        told(&Settings::default(), |bar, _| {
            let of = |x: f32, y: f32| super::super::home::spot_at(&bar.quick.spots, x, y).map(|(spot, _)| spot);
            let at = |spot: Spot| bar.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| *at).unwrap();
            let network = at(Spot::Tile(Tile::Network));
            assert_eq!([network.x + 10.0, network.x + network.w - 20.0].map(|x| of(x, network.y + 28.0)), [Some(Spot::Tile(Tile::Network)), Some(Spot::View(Tile::Network))]);
            // A small one answers on its box and on its name.
            let dark = at(Spot::Tile(Tile::Dark));
            assert_eq!([10.0, SMALL - 4.0].map(|y| of(dark.x + 5.0, dark.y + y)), [Some(Spot::Tile(Tile::Dark)); 2]);
            Ok(())
        })
    }

    /// Every name of a tile has the room it takes in both shapes, and what a wide one says too, in each language and typeface.
    #[test]
    fn no_name_is_cut() -> Result<()> {
        use lumbak_core::settings::Language;
        let mut cut = Vec::new();
        for (language, font) in [Language::En, Language::Es, Language::PtBr].into_iter().flat_map(|language| [Font::Inter, Font::Windows].map(|font| (language, font))) {
            crate::lang::choose(language);
            told(&Settings { font, ..Settings::default() }, |bar, _| {
                let inner = WIDE - 2.0 * EDGE;
                let mut fits = |text: &Text, what: &str, room: f32| -> Result<()> {
                    let wide = text.measure(what)?.0;
                    if wide > room {
                        cut.push(format!("{language:?} {font:?}: {what}, {wide} of {room}"));
                    }
                    Ok(())
                };
                let state = State { wifi: Some(true), bluetooth: Some(true), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
                let offline = Network { kind: NetworkKind::None, internet: false, name: String::new() };
                let q = Quick { sound: Some((' ', 0)), outputs: &[], apps: None, screens: &[], state, network: &offline, devices: &[], battery: None, known: true, leaving: false };
                let cell = (inner + GAP) / rules::SMALL as f32 - GAP;
                let half = (inner - GAP) / 2.0 - SAYS;
                for (tile, _) in Tile::ALL {
                    let room = half - if state.views(tile) { ENDS } else { 12.0 };
                    for name in [super::told(tile).1, &says(tile, &q).1] {
                        fits(&bar.quick.small, name, cell)?;
                        fits(&bar.face, name, room)?;
                    }
                }
                let room = half - ENDS;
                let days = [desk::now() + 60, desk::now() + 26 * 3600, desk::now() + 100 * 24 * 3600].map(subview::notes::moment);
                for state in Mode::ALL.map(mode).into_iter().chain([crate::say("Off", "Desactivado"), crate::say("On", "Activado"), crate::say("Offline", "Sin conexión"), &crate::say("99+ unread".to_string(), "99+ sin leer".to_string())]).chain(days.iter().map(String::as_str)) {
                    fits(&bar.dim, state, room)?;
                }
                // (The edit mode's foot, and an empty section.)
                let done = bar.face.measure(crate::say("Done", "Listo"))?.0 + 26.0 + GAP;
                fits(&bar.dim, hint(), inner - done)?;
                fits(&bar.dim, hollow(Section::Wide), inner - 2.0 * GAP)?;
                fits(&bar.dim, hollow(Section::Small), inner - 2.0 * GAP)
            })?;
        }
        crate::lang::choose(Language::En);
        assert!(cut.is_empty(), "{cut:#?}");
        Ok(())
    }

    #[test]
    fn one_that_is_higher_than_wide_goes_up() {
        let bar = Shape { x: 20.0, y: 100.0, w: 12.0, h: 112.0, r: 0.0 };
        assert_eq!([0.0, 106.0, 156.0, 206.0, 900.0].map(|y| part(bar, 500.0, y)), [1.0, 1.0, 0.5, 0.0, 0.0]);
    }

    /// The fill's round end is around the pointer all along the bar, and past its ends it stays full or empty.
    #[test]
    fn a_slider_fills_up_to_the_pointer() {
        let bar = Shape { x: 100.0, y: 7.0, w: 226.0, h: 26.0, r: 13.0 };
        for x in [113.0, 150.0, 213.0, 313.0] {
            let fill = filled(bar, along(bar, x));
            assert!((fill.x + fill.w - fill.h / 2.0 - x).abs() < 0.01, "at {x}: {fill:?}");
        }
        assert_eq!([along(bar, -500.0), along(bar, 100.0), along(bar, 326.0), along(bar, 2000.0)], [0.0, 0.0, 1.0, 1.0]);
    }
}
