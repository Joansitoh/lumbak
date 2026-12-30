//! The settings of the bar itself: a window of their own, as an app's, over the blur of what is behind.
//! Down its left side the pages' names in groups, and at their right the page chosen: pictures and rows
//! of things to choose. (What the PC does is the quick settings' business, not this one's.)
//!
//! What is offered but not built yet says so ("Soon") and can't be clicked: nothing here pretends.
//!
//! A page is laid out from the settings as they are: a [`Plan`], which costs some measuring and no paint. Each
//! thing that can be clicked carries the settings there would be after the click, so there is nothing else
//! to decide when it comes: the loop takes them, saves them and gives them to the bars.
//!
//! Nothing changes in a cut. What shows a choice (the plate under the word chosen, a switch's colour and
//! its knob, how full a slider is) is a [`Plate`] the compositor moves, so choosing paints nothing; where the
//! words themselves change (a row that no longer has a say goes dim) the page comes through itself. The page
//! turned to comes in as the other leaves; opening, minimising and closing are Windows' own. (The widgets' cards, which
//! fold, are each a plate with pictures of its own: see `widgets`.)
//!
//! Three pages are in files of their own: what the icons look like (`icons`, with `colour` to pick one), what is added to
//! the bar (`widgets`) and what lumbak uses (`usage`). So are the list of the languages (`languages`) and the updater's card (`updates`). The welcome tour, a window
//! of its own made of the same pieces, is in `welcome`; the film for who comes from the old lumbak, in `moved`; and what is new
//! in a version, in `latest`.
//!
//! Over the pages' names there is a box to look for any of what they have (`seek`).
use super::*;
use crate::program::admin::Stand;
use crate::{Event, TRIAL, WM_MOUSELEAVE, carry};
use lumbak_compose::{Context, Roll, View, Window, flag};
use lumbak_core::files::{self, Search};
use lumbak_core::icon_look::{self, IconLook};
use lumbak_core::own_icons as own;
use lumbak_core::settings::{self, AltTab, AltTabBehind, AltTabSize, Hours, Language, Settings, StartIcon, StartMenu, StartPlace, StartSide, Widget, WinTab};
use lumbak_platform::{clipboard, keys};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, GetKeyState, ReleaseCapture, SetCapture, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::*;

mod colour;
mod desks;
mod hint;
mod icons;
mod monitors;
pub mod latest;
pub mod moved;
pub(super) mod languages;
pub(super) mod seek;
mod system;
mod themes;
mod tiles;
mod tour;
mod updates;
mod usage;
pub(super) mod welcome;
pub(super) mod widgets;
use colour::{Picker, Track};
use icons::{Faces, Hue, Part, Swatch, Whose};
use usage::Usage;
use lumbak_core::ai::Ai;
use std::sync::{Mutex, PoisonError};
use widgets::{Doing, Of};

const SIZE: (f32, f32) = (880.0, 620.0);
/// How high it is in the trial of the icons: all of their page is seen.
const TALL: f32 = 1010.0;
const SIDE: f32 = 220.0;
const EDGE: f32 = 28.0;
const ROW: f32 = 62.0;
/// The page's name and what it is about: they stay while what is under them rolls.
const HEAD: f32 = 90.0;
/// How softly a page ends where there is more of it.
const SOFT: f32 = 28.0;
/// A look's card: how high its picture is, and the card.
const CARD: (f32, f32) = (84.0, 128.0);
/// One of the two buttons at the top right corner, and from them to the window's edges.
const TOP: (f32, f32) = (38.0, 32.0);
const CORNER: f32 = 14.0;
/// The colour a pick starts from when there is none yet: none of those offered.
const FIRST: icon_look::Rgb = [255, 92, 138];
const KNOB: f32 = 18.0;
/// How much is seen of what has no say.
const ASLEEP: f32 = 0.35;
/// Darker than a pill's glass: there is a lot to read on it.
const PANE: Color = Color { A: 190, R: 18, G: 20, B: 28 };
const RAISED: Color = Color { A: 17, ..WHITE };
const DARK: Color = Color { A: 215, R: 14, G: 16, B: 24 };

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Style,
    /// Its colours.
    Look,
    /// The bar itself: where it is, when it shows, its apps, the music.
    Content,
    Notices,
    /// The clock, and the tray with its panel.
    Clock,
    /// Its icons: all of them, or one app's.
    Icons,
    /// What the user adds to it.
    Widgets,
    /// The AIs the user has connected, for whoever uses them.
    Accounts,
    Lumbi,
    Start,
    Switcher,
    System,
    Performance,
    /// What the search found: it has no name down the side.
    Found,
}

/// A page's name down the side.
struct Entry {
    tab: Tab,
    /// The group it starts, if it starts one (with no name, only some air).
    group: Option<&'static str>,
    sign: &'static str,
    name: &'static str,
    about: &'static str,
}

fn entries() -> [Entry; Sheet::PAGES] {
    let say = crate::say::<&'static str>;
    let entry = |tab, group, sign, name, about| Entry { tab, group, sign, name, about };
    [
        entry(Tab::Style, Some(say("Personalization", "Personalización")), "\u{E771}", say("Style", "Estilo"), say("The look of it all, its corners and its font.", "El aspecto de todo, sus esquinas y su fuente.")),
        entry(Tab::Look, None, "\u{E790}", say("Colors and background", "Colores y fondo"), say("The accent, and the glass of the bar, its panels and menus.", "El acento, y el cristal de la barra, sus paneles y sus menús.")),
        entry(Tab::Icons, None, "\u{E8B9}", say("Icons", "Iconos"), say("Ready-made packs, their color and design, and each app's own.", "Paquetes listos, su color y diseño, y el de cada app.")),
        entry(Tab::Content, Some(say("Taskbar", "Barra de tareas")), "\u{E90E}", say("Bar and apps", "Barra y apps"), say("Where it is, when it shows and what is on it.", "Dónde está, cuándo se ve y qué lleva.")),
        entry(Tab::Notices, None, "\u{EA8F}", say("Notifications", "Notificaciones"), say("How new ones come, and where they stay.", "Cómo llegan las nuevas y dónde se quedan.")),
        entry(Tab::Clock, None, "\u{E823}", say("Clock and tray", "Reloj y bandeja"), say("The time, the calendar and the status panel.", "La hora, el calendario y el panel de estado.")),
        entry(Tab::Widgets, None, "\u{E74C}", say("Widgets", "Widgets"), say("Extra information on the bar.", "Información extra en la barra.")),
        entry(Tab::Start, Some(say("Menus", "Menús")), "\u{E80A}", say("Start menu", "Menú Inicio"), say("Choose the Start menu and what it shows.", "Elige el menú Inicio y qué muestra.")),
        entry(Tab::Switcher, None, "\u{E765}", say("Keyboard shortcuts", "Atajos de teclado"), say("What Alt + Tab, Win + Tab and Win + C open.", "Qué abren Alt + Tab, Win + Tab y Win + C.")),
        entry(Tab::Accounts, Some(say("Artificial intelligence", "Inteligencia artificial")), "\u{E99A}", say("AI accounts", "Cuentas de IA"), say("Connect them once: the widget, the quick settings and Lumbi use them.", "Conéctalas una vez: las usan el widget, los ajustes rápidos y Lumbi.")),
        entry(Tab::Lumbi, None, "", "Lumbi", say("An early version: it can get things wrong, above all by voice.", "Una versión muy temprana: puede equivocarse, sobre todo por voz.")),
        entry(Tab::System, Some(""), "\u{E713}", say("System", "Sistema"), say("Updates, startup and language.", "Actualizaciones, inicio e idioma.")),
        entry(Tab::Performance, None, "\u{EC4A}", say("Performance", "Rendimiento"), say("How much memory and processor lumbak uses.", "Cuánta memoria y procesador usa lumbak.")),
    ]
}

/// What page `tab` is called. (After the last there are the search's results.)
fn entry(tab: usize) -> Entry {
    entries().into_iter().nth(tab).unwrap_or_else(|| Entry {
        tab: Tab::Found,
        group: None,
        sign: "",
        name: crate::say("Results", "Resultados"),
        about: crate::say("Enter opens the first one, Esc goes back.", "Intro abre el primero, Esc vuelve atrás."),
    })
}

/// The looks offered, ours first, then macOS's and Windows', each with its name.
pub fn looks() -> [(settings::Look, &'static str); 7] {
    use settings::Look::*;
    [(Islands, crate::say("Islands", "Islas")), (Base, "Base"), (Macos, "macOS"), (Windows10, "Windows 10"), (Windows81, "Windows 8.1"), (Windows7, "Windows 7"), (WindowsVista, "Windows Vista")]
}

/// The edges of the screen, each with its name.
pub fn edges() -> [(Edge, &'static str); 4] {
    let say = crate::say::<&'static str>;
    [(Edge::Bottom, say("Bottom", "Abajo")), (Edge::Top, say("Top", "Arriba")), (Edge::Left, say("Left side", "Izquierda")), (Edge::Right, say("Right side", "Derecha"))]
}

/// What a click on something in a page does.
#[derive(Clone, PartialEq)]
enum Act {
    /// The settings are these from now on.
    Become(Settings),
    /// A slider: it goes to the pointer.
    Slide(Dial),
    /// That colour is picked by hand from now on.
    Free(Hue),
    /// That app is the one chosen among the icons.
    Pick(String),
    /// That card unfolds, or folds if it is the one that is.
    Fold(widgets::Of),
    /// Something of the user's own icons, which aren't all in the settings (`own_icons`).
    Icons(own_icons::Ask),
    /// The list of the languages comes out.
    Languages,
    /// Something among the AI accounts, which aren't all in the settings; or the way to them.
    Ai(widgets::Ask),
    /// Who thinks for Lumbi, which isn't either.
    Mind(widgets::Mind),
    /// The updater's button: what it does is what it says (`crate::update`).
    Update,
    /// What the version that waits changes, in the browser.
    Notes,
    /// lumbak ends and starts again.
    Restart,
    /// The status panel opens where its theme is chosen.
    Themes,
    /// Working with administrators' windows, or no more: Windows is asked, not the settings (`crate::admin`).
    Admin,
    /// The configuration out to a file, in from one, or as it was before (`crate::carry`).
    Carry(carry::Ask),
    /// To that one of the search's results.
    Go(usize),
    /// Something of the welcome tour.
    Tour(welcome::Ask),
    /// Something of the film for who comes from the old lumbak.
    Scene(moved::Ask),
    /// Something of the window with what is new.
    Latest(latest::Ask),
}

/// What a slider drives.
#[derive(Clone, Copy, PartialEq)]
enum Dial {
    Corners,
    /// How much of the bar's colour covers what is behind.
    Ground,
    /// How blurred what is behind is.
    Blur,
    /// How much the Dock's icons grow under the pointer.
    Grow,
    /// How many columns the Start menu of blocks has.
    Wide,
    /// Of the icons' look, or of the one an app has of its own.
    Icons(Whose, Part),
}

impl Dial {
    /// The least, the most, and how far a key takes it.
    fn range(self) -> (u8, u8, u8) {
        match self {
            Dial::Corners => (0, 20, 1),
            Dial::Ground | Dial::Blur => (0, 100, 5),
            Dial::Grow => (lumbak_core::mac::LEAST, 100, 5),
            Dial::Wide => (lumbak_core::blocks::LEAST as u8, super::start::WIDEST.load(Relaxed), 1),
            Dial::Icons(_, part) => part.range(),
        }
    }

    /// Whose look it is about.
    fn whose(self) -> Whose {
        if let Dial::Icons(whose, _) = self { whose } else { Whose::All }
    }

    /// (For an app's own look, of settings with that one in place of the look of all: [`Sheet::seen`].)
    fn of(self, chosen: &Settings) -> u8 {
        match self {
            Dial::Corners => chosen.corners,
            Dial::Ground => chosen.bar_tint_strength,
            Dial::Blur => chosen.bar_blur,
            Dial::Grow => chosen.dock_growth,
            // (It may have been made on a wider monitor.)
            Dial::Wide => (chosen.start_blocks.columns as u8).min(self.range().1),
            Dial::Icons(_, part) => part.of(chosen.icon_look),
        }
    }

    /// The settings with that value, and whether to write them down; nothing, if it is the one they have.
    fn to(self, value: u8, chosen: &Settings, last: bool) -> Said {
        if value == self.of(chosen) {
            return Said::Nothing;
        }
        let mut to = chosen.clone();
        match self {
            Dial::Corners => to.corners = value,
            Dial::Ground => to.bar_tint_strength = value,
            Dial::Blur => to.bar_blur = value,
            Dial::Grow => to.dock_growth = value,
            Dial::Wide => to.start_blocks.columns = value.into(),
            Dial::Icons(_, part) => *part.at(&mut to.icon_look) = value,
        }
        Said::Chosen(to, last)
    }

    fn said(self, value: u8) -> String {
        if matches!(self, Dial::Corners | Dial::Wide | Dial::Icons(_, Part::Width)) { value.to_string() } else { format!("{value} %") }
    }
}

/// What a row has at its right. With no settings to become, it isn't built yet.
enum Control<'a> {
    /// Words to choose one of: each with what a click on it makes and whether it is the one chosen.
    Words(&'a [(&'a str, Option<Settings>, bool)]),
    Switch(bool, Option<Settings>),
    /// The marks of the Start menu's tile, one to choose.
    Marks(&'a [(StartIcon, Act, bool)]),
    /// Colours, one to choose.
    Swatches(&'a [(Swatch, Act, bool)]),
    /// The signs of a folder, one to choose, and none of them.
    Signs(&'a [(Option<char>, Act, bool)]),
    /// A slider, and the value it is at.
    Slider(Dial, u8),
    /// A switch of something that isn't in the settings: what a click asks for.
    Turn(bool, own_icons::Ask),
    /// The switch of `Act::Admin`.
    Admin(bool),
    /// A button. (Nothing to do: there is nothing for it to do now.)
    Button(&'a str, Option<Act>),
    /// Buttons side by side, each with what it asks for (nothing: not now).
    Icons(&'a [(&'a str, Option<own_icons::Ask>)]),
    /// The language chosen, on a button that brings all of them.
    Language(Language),
    /// Only something to read.
    Said(&'a str),
}

/// A row: its name, what it is about, its control, and whether it has a say as the rest is.
type Row<'a> = (&'a str, &'a str, Control<'a>, bool);

/// A way of writing.
#[derive(Clone, Copy, PartialEq)]
enum Pen {
    Title,
    Face,
    Dim,
    Glyph,
    /// A group's name.
    Small,
    /// `Face` and `Dim` for what has no say now: as wide, so that nothing shifts when it goes dim.
    Faint,
    FaintDim,
}

/// What a row or a tile is known by.
#[derive(Clone, Copy, PartialEq)]
enum Emblem {
    Brand(lumbak_core::ai::Ai),
    /// Its little head.
    Lumbi,
    Glyph(&'static str),
}

/// A plate that shows a choice: where it is, how much of it is seen, and whether it is a knob (white, over
/// the words) or what lights the word or the switch (under them).
#[derive(Clone, Copy)]
struct Moving {
    at: Shape,
    opacity: f32,
    knob: bool,
}

/// A plate over the words that is of the colour chosen, whatever it is, or of the accent: none is painted when it is another.
#[derive(Clone, Copy)]
struct Dot {
    at: Shape,
    tint: Tint,
    opacity: f32,
}

fn inside(at: &Shape, x: f32, y: f32) -> bool {
    (at.x..at.x + at.w).contains(&x) && (at.y..at.y + at.h).contains(&y)
}

/// A part of the window laid out, not painted: boxes, words, where a click lands, and what moves.
struct Plan<'a> {
    /// In the order of `Pen`.
    texts: &'a [Text; 7],
    scale: f32,
    fills: Vec<(Shape, Color)>,
    /// The small screens ([`desks`]).
    desks: Vec<desks::Laid>,
    /// How, what, its top left corner and the room it has.
    words: Vec<(Pen, String, f32, f32, f32)>,
    /// Flags, by their languages. (`Leaf` doesn't keep them: beside each goes its name.)
    flags: Vec<(Shape, &'static str)>,
    /// Boxes over the plates, as the words are. (`Leaf` doesn't keep them: they change only when the words of
    /// their row do.)
    over: Vec<(Shape, Color)>,
    /// The logos of the AI's providers, and the glyphs that can go dim as they do: where each is, how wide, and how much of
    /// it is seen.
    logos: Vec<(Emblem, (f32, f32), f32, f32)>,
    spots: Vec<(Shape, Act)>,
    /// What has no words of its own, and what it says when the pointer rests on it ([`hint`]).
    tips: Vec<(Shape, String)>,
    moving: Vec<Moving>,
    dots: Vec<Dot>,
    /// On a light accent, the plates what is written on is dark ([`Plan::ink`]).
    inked: Vec<Shape>,
    /// The sliders' numbers, which change without a paint: where, how much of it is seen, and what it says.
    numbers: Vec<(f32, f32, f32, String)>,
    /// A row that says what passes outside the settings: where it is, and what is on it, from its own corner. It has
    /// a surface of its own, so that nothing else is painted when it changes.
    news: Option<(Shape, Box<Plan<'a>>)>,
    /// The updater's card, which says what passes outside them too.
    update: Option<updates::Laid>,
    /// The Performance page's numbers and lines, which change while one looks.
    usage: Option<usage::Places>,
    /// Where the Icons page has the icons themselves; and the app chosen in it.
    icons: Option<icons::Places>,
    picked: Option<String>,
    /// What there is to be found in it, and the part of the page being laid out.
    named: Vec<seek::Named>,
    section: String,
    /// Its cards; and which colour is being picked.
    cards: Vec<icons::Laid<'a>>,
    free: Option<Hue>,
    /// In macOS' look what doesn't apply isn't there: one who has a Mac would look for no such thing.
    mac: bool,
    /// How high a row is.
    row: f32,
    /// The cards that unfold: the Widgets page's, and one in the Content page. And what is being done in them.
    widgets: Vec<widgets::Laid<'a>>,
    doing: Option<&'a Doing>,
}

impl<'a> Plan<'a> {
    fn new(texts: &'a [Text; 7], scale: f32) -> Self {
        Plan { texts, scale, fills: Vec::new(), desks: Vec::new(), words: Vec::new(), flags: Vec::new(), over: Vec::new(), logos: Vec::new(), spots: Vec::new(), tips: Vec::new(), moving: Vec::new(), dots: Vec::new(), inked: Vec::new(), numbers: Vec::new(), news: None, update: None, usage: None, icons: None, picked: None, named: Vec::new(), section: String::new(), cards: Vec::new(), free: None, mac: false, row: (ROW * scale).round(), widgets: Vec::new(), doing: None }
    }
}

impl Plan<'_> {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    fn fill(&mut self, at: Shape, tint: Color) {
        self.fills.push((at, tint));
    }

    fn wide(&self, pen: Pen, what: &str) -> Result<f32> {
        // (With no scale it is only to hear what there is in it, `seek::known`: to measure it all is nearly all of the time it takes.)
        if self.scale == 0.0 { Ok(0.0) } else { Ok(self.texts[pen as usize].measure(what)?.0) }
    }

    /// A line of `what`, its middle at the height of `y`.
    fn word(&mut self, pen: Pen, what: &str, x: f32, y: f32, room: f32) -> Result<()> {
        let h = if self.scale == 0.0 { return Ok(()) } else { self.texts[pen as usize].measure(what)?.1 };
        self.words.push((pen, what.to_string(), x, (y - h / 2.0).round(), room));
        Ok(())
    }

    fn paint_fills(&self, dc: &Context) -> Result<()> {
        self.fills.iter().try_for_each(|(at, tint)| fill(dc, *at, *tint))
    }

    /// On a light accent white is lost: what is on a plate that is all lit is to be dark. (Before the plates are sent
    /// back to where they were: it is where they go that counts.)
    fn ink(&mut self) {
        if accent::is_light() {
            let lit = self.moving.iter().filter(|m| !m.knob && m.opacity == 1.0).map(|m| m.at);
            self.inked.extend(lit.filter(|at| self.words.iter().any(|(_, _, x, y, _)| at.has(*x, *y))));
        }
    }

    /// The same of the boxes drawn from the `first` on, on the plate just laid.
    fn ink_over(&mut self, first: usize) {
        if let Some(lit) = self.moving.last().filter(|m| accent::is_light() && m.opacity == 1.0) {
            self.over[first..].iter_mut().filter(|(box_, _)| lit.at.has(box_.x, box_.y)).for_each(|(_, tint)| *tint = accent::ink(accent::now(), accent::WORDS));
            self.inked.push(lit.at);
        }
    }

    fn paint_words(&self, dc: &Context) -> Result<()> {
        self.words.iter().try_for_each(|(pen, what, x, y, room)| {
            let pen = &self.texts[*pen as usize];
            if self.inked.iter().any(|at| at.has(*x, *y)) {
                return pen.tinted(accent::ink(accent::now(), accent::WORDS)).draw(dc, what, *x, *y, *room);
            }
            pen.draw(dc, what, *x, *y, *room)
        })?;
        for (at, language) in &self.flags {
            // (A language without one, and Windows' own whichever it is, have a globe.)
            if !flag(dc, language, *at)? {
                let (globe, pen) = ("\u{E774}", &self.texts[Pen::Glyph as usize]);
                let (w, h) = pen.measure(globe)?;
                pen.draw(dc, globe, at.x + (at.w - w) / 2.0, at.y + (at.h - h) / 2.0, f32::MAX)?;
            }
        }
        self.logos.iter().try_for_each(|(what, at, wide, seen)| match what {
            Emblem::Brand(ai) => brand(dc, *ai, *at, *wide, *seen),
            Emblem::Lumbi => lumbak_compose::logo(dc, lumbak_compose::HEAD, *at, *wide, Color { A: (seen * 255.0) as u8, ..WHITE }),
            Emblem::Glyph(sign) => {
                let pen = self.texts[Pen::Glyph as usize].tinted(Color { A: (seen * 255.0) as u8, ..WHITE });
                let (w, h) = pen.measure(sign)?;
                pen.draw(dc, sign, at.0 + ((wide - w) / 2.0).round(), at.1 + ((wide - h) / 2.0).round(), f32::MAX)
            }
        })?;
        self.over.iter().try_for_each(|(at, tint)| fill(dc, *at, *tint))
    }

    /// Things to choose one of, side by side in one raised pill that ends at `right`, as `segments` has words: each
    /// `wide` across and drawn by `draw`. Where it starts.
    fn choices<T: Copy>(&mut self, wide: f32, all: &[(T, Act, bool)], (right, y): (f32, f32), draw: fn(&mut Self, T, Shape) -> Result<()>, awake: bool) -> Result<f32> {
        let (w, h, seen) = (self.px(wide), self.px(30.0), if awake { 1.0 } else { ASLEEP });
        let left = right - w * all.len() as f32;
        self.fill(Shape { x: left, y: y - h / 2.0, w: right - left, h, r: h / 2.0 }, RAISED);
        let place = |n: usize| Shape { x: left + w * n as f32, y: y - h / 2.0, w, h, r: h / 2.0 };
        let (first, dots) = (self.over.len(), self.dots.len());
        for (n, (what, to, _)) in all.iter().enumerate() {
            draw(self, *what, place(n))?;
            if awake {
                self.spots.push((place(n), to.clone()));
            }
        }
        self.over[first..].iter_mut().for_each(|(_, tint)| tint.A = (tint.A as f32 * seen) as u8);
        self.dots[dots..].iter_mut().for_each(|dot| dot.opacity *= seen);
        // (None of them, for a value that only the file can have: the plate is there, out of sight.)
        let lit = all.iter().position(|a| a.2);
        self.moving.push(Moving { at: place(lit.unwrap_or(0)), opacity: if lit.is_some() { seen } else { 0.0 }, knob: false });
        Ok(left)
    }

    /// A mark of the Start menu's tile in the middle of its place.
    fn mark(&mut self, icon: StartIcon, at: Shape) -> Result<()> {
        let side = self.px(GLYPH);
        if icon == StartIcon::Own {
            let sign = "\u{E8B9}"; // a picture
            let w = self.wide(Pen::Glyph, sign)?;
            return self.word(Pen::Glyph, sign, at.x + ((at.w - w) / 2.0).round(), at.y + at.h / 2.0, f32::MAX);
        }
        self.over.extend(start::mark(icon, at.x + ((at.w - side) / 2.0).round(), at.y + ((at.h - side) / 2.0).round(), side, self.scale));
        Ok(())
    }

    /// A switch ending at `right`, its middle at `y`. With nothing for a click to do, it isn't built yet.
    fn switch(&mut self, on: bool, to: Option<Act>, right: f32, y: f32, awake: bool) -> Result<f32> {
        let (w, h, seen) = (self.px(44.0), self.px(24.0), if awake { 1.0 } else { ASLEEP });
        let at = Shape { x: right - w, y: y - h / 2.0, w, h, r: h / 2.0 };
        self.fill(at, Color { A: if on && to.is_none() { 70 } else { 36 }, ..WHITE });
        let Some(to) = to else {
            self.fill(knob(at, on, self.scale), Color { A: 120, ..WHITE });
            return self.soon(at.x - self.px(10.0), y);
        };
        self.moving.push(Moving { at, opacity: if on { seen } else { 0.0 }, knob: false });
        self.moving.push(Moving { at: knob(at, on, self.scale), opacity: seen, knob: true });
        if awake {
            self.spots.push((at, to));
        }
        Ok(at.x)
    }

    /// "Soon", ending at `right` with its middle at `y`. Where it starts.
    fn soon(&mut self, right: f32, y: f32) -> Result<f32> {
        let what = crate::say("Soon", "Pronto");
        let (w, h) = (self.wide(Pen::Dim, what)? + self.px(16.0), self.px(22.0));
        self.fill(Shape { x: right - w, y: y - h / 2.0, w, h, r: h / 2.0 }, RAISED);
        self.word(Pen::Dim, what, right - w + self.px(8.0), y, f32::MAX)?;
        Ok(right - w)
    }

    /// Words side by side in one raised pill that ends at `right`, its middle at `y`: where each is.
    fn segments(&mut self, words: &[&str], pen: Pen, right: f32, y: f32) -> Result<Vec<Shape>> {
        let (h, pad) = (self.px(30.0), self.px(14.0));
        let wides = words.iter().map(|word| Ok(self.wide(pen, word)? + 2.0 * pad)).collect::<Result<Vec<f32>>>()?;
        let mut x = right - wides.iter().sum::<f32>();
        self.fill(Shape { x, y: y - h / 2.0, w: right - x, h, r: h / 2.0 }, RAISED);
        let mut places = Vec::new();
        for (word, w) in words.iter().zip(wides) {
            self.word(pen, word, x + pad, y, f32::MAX)?;
            places.push(Shape { x, y: y - h / 2.0, w, h, r: h / 2.0 });
            x += w;
        }
        Ok(places)
    }

    /// A control ending at `right`, its middle at `y`, and whether it has a say. Where it starts.
    fn control(&mut self, control: &Control, right: f32, y: f32, awake: bool) -> Result<f32> {
        // One with no say shows how it is, dimly, and takes no click.
        let (pen, seen) = if awake { (Pen::Face, 1.0) } else { (Pen::Faint, ASLEEP) };
        let first = |places: &[Shape]| places.first().map_or(right, |at| at.x);
        match control {
            Control::Words(words) => {
                let built = words.iter().any(|(_, to, _)| to.is_some());
                let names: Vec<&str> = words.iter().map(|w| w.0).collect();
                let places = self.segments(&names, if built { pen } else { Pen::Dim }, right, y)?;
                for ((_, to, lit), at) in words.iter().zip(&places) {
                    match (lit, built) {
                        (true, true) => self.moving.push(Moving { at: *at, opacity: seen, knob: false }),
                        (true, false) => self.fill(*at, Color { A: 30, ..WHITE }),
                        _ => {}
                    }
                    if let Some(to) = to.as_ref().filter(|_| awake) {
                        self.spots.push((*at, Act::Become(to.clone())));
                    }
                }
                if built { Ok(first(&places)) } else { self.soon(first(&places) - self.px(10.0), y) }
            }
            Control::Switch(on, to) => self.switch(*on, to.clone().map(Act::Become), right, y, awake),
            Control::Turn(on, ask) => self.switch(*on, Some(Act::Icons(ask.clone())), right, y, awake),
            Control::Admin(on) => self.switch(*on, Some(Act::Admin), right, y, awake),
            Control::Marks(marks) => {
                let boxes = self.over.len();
                let left = self.choices(38.0, marks, (right, y), Self::mark, awake)?;
                if awake {
                    let (w, h) = (self.px(38.0), self.px(30.0));
                    self.tips.extend(marks.iter().enumerate().map(|(n, (icon, ..))| (Shape { x: left + w * n as f32, y: y - h / 2.0, w, h, r: 0.0 }, start::called(*icon).to_string())));
                }
                self.ink_over(boxes);
                Ok(left)
            }
            Control::Swatches(swatches) => self.choices(30.0, swatches, (right, y), Self::swatch, awake),
            Control::Signs(signs) => {
                let boxes = self.over.len();
                let left = self.choices(26.0, signs, (right, y), Self::sign, awake)?;
                self.ink_over(boxes);
                Ok(left)
            }
            Control::Slider(dial, value) => {
                let (least, most, _) = dial.range();
                let part = (value - least) as f32 / (most - least) as f32;
                let (w, high, side) = (self.px(190.0), self.px(4.0), self.px(KNOB));
                let track = Shape { x: right - w, y: (y - high / 2.0).round(), w, h: high, r: high / 2.0 };
                self.fill(track, Color { A: 46, ..WHITE });
                let x = (track.x + (w - side) * part).round();
                self.moving.push(Moving { at: Shape { w: x - track.x + side / 2.0, ..track }, opacity: seen, knob: false });
                self.moving.push(Moving { at: Shape { x, y: y - side / 2.0, w: side, h: side, r: side / 2.0 }, opacity: seen, knob: true });
                if awake {
                    self.spots.push((Shape { x: track.x, y: y - self.px(15.0), w, h: self.px(30.0), r: 0.0 }, Act::Slide(*dial)));
                }
                // The number has the room of its widest.
                let (_, th) = self.texts[Pen::Face as usize].measure("0")?;
                let left = track.x - self.px(12.0) - self.wide(Pen::Face, &dial.said(most))?;
                self.numbers.push((left, (y - th / 2.0).round(), seen, dial.said(*value)));
                Ok(left)
            }
            Control::Button(what, to) => {
                let at = self.segments(&[what], if to.is_some() { Pen::Face } else { Pen::Faint }, right, y)?;
                if let (Some(at), Some(to)) = (at.first(), to) {
                    self.spots.push((*at, to.clone()));
                }
                Ok(first(&at))
            }
            Control::Icons(buttons) => {
                let mut left = right;
                for (what, ask) in buttons.iter().rev() {
                    let at = self.segments(&[what], if ask.is_some() { Pen::Face } else { Pen::Faint }, left, y)?[0];
                    if let Some(ask) = ask {
                        self.spots.push((at, Act::Icons(ask.clone())));
                    }
                    left = at.x - self.px(8.0);
                }
                Ok(left + self.px(8.0))
            }
            Control::Language(language) => self.language(*language, right, y),
            Control::Said(what) => {
                let w = self.wide(Pen::Dim, what)?;
                self.word(Pen::Dim, what, right - w, y, f32::MAX)?;
                Ok(right - w)
            }
        }
    }

    /// Rows on one raised card from `y` down, each with its name, what it is about and its control.
    /// Where the card ends.
    fn rows(&mut self, x: f32, y: f32, w: f32, rows: &[Row]) -> Result<f32> {
        let there = rows.iter().filter(|row| row.3 || !self.mac).count();
        if there == 0 {
            return Ok(y);
        }
        self.fill(Shape { x, y, w, h: self.row * there as f32, r: self.px(if self.mac { 12.0 } else { 16.0 }) }, RAISED);
        self.lines(x, y, w, rows, false)
    }

    /// The rows by themselves, on a card there is already. `under`: something of it is over the first. Where they end.
    fn lines(&mut self, x: f32, y: f32, w: f32, rows: &[Row], under: bool) -> Result<f32> {
        let (row, pad) = (self.row, self.px(18.0));
        let mac = self.mac;
        let there = || rows.iter().filter(|row| row.3 || !mac);
        for (n, (name, about, control, awake)) in there().enumerate() {
            let top = y + row * n as f32;
            self.name(name, about, top, top + row);
            if n > 0 || under {
                self.fill(Shape { x: x + pad, y: top, w: w - 2.0 * pad, h: 1.0, r: 0.0 }, Color { A: 20, ..WHITE });
            }
            let left = self.control(control, x + w - pad, top + row / 2.0, *awake)?;
            let room = left - self.px(14.0) - x - pad;
            let pens = if *awake { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) };
            // (With nothing more to say of it, the name has the middle.)
            self.word(pens.0, name, x + pad, top + row / 2.0 - if about.is_empty() { 0.0 } else { self.px(9.0) }, room)?;
            if !about.is_empty() {
                self.word(pens.1, about, x + pad, top + row / 2.0 + self.px(10.0), room)?;
            }
        }
        Ok(y + row * there().count() as f32)
    }

    /// A card for each of `all`, one beside another: its picture, and its name on the plate that goes to the
    /// one chosen. Asleep they are dim and take no click. Where they end.
    fn cards<T: Copy>(&mut self, at: (f32, f32, f32), all: &[(T, &str, Settings, bool)], draw: fn(&mut Self, T, Shape), awake: bool) -> Result<f32> {
        let all: Vec<_> = all.iter().map(|(what, said, to, lit)| (*what, *said, Act::Become(to.clone()), *lit)).collect();
        self.cards_that(at, &all, draw, awake)
    }

    /// The same, each with what a click on it does.
    fn cards_that<T: Copy>(&mut self, (x, y, wide): (f32, f32, f32), all: &[(T, &str, Act, bool)], draw: fn(&mut Self, T, Shape), awake: bool) -> Result<f32> {
        let (pen, seen) = if awake { (Pen::Face, 1.0) } else { (Pen::Faint, ASLEEP) };
        let (gap, pad, pic, name) = (self.px(12.0), self.px(8.0), self.px(CARD.0), self.px(30.0));
        // (More than four don't fit side by side with their names.)
        let across = if all.len() > 4 { 3 } else { all.len() };
        let w = ((wide - gap * (across - 1) as f32) / across as f32).floor();
        let high = pad + pic + pad + name + pad;
        let top = y;
        for (n, (what, said, to, lit)) in all.iter().enumerate() {
            let y = top + (n / across) as f32 * (high + gap);
            let at = Shape { x: x + (n % across) as f32 * (w + gap), y, w, h: high, r: self.px(14.0) };
            self.fill(at, RAISED);
            self.name(said, "", y, y + high);
            self.desk(seen, Shape { x: at.x + pad, y: y + pad, w: w - 2.0 * pad, h: pic, r: 0.0 }, |plan, at| draw(plan, *what, at));
            let plate = Shape { x: at.x + pad, y: y + pad + pic + pad, w: w - 2.0 * pad, h: name, r: name / 2.0 };
            if *lit {
                self.moving.push(Moving { at: plate, opacity: seen, knob: false });
            }
            let (wide, room) = (self.wide(pen, said)?, plate.w - 2.0 * pad);
            self.word(pen, said, plate.x + ((plate.w - wide.min(room)) / 2.0).round(), plate.y + name / 2.0, room)?;
            if awake {
                self.spots.push((at, to.clone()));
            }
        }
        Ok(top + all.len().div_ceil(across) as f32 * (high + gap) - gap)
    }

    /// The looks offered from `top` down, each with its picture: so many at most on a line, ours first and under them those that are as a system's. Where they end.
    /// With a switch on those that have a pack of icons (`icons`).
    fn looks(&mut self, x: f32, mut top: f32, inner: f32, most: usize, chosen: &Settings) -> Result<f32> {
        // What shows is the look in use: one that isn't offered can be in the file, but not on screen.
        let using = looks().into_iter().find(|(look, _)| *look == chosen.look).map_or(settings::Look::Islands, |l| l.0);
        let (gap, (pic, card)) = (self.px(12.0), (self.px(CARD.0), self.px(CARD.1)));
        // (macOS' is beside ours: each heading is over its first.)
        for (named, some) in [(&[("lumbak", 0), ("macOS", 2)][..], &looks()[..3]), (&[("Windows", 0)], &looks()[3..])] {
            let across = some.len().clamp(3, most);
            let w = ((inner - gap * (across - 1) as f32) / across as f32).floor();
            for (name, first) in named {
                self.word(Pen::Dim, name, x + *first as f32 * (w + gap), top + self.px(8.0), f32::MAX)?;
            }
            top += self.px(24.0);
            for (n, (look, name)) in some.iter().enumerate() {
                if n > 0 && n % across == 0 { top += card + gap; }
                let at = Shape { x: x + (n % across) as f32 * (w + gap), y: top, w, h: card, r: self.px(14.0) };
                let lit = *look == using;
                self.name(name, "", top, top + card);
                self.fill(at, if lit { Color { A: 70, ..accent::now() } } else { RAISED });
                self.desk(1.0, Shape { x: at.x + self.px(8.0), y: at.y + self.px(8.0), w: w - self.px(16.0), h: pic, r: 0.0 }, |plan, at| plan.picture(*look, at));
                let mid = at.y + self.px(8.0) + pic + (card - pic - self.px(8.0)) / 2.0;
                self.word(Pen::Face, name, at.x + self.px(12.0), mid, f32::MAX)?;
                if lit {
                    let x = at.x + w - self.px(12.0) - self.wide(Pen::Glyph, "\u{E73E}")?;
                    self.word(Pen::Glyph, "\u{E73E}", x, mid, f32::MAX)?;
                }
                self.spots.push((at, Act::Become(Settings { look: *look, ..chosen.clone() })));
            }
            top += card + self.px(14.0);
        }
        Ok(top - self.px(14.0))
    }

    /// A small screen with the bar as `look` has it.
    fn picture(&mut self, look: settings::Look, at: Shape) {
        use settings::Look::*;
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = |x: f32, y: f32, w: f32, h: f32, r: f32, tint: Color| self.fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint));
        // Two windows, the one in front with something in it.
        block((at.w * 0.5).round(), px(18.0), (at.w * 0.36).round(), (at.h * 0.42).round(), px(3.0), Color { A: 34, ..WHITE });
        block(px(14.0), px(10.0), (at.w * 0.44).round(), (at.h * 0.5).round(), px(3.0), Color { A: 72, ..WHITE });
        for (y, wide, a) in [(15.0, 0.14, 190), (23.0, 0.36, 90), (29.0, 0.30, 90), (35.0, 0.20, 90)] {
            block(px(20.0), px(y), (at.w * wide).round(), px(3.0), px(1.5), Color { A: a, ..WHITE });
        }
        let light = Color { A: 215, ..WHITE };
        let span = |n: usize, size: f32| n as f32 * (size + px(3.0)) - px(3.0);
        // Dots for the apps, from `x` on: so many of them, so big and so round.
        macro_rules! dots {
            ($x:expr, $mid:expr, $n:expr, $size:expr, $r:expr) => {
                for i in 0..$n {
                    block($x + i as f32 * ($size + px(3.0)), $mid - $size / 2.0, $size, $size, $r, if i == 1 { accent::now() } else { light });
                }
            };
        }
        match look {
            // Pills that float: the one that changes, the apps, the status and the clock.
            Islands => {
                let (h, gap, wides) = (px(11.0), px(4.0), [px(26.0), px(52.0), px(20.0), px(24.0)]);
                let (y, mut x) = (at.h - px(5.0) - h, ((at.w - wides.iter().sum::<f32>() - 3.0 * gap) / 2.0).round());
                for (n, w) in wides.into_iter().enumerate() {
                    block(x, y, w, h, h / 2.0, DARK);
                    match n {
                        1 => dots!(x + ((w - span(5, px(5.0))) / 2.0).round(), y + h / 2.0, 5, px(5.0), px(2.5)),
                        _ => block(x + px(6.0), y + h / 2.0 - px(1.5), w - px(12.0), px(3.0), px(1.5), Color { A: 120, ..WHITE }),
                    }
                    x += w + gap;
                }
            }
            // One bar of the same glass, against the edge.
            Base | Windows11 => {
                let h = px(13.0);
                block(0.0, at.h - h, at.w, h, px(4.0), DARK);
                dots!(((at.w - span(6, px(5.0))) / 2.0).round(), at.h - h / 2.0, 6, px(5.0), px(2.5));
                block(at.w - px(22.0), at.h - h / 2.0 - px(1.5), px(16.0), px(3.0), px(1.5), Color { A: 120, ..WHITE });
            }
            // The Dock with its icons and the dots under them, and the menu bar over it all.
            Macos => {
                let (bar, h) = (px(7.0), px(14.0));
                block(0.0, 0.0, at.w, bar, px(3.0), Color { A: 90, R: 10, G: 12, B: 18 });
                block(px(5.0), px(2.0), px(3.0), px(3.0), px(1.5), light);
                for (x, w, a) in [(px(11.0), px(14.0), 215), (at.w - px(38.0), px(3.0), 170), (at.w - px(32.0), px(3.0), 170), (at.w - px(26.0), px(3.0), 170), (at.w - px(20.0), px(15.0), 170)] {
                    block(x, bar / 2.0 - px(1.0), w, px(2.0), px(1.0), Color { A: a, ..WHITE });
                }
                let (icon, gap) = (px(8.0), px(3.0));
                let wide = 6.0 * icon + 5.0 * gap + px(7.0);
                let (x, y) = (((at.w - wide) / 2.0).round(), at.h - px(3.0) - h);
                block(x, y, wide, h, px(4.5), Color { A: 120, R: 120, G: 128, B: 150 });
                for n in 0..6 {
                    let x = x + px(3.5) + n as f32 * (icon + gap);
                    block(x, y + px(2.5), icon, icon, px(2.0), if n == 1 { accent::now() } else { light });
                    if n % 2 == 1 {
                        block(x + (icon - px(1.5)) / 2.0, y + h - px(2.5), px(1.5), px(1.5), px(0.75), light);
                    }
                }
            }
            // Flat and square: the button, and the apps from the left.
            Windows10 => {
                let h = px(12.0);
                block(0.0, at.h - h, at.w, h, px(3.0), Color { A: 255, R: 12, G: 12, B: 14 });
                block(px(5.0), at.h - h / 2.0 - px(3.0), px(6.0), px(6.0), 0.0, light);
                dots!(px(18.0), at.h - h / 2.0, 5, px(6.0), 0.0);
                block(at.w - px(22.0), at.h - h / 2.0 - px(1.5), px(16.0), px(3.0), 0.0, Color { A: 120, ..WHITE });
            }
            // Flat too, in the window's colour: the four panes, and a plate under each app that is open.
            Windows81 => {
                let (h, side) = (px(13.0), px(3.0));
                let mid = at.h - (h / 2.0).round();
                block(0.0, at.h - h, at.w, h, px(3.0), Color { A: 255, R: 43, G: 108, B: 158 });
                for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    block(px(5.0) + x * (side + 1.0), mid - side + y * (side + 1.0), side, side, 0.0, light);
                }
                for i in 0..4 {
                    let x = px(17.0) + i as f32 * px(15.0);
                    if i < 2 {
                        block(x, at.h - h + 1.0, px(14.0), h - 2.0, 0.0, Color { A: if i == 0 { 130 } else { 60 }, ..WHITE });
                    }
                    block(x + px(4.0), mid - px(3.0), px(6.0), px(6.0), 0.0, light);
                }
                block(at.w - px(22.0), mid - px(1.5), px(16.0), px(3.0), 0.0, Color { A: 170, ..WHITE });
            }
            // Clear glass with a shine along its top, the round button and a box for each app.
            Windows7 => {
                let h = px(15.0);
                block(0.0, at.h - h, at.w, h, px(3.0), Color { A: 150, R: 150, G: 190, B: 232 });
                block(0.0, at.h - h, at.w, 1.0, 0.0, Color { A: 130, ..WHITE });
                block(px(4.0), at.h - h / 2.0 - px(5.5), px(11.0), px(11.0), px(5.5), Color { A: 255, R: 36, G: 110, B: 206 });
                block(px(7.5), at.h - h / 2.0 - px(2.0), px(4.0), px(4.0), px(2.0), light);
                for i in 0..3 {
                    block(px(20.0) + i as f32 * px(21.0), at.h - h / 2.0 - px(5.0), px(18.0), px(10.0), px(2.0), Color { A: if i == 0 { 120 } else { 60 }, ..WHITE });
                }
                block(at.w - px(22.0), at.h - h / 2.0 - px(1.5), px(16.0), px(3.0), px(1.5), Color { A: 170, ..WHITE });
            }
            // Low and nearly black, lighter in its upper half, with the button out over it and a title in each box.
            WindowsVista => {
                let h = px(11.0);
                block(0.0, at.h - h, at.w, h, px(3.0), Color { A: 250, R: 10, G: 16, B: 22 });
                block(0.0, at.h - h, at.w, (h / 2.0).round(), px(3.0), Color { A: 90, ..WHITE });
                block(px(3.0), at.h - px(13.0), px(13.0), px(13.0), px(6.5), Color { A: 255, R: 20, G: 40, B: 60 });
                block(px(4.0), at.h - px(12.0), px(11.0), px(11.0), px(5.5), Color { A: 255, R: 36, G: 110, B: 206 });
                block(px(7.5), at.h - px(8.5), px(4.0), px(4.0), px(2.0), light);
                for i in 0..2 {
                    let x = px(20.0) + i as f32 * px(33.0);
                    block(x, at.h - h + px(1.5), px(31.0), h - px(3.0), px(1.5), if i == 0 { Color { A: 70, ..WHITE } } else { Color { A: 190, R: 6, G: 8, B: 12 } });
                    block(x + px(3.0), at.h - h / 2.0 - px(2.0), px(4.0), px(4.0), px(1.0), if i == 1 { accent::now() } else { light });
                    block(x + px(9.0), at.h - h / 2.0 - px(1.0), px(17.0), px(2.0), px(1.0), light);
                }
                block(at.w - px(16.0), at.h - h / 2.0 - px(1.0), px(12.0), px(2.0), px(1.0), light);
            }
        }
    }

    /// A small screen with the bar at `edge`: pills that float, one bar of their glass, or one flat bar in Windows 10's look.
    fn placed(&mut self, (edge, look): (Edge, settings::Look), at: Shape) {
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let ((long, deep), flat, base) = (edge.pair((at.w, at.h)), look.flat(), look == settings::Look::Base);
        // (As if it lay on the bottom, like the bar itself.)
        let mut block = |x: f32, y: f32, w: f32, h: f32, r: f32, tint: Color| {
            let [x, y, w, h] = edge.turn([x, y, w, h], deep);
            self.fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint));
        };
        let (h, dot, gap) = (px(11.0), px(5.0), px(3.0));
        let (y, apps, r) = (deep - h - if flat || base { 0.0 } else { px(4.0) }, 3.0 * dot + 2.0 * gap, if flat { 0.0 } else { dot / 2.0 });
        // (macOS': the Dock there, and the menu bar over the screen whatever the edge.)
        if look == settings::Look::Macos {
            let wide = apps + 2.0 * gap;
            let x = ((long - wide) / 2.0).round();
            block(x, y, wide, h, gap, DARK);
            for n in 0..3 {
                block(x + gap + n as f32 * (dot + gap), y + (h - dot) / 2.0, dot, dot, 0.3 * dot, if n == 1 { accent::now() } else { Color { A: 215, ..WHITE } });
            }
            return self.fills.push((Shape { w: at.w, h: px(6.0), r: gap, ..at }, DARK));
        }
        let x = if flat {
            block(0.0, y, long, h, gap, Color { A: 255, R: 12, G: 12, B: 14 });
            px(6.0)
        } else if base {
            block(0.0, y, long, h, gap, DARK);
            ((long - apps) / 2.0).round()
        } else {
            // (The apps' pill, and a short one at each side.)
            let (wide, short) = (apps + 2.0 * gap, px(14.0));
            let x = ((long - wide) / 2.0).round();
            for (x, w) in [(x - gap - short, short), (x, wide), (x + wide + gap, short)] {
                block(x, y, w, h, h / 2.0, DARK);
            }
            x + gap
        };
        for n in 0..3 {
            block(x + n as f32 * (dot + gap), y + (h - dot) / 2.0, dot, dot, r, if n == 1 { accent::now() } else { Color { A: 215, ..WHITE } });
        }
    }

    /// A small screen with the windows' switcher on it, as `style` has it.
    fn switcher(&mut self, style: AltTab, at: Shape) {
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = |x: f32, y: f32, w: f32, h: f32, r: f32, tint: Color| self.fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint));
        let window = Color { A: 120, ..WHITE };
        // The panel, in the middle: how big it is, and what is on it.
        let mut panel = |w: f32, h: f32, r: f32, tint: Color| {
            let corner = (((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round());
            block(corner.0, corner.1, w, h, r, tint);
            corner
        };
        match style {
            // Its own grey, and a line around the one chosen.
            AltTab::Windows => {
                let (x, y) = panel(px(108.0), px(48.0), px(5.0), Color { A: 255, R: 58, G: 60, B: 66 });
                block(x + px(38.0), y + px(6.0), px(32.0), px(36.0), px(4.0), Color { A: 230, ..WHITE });
                block(x + px(40.0), y + px(8.0), px(28.0), px(32.0), px(3.0), Color { A: 255, R: 58, G: 60, B: 66 });
                for n in 0..3 {
                    block(x + px(8.0 + 34.0 * n as f32), y + px(16.0), px(24.0), px(22.0), px(1.0), window);
                    block(x + px(8.0 + 34.0 * n as f32), y + px(10.0), px(12.0), px(3.0), 0.0, window);
                }
            }
            AltTab::Pictures => {
                let (x, y) = panel(px(108.0), px(48.0), px(9.0), DARK);
                block(x + px(37.0), y + px(5.0), px(34.0), px(38.0), px(6.0), Color { A: 110, ..accent::now() });
                for n in 0..3 {
                    block(x + px(8.0 + 33.0 * n as f32), y + px(17.0), px(26.0), px(22.0), px(3.0), window);
                    block(x + px(8.0 + 33.0 * n as f32), y + px(9.0), px(4.0), px(4.0), px(1.5), Color { A: 215, ..WHITE });
                    block(x + px(14.0 + 33.0 * n as f32), y + px(9.5), px(14.0), px(3.0), px(1.5), window);
                }
            }
            // No panel: one in front of the others, its name under it, and the dots.
            AltTab::Carousel => {
                let mid = (at.w / 2.0).round();
                let foot = ((at.h - px(62.0)) / 2.0).round();
                for (out, w, h, light) in [(39.0, 24.0, 26.0, 90), (24.0, 32.0, 32.0, 140), (0.0, 48.0, 40.0, 226)] {
                    for side in if out == 0.0 { &[1.0][..] } else { &[-1.0, 1.0] } {
                        block(mid + side * px(out) - (px(w) / 2.0).round(), foot + ((px(40.0) - px(h)) / 2.0).round(), px(w), px(h), px(4.0), Color { A: 255, R: light, G: light + 4, B: light + 16 });
                    }
                }
                block(mid - px(17.0), foot + px(45.0), px(34.0), px(9.0), px(4.5), DARK);
                block(mid - px(13.0), foot + px(47.5), px(4.0), px(4.0), px(1.5), Color { A: 215, ..WHITE });
                block(mid - px(6.0), foot + px(48.0), px(18.0), px(3.0), px(1.5), window);
                for (x, w, tint) in [(-11.0, 3.0, window), (-5.0, 10.0, accent::now()), (8.0, 3.0, window)] {
                    block(mid + px(x), foot + px(58.0), px(w), px(3.0), px(1.5), tint);
                }
            }
            AltTab::Icons => {
                let (x, y) = panel(px(100.0), px(38.0), px(9.0), DARK);
                block(x + px(27.0), y + px(4.0), px(22.0), px(22.0), px(6.0), Color { A: 110, ..accent::now() });
                for n in 0..4 {
                    block(x + px(8.0 + 23.0 * n as f32), y + px(8.0), px(14.0), px(14.0), px(4.0), Color { A: 215, ..WHITE });
                }
                block(x + px(34.0), y + px(29.0), px(32.0), px(3.0), px(1.5), window);
            }
            AltTab::List => {
                let (x, y) = panel(px(108.0), px(56.0), px(9.0), DARK);
                block(x + px(4.0), y + px(15.0), px(46.0), px(12.0), px(4.0), Color { A: 110, ..accent::now() });
                for n in 0..4 {
                    block(x + px(8.0), y + px(7.0 + 12.0 * n as f32), px(5.0), px(5.0), px(1.5), Color { A: 215, ..WHITE });
                    block(x + px(17.0), y + px(8.0 + 12.0 * n as f32), px([28.0, 22.0, 26.0, 18.0][n]), px(3.0), px(1.5), window);
                }
                block(x + px(56.0), y + px(10.0), px(46.0), px(34.0), px(3.0), window);
            }
        }
    }

    /// The options of our own switcher, from `y` down: all of them asleep while it is Windows' that comes up. Where
    /// they end.
    fn switcher_rows(&mut self, (x, y, inner): (f32, f32, f32), chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (ours, air) = (chosen.alt_tab != AltTab::Windows, self.px(14.0));
        let with = |change: &dyn Fn(&mut Settings)| {
            let mut to = chosen.clone();
            change(&mut to);
            Some(to)
        };
        let size = |name, to| (name, with(&|s| s.alt_tab_size = to), chosen.alt_tab_size == to);
        let dims = chosen.alt_tab_behind == AltTabBehind::Dim;
        let end = self.rows(x, y, inner, &[
            (
                say("Show the keys", "Mostrar las teclas"),
                say("A line at the bottom says what each key does.", "Una línea abajo recuerda para qué sirve cada tecla."),
                Control::Switch(chosen.alt_tab_keys, with(&|s| s.alt_tab_keys ^= true)),
                ours,
            ),
            (
                say("Size", "Tamaño"),
                say("With many windows open, they get smaller to fit.", "Con muchas ventanas se reducen para que quepan."),
                Control::Words(&[size(say("Small", "Pequeño"), AltTabSize::Small), size(say("Medium", "Mediano"), AltTabSize::Medium), size(say("Large", "Grande"), AltTabSize::Large)]),
                ours,
            ),
            (
                say("Open from the bar", "Abrir desde la barra"),
                say("It comes out of the bar, not in the middle of the screen.", "Sale de la barra y no en el centro de la pantalla."),
                Control::Switch(chosen.alt_tab_docked, with(&|s| s.alt_tab_docked ^= true)),
                ours,
            ),
            (
                say("Dim the screen", "Oscurecer la pantalla"),
                say("While you choose a window.", "Mientras eliges una ventana."),
                Control::Switch(dims, with(&|s| s.alt_tab_behind = if dims { AltTabBehind::Nothing } else { AltTabBehind::Dim })),
                ours,
            ),
        ])?;
        let end = self.rows(x, end + air, inner, &[
            (
                say("Include minimised windows", "Incluir ventanas minimizadas"),
                "",
                Control::Switch(chosen.alt_tab_minimized, with(&|s| s.alt_tab_minimized ^= true)),
                ours,
            ),
            (
                say("Only this monitor's windows", "Solo las ventanas de este monitor"),
                say("Shows those on the monitor the mouse is on.", "Muestra las del monitor donde tienes el ratón."),
                Control::Switch(chosen.alt_tab_here, with(&|s| s.alt_tab_here ^= true)),
                ours,
            ),
            (
                say("Group by app", "Agrupar por app"),
                say("Each app shows once and takes you to its last window you used.", "Cada app sale una vez y te lleva a su última ventana usada."),
                Control::Switch(chosen.alt_tab_apps, with(&|s| s.alt_tab_apps ^= true)),
                ours,
            ),
        ])?;
        self.rows(x, end + air, inner, &[
            (
                say("Type to search", "Escribir para buscar"),
                say("Holding Alt, type the name of a window or an app.", "Con Alt pulsado, escribe el nombre de una ventana o app."),
                Control::Switch(chosen.alt_tab_search, with(&|s| s.alt_tab_search ^= true)),
                ours,
            ),
        ])
    }

    /// A small screen with the Start menu open on it, out of where `style` has it come from.
    fn starter(&mut self, style: StartMenu, at: Shape) {
        let s = self.scale;
        let px = |v: f32| (v * s).round();
        let mut block = |x: f32, y: f32, w: f32, h: f32, r: f32, tint: Color| self.fills.push((Shape { x: at.x + x, y: at.y + y, w, h, r }, tint));
        let (light, line) = (Color { A: 215, ..WHITE }, Color { A: 120, ..WHITE });
        // The menu: its field and the apps, `mid` its middle.
        let mut menu = |mid: f32, foot: f32, r: f32, tint: Color| {
            let (w, h) = (px(58.0), px(48.0));
            let (x, y) = ((mid - w / 2.0).round(), foot - h);
            block(x, y, w, h, r, tint);
            block(x + px(6.0), y + px(6.0), w - px(12.0), px(6.0), px(3.0), Color { A: 50, ..WHITE });
            for n in 0..8 {
                block(x + px(8.0 + 12.0 * (n % 4) as f32), y + px(18.0 + 13.0 * (n / 4) as f32), px(7.0), px(7.0), px(2.0), light);
            }
        };
        if style == StartMenu::Windows {
            menu(at.w / 2.0, at.h - px(16.0), px(5.0), Color { A: 255, R: 72, G: 75, B: 84 });
            block(0.0, at.h - px(13.0), at.w, px(13.0), px(3.0), Color { A: 255, R: 72, G: 75, B: 84 });
            for n in 0..5 {
                block((at.w / 2.0).round() + px(-19.0 + 8.0 * n as f32), at.h - px(9.0), px(5.0), px(5.0), px(1.5), if n == 0 { accent::now() } else { light });
            }
            return;
        }
        // macOS': in the middle, over the Dock.
        if self.mac {
            let (w, h) = (px(66.0), px(46.0));
            let (x, y, dock) = (((at.w - w) / 2.0).round(), px(7.0), px(74.0));
            block(x, y, w, h, px(8.0), DARK);
            block(x + px(7.0), y + px(6.0), px(26.0), px(3.0), px(1.5), line);
            for n in 0..10 {
                block(x + px(8.0 + 11.0 * (n % 5) as f32), y + px(16.0 + 14.0 * (n / 5) as f32), px(7.0), px(7.0), px(2.2), light);
            }
            block(((at.w - dock) / 2.0).round(), at.h - px(15.0), dock, px(12.0), px(4.0), DARK);
            for n in 0..7 {
                block(((at.w - dock) / 2.0).round() + px(5.0 + 9.5 * n as f32), at.h - px(12.5), px(7.0), px(7.0), px(2.2), if n == 0 { accent::now() } else { light });
            }
            return;
        }
        // Ours: the pill that changes, and the apps with the menu's tile before them (or none).
        let tile = style == StartMenu::Tile;
        let (h, y, pill, apps) = (px(11.0), at.h - px(16.0), px(34.0), px(56.0));
        let x = ((at.w - pill - px(4.0) - apps) / 2.0).round();
        let from = if tile { x + pill + px(4.0) + px(9.0) } else { x + pill / 2.0 };
        menu(from, y - px(3.0), px(9.0), DARK);
        block(x, y, pill, h, h / 2.0, if tile { DARK } else { accent::now() });
        block(x + px(8.0), y + px(4.0), pill - px(16.0), px(3.0), px(1.5), if tile { line } else { light });
        block(x + pill + px(4.0), y, apps, h, h / 2.0, DARK);
        for n in 0..5 {
            block(x + pill + px(4.0) + px(7.0 + 9.0 * n as f32), y + px(3.0), px(5.0), px(5.0), px(if n == 0 && tile { 1.0 } else { 2.5 }), if n == 0 && tile { accent::now() } else { light });
        }
    }

    /// The name of a part of a page, with its sign, from `top`; said to come soon if it isn't built. Where what
    /// it names starts.
    fn part(&mut self, sign: &str, name: &str, x: f32, top: f32, w: f32, soon: bool) -> Result<f32> {
        let mid = top + self.px(11.0);
        self.section.clear();
        self.name(name, "", top, top + self.px(34.0));
        self.section = name.into();
        self.word(Pen::Glyph, sign, x + self.px(4.0), mid, f32::MAX)?;
        self.word(if soon { Pen::Faint } else { Pen::Face }, name, x + self.px(32.0), mid, f32::MAX)?;
        if soon {
            self.soon(x + w, mid)?;
        }
        Ok(top + self.px(34.0))
    }

    /// A line under what ends at `end`, about all of it. Where it ends.
    fn note(&mut self, said: &str, x: f32, end: f32, room: f32) -> Result<f32> {
        self.word(Pen::Dim, said, x, end + self.px(22.0), room)?;
        Ok(end + self.px(32.0))
    }

    /// What our own Start menu is like, from `y` down: its tile, where it opens and what opens it; and what it
    /// shows. What the kind chosen doesn't have is asleep. Where it ends.
    fn start_rows(&mut self, chosen: &Settings, x: f32, y: f32, wide: f32) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let with = |change: &dyn Fn(&mut Settings)| {
            let mut to = chosen.clone();
            change(&mut to);
            to
        };
        let ours = !chosen.look.flat() && chosen.start_menu != StartMenu::Windows;
        let mac = chosen.look == settings::Look::Macos;
        let pill = ours && chosen.start_menu == StartMenu::Pill && !mac;
        let tile = ours && !pill;
        // (The user's own is always asked for: so is another in its place.)
        let act = |icon| if icon == StartIcon::Own { Act::Icons(own_icons::Ask::Start) } else { Act::Become(with(&|s| s.start_icon = icon)) };
        let marks = StartIcon::ALL.map(|(icon, _)| (icon, act(icon), icon == chosen.start_icon));
        let tints = icons::start_tints(chosen, self.free == Some(Hue::Start));
        let place = |to| Some(with(&|s| s.start_place = to));
        let over = chosen.start_place == StartPlace::Tile;
        // (True of its button and of the main pill: the page is the same for both.)
        let places = [(say("Where you click", "Donde haces clic"), place(StartPlace::Tile), over), (say("In the middle", "En el centro"), place(StartPlace::Middle), !over)];
        let width = (
            say("Width", "Ancho"),
            say("In columns. Or press its pencil and drag its side.", "En columnas. O pulsa su lápiz y arrastra el borde."),
            Control::Slider(Dial::Wide, Dial::Wide.of(chosen)),
            true,
        );
        let mut first = vec![
            (
                say("Icon", "Icono"),
                say("The last one is any picture of yours.", "El último es cualquier imagen tuya."),
                Control::Marks(&marks),
                tile,
            ),
            (
                say("Icon color", "Color del icono"),
                say("A picture of several colors keeps its own.", "Una imagen de varios colores conserva los suyos."),
                Control::Swatches(&tints),
                tile,
            ),
            (
                say("Where it opens", "Dónde se abre"),
                say("In the middle it always opens in the same place.", "En el centro se abre siempre en el mismo sitio."),
                Control::Words(&places),
                ours && !mac,
            ),
            (
                say("Open with the Windows key", "Abrir con la tecla Windows"),
                say("If off, the key opens Windows' Start.", "Si lo desactivas, la tecla abre el Inicio de Windows."),
                Control::Switch(chosen.start_key, Some(with(&|s| s.start_key ^= true))),
                ours,
            ),
        ];
        // (Only the menu of blocks has it.)
        if ours && !mac && !chosen.start_blocks.is_empty() {
            first.insert(3, width);
        }
        // (Windows' own Start has a button on our bars too; only in the pill is there none, and this sleeps: a row that went would have the
        // whole page come through itself.)
        let side = |to| Some(with(&|s| s.start_side = to));
        let (from, to) = if chosen.edge().stands() { (say("Top", "Arriba"), say("Bottom", "Abajo")) } else { (say("Left side", "Izquierda"), say("Right side", "Derecha")) };
        let at_end = chosen.start_side == StartSide::End;
        let sides = [(from, side(StartSide::Start), !at_end), (to, side(StartSide::End), at_end)];
        first.insert(2, (
            say("Where the button is", "Dónde está el botón"),
            say("Beside your apps. You can also drag it.", "Junto a tus apps. También puedes arrastrarlo."),
            Control::Words(&sides),
            !chosen.look.flat() && !pill && !mac,
        ));
        let end = self.rows(x, y, wide, &first)?;
        let end = self.rows(x, end + self.px(14.0), wide, &[
            (
                say("Pinned apps", "Apps ancladas"),
                say("Shows the apps pinned to the bar first.", "Muestra primero las apps que tienes ancladas en la barra."),
                Control::Switch(chosen.start_pins, Some(with(&|s| s.start_pins ^= true))),
                ours,
            ),
            (
                say("Windows' pinned apps", "Apps ancladas en Windows"),
                say("Adds those of Windows' Start. Removing them here keeps them there.", "Añade las del Inicio de Windows. Quitarlas aquí no las quita allí."),
                Control::Switch(chosen.start_windows, Some(with(&|s| s.start_windows ^= true))),
                // (Windows' looks always show the pins.)
                (ours && chosen.start_pins) || chosen.look.flat(),
            ),
            (
                say("Most used", "Más usadas"),
                say("The apps you open most from this menu.", "Las apps que más abres desde este menú."),
                Control::Switch(chosen.start_used, Some(with(&|s| s.start_used ^= true))),
                // (The menu of Windows' looks has them too, at the top of its list.)
                ours || chosen.look.flat(),
            ),
            (
                say("Greeting, day and time", "Saludo, día y hora"),
                say("Only if Start opens from the main pill.", "Solo si Inicio se abre desde la píldora principal."),
                Control::Switch(chosen.start_greeting, Some(with(&|s| s.start_greeting ^= true))),
                pill,
            ),
            (
                say("Your name", "Tu nombre"),
                say("Click it to open your Windows account.", "Al hacer clic se abre tu cuenta de Windows."),
                Control::Switch(chosen.start_user, Some(with(&|s| s.start_user ^= true))),
                ours && !mac,
            ),
            (
                say("Lock and power", "Bloquear y apagar"),
                say("The buttons at the bottom of the menu.", "Los botones de la parte de abajo del menú."),
                Control::Switch(chosen.start_power, Some(with(&|s| s.start_power ^= true))),
                ours && !mac,
            ),
        ])?;
        let top = self.part("\u{E721}", say("Search", "Búsqueda"), x, end + self.px(26.0), wide, false)?;
        self.search_rows(chosen, x, top, wide, ours || chosen.look.flat())
    }

    /// Where the menu's search looks for files: the folders lumbak has a list of, each with its way out; what is left out; and
    /// Windows' index. Asleep if the menu is Windows'. Where it ends.
    fn search_rows(&mut self, chosen: &Settings, x: f32, y: f32, wide: f32, awake: bool) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let search = |change: &dyn Fn(&mut Search)| {
            let mut to = chosen.clone();
            change(&mut to.search);
            to
        };
        let add = |out| [(say("Add…", "Añadir…"), awake.then_some(own_icons::Ask::Folder(out)))];
        let (more, less) = (add(false), add(true));
        let now = &chosen.search;
        let one = |path, without: Settings| (files::title(path), path, Control::Button(say("Remove", "Quitar"), awake.then_some(Act::Become(without))), awake);
        let mut rows: Vec<Row> = vec![(
            say("Folders to search", "Carpetas donde buscar"),
            say("Any folder or drive. lumbak finds what is in them by itself.", "Cualquier carpeta o unidad. lumbak encuentra por sí solo lo que hay dentro."),
            Control::Icons(&more),
            awake,
        )];
        rows.extend(now.folders.iter().enumerate().map(|(n, path)| one(&path[..], search(&|s| _ = s.folders.remove(n)))));
        rows.push((
            say("Leave out", "No buscar en"),
            say("Those of the system and of programs are never searched.", "En las del sistema y las de los programas nunca se busca."),
            Control::Icons(&less),
            awake,
        ));
        rows.extend(now.leave_out.iter().enumerate().map(|(n, path)| one(&path[..], search(&|s| _ = s.leave_out.remove(n)))));
        rows.push((
            say("Hidden files", "Archivos ocultos"),
            say("Also finds those in the folders you add.", "Encuentra también los que hay en las carpetas que añades."),
            Control::Switch(now.hidden, Some(search(&|s| s.hidden ^= true))),
            // (Of the others Windows' index knows nothing.)
            awake && !now.folders.is_empty(),
        ));
        rows.push((
            say("Windows' index", "Índice de Windows"),
            say("What Windows already has listed, such as your documents.", "Lo que Windows ya tiene indexado, como tus documentos."),
            Control::Switch(now.windows, Some(search(&|s| s.windows ^= true))),
            awake,
        ));
        let end = self.rows(x, y, wide, &rows)?;
        self.note(say("Type > first to search for text inside the files.", "Escribe > delante para buscar texto dentro de los archivos."), x + self.px(18.0), end, wide)
    }

    /// What lumbak is, and how it comes by its next version, from `y` down. Where it ends.
    fn updates(&mut self, x: f32, y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        let y = self.update_card(x, y, w)? + self.px(14.0);
        let say = crate::say::<&'static str>;
        let to = |channel| Some(Settings { update_channel: channel, ..chosen.clone() });
        let nightly = chosen.update_channel == settings::Channel::Nightly;
        self.rows(x, y, w, &[
            (
                "lumbak",
                say("A taskbar for Windows.", "Una barra de tareas para Windows."),
                Control::Said(&crate::program::update::said_version()),
                true,
            ),
            (
                say("What's new", "Novedades"),
                say("What this version brings, and all that has changed.", "Lo que trae esta versión y todo lo que ha cambiado."),
                Control::Button(say("See", "Ver"), Some(Act::Latest(latest::Ask::Open))),
                true,
            ),
            (
                say("Update channel", "Canal de actualizaciones"),
                say("Nightly gets new things sooner, but less tested.", "Nightly recibe antes las novedades, pero menos probadas."),
                Control::Words(&[(say("Stable", "Estable"), to(settings::Channel::Stable), !nightly), ("Nightly", to(settings::Channel::Nightly), nightly)]),
                true,
            ),
            (
                say("Restart lumbak", "Reiniciar lumbak"),
                say("If something looks wrong. The taskbar is back in a moment.", "Si algo se ve mal. La barra vuelve en un momento."),
                Control::Button(say("Restart", "Reiniciar"), Some(Act::Restart)),
                true,
            ),
        ])
    }

    /// What page `tab` holds, `wide` across, as the settings are. Where it ends.
    fn page(&mut self, tab: Tab, chosen: &Settings, wide: f32) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let edge = self.px(EDGE);
        let (x, y, inner) = (edge, self.px(4.0), wide - 2.0 * edge);
        self.mac = chosen.look == settings::Look::Macos;
        self.row = self.px(if self.mac { system::ROW } else { ROW });
        // The settings there would be with one of them another.
        let with = |change: &dyn Fn(&mut Settings)| {
            let mut to = chosen.clone();
            change(&mut to);
            to
        };
        // Each of Windows' looks is one choice, with nothing of its own to choose: what is only of ours is asleep in it.
        let ours = !chosen.look.flat();
        // (macOS' has a Dock and a menu bar, each with its parts and where they are.)
        let mac = chosen.look == settings::Look::Macos;
        let between = self.px(26.0);
        let end = match tab {
            Tab::Style => {
                let end = self.looks(x, y, inner, 3, chosen)?;
                let mut card = Plan { row: self.row, mac: self.mac, ..Plan::new(self.texts, self.scale) };
                let icons = Control::Switch(chosen.look_icons, Some(with(&|s| s.look_icons ^= true)));
                let high = card.lines(0.0, 0.0, inner, &[(say("Matching icons", "Iconos a juego"), &icons::with_looks(), icons, true)], false)?;
                let end = self.card_of(x, end + self.px(12.0), inner, (card, high), None);
                let fonts = [("Inter", settings::Font::Inter), ("Segoe UI", settings::Font::Windows)].map(|(name, font)| (name, Some(with(&|s| s.font = font)), chosen.font == font));
                let top = self.part("\u{E8D2}", say("Corners and font", "Esquinas y fuente"), x, end + between, inner, false)?;
                // (On a card of its own: with another look they wake or go to sleep, and nothing else of the page is painted.)
                let mut card = Plan { row: self.row, mac: self.mac, ..Plan::new(self.texts, self.scale) };
                let high = card.lines(0.0, 0.0, inner, &[
                    (
                        say("Corners", "Esquinas"),
                        say("How rounded the bar and its panels are.", "Lo redondeados que son la barra y sus paneles."),
                        Control::Slider(Dial::Corners, lumbak_core::mac::corners(chosen)),
                        ours && !mac,
                    ),
                    (
                        say("Font", "Fuente"),
                        say("Of the bar, its panels and these settings. Segoe UI is Windows' own.", "La de la barra, sus paneles y estos ajustes. Segoe UI es la de Windows."),
                        Control::Words(&fonts),
                        ours,
                    ),
                ], false)?;
                self.card_of(x, top, inner, (card, high), None)
            }
            Tab::Look => {
                let liquid = chosen.islands_glass == settings::Glass::Liquid;
                let glass = |to| Some(with(&|s| s.islands_glass = to));
                let accents = icons::accents(chosen, self.free == Some(Hue::Accent));
                let grounds = icons::grounds(chosen, self.free == Some(Hue::Ground));
                let effects = [(say("Blurred", "Borroso"), glass(settings::Glass::Blur), !liquid), (say("Liquid", "Líquido"), glass(settings::Glass::Liquid), liquid)];
                let rows = [
                    (
                        say("Accent color", "Color de acento"),
                        say("For switches and what is selected.", "En interruptores y lo seleccionado."),
                        Control::Swatches(&accents),
                        true,
                    ),
                    (
                        say("Background color", "Color de fondo"),
                        say("Also in the panels and menus.", "También en los paneles y menús."),
                        Control::Swatches(&grounds),
                        ours,
                    ),
                    (
                        say("Intensity", "Intensidad"),
                        say("At 100 %, nothing shows through.", "Al 100 % no se ve lo que hay detrás."),
                        Control::Slider(Dial::Ground, chosen.bar_tint_strength),
                        ours,
                    ),
                    (
                        say("Background effect", "Efecto de fondo"),
                        say("Liquid bends what is behind at its edges and glows with its colors.", "Líquido curva lo que hay detrás en sus bordes y brilla con sus colores."),
                        Control::Words(&effects),
                        ours,
                    ),
                    (
                        say("Blur", "Desenfoque"),
                        say("How blurred what is behind looks.", "Lo borroso que se ve lo que hay detrás."),
                        Control::Slider(Dial::Blur, chosen.bar_blur),
                        ours,
                    ),
                    (
                        say("Light that follows the mouse", "Luz que sigue al ratón"),
                        say("With Liquid, the edge also shines where you point.", "Con Líquido, el borde brilla también por donde pasas."),
                        Control::Switch(chosen.pointer_light, Some(with(&|s| s.pointer_light ^= true))),
                        ours && liquid,
                    ),
                ];
                if ours {
                    let parts = [("\u{E790}", say("Color", "Color"), &rows[..3]), ("\u{E91B}", say("Glass", "Cristal"), &rows[3..])];
                    let mut end = y - between;
                    for (sign, name, rows) in parts {
                        let top = self.part(sign, name, x, end + between, inner, false)?;
                        end = self.rows(x, top, inner, rows)?;
                    }
                    end
                } else {
                    // (Windows' looks have their own background and their own colours.)
                    let [accent, _, _, effect, ..] = rows;
                    self.rows(x, y, inner, &[accent, effect])?
                }
            }
            Tab::Content => {
                let (every, scrolls) = (chosen.screens == settings::Screens::All, chosen.overflow == settings::Overflow::Scroll);
                let overflow = |to| Some(with(&|s| s.overflow = to));
                let screens = |to| Some(with(&|s| s.screens = to));
                let first = Settings::default().order;
                let all = edges().map(|(edge, name)| ((edge, chosen.look), name, with(&|s| s.position = edge), edge == chosen.edge()));
                let top = self.part("\u{E90E}", say("Position", "Posición"), x, y, inner, false)?;
                // (One of a flat look lies, so far: `Settings::edge`.)
                let end = self.cards((x, top, inner), &all[..if chosen.look.flat() { 2 } else { 4 }].iter().filter(|card| !mac || card.0.0 != Edge::Top).cloned().collect::<Vec<_>>(), Plan::placed, true)?;
                let end = self.rows(x, end + self.px(14.0), inner, &[
                    (
                        say("Hide automatically", "Ocultar automáticamente"),
                        say("Move the mouse to the edge of the screen to show it.", "Lleva el ratón al borde de la pantalla para que aparezca."),
                        Control::Words(&[(say("Never", "Nunca"), false, false), (say("If covered", "Si la tapan"), true, true), (say("Always", "Siempre"), true, false)].map(|(name, hides, covered)| {
                            let now = chosen.hide_automatically == hides && (!hides || chosen.hide_only_covered == covered);
                            (name, Some(with(&|s| (s.hide_automatically, s.hide_only_covered) = (hides, covered))), now)
                        })),
                        true,
                    ),
                    (
                        say("Lock the taskbar", "Bloquear la barra de tareas"),
                        say("If off, drag any part of the bar to move it.", "Si lo desactivas, arrastra cualquier parte de la barra para moverla."),
                        Control::Switch(chosen.lock_bar, Some(with(&|s| s.lock_bar ^= true))),
                        ours,
                    ),
                    (
                        say("Places at the other edges", "Sitios en los otros bordes"),
                        say("Drag a part of the bar off it to hook it to one.", "Arrastra una parte fuera de la barra para engancharla en uno."),
                        Control::Words(&lumbak_core::hook::SECTIONS.map(|of| (["3", "5", "7", "9"][lumbak_core::hook::SECTIONS.iter().position(|n| *n == of).unwrap_or(0)], Some(with(&|s| s.hook_sections = of)), chosen.hook_sections == of))),
                        true,
                    ),
                    (
                        say("Order of the bar", "Orden de la barra"),
                        say("Puts each part of the bar back in its first place.", "Devuelve cada parte de la barra a su sitio original."),
                        Control::Button(say("Put back", "Restablecer"), (ours && (chosen.order, chosen.order_cuts) != (first, None)).then(|| Act::Become(with(&|s| (s.order, s.order_cuts) = (first, None))))),
                        ours,
                    ),
                ])?;
                let end = if mac {
                    let top = self.part("\u{E8A3}", "Dock", x, end + between, inner, false)?;
                    self.rows(x, top, inner, &[
                        (
                            say("Magnify the icons", "Ampliar los iconos"),
                            say("They grow as the mouse passes over them.", "Crecen al pasar el ratón por encima."),
                            Control::Switch(chosen.dock_grows, Some(with(&|s| s.dock_grows ^= true))),
                            true,
                        ),
                        (
                            say("How much", "Cuánto"),
                            say("At 100 %, twice as big.", "Al 100 %, el doble de grandes."),
                            Control::Slider(Dial::Grow, chosen.dock_growth),
                            chosen.dock_grows,
                        ),
                    ])?
                } else {
                    end
                };
                let top = self.part("\u{E7F4}", say("Screens", "Pantallas"), x, end + between, inner, false)?;
                let end = self.rows(x, top, inner, &[
                    (
                        say("Monitors", "Monitores"),
                        say("The ones that show the bar.", "En cuáles aparece la barra."),
                        Control::Words(&[(say("All", "Todos"), screens(settings::Screens::All), every), (say("Main only", "Solo el principal"), screens(settings::Screens::MainOnly), !every)]),
                        true,
                    ),
                    (
                        say("Separate apps by monitor", "Separar las apps por monitor"),
                        say("Each bar shows only the apps open on its monitor.", "Cada barra muestra solo las apps abiertas en su monitor."),
                        Control::Switch(chosen.apps_by_monitor, Some(with(&|s| s.apps_by_monitor ^= true))),
                        every,
                    ),
                ])?;
                let top = self.part("\u{E71D}", "Apps", x, end + between, inner, false)?;
                let pinned = crate::acts::bar_pins::hint();
                let end = self.rows(x, top, inner, &[
                    (
                        say("Apps pinned to Windows' taskbar", "Apps ancladas en la barra de Windows"),
                        &pinned,
                        Control::Button(say("Import", "Importar"), Some(Act::Carry(carry::Ask::Pins))),
                        true,
                    ),
                    (
                        say("When there are too many apps", "Si hay demasiadas apps"),
                        say("Shrink the bar, or move along it with the wheel.", "Encoger la barra, o moverte por ella con la rueda."),
                        Control::Words(&[(say("Shrink", "Encoger"), overflow(settings::Overflow::Compress), !scrolls), (say("Scroll", "Desplazar"), overflow(settings::Overflow::Scroll), scrolls)]),
                        ours && !mac,
                    ),
                    (
                        say("App names", "Nombres de las apps"),
                        say("Beside each icon. Not in the Islands style.", "Al lado de cada icono. En el estilo Islas no salen."),
                        Control::Switch(chosen.app_names, None),
                        !mac,
                    ),
                    (
                        say("A mark for each window", "Una marca por ventana"),
                        say("Shows how many windows each app has open, up to three.", "Indica cuántas ventanas tiene abiertas cada app, hasta tres."),
                        Control::Switch(chosen.window_marks, Some(with(&|s| s.window_marks ^= true))),
                        ours && !mac,
                    ),
                    (
                        say("Drag windows out of the previews", "Arrastrar ventanas desde las miniaturas"),
                        say("Drop the picture anywhere to move its window there.", "Suelta la miniatura donde quieras para llevar allí la ventana."),
                        Control::Switch(chosen.drag_previews, Some(with(&|s| s.drag_previews ^= true))),
                        true,
                    ),
                    (
                        say("End task on right click", "Finalizar tarea con clic derecho"),
                        say("Force closes the app: whatever you haven't saved is lost.", "Fuerza el cierre de la app: se pierde lo que no hayas guardado."),
                        Control::Switch(chosen.end_task, Some(with(&|s| s.end_task ^= true))),
                        true,
                    ),
                ])?;
                let top = self.part("\u{E8D6}", say("Music", "Música"), x, end + between, inner, false)?;
                let end = self.rows(x, top, inner, &[
                    (
                        say("What is playing", "Lo que suena"),
                        say("The song you are listening to, with its cover.", "La canción que estás escuchando, con su portada."),
                        Control::Switch(chosen.pill_media, Some(with(&|s| s.pill_media ^= true))),
                        ours,
                    ),
                    (
                        say("Waves", "Ondas"),
                        say("An animation beside the song that follows the sound.", "Una animación junto a la canción que sigue el sonido."),
                        Control::Switch(chosen.pill_waves, Some(with(&|s| s.pill_waves ^= true))),
                        ours && chosen.pill_media,
                    ),
                    (
                        say("Artist", "Artista"),
                        say("Beside the song's name.", "Al lado del nombre de la canción."),
                        Control::Switch(chosen.pill_artist, Some(with(&|s| s.pill_artist ^= true))),
                        ours && chosen.pill_media,
                    ),
                ])?;
                if ours { end } else { self.note(say("This look doesn't show the music on the bar.", "Este estilo no muestra la música en la barra."), x, end, inner)? }
            }
            Tab::Notices => {
                let mut rows = vec![
                    (
                        say("Show new ones", "Mostrar las nuevas"),
                        say("They come out of the bar for a few seconds.", "Salen de la barra unos segundos."),
                        Control::Switch(chosen.pill_notifications, Some(with(&|s| s.pill_notifications ^= true))),
                        true,
                    ),
                    (
                        say("Hide Windows' own banners", "Ocultar los avisos de Windows"),
                        if ours && !mac { say("New notifications show only on the pill.", "Las notificaciones nuevas salen solo en la píldora.") } else { say("This look always hides them: it has its own.", "Este estilo siempre los oculta: tiene los suyos.") },
                        Control::Switch(chosen.quiet_banners || !ours || mac, Some(with(&|s| s.quiet_banners ^= true))),
                        ours && !mac && chosen.pill_notifications,
                    ),
                    (
                        say("Over full-screen apps too", "También sobre apps en pantalla completa"),
                        say("Only their card. Point at it and the taskbar comes too.", "Solo su tarjeta. Pon el ratón encima y sale también la barra."),
                        Control::Switch(chosen.notices_full_screen, Some(with(&|s| s.notices_full_screen ^= true))),
                        chosen.pill_notifications,
                    ),
                    (
                        say("Show sign-in codes big", "Mostrar en grande los códigos de acceso"),
                        // (Without a mailbox no text is read.)
                        if chosen.mail_boxes.is_empty() || !chosen.mail_notices {
                            say("With a button to copy them.", "Con un botón para copiarlos.")
                        } else {
                            say("With a button to copy them. The text of new mail is read only to look for one.", "Con un botón para copiarlos. Del correo nuevo se lee el texto solo para buscar uno.")
                        },
                        Control::Switch(chosen.code_notices, Some(with(&|s| s.code_notices ^= true))),
                        chosen.pill_notifications,
                    ),
                ];
                // (With no mailbox there is nothing to tell.)
                if !chosen.mail_boxes.is_empty() {
                    rows.push((
                        say("New mail", "Correo nuevo"),
                        say("From your mailboxes. Each stays in the list until you read it.", "De tus buzones. Cada uno queda en la lista hasta que lo leas."),
                        Control::Switch(chosen.mail_notices, Some(with(&|s| s.mail_notices ^= true))),
                        true,
                    ));
                }
                let end = self.rows(x, y, inner, &rows)?;
                // (A menu bar has them with the clock, and nowhere else.)
                let at = chosen.notifications;
                let end = self.rows(x, end + self.px(14.0), inner, &[
                    (
                        say("Where they are", "Dónde están"),
                        say("Win+N opens them there too.", "Win+N las abre también ahí."),
                        Control::Words(&[
                            (say("Main pill", "Píldora principal"), settings::News::Pill),
                            (say("On their own", "Aparte"), settings::News::Own),
                            (say("With the clock", "Con el reloj"), settings::News::Clock),
                        ].iter().map(|&(name, to)| (name, Some(with(&|s| s.notifications = to)), at == to)).collect::<Vec<_>>()),
                        ours && !mac,
                    ),
                ])?;
                // (With one bar there is nothing to choose.)
                let there = if chosen.screens == settings::Screens::All { monitors::places() } else { Vec::new() };
                let end = if there.len() < 2 { end } else {
                    let (one, awake) = (chosen.notices_on != settings::ALL, chosen.pill_notifications);
                    let end = self.rows(x, end + self.px(14.0), inner, &[(
                        say("Monitors", "Monitores"),
                        say("The ones where new ones come out.", "En cuáles salen las nuevas."),
                        Control::Words(&[(say("All", "Todos"), Some(with(&|s| s.notices_on = settings::ALL.into())), !one), (say("Only one", "Solo uno"), Some(if one { chosen.clone() } else { with(&|s| s.notices_on = settings::MAIN.into()) }), one)]),
                        awake,
                    )])?;
                    self.monitors((&there, awake), chosen, x, end + self.px(14.0), inner)?
                };
                end
            }
            Tab::Clock => {
                let top = self.part("\u{E823}", say("Clock", "Reloj"), x, y, inner, false)?;
                // (Windows' looks have both in one already: they don't show the first.)
                let end = self.rows(x, top, inner, &[
                    (
                        say("Join the clock and the tray", "Unir el reloj y la bandeja"),
                        say("One click opens the status panel.", "Un clic abre el panel de estado."),
                        Control::Switch(chosen.clock_in_status, Some(with(&|s| s.clock_in_status ^= true))),
                        !mac,
                    ),
                    (
                        say("Date", "Fecha"),
                        say("The day and month, before the time.", "El día y el mes, delante de la hora."),
                        Control::Switch(chosen.clock_date, Some(with(&|s| s.clock_date ^= true))),
                        ours && !mac,
                    ),
                    (
                        say("Time format", "Formato de hora"),
                        "",
                        Control::Words(&[
                            (say("As Windows", "Como Windows"), Some(with(&|s| s.hours = Hours::Windows)), chosen.hours == Hours::Windows),
                            ("12 h", Some(with(&|s| s.hours = Hours::Twelve)), chosen.hours == Hours::Twelve),
                            ("24 h", Some(with(&|s| s.hours = Hours::Whole)), chosen.hours == Hours::Whole),
                        ]),
                        true,
                    ),
                    (
                        say("Seconds", "Segundos"),
                        "",
                        Control::Switch(chosen.clock_seconds, Some(with(&|s| s.clock_seconds ^= true))),
                        true,
                    ),
                    (
                        say("Calendar", "Calendario"),
                        say("In the main pill's panel, or by clicking the clock.", "En el panel de la píldora principal o al hacer clic en el reloj."),
                        Control::Words(&[
                            (say("Main pill", "Píldora principal"), Some(with(&|s| s.calendar_on_clock = false)), !chosen.calendar_on_clock && !mac),
                            (say("Clock", "Reloj"), Some(with(&|s| s.calendar_on_clock = true)), chosen.calendar_on_clock || mac),
                        ]),
                        ours && !mac,
                    ),
                ][usize::from(!ours)..])?;
                let top = self.part("\u{E9E9}", say("Tray", "Bandeja"), x, end + between, inner, false)?;
                // (The last: it grows and shrinks, and nothing of the page is under it to be painted again.)
                self.card(Of::Quick, x, top, inner, chosen)?
            }
            Tab::Icons => self.icons(x, y, inner, chosen, &own_icons::there())?,
            Tab::Widgets => self.widgets(x, y, inner, chosen)?,
            Tab::Accounts => self.accounts(x, y, inner, chosen)?,
            Tab::Lumbi => self.lumbi(x, y, inner, chosen)?,
            Tab::Start => {
                let all = [
                    (StartMenu::Tile, if mac { say("macOS' own", "El de macOS") } else { say("Its own tile", "Su propio botón") }),
                    (StartMenu::Pill, say("Main pill", "Píldora principal")),
                    (StartMenu::Windows, say("Windows' own", "El de Windows")),
                ];
                // (The Dock has no pill for it to be in: it is an icon there then.)
                let chosen_one = if mac && chosen.start_menu == StartMenu::Pill { StartMenu::Tile } else { chosen.start_menu };
                let all: Vec<_> = all.into_iter().filter(|(style, _)| !mac || *style != StartMenu::Pill).map(|(style, name)| (style, name, with(&|s| s.start_menu = style), style == chosen_one)).collect();
                let end = self.cards((x, y, inner), &all, Plan::starter, ours)?;
                let end = if ours { end } else { self.note(say("This look always opens its own Start menu.", "Este estilo abre siempre su propio menú Inicio."), x, end, inner)? };
                self.start_rows(chosen, x, end + self.px(14.0), inner)?
            }
            Tab::Switcher => {
                // (In macOS' look Windows' own is none of them, nor the one with only icons: what there is then is what `keyed` says.)
                let keyed = lumbak_core::mac::keyed(chosen);
                let chosen = &*keyed;
                let with = |change: &dyn Fn(&mut Settings)| {
                    let mut to = chosen.clone();
                    change(&mut to);
                    to
                };
                let all = [
                    (AltTab::Windows, say("Windows' own", "El de Windows")),
                    (AltTab::Pictures, say("Pictures", "Miniaturas")),
                    (AltTab::Carousel, say("Carousel", "Carrusel")),
                    (AltTab::Icons, say("Icons", "Iconos")),
                    (AltTab::List, say("List", "Lista")),
                ];
                let all = all.map(|(style, name)| (style, name, with(&|s| s.alt_tab = style), style == chosen.alt_tab));
                let all: Vec<_> = all.into_iter().filter(|(style, ..)| !mac || !matches!(style, AltTab::Windows | AltTab::Icons)).collect();
                let end = self.cards((x, y, inner), &all, Plan::switcher, true)?;
                let end = self.switcher_rows((x, end + self.px(14.0), inner), chosen)?;
                let top = if mac { end } else { self.part("\u{E7C4}", say("Task view", "Vista de tareas"), x, end + self.px(22.0), inner, false)? };
                let one = |name, to| (name, Some(with(&|s| s.win_tab = to)), chosen.win_tab == to);
                let end = if mac { end } else { self.rows(x, top, inner, &[(
                    say("With Win + Tab", "Con Win + Tab"),
                    say("All your windows at once, and your desktops.", "Todas tus ventanas a la vez, y tus escritorios."),
                    Control::Words(&[one(say("lumbak's", "La de lumbak"), WinTab::Lumbak), one(say("Windows'", "La de Windows"), WinTab::Windows)]),
                    true,
                )])? };
                let top = self.part("\u{E90D}", say("Charms bar", "Barra de accesos"), x, end + self.px(22.0), inner, false)?;
                self.rows(x, top, inner, &[(
                    say("Open with Win + C", "Abrir con Win + C"),
                    say("Search, Start, Devices and Settings at the right edge, as in Windows 8.", "Buscar, Inicio, Dispositivos y Configuración en el borde derecho, como en Windows 8."),
                    Control::Switch(chosen.charms, Some(with(&|s| s.charms ^= true))),
                    true,
                )])?
            }
            Tab::System => {
                // (First: it is where the sign of a new version leads.)
                let top = self.part("\u{E895}", say("Version and updates", "Versión y actualizaciones"), x, y, inner, false)?;
                let end = self.updates(x, top, inner, chosen)?;
                let top = self.part("\u{E7E8}", say("When the PC starts", "Al encender el PC"), x, end + between, inner, false)?;
                let end = self.rows(x, top, inner, &[
                    (
                        say("Start with Windows", "Iniciar con Windows"),
                        say("lumbak opens when you sign in.", "lumbak se abre al iniciar sesión."),
                        Control::Switch(chosen.start_with_windows, Some(with(&|s| s.start_with_windows ^= true))),
                        true,
                    ),
                    // (The main pill asks. What is kept is all that can worry anybody.)
                    (
                        say("Bring back the apps you had open", "Recuperar las apps que tenías abiertas"),
                        say("It asks you first. Only which apps and where they were is saved.", "Antes te pregunta. Solo se guarda qué apps eran y dónde estaban."),
                        Control::Switch(chosen.resume_apps, Some(with(&|s| s.resume_apps ^= true))),
                        ours,
                    ),
                ])?;
                let top = self.part("\u{E713}", crate::say("General", "General"), x, end + between, inner, false)?;
                let mut rows = vec![(
                    say("Language", "Idioma"),
                    say("For lumbak's texts and dates.", "El de los textos y las fechas de lumbak."),
                    Control::Language(chosen.language),
                    true,
                )];
                let stand = crate::program::admin::stand();
                if stand != Stand::Hidden {
                    let row = say("Control administrator windows too", "Controlar también las ventanas de administrador");
                    rows.push((row, crate::program::admin::hint(stand), Control::Admin(matches!(stand, Stand::On | Stand::Asking(true))), true));
                }
                let end = self.rows(x, top, inner, &rows)?;
                let top = self.part("\u{E74E}", say("Copy of your configuration", "Copia de tu configuración"), x, end + between, inner, false)?;
                let [out, brought] = carry::hints();
                let mut rows = vec![
                    (say("Export the configuration", "Exportar la configuración"), out, Control::Button(say("Export", "Exportar"), Some(Act::Carry(carry::Ask::Out))), true),
                    (say("Import a configuration", "Importar una configuración"), brought, Control::Button(say("Import", "Importar"), Some(Act::Carry(carry::Ask::In))), true),
                ];
                if carry::can_go_back() {
                    rows.push((
                        say("Undo the import", "Deshacer la importación"),
                        say("Back to what you had before it.", "Vuelve a lo que tenías antes."),
                        Control::Button(say("Undo", "Deshacer"), Some(Act::Carry(carry::Ask::Back))),
                        true,
                    ));
                }
                let end = self.rows(x, top, inner, &rows)?;
                let top = self.part("\u{E9D9}", say("If something fails", "Si algo falla"), x, end + between, inner, false)?;
                self.rows(x, top, inner, &[(
                    say("Create a report for GitHub", "Crear un informe para GitHub"),
                    carry::report_hint(),
                    Control::Button(say("Create", "Crear"), Some(Act::Carry(carry::Ask::Report))),
                    true,
                )])?
            }
            Tab::Found => self.results(x, y, inner)?,
            Tab::Performance => {
                let end = self.rows(x, y, inner, &[(
                    say("Performance mode", "Modo rendimiento"),
                    say("Short, simple animations: panels fade in, and nothing moves by itself.", "Animaciones cortas: los paneles aparecen con un fundido y nada se mueve solo."),
                    Control::Switch(chosen.light_motion, Some(with(&|s| s.light_motion ^= true))),
                    true,
                )])?;
                let end = self.usage(x, end + between, inner)?;
                // (Windows' own Start in use is one that is to be quick.)
                if !crate::own_start(chosen) { end } else {
                    self.rows(x, end + between, inner, &[(
                        say("Let Windows' Start and search rest", "Dejar en reposo el Inicio y la búsqueda de Windows"),
                        say("You use lumbak's: theirs give back the memory they hold.", "Usas los de lumbak: los suyos devuelven la memoria que guardan."),
                        Control::Switch(chosen.rest_windows, Some(with(&|s| s.rest_windows ^= true))),
                        true,
                    )])?
                }
            }
        };
        Ok(end + edge)
    }
}

/// Where a switch's knob is in its track.
pub(super) fn knob(track: Shape, on: bool, scale: f32) -> Shape {
    let (side, pad) = ((16.0 * scale).round(), (4.0 * scale).round());
    Shape { x: if on { track.x + track.w - side - pad } else { track.x + pad }, y: track.y + (track.h - side) / 2.0, w: side, h: side, r: side / 2.0 }
}

/// Where the name of entry `n` is, down the side. Its group's name, if it starts one, is over it.
fn item(n: usize, scale: f32, mac: bool) -> Shape {
    let px = |v: f32| (v * scale).round();
    if mac {
        return system::item(n, scale);
    }
    let before = entries().iter().take(n + 1).filter_map(|e| e.group).map(|name| if name.is_empty() { px(14.0) } else { px(28.0) }).sum::<f32>();
    Shape { x: px(12.0), y: px(58.0) + n as f32 * px(32.0) + before, w: px(SIDE - 24.0), h: px(30.0), r: px(9.0) }
}

/// The line beside the name of the page chosen.
fn line(n: usize, scale: f32, mac: bool) -> Shape {
    let (at, px) = (item(n, scale, mac), |v: f32| (v * scale).round());
    Shape { x: at.x, y: at.y + at.h / 2.0 - px(8.0), w: px(3.0), h: px(16.0), r: px(1.5) }
}

/// The light under the pointer: it goes from one thing to the next, and gives a little when it is pressed.
struct Light {
    plate: Plate,
    on: Option<(Shape, bool)>,
}

impl Light {
    /// Out, over all that `under` holds.
    fn new(painter: &Painter, under: &Surface) -> Result<Light> {
        let plate = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, Color { A: 46, ..WHITE })?;
        plate.visual().SetOpacity(0.0)?;
        under.visual().Children()?.InsertAtTop(plate.visual())?;
        Ok(Light { plate, on: None })
    }

    /// (`at_once`: with no spring, for the ring around a knob that is under the hand.)
    fn go(&mut self, on: Option<(Shape, bool)>, scale: f32, at_once: bool) -> Result<()> {
        if on == self.on {
            return Ok(());
        }
        if let Some((at, pressed)) = on {
            let give = if pressed { (2.0 * scale).round() } else { 0.0 };
            let at = Shape { x: at.x + give, y: at.y + give, w: at.w - 2.0 * give, h: at.h - 2.0 * give, r: at.r };
            // (It was out: it appears there.)
            if self.on.is_some() && !at_once { self.plate.go(at)? } else { self.plate.put(at)? }
        }
        let seen = |on: Option<(Shape, bool)>| on.map_or(0.0, |(_, pressed)| if pressed { 1.0 } else { 0.5 });
        if seen(on) != seen(self.on) {
            self.plate.fade(seen(on))?;
        }
        self.on = on;
        Ok(())
    }
}

/// `Plan::news`, as it shows.
struct News {
    at: Shape,
    fills: Vec<(Shape, Color)>,
    words: Vec<(Pen, String, f32, f32, f32)>,
    there: Surface,
}

impl News {
    fn new(painter: &Painter, (at, plan): (Shape, Box<Plan>), under: &Surface) -> Result<News> {
        let there = Surface::new(painter, at.w as u32, at.h as u32)?;
        there.paint(|dc| plan.paint_fills(dc).and_then(|_| plan.paint_words(dc)))?;
        there.place(at.x, at.y)?;
        // (Under the plates: a switch on it is lit over its groove, as any other.)
        under.visual().Children()?.InsertAtBottom(there.visual())?;
        Ok(News { at, fills: plan.fills, words: plan.words, there })
    }
}

/// The dot that says a new version waits, beside the name of the page that has it.
fn sign_of_new(scale: f32, mac: bool) -> Shape {
    let (at, side) = (item(Sheet::SYSTEM, scale, mac), (8.0 * scale).round());
    Shape { x: at.x + at.w - (12.0 * scale).round() - side, y: at.y + ((at.h - side) / 2.0).round(), w: side, h: side, r: side / 2.0 }
}

/// What a page holds, as it shows: what is under the words (with the plates of what is chosen, and the
/// light), the words, and over them the knobs.
struct Leaf {
    /// Each with how much of it is seen, and whether it is a knob.
    plates: Vec<(Plate, f32, bool)>,
    /// (And its colour.)
    dots: Vec<(Plate, Tint, f32)>,
    /// (And how much of it is seen.)
    numbers: Vec<(Digits, f32)>,
    news: Option<News>,
    desks: Vec<desks::Desk>,
    update: Option<updates::Card>,
    usage: Option<Usage>,
    /// Of the Icons page: where its icons go, and their pictures there (`Sheet::dress`).
    icons: Option<icons::Places>,
    faces: Option<[Surface; 2]>,
    cards: Vec<icons::Card>,
    /// The Widgets page's cards.
    widgets: Vec<widgets::Card>,
    light: Light,
    /// The words. What has changed in the page since it was painted is on others beside it and `back`: the boxes, the words.
    front: Surface,
    changed: [Option<Surface>; 2],
    /// As painted, to know when it has to be again.
    fills: Vec<(Shape, Color)>,
    words: Vec<(Pen, String, f32, f32, f32)>,
    logos: Vec<(Emblem, (f32, f32), f32, f32)>,
    /// What of it is written in dark, and whether the accent asked for that.
    inked: Vec<Shape>,
    light_accent: bool,
    over: Vec<(Shape, Color)>,
    flags: Vec<(Shape, &'static str)>,
    spots: Vec<(Shape, Act)>,
    tips: Vec<(Shape, String)>,
    back: Surface,
}

/// A knob on a light accent has a line around it: it is white, and so may be what is under it.
pub(super) fn edge_knob(knob: &Plate, scale: f32) -> Result<()> {
    knob.edge(scale.round(), Color { A: if accent::is_light() { 90 } else { 0 }, R: 0, G: 0, B: 0 })
}

/// A line of a page: how, what, where and the room it has.
type Word = (Pen, String, f32, f32, f32);

impl Leaf {
    fn new(painter: &Painter, mut plan: Plan, w: f32, h: f32) -> Result<Leaf> {
        plan.ink();
        Self::made(painter, plan, w, h)
    }

    fn made(painter: &Painter, plan: Plan, w: f32, h: f32) -> Result<Leaf> {
        let (texts, scale) = (plan.texts, plan.scale);
        let (back, front) = (Surface::new(painter, w as u32, h as u32)?, Surface::new(painter, w as u32, h as u32)?);
        back.paint(|dc| plan.paint_fills(dc))?;
        front.paint(|dc| plan.paint_words(dc))?;
        let inside = back.visual().Children()?;
        let light = Light::new(painter, &back)?;
        inside.InsertAtTop(front.visual())?;
        let mut plates = Vec::new();
        for moving in &plan.moving {
            let plate = Plate::new(painter, moving.at, if moving.knob { WHITE.into() } else { accent::LIVE })?;
            if moving.knob {
                edge_knob(&plate, scale)?;
            }
            plate.visual().SetOpacity(moving.opacity)?;
            if moving.knob { inside.InsertAtTop(plate.visual())? } else { inside.InsertAtBottom(plate.visual())? }
            plates.push((plate, moving.opacity, moving.knob));
        }
        let mut dots = Vec::new();
        for dot in &plan.dots {
            let plate = Plate::new(painter, dot.at, dot.tint)?;
            plate.edge(scale.round(), Color { A: 130, ..WHITE })?;
            plate.visual().SetOpacity(dot.opacity)?;
            inside.InsertAtTop(plate.visual())?;
            dots.push((plate, dot.tint, dot.opacity));
        }
        let mut numbers = Vec::new();
        for (x, y, seen, what) in &plan.numbers {
            let number = Digits::new(painter, &plan.texts[Pen::Face as usize], "0123456789 %", 5)?;
            number.place(*x, *y)?;
            number.show(what)?;
            number.visual().SetOpacity(*seen)?;
            inside.InsertAtTop(number.visual())?;
            numbers.push((number, *seen));
        }
        let desks = plan.desks.into_iter().map(|laid| desks::Desk::new(painter, laid, &back)).collect::<Result<_>>()?;
        let news = plan.news.map(|news| News::new(painter, news, &back)).transpose()?;
        let update = plan.update.map(|laid| updates::Card::new(painter, laid, texts, scale, &back)).transpose()?;
        let usage = plan.usage.map(|places| Usage::new(painter, places, texts, scale, &back)).transpose()?;
        let widgets = plan.widgets.into_iter().map(|card| widgets::Card::new(painter, card, &back)).collect::<Result<_>>()?;
        let cards = plan.cards.into_iter().map(|card| icons::Card::new(painter, card, &back)).collect::<Result<_>>()?;
        Ok(Leaf { plates, dots, numbers, news, desks, update, usage, icons: plan.icons, faces: None, cards, widgets, light, front, changed: [None, None], over: plan.over, flags: plan.flags, fills: plan.fills, words: plan.words, logos: plan.logos, inked: plan.inked, light_accent: accent::is_light(), spots: plan.spots, tips: plan.tips, back })
    }

    /// It is as `plan` says from now on, `high` px of it: what shows a choice goes to its place (at once under a slider
    /// that is `held`: a spring would lag behind the hand), and if the words are others another comes through it. What
    /// leaves, to be kept until it has gone.
    fn tell(&mut self, painter: &Painter, mut plan: Plan, high: f32, held: bool) -> Result<Vec<Box<dyn Any>>> {
        plan.ink();
        let (moving, mut gone) = (std::mem::take(&mut plan.moving), Vec::<Box<dyn Any>>::new());
        for ((number, seen), (_, _, now, what)) in self.numbers.iter_mut().zip(&plan.numbers) {
            number.show(what)?;
            if std::mem::replace(seen, *now) != *now {
                number.fade(*now)?;
            }
        }
        // (With anything in another place it is another page.)
        let rest = plan.logos == self.logos && plan.flags == self.flags && plan.desks.len() == self.desks.len() && self.desks.iter().zip(&plan.desks).all(|(desk, laid)| desk.is(laid));
        let same = plan.fills == self.fills && plan.words == self.words && plan.inked == self.inked;
        let laid = plan.fills.iter().map(|f| f.0).eq(self.fills.iter().map(|f| f.0)) && moving.len() == self.plates.len() && plan.dots.len() == self.dots.len() && plan.numbers.len() == self.numbers.len();
        if rest && (same || laid) {
            if !same {
                self.rewrite(painter, &mut plan, high, &mut gone)?;
            }
            (self.spots, self.tips, self.icons) = (plan.spots, plan.tips, plan.icons);
            if std::mem::replace(&mut self.light_accent, accent::is_light()) != accent::is_light() {
                self.plates.iter().filter(|plate| plate.2).try_for_each(|plate| edge_knob(&plate.0, plan.scale))?;
            }
            self.tune(&moving, held)?;
            for ((plate, tint, seen), dot) in self.dots.iter_mut().zip(&plan.dots) {
                // (One of the accent follows it by itself.)
                if let (true, Tint::Is(colour)) = (std::mem::replace(tint, dot.tint) != dot.tint, dot.tint) {
                    plate.tint(colour)?;
                }
                if std::mem::replace(seen, dot.opacity) != dot.opacity {
                    plate.fade(dot.opacity)?;
                }
            }
            // Only this row says something else: it comes through itself, and the rest is not touched.
            if let (Some(new), Some(old)) = (plan.news, self.news.take()) {
                if new.0 == old.at && new.1.fills == old.fills && new.1.words == old.words {
                    self.news = Some(old);
                } else {
                    let new = News::new(painter, new, &self.back)?;
                    new.there.cross(&old.there, 220)?;
                    self.news = Some(new);
                    gone.push(Box::new(old));
                }
            }
            for (desk, laid) in self.desks.iter_mut().zip(plan.desks) {
                gone.extend(desk.tell(painter, laid)?.map(|was| Box::new(was) as Box<dyn Any>));
            }
            if let (Some(card), Some(laid)) = (&mut self.update, plan.update) {
                gone.extend(card.tell(painter, laid, plan.texts)?);
            }
            for (card, laid) in self.widgets.iter_mut().zip(plan.widgets) {
                gone.extend(card.tell(painter, laid)?);
            }
            // (One that comes or goes, with the first app or the last, has the page's own parts be others too.)
            for (card, laid) in self.cards.iter_mut().zip(plan.cards) {
                gone.extend(card.tell(painter, laid, held)?);
            }
        } else {
            // The new plates start where the old ones are, and go from there. (Those of a row that wasn't there come in
            // their place.)
            let old = self.plates.iter().map(Some).chain(std::iter::repeat(None));
            plan.moving = moving.iter().zip(old).map(|(m, old)| old.map_or(Moving { opacity: 0.0, ..*m }, |(plate, seen, _)| Moving { at: plate.to(), opacity: *seen, ..*m })).collect();
            let mut new = Leaf::made(painter, plan, self.back.size().0 as f32, high)?;
            let (there, here) = (new.back.visual(), self.back.visual());
            there.SetOffset(here.Offset()?)?;
            here.Parent()?.Children()?.InsertAtTop(there)?;
            new.back.cross(&self.back, 220)?;
            // (Both together, or for a moment there would be two knobs.)
            new.tune(&moving, false)?;
            self.tune(&moving, false)?;
            gone.push(Box::new(std::mem::replace(self, new)));
        }
        Ok(gone)
    }

    /// Nothing is in another place, and some of it says something else, or in another colour: only that comes through what was
    /// there. The rest is painted as it was, and isn't seen to be.
    // (One page through the other, whole, is seen as a blink of all of it: two half clear greys make a lighter one.)
    fn rewrite(&mut self, painter: &Painter, plan: &mut Plan, high: f32, gone: &mut Vec<Box<dyn Any>>) -> Result<()> {
        let dark = |inked: &[Shape], x: f32, y: f32| inked.iter().any(|at| at.has(x, y));
        let words = |all: &[Word], inked: &[Shape]| all.iter().map(|word| (word.clone(), dark(inked, word.2, word.3))).collect::<Vec<_>>();
        let (old, new) = (words(&self.words, &self.inked), words(&plan.words, &plan.inked));
        let part = |all: &[(Word, bool)], of: &[(Word, bool)], in_both: bool| all.iter().filter(|word| of.contains(word) == in_both).map(|word| word.0.clone()).collect::<Vec<_>>();
        let boxes = |all: &[(Shape, Color)], of: &[(Shape, Color)], in_both: bool| all.iter().filter(|one| of.contains(one) == in_both).copied().collect::<Vec<_>>();
        let (wide, all) = (self.back.size().0, std::mem::take(&mut plan.words));
        let over = std::mem::take(&mut plan.over);
        // A piece of the page with those boxes and words, as deep as they are.
        let piece = |fills: Vec<(Shape, Color)>, words: Vec<Word>, inked: &[Shape]| -> Result<Option<Surface>> {
            let mut tall = fills.iter().map(|(at, _)| (at.y, at.y + at.h)).collect::<Vec<_>>();
            for (pen, what, _, y, _) in &words {
                tall.push((*y, y + plan.texts[*pen as usize].measure(what)?.1));
            }
            let (top, end) = tall.iter().fold((f32::MAX, 0.0f32), |(top, end), (a, b)| (top.min(a.floor()), end.max(b.ceil())));
            if top >= end {
                return Ok(None);
            }
            let up = |at: Shape| Shape { y: at.y - top, ..at };
            let mut some = Plan::new(plan.texts, plan.scale);
            some.over = fills.into_iter().map(|(at, tint)| (up(at), tint)).collect();
            some.words = words.into_iter().map(|(pen, what, x, y, room)| (pen, what, x, y - top, room)).collect();
            some.inked = inked.iter().map(|at| up(*at)).collect();
            let piece = Surface::new(painter, wide, (end - top) as u32)?;
            piece.paint(|dc| some.paint_words(dc))?;
            piece.place(0.0, top)?;
            Ok(Some(piece))
        };
        let boxes_now = [piece(boxes(&self.fills, &plan.fills, false), Vec::new(), &[])?, piece(boxes(&plan.fills, &self.fills, false), Vec::new(), &[])?];
        let words_now = [piece(boxes(&self.over, &over, false), part(&old, &new, false), &self.inked)?, piece(boxes(&over, &self.over, false), part(&new, &old, false), &plan.inked)?];
        // What stays is painted without them.
        for surface in [&self.back, &self.front] {
            if surface.size().1 != high as u32 {
                surface.resize(wide, high as u32)?;
            }
        }
        self.back.paint(|dc| boxes(&plan.fills, &self.fills, true).iter().try_for_each(|(at, tint)| fill(dc, *at, *tint)))?;
        (plan.words, plan.over) = (part(&new, &old, true), boxes(&over, &self.over, true));
        self.front.paint(|dc| plan.paint_words(dc))?;
        let inside = self.back.visual().Children()?;
        self.changed = [None, None];
        for (n, [was, now]) in [boxes_now, words_now].into_iter().enumerate() {
            for piece in was.iter().chain(&now) {
                if n == 0 { inside.InsertAtBottom(piece.visual())? } else { inside.InsertAbove(piece.visual(), self.front.visual())? }
            }
            if let Some(was) = was {
                was.leave()?;
                gone.push(Box::new(was));
            }
            if let Some(now) = &now {
                now.enter(0.0, 0.0)?;
            }
            self.changed[n] = now;
        }
        (self.fills, self.words, self.over, self.inked) = (std::mem::take(&mut plan.fills), all, over, std::mem::take(&mut plan.inked));
        Ok(())
    }

    /// The plates go to where the settings have them now.
    fn tune(&mut self, moving: &[Moving], at_once: bool) -> Result<()> {
        for ((plate, seen, _), moving) in self.plates.iter_mut().zip(moving) {
            if plate.to() != moving.at {
                if at_once { plate.put(moving.at)? } else { plate.go(moving.at)? }
            }
            if *seen != moving.opacity {
                *seen = moving.opacity;
                plate.fade(moving.opacity)?;
            }
        }
        Ok(())
    }
}

/// The page turned to: its name, which stays, and what it holds, which rolls under it.
struct Page {
    head: Surface,
    leaf: Leaf,
    roll: Roll,
    /// How far it can roll.
    most: f32,
}

/// All that is painted in the window, for its size and its monitor's scale.
struct Body {
    scale: f32,
    /// As macOS' own settings are, in its look.
    mac: bool,
    size: (f32, f32),
    texts: [Text; 7],
    // In the order they go.
    /// Under the name of the page chosen, and the line beside it.
    marks: [Plate; 2],
    /// A new version waits, on the page where it is told.
    waits: Plate,
    /// The lights over the pages' names and over the two buttons at the top.
    lights: [Light; 2],
    /// Where the page is, when it is longer than its place.
    thumb: Plate,
    page: Page,
    view: View,
    tops: Surface,
    /// In macOS' look, the signs in its circles: they come out under the pointer.
    signs: Surface,
    /// The side's words, by themselves for [`Sheet::reword`]; and the side, which holds them.
    names: Surface,
    side: Surface,
    seek: seek::Line,
}

/// The search's sign and the pages' names in their groups, on the window's side.
fn names(painter: &Painter, texts: &[Text; 7], (scale, mac): (f32, bool), side: &Surface) -> Result<Surface> {
    let px = |v: f32| (v * scale).round();
    let mut down = Plan::new(texts, scale);
    let at = seek::place(scale, mac);
    down.word(Pen::Glyph, "\u{E721}", at.x + px(if mac { 8.0 } else { 12.0 }), at.y + at.h / 2.0, f32::MAX)?;
    for (n, entry) in entries().iter().enumerate() {
        let at = item(n, scale, mac);
        let mid = at.y + at.h / 2.0;
        if mac {
            down.word(Pen::Face, entry.name, at.x + px(36.0), mid, at.w - px(40.0))?;
            continue;
        }
        if let Some(group) = entry.group {
            down.word(Pen::Small, group, px(26.0), at.y - px(11.0), f32::MAX)?;
        }
        // (Lumbi's sign is its own head, a bit wider than a glyph for as much of it to be seen.)
        if entry.tab == Tab::Lumbi { down.logos.push((Emblem::Lumbi, (at.x + px(13.0), mid - px(9.0)), px(18.0), 1.0)); }
        down.word(Pen::Glyph, entry.sign, at.x + px(14.0), mid, f32::MAX)?;
        down.word(Pen::Face, entry.name, at.x + px(44.0), mid, at.w - px(48.0))?;
    }
    let names = Surface::new(painter, side.size().0, side.size().1)?;
    let small = Text::glyphs(painter, px(12.0), WHITE)?;
    names.paint(|dc| {
        if mac {
            entries().iter().enumerate().try_for_each(|(n, entry)| system::badge(dc, &small, entry, system::badge_at(item(n, scale, mac), scale)))?;
        }
        down.paint_words(dc)?;
        entries().iter().enumerate().filter(|(_, entry)| entry.tab == Tab::Lumbi).try_for_each(|(n, entry)| {
            let at = item(n, scale, mac);
            super::widget::lumbi::alpha(dc, &texts[Pen::Small as usize], (at.x + px(if mac { 36.0 } else { 44.0 }) + down.wide(Pen::Face, entry.name)?, at.y + at.h / 2.0), scale)
        })
    })?;
    side.visual().Children()?.InsertAtTop(names.visual())?;
    Ok(names)
}

/// The ways of writing, in the order of `Pen`, for a monitor of that scale and a title that high.
fn pens(painter: &Painter, scale: f32, title: f32) -> Result<[Text; 7]> {
    let px = |v: f32| (v * scale).round();
    Ok([
        Text::new(painter, px(title), 600, WHITE)?,
        Text::new(painter, px(13.0), 600, WHITE)?,
        Text::new(painter, px(12.5), 400, Color { A: 168, ..WHITE })?,
        Text::glyphs(painter, px(GLYPH), WHITE)?,
        Text::new(painter, px(11.5), 600, Color { A: 130, ..WHITE })?,
        Text::new(painter, px(13.0), 600, Color { A: 96, ..WHITE })?,
        Text::new(painter, px(12.5), 400, Color { A: 76, ..WHITE })?,
    ])
}

impl Body {
    fn new(painter: &Painter, window: &Window, (tab, picked, doing): (usize, Option<&str>, &Doing), chosen: &Settings) -> Result<Body> {
        let high = if own_icons::PLAYS.load(Relaxed) { TALL } else { SIZE.1 };
        Self::sized(painter, window, (window.fit(SIZE.0, high), window.scale()), (tab, picked, doing), chosen)
    }

    /// Of that size and scale, which are the window's.
    fn sized(painter: &Painter, window: &Window, (size, scale): ((f32, f32), f32), (tab, picked, doing): (usize, Option<&str>, &Doing), chosen: &Settings) -> Result<Body> {
        let px = |v: f32| (v * scale).round();
        let ((w, h), side, mac) = (size, px(SIDE), chosen.look == settings::Look::Macos);
        let texts = pens(painter, scale, 19.0)?;
        let side_there = Surface::new(painter, side as u32, h as u32)?;
        side_there.paint(|dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, w: side, h, r: 0.0 }, Color { A: 70, R: 0, G: 0, B: 0 })?;
            fill(dc, seek::place(scale, mac), Color { A: 26, ..WHITE })
        })?;
        window.hold(side_there.visual())?;
        let names = names(painter, &texts, (scale, mac), &side_there)?;
        // (macOS' is full of the accent, under the words, and has no line.)
        let marks = [Plate::new(painter, item(tab, scale, mac), if mac { accent::faint(system::CHOSEN) } else { Color { A: 28, ..WHITE }.into() })?, Plate::new(painter, line(tab, scale, mac), if mac { Color::default().into() } else { accent::LIVE })?];
        for mark in &marks {
            let all = side_there.visual().Children()?;
            if mac { all.InsertAtBottom(mark.visual())? } else { all.InsertAtTop(mark.visual())? }
            if tab == Sheet::FOUND { mark.visual().SetOpacity(0.0)?; }
        }
        let waits = Plate::new(painter, sign_of_new(scale, mac), accent::LIVE)?.hidden()?;
        waits.show(if crate::program::update::waits().is_some() { 1.0 } else { 0.0 }, 1)?;
        side_there.visual().Children()?.InsertAtTop(waits.visual())?;
        let seek = seek::Line::new(painter, &side_there, scale, mac)?;

        let view = View::new(painter, w - side, h - px(HEAD))?;
        view.place(side, px(HEAD))?;
        window.hold(view.visual())?;
        let thumb = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: px(2.0) }, Color { A: 90, ..WHITE })?;
        thumb.visual().SetOpacity(0.0)?;
        window.hold(thumb.visual())?;
        // The buttons at the top, which stay while the pages turn.
        let (tops, signs) = if mac { system::circles(painter, scale)? } else {
            let (tops, signs) = (Surface::new(painter, px(2.0 * TOP.0) as u32, px(TOP.1) as u32)?, Text::glyphs(painter, px(10.0), WHITE)?);
            tops.paint(|dc| {
                ["\u{E921}", "\u{E8BB}"].iter().enumerate().try_for_each(|(n, sign)| {
                    let (gw, gh) = signs.measure(sign)?;
                    signs.draw(dc, sign, (px(TOP.0) * n as f32 + (px(TOP.0) - gw) / 2.0).round(), ((px(TOP.1) - gh) / 2.0).round(), f32::MAX)
                })
            })?;
            tops.place(w - px(CORNER + 2.0 * TOP.0), px(CORNER))?;
            (tops, Surface::new(painter, 1, 1)?)
        };
        window.hold(tops.visual())?;
        let lights = [Light::new(painter, &side_there)?, Light::new(painter, &tops)?];
        let page = Page::new(painter, window, &view, &texts, (scale, size), (tab, picked, doing), chosen)?;
        let body = Body { scale, mac, size, texts, marks, waits, lights, thumb, page, view, tops, signs, names, side: side_there, seek };
        body.fades()?;
        body.show_thumb()?;
        Ok(body)
    }

    /// All that is seen of it but the page's thumb.
    fn parts(&self) -> [&Surface; 4] {
        [&self.side, &self.tops, &self.page.head, &self.page.leaf.back]
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// Where one of the two buttons at the top is, in the window.
    fn top(&self, n: usize) -> Shape {
        if self.mac {
            return system::circle(1 - n, self.scale);
        }
        Shape { x: self.size.0 - self.px(CORNER + 2.0 * TOP.0) + self.px(TOP.0) * n as f32, y: self.px(CORNER), w: self.px(TOP.0), h: self.px(TOP.1), r: self.px(10.0) }
    }

    /// What can be clicked at that point.
    fn at(&self, x: f32, y: f32) -> Option<Place> {
        // (A circle is small: what is around it is its own too.)
        let more = if self.mac { self.px(4.0) } else { 0.0 };
        let around = |s: Shape| Shape { x: s.x - more, y: s.y - more, w: s.w + 2.0 * more, h: s.h + 2.0 * more, r: 0.0 };
        if let Some(n) = (0..2).find(|n| around(self.top(*n)).has(x, y)) {
            return Some(Place::Top(n));
        }
        if seek::place(self.scale, self.mac).has(x, y) {
            return Some(Place::Seek);
        }
        if x < self.px(SIDE) {
            return (0..entries().len()).find(|n| item(*n, self.scale, self.mac).has(x, y)).map(Place::Side);
        }
        let (x, down) = (x - self.px(SIDE), y - self.px(HEAD));
        (down >= 0.0).then(|| self.page.leaf.spots.iter().position(|(s, _)| s.has(x, down + self.page.roll.to())).map(Place::Page))?
    }

    /// Around the knob of the slider at `track`. (No other knob is as big, and that one is on its track.)
    fn halo(&self, track: Shape) -> Shape {
        let leaf = &self.page.leaf;
        let knob = leaf.plates.iter().map(|p| p.0.to()).chain(leaf.cards.iter().flat_map(icons::Card::plates)).chain(leaf.widgets.iter().flat_map(widgets::Card::plates)).find(|at| at.w == self.px(KNOB) && at.y >= track.y && at.y < track.y + track.h).unwrap_or(track);
        let more = self.px(6.0);
        Shape { x: knob.x - more, y: knob.y - more, w: knob.w + 2.0 * more, h: knob.h + 2.0 * more, r: knob.r + more }
    }

    /// The light is over that place, pressed or not, and over no other.
    fn shine(&mut self, on: Option<(Place, bool)>) -> Result<()> {
        let at = |n| match on {
            Some((Place::Seek, pressed)) if n == 0 => Some((seek::place(self.scale, self.mac), pressed)),
            Some((Place::Side(i), pressed)) if n == 0 => Some((item(i, self.scale, self.mac), pressed)),
            Some((Place::Top(i), pressed)) if n == 1 => {
                let (at, first) = (self.top(i), self.top(if self.mac { 1 } else { 0 }));
                Some((Shape { x: at.x - first.x, y: 0.0, ..at }, pressed))
            }
            // (The slider's is a ring around its knob.)
            Some((Place::Page(i), pressed)) if n == 2 => self.page.leaf.spots.get(i).map(|(at, act)| (if matches!(act, Act::Slide(_)) { self.halo(*at) } else { *at }, pressed)),
            _ => None,
        };
        let (side, top, page) = (at(0), at(1), at(2));
        let held = matches!(on, Some((Place::Page(i), true)) if matches!(self.page.leaf.spots.get(i), Some((_, Act::Slide(_)))));
        if self.mac {
            self.signs.fade(top.is_some() as u8 as f32)?;
        }
        self.lights[0].go(side, self.scale, false)?;
        self.lights[1].go(top, self.scale, false)?;
        self.page.leaf.light.go(page, self.scale, held)
    }

    /// Where the page is, at the window's edge: nothing if all of it shows.
    fn show_thumb(&self) -> Result<()> {
        let (most, high) = (self.page.most, self.size.1 - self.px(HEAD) - self.px(12.0));
        if most > 0.0 {
            let h = (high * high / (high + most)).round();
            let y = self.px(HEAD) + ((high - h) * self.page.roll.to() / most).round();
            self.thumb.go(Shape { x: self.size.0 - self.px(9.0), y, w: self.px(3.0), h, r: self.px(1.5) })?;
        }
        self.thumb.fade(if most > 0.0 { 1.0 } else { 0.0 })
    }

    /// Roll to have `down` px of the page over its place's top, as far as there is page.
    /// What goes on past the window's foot, or under its head, fades there.
    fn fades(&self) -> Result<()> {
        let shown = self.size.1 - self.px(HEAD);
        self.view.fades(&self.page.roll, self.page.most + shown, shown, self.px(SOFT))
    }

    fn roll(&mut self, down: f32) -> Result<()> {
        self.page.roll.go(down.clamp(0.0, self.page.most).round())?;
        self.show_thumb()
    }
}

impl Page {
    fn new(painter: &Painter, window: &Window, view: &View, texts: &[Text; 7], (scale, size): (f32, (f32, f32)), (tab, picked, doing): (usize, Option<&str>, &Doing), chosen: &Settings) -> Result<Page> {
        let px = |v: f32| (v * scale).round();
        let (wide, high) = (size.0 - px(SIDE), size.1 - px(HEAD));
        let entry = entry(tab);
        let mac = chosen.look == settings::Look::Macos;
        let head = Surface::new(painter, (wide - if mac { 0.0 } else { px(CORNER + 2.0 * TOP.0) }) as u32, px(HEAD) as u32)?;
        let mut plan = Plan::new(texts, scale);
        // (macOS has the page's sign beside its name.)
        let badge = (mac && entry.tab != Tab::Found).then(|| Shape { x: px(EDGE), y: px(30.0), w: px(42.0), h: px(42.0), r: px(10.0) });
        let from = badge.map_or(px(EDGE), |at| at.x + at.w + px(14.0));
        plan.word(Pen::Title, entry.name, from, px(if mac { 41.0 } else { 38.0 }), f32::MAX)?;
        plan.word(Pen::Dim, entry.about, from, px(64.0), head.size().0 as f32 - from)?;
        let big = Text::glyphs(painter, px(22.0), WHITE)?;
        head.paint(|dc| {
            badge.map_or(Ok(()), |at| system::badge(dc, &big, &entry, at))?;
            plan.paint_words(dc)?;
            if entry.tab != Tab::Lumbi { return Ok(()) }
            super::widget::lumbi::alpha(dc, &texts[Pen::Small as usize], (from + plan.wide(Pen::Title, entry.name)?, px(if mac { 41.0 } else { 38.0 })), scale)
        })?;
        head.place(px(SIDE), 0.0)?;
        window.hold(head.visual())?;

        let mut plan = Plan { picked: picked.map(str::to_string), doing: Some(doing), ..Plan::new(texts, scale) };
        let end = plan.page(entry.tab, chosen, wide)?.max(high);
        let paper = paper(&plan, end);
        let leaf = Leaf::new(painter, plan, wide, paper)?;
        let roll = view.roll()?;
        roll.hold(leaf.back.visual())?;
        Ok(Page { head, leaf, roll, most: end - high })
    }
}

/// How high what the page itself paints is, of all that ends at `end`: what is on cards is painted on them.
fn paper(plan: &Plan, end: f32) -> f32 {
    plan.icons.as_ref().map_or(end, |icons| icons.paper.min(end))
}

/// A place that can be clicked: a page's name, one of the two buttons at the top (minimise, close), or
/// something in the page, by its number.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// The search's box.
    Seek,
    Side(usize),
    Page(usize),
    Top(usize),
}

/// What the button went down on.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    /// The window, by a point of it where there is nothing to click.
    Window(f32, f32),
    Slider(Dial),
    /// The colour being picked.
    Colour(Track),
    Thing(Place),
}

/// What the loop is told after something happened in the window.
pub enum Said {
    Nothing,
    /// The settings are these now, for every bar; and whether to write them down (a slider that is still
    /// held will say so when it is let go).
    Chosen(Settings, bool),
    /// A page of the web, for the user's browser.
    Page(&'static str),
    /// What was asked for in the film for who comes from the old lumbak.
    Scene(moved::Ask),
    /// The settings, in place of the tour that asks.
    Settings,
    /// That page of them, in place of the window with what is new.
    Look(usize),
    /// And that window.
    Latest,
    /// The themes of the status panel, in it.
    Themes,
    /// The configuration is to go out to a file, or to come from one.
    Carry(carry::Ask),
    Close,
}

/// The settings window, while it is open. Dropped, nothing of it is left.
pub struct Sheet {
    /// The page shown.
    tab: usize,
    /// What is looked for among all of them.
    seek: seek::Seek,
    /// Where a result led, lit for a moment.
    lit: Option<Plate>,
    held: Option<Held>,
    /// Where the pointer is, and what the light is on (the pointer's or the keys' choice).
    pointer: Option<(f32, f32)>,
    hot: Option<Place>,
    /// The app chosen among the icons; and those icons, while their page shows.
    picked: Option<String>,
    faces: Option<Faces>,
    /// The card a colour is picked on, while it is out.
    picker: Option<Picker>,
    /// What the thing under the pointer is for.
    hint: Option<hint::Hint>,
    /// The list of the languages, while it is out.
    list: Option<languages::List>,
    /// What is being done among the widgets' cards.
    doing: Doing,
    body: Body,
    /// What is leaving, until it has gone ([`Sheet::tidy`]).
    gone: Vec<Box<dyn Any>>,
    window: Window,
}

/// Shift is held. (A test never asks the real keyboard: whoever is at the PC may be holding it.)
fn shifted() -> bool {
    !cfg!(test) && unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0
}

const ESC: usize = 0x1B;
/// No key: the window is told to close, whatever is over its page.
const CLOSE: usize = usize::MAX;

/// Whose line is typed in, by the account's id, and whether it is its name (`Doing::adding`).
type Line = Option<(String, bool)>;
/// What was copied, read off the loop, and the line it was asked for.
static PASTED: Mutex<Option<(Line, String)>> = Mutex::new(None);

/// The window's name, for its button and Alt+Tab.
fn title() -> &'static str {
    crate::say("lumbak settings", "Ajustes de lumbak")
}

/// All of it is its inside, and it only writes down what happened, as the bars' windows do.
unsafe extern "system" fn heard(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE if w.0 != 0 => {}
        WM_NCHITTEST => return LRESULT(HTCLIENT as isize),
        // (-1: without drawing the title it doesn't have.)
        WM_NCACTIVATE => return unsafe { DefWindowProcW(h, msg, w, LPARAM(-1)) },
        WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEWHEEL | WM_KEYDOWN | WM_CHAR | WM_DPICHANGED => return unsafe { crate::input(h, msg, w, l) },
        // Alt+F4, the taskbar's cross, Alt+Tab's.
        WM_CLOSE => crate::EVENTS.with_borrow_mut(|q| q.push(Event::Key(h, CLOSE))),
        // Windows moves a window and shows its menu in a loop of its own, which throws away what is posted
        // to ours meanwhile. We move it ourselves, and it has no such menu.
        WM_SYSCOMMAND if matches!(w.0 as u32 & 0xFFF0, SC_MOVE | SC_SIZE | SC_KEYMENU | SC_MOUSEMENU) => {}
        _ => return unsafe { DefWindowProcW(h, msg, w, l) },
    }
    LRESULT(0)
}

/// That window of ours comes to the front (`Sheet::show`).
fn front(h: HWND) {
    unsafe {
        if TRIAL.load(Relaxed) {
            _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            return;
        }
        _ = ShowWindow(h, if IsIconic(h).as_bool() { SW_RESTORE } else { SW_SHOW });
        _ = SetForegroundWindow(h);
        if GetForegroundWindow() != h {
            keys::insist(h);
        }
    }
}

impl Sheet {
    /// How many pages there are.
    pub const PAGES: usize = 13;
    /// Where among them the icons' is, the clock's with the tray, the widgets', the AI accounts', and Lumbi's.
    pub const ICONS: usize = 2;
    pub const NOTICES: usize = 4;
    pub const CLOCK: usize = 5;
    pub const WIDGETS: usize = 6;
    pub const ACCOUNTS: usize = 9;
    pub const LUMBI: usize = 10;
    /// And the one with the language.
    pub const SYSTEM: usize = 11;
    /// After all of them, what the search found.
    const FOUND: usize = Self::PAGES;

    /// `open` is the window from now on: made on page `tab` in the middle of `monitor`, if it wasn't there. And
    /// it comes to the front.
    pub fn open(open: &mut Option<Sheet>, engine: &Engine, painter: &Painter, chosen: &Settings, monitor: RECT, tab: usize) -> Result<()> {
        if open.is_none() {
            carry::fresh();
            crate::acts::bar_pins::fresh();
            let window = Window::new(engine, Some(heard), title(), monitor, PANE)?;
            let mut doing = Doing::new();
            doing.begin(tab, chosen);
            let body = Body::new(painter, &window, (tab, None, &doing), chosen)?;
            let mut sheet = Sheet { tab, seek: seek::Seek::default(), lit: None, held: None, pointer: None, hot: None, picked: None, faces: None, picker: None, hint: None, list: None, doing, body, gone: Vec::new(), window };
            sheet.dress(painter)?;
            *open = Some(sheet);
        }
        open.iter().for_each(Sheet::show);
        Ok(())
    }

    /// That page, as a click on its name.
    pub fn look(&mut self, painter: &Painter, chosen: &Settings, tab: usize) -> Result<()> {
        if tab == self.tab { Ok(()) } else { self.turn(painter, chosen, tab) }
    }

    /// To what the Start menu found of ours, in sight and lit; or to its page, if it isn't in it any more.
    pub fn lead(&mut self, painter: &Painter, chosen: &Settings, to: &seek::Found) -> Result<()> {
        self.sought()?;
        let body = &self.body;
        match to.among(seek::all(&body.texts, body.scale, body.size.0 - body.px(SIDE), chosen)?) {
            Some(to) => self.reach(painter, chosen, &to),
            None => self.look(painter, chosen, to.tab()),
        }
    }

    /// To the front, with the keyboard, also when it was minimised. (A trial leaves the keyboard where it is.)
    fn show(&self) {
        front(self.window.hwnd());
    }

    /// It fades away. (Keep it until it has gone.)
    pub fn leave(&self) {
        self.window.leave();
    }

    pub fn is(&self, h: HWND) -> bool {
        self.window.hwnd() == h
    }

    pub fn hwnd(&self) -> HWND {
        self.window.hwnd()
    }

    /// The page to come back to.
    pub fn page(&self) -> usize {
        if self.tab == Self::FOUND { self.seek.before } else { self.tab }
    }

    /// All of it painted anew: its monitor has another scale, or Windows took the painting device away.
    pub fn renew(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        (self.held, self.hot, self.picker, self.list, self.hint) = (None, None, None, None, None);
        self.gone.clear();
        self.body = Body::new(painter, &self.window, (self.tab, self.picked.as_deref(), &self.doing), chosen)?;
        self.lit = None;
        self.say_sought()?;
        self.dress(painter)
    }

    /// The look goes to macOS' or comes from it: the window is as the other's, and one fades into the other.
    fn recast(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.put_list_away()?;
        (self.held, self.picker, self.hint, self.lit) = (None, None, None, None);
        let new = Body::new(painter, &self.window, (self.tab, self.picked.as_deref(), &self.doing), chosen)?;
        let old = std::mem::replace(&mut self.body, new);
        // (As slowly as the other comes: between the two the window is never empty.)
        for part in old.parts() {
            lumbak_compose::leave_in(part.visual(), 260)?;
        }
        old.thumb.fade(0.0)?;
        for part in self.body.parts() {
            part.enter(0.0, 0.0)?;
        }
        self.body.page.roll.put(old.page.roll.to().min(self.body.page.most))?;
        self.body.show_thumb()?;
        self.bin(old);
        self.say_sought()?;
        self.dress(painter)?;
        self.hot = self.pointer.and_then(|(x, y)| self.body.at(x, y));
        self.light()
    }

    /// The Icons page has its icons as they are now, if that is the page. (With another, none is kept.)
    fn dress(&mut self, painter: &Painter) -> Result<()> {
        let quick = self.sliding();
        let Body { page: Page { leaf, .. }, texts, .. } = &mut self.body;
        let Some(places) = &leaf.icons else {
            self.faces = None;
            return Ok(());
        };
        if let Some(old) = self.faces.get_or_insert_with(Faces::new).show(painter, places, &mut leaf.faces, &texts[Pen::Face as usize], &leaf.back, quick)? {
            self.bin(old);
        }
        Ok(())
    }

    /// The hand has something whose every step is a choice.
    fn sliding(&self) -> bool {
        matches!(self.held, Some(Held::Slider(_) | Held::Colour(_)))
    }

    /// The app whose own look the Icons page has.
    fn app(&self) -> Option<&str> {
        self.body.page.leaf.icons.as_ref()?.app.as_deref()
    }

    /// The settings as a control for that look sees them: with an app's own in place of the look of all.
    fn seen(&self, whose: Whose, chosen: &Settings) -> Settings {
        let own = self.app().filter(|_| whose == Whose::App).map(|app| own::own_look(&own_icons::there().looks, app));
        Settings { icon_look: own.unwrap_or(chosen.icon_look), ..chosen.clone() }
    }

    /// What such a control said: for an app's own look, that isn't in the settings, it is done here.
    fn done(&self, whose: Whose, said: Said) -> Said {
        match (whose, said) {
            (Whose::App, Said::Chosen(to, last)) => {
                self.app().into_iter().for_each(|app| own_icons::give(app, to.icon_look, last));
                Said::Nothing
            }
            (_, said) => said,
        }
    }

    /// The colour being picked is this.
    fn paint(&self, is: icon_look::Rgb, chosen: &Settings, last: bool) -> Said {
        let Some(of) = self.picker.as_ref().map(|picker| picker.of) else { return Said::Nothing };
        let mut to = self.seen(of.whose(), chosen);
        match of {
            Hue::Accent => to.accent = lumbak_core::accent::Accent::Fixed(is),
            Hue::Ground => to.bar_tint = icon_look::Tint::Fixed(is),
            Hue::Quick => to.quick_accent = icon_look::Tint::Fixed(is),
            Hue::Start => to.start_tint = icon_look::Tint::Fixed(is),
            Hue::Icons(_, which) => to.icon_look = which.with(icon_look::Tint::Fixed(is), to.icon_look),
        }
        self.done(of.whose(), Said::Chosen(to, last))
    }

    /// The card to pick that colour comes out by its swatch, on the one there is; and it is the one chosen.
    fn pick_colour(&mut self, painter: &Painter, chosen: &Settings, of: Hue, at: Shape) -> Result<Said> {
        let is = match of {
            Hue::Accent => accent::rgb(),
            Hue::Ground => chosen.bar_tint.colour(accent::rgb()).unwrap_or([TINT.R, TINT.G, TINT.B]),
            Hue::Quick => chosen.quick_accent.colour(accent::rgb()).or(lumbak_core::theme::named(chosen.quick_theme).accent).unwrap_or_else(accent::rgb),
            Hue::Start => chosen.start_tint.colour(accent::rgb()).unwrap_or(FIRST),
            Hue::Icons(whose, which) => which.of(&self.seen(whose, chosen).icon_look).colour(accent::rgb()).unwrap_or(FIRST),
        };
        let body = &self.body;
        let by = Shape { x: at.x + body.px(SIDE), y: at.y + body.px(HEAD) - body.page.roll.to(), ..at };
        self.picker = Some(Picker::new(painter, &self.window, (body.size, body.scale), &body.texts[Pen::Face as usize], of, is, by)?);
        let said = self.paint(is, chosen, true);
        self.tell(painter, chosen)?;
        Ok(said)
    }

    /// That card goes.
    fn put_away(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        if let Some(picker) = self.picker.take() {
            picker.leave()?;
            self.bin(picker);
            self.tell(painter, chosen)?;
        }
        Ok(())
    }

    /// Icons that page asked for came.
    pub fn icons_came(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        // (All of it told anew: a picture may have turned out to be gone.)
        if self.faces.as_mut().is_some_and(Faces::came) || entries().get(self.tab).is_some_and(|entry| entry.tab == Tab::Style) { self.tell(painter, chosen) } else { Ok(()) }
    }

    /// The Icons page, with that app chosen in it and what can be done with it in sight.
    pub fn pick(&mut self, painter: &Painter, chosen: &Settings, app: &str) -> Result<()> {
        self.put_away(painter, chosen)?;
        self.picked = Some(app.to_string());
        if self.tab == Self::ICONS { self.tell(painter, chosen)? } else { self.turn(painter, chosen, Self::ICONS)? }
        let one = self.body.page.leaf.icons.as_ref().map(|places| places.one);
        one.map_or(Ok(()), |one| self.bring_in_sight(one))
    }

    /// The Widgets page, with that one's card unfolded and in sight; or Lumbi's own.
    pub fn widget(&mut self, painter: &Painter, chosen: &Settings, widget: Widget) -> Result<()> {
        if widget == Widget::Lumbi { return self.turn(painter, chosen, Self::LUMBI) }
        self.unfold(painter, chosen, Of::Widget(widget))
    }

    /// And the clock's page, with that of the status pill's panel.
    pub fn quick(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.unfold(painter, chosen, Of::Quick)
    }

    fn unfold(&mut self, painter: &Painter, chosen: &Settings, of: Of) -> Result<()> {
        self.doing.unfold(Some(of));
        if of == Of::Widget(Widget::Ai) {
            crate::feeds::ai::look(chosen.ai_providers.clone(), || crate::post(crate::WM_AI)); // who is signed in may be others
        }
        let tab = if of == Of::Quick { Self::CLOCK } else { Self::WIDGETS };
        if self.tab == tab { self.tell(painter, chosen)? } else { self.turn(painter, chosen, tab)? }
        // (With the air over the page's first: in sight, a card isn't cut by the page's name.)
        let (air, card) = (self.body.px(4.0), self.body.page.leaf.widgets.iter().find(|card| card.of == of));
        let place = card.map(|card| card.ground.to()).map(|at| (at.y - air, at.y + at.h));
        place.map_or(Ok(()), |place| self.bring_in_sight(place))
    }

    /// A click on the head of that card, or Enter: it unfolds, and the one that was folds; or it folds.
    fn fold(&mut self, painter: &Painter, chosen: &Settings, of: Of) -> Result<()> {
        let pointed = self.pointer.is_some_and(|(x, y)| self.body.at(x, y) == self.hot);
        match widgets::after(self.doing.unfolded, of) {
            Some(of) => self.unfold(painter, chosen, of)?,
            None => {
                self.doing.unfold(None);
                self.tell(painter, chosen)?;
            }
        }
        // The light stays on that head for the keys, and under the pointer for the pointer.
        if pointed {
            return self.point(self.pointer);
        }
        self.hot = self.body.page.leaf.spots.iter().position(|(_, act)| *act == Act::Fold(of)).map(Place::Page);
        self.light()
    }

    /// Among the AI accounts, the box to add that one opens, in sight; or the one open shuts.
    pub fn offer(&mut self, painter: &Painter, chosen: &Settings, ai: Option<Ai>) -> Result<()> {
        self.doing.offer(ai);
        if let Some(ai) = ai {
            // (Of one that is signed in to from here it is its program's own that is looked for: there is nobody in another yet.)
            crate::feeds::ai::look(vec![if ai.signs_in() { ai.first() } else { ai }], || crate::post(crate::WM_AI));
        }
        self.shows_box(painter, chosen)
    }

    /// The box that is open shows, in sight.
    fn shows_box(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.tell(painter, chosen)?;
        let place = self.body.page.leaf.widgets.iter().find_map(|card| card.place(widgets::BOX));
        place.map_or(Ok(()), |place| self.bring_in_sight(place))
    }

    /// The page shown is one where something is typed.
    fn typing(&self) -> bool { matches!(self.tab, Self::ACCOUNTS | Self::LUMBI) }

    /// That is typed, as the keyboard would.
    pub fn write(&mut self, painter: &Painter, chosen: &Settings, text: &str) -> Result<()> {
        text.encode_utf16().try_for_each(|unit| self.typed(painter, chosen, unit))
    }

    /// A letter, or what Windows makes of a key with Ctrl: it goes to the line there is in the page, if there is one.
    fn typed(&mut self, painter: &Painter, chosen: &Settings, unit: u16) -> Result<()> {
        const PASTE: u16 = 0x16;
        let adding = self.doing.adding();
        let line = self.doing.line(chosen);
        let changed = line.is_some_and(|line| match unit {
            // (What the user has copied isn't read in a trial. And whoever has it may take its time to say it.)
            PASTE if !TRIAL.load(Relaxed) => {
                std::thread::spawn(move || {
                    *PASTED.lock().unwrap_or_else(PoisonError::into_inner) = clipboard::text(lumbak_core::ai::KEY).map(|text| (adding, text));
                    crate::post(crate::WM_PASTED);
                });
                false
            }
            _ => line.typed(unit),
        });
        if changed { self.tell(painter, chosen) } else { Ok(()) }
    }

    /// What was copied came: into the line it was asked for, if that is still there. (A key must not end where letters are
    /// seen.)
    pub fn pasted(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        let came = PASTED.lock().unwrap_or_else(PoisonError::into_inner).take();
        // (It may be a key, or a code: it is cleared once it is in its line.)
        let Some((adding, text)) = came.map(|(adding, text)| (adding, lumbak_core::mail::Secret::new(text))) else { return Ok(()) };
        if adding == self.doing.adding() && self.doing.line(chosen).is_some_and(|line| line.paste(text.text())) { self.tell(painter, chosen) } else { Ok(()) }
    }

    /// What a click on who thinks for Lumbi asked for.
    fn mind(&mut self, painter: &Painter, chosen: &Settings, ask: widgets::Mind) -> Result<Said> {
        use widgets::Mind;
        match ask {
            Mind::Open(id) => {
                self.doing.consider(id);
                // (What it lacked may be there by now.)
                if id.is_some() { crate::thinks::look_around(chosen, || crate::post(crate::lumbi::MODELS)); }
                self.shows_box(painter, chosen)?;
            }
            Mind::Use => match self.doing.mind(chosen) {
                Some(to) => {
                    crate::lumbi::models(&to);
                    return Ok(Said::Chosen(to, true));
                }
                None => self.tell(painter, chosen)?,
            },
            Mind::Off => return Ok(Said::Chosen(self.doing.unmind(chosen), true)),
            Mind::Bring(yes) => {
                if yes { crate::thinks::bring_here(); } else { crate::thinks::forget_here(); }
                self.tell(painter, chosen)?;
            }
        }
        Ok(Said::Nothing)
    }

    /// What a click among the AI accounts, or on the way to them, asked for.
    fn ai(&mut self, painter: &Painter, chosen: &Settings, ask: widgets::Ask) -> Result<Said> {
        use widgets::Ask;
        match ask {
            Ask::Accounts => self.look(painter, chosen, Self::ACCOUNTS)?,
            Ask::Offer(ai) => self.offer(painter, chosen, ai)?,
            Ask::Connect(ai) => {
                self.look(painter, chosen, Self::ACCOUNTS)?;
                if let Some(ai) = widgets::to_connect(ai, chosen) {
                    self.offer(painter, chosen, Some(ai))?;
                    // (Antigravity's begins at once: they have just asked for it.)
                    if self.doing.sign_in_for_lumbi() { self.shows_box(painter, chosen)?; }
                }
            }
            Ask::Page(page) => return Ok(Said::Page(page)),
            Ask::Add => match self.doing.add(chosen) {
                Some(to) => return Ok(Said::Chosen(to, true)),
                None => self.tell(painter, chosen)?,
            },
            Ask::Call => return Ok(self.doing.call(chosen).map_or(Said::Nothing, |to| Said::Chosen(to, true))),
            Ask::Stay | Ask::SignIn | Ask::Give | Ask::Cancel | Ask::Line(_) | Ask::Rename(_) => {
                match ask {
                    Ask::SignIn => self.doing.sign_in(),
                    Ask::Give => self.doing.give(),
                    Ask::Cancel => crate::feeds::ai::cancel(), // (its end is heard as any other)
                    Ask::Line(name) => self.doing.go_to(name),
                    Ask::Rename(ai) => self.doing.rename(ai, chosen),
                    _ => self.doing.offer(None),
                }
                self.tell(painter, chosen)?;
            }
            Ask::Remove(ai) => match self.doing.remove(ai, chosen) {
                Some(to) => return Ok(Said::Chosen(to, true)),
                None => self.tell(painter, chosen)?,
            },
        }
        Ok(Said::Nothing)
    }

    /// The page rolls as little as it takes to have what goes from `top` to `end` in sight; its top, if it is too long.
    fn bring_in_sight(&mut self, (top, end): (f32, f32)) -> Result<()> {
        let (was, high) = (self.body.page.roll.to(), self.body.size.1 - self.body.px(HEAD + EDGE));
        self.body.roll(was.clamp((end - high).min(top), top))?;
        if self.body.page.roll.to() != was {
            self.point(self.pointer)?;
        }
        Ok(())
    }

    /// Whether that timer is the Performance page's.
    pub fn ticks(&self, timer: usize) -> bool {
        self.body.page.leaf.usage.as_ref().is_some_and(|usage| usage.ticks(timer))
    }

    /// It fired: the page tells what is used now.
    pub fn tick(&mut self, painter: &Painter) -> Result<()> {
        let body = &mut self.body;
        let leaf = &mut body.page.leaf;
        if let Some(usage) = &mut leaf.usage
            && let Some(old) = usage.tick(painter, &body.texts, body.scale, &leaf.back)?
        {
            self.bin(old);
        }
        Ok(())
    }

    /// That page looks at what is used only while it can be seen. Asked at every turn of the loop.
    pub fn watch(&mut self) {
        if let Some(usage) = &mut self.body.page.leaf.usage {
            usage.seen(self.window.hwnd());
        }
    }

    /// Drop what has gone. The loop calls it when `TIDY` fires.
    pub fn tidy(&mut self) {
        self.gone.clear();
    }

    fn bin(&mut self, thing: impl Any) {
        self.gone.push(Box::new(thing));
        tidy_soon();
    }

    /// The settings are these now: what shows a choice goes to its place. If the words are others (a row
    /// that has a say again, or no longer), the page comes through itself.
    pub fn tell(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        self.doing.settle(chosen);
        if self.body.mac != (chosen.look == settings::Look::Macos) {
            return self.recast(painter, chosen);
        }
        self.body.waits.show(if crate::program::update::waits().is_some() { 1.0 } else { 0.0 }, 260)?;
        let (held, high_box) = (self.sliding(), |body: &Body| body.page.leaf.widgets.iter().find_map(|card| card.place(widgets::BOX)));
        let was = high_box(&self.body).map(|(top, end)| end - top);
        let body = &mut self.body;
        let mut plan = Plan { picked: self.picked.clone(), doing: Some(&self.doing), free: self.picker.as_ref().map(|picker| picker.of), ..Plan::new(&body.texts, body.scale) };
        let high = body.size.1 - (HEAD * body.scale).round();
        let end = plan.page(entry(self.tab).tab, chosen, body.size.0 - (SIDE * body.scale).round())?.max(high);
        // (Other apps in the same places.)
        if !icons::Places::same(body.page.leaf.icons.as_ref(), plan.icons.as_ref()) {
            self.faces.iter_mut().for_each(Faces::moved);
        }
        let pointed = self.held.is_none() && self.pointer.is_some_and(|(x, y)| self.hot.is_some() && body.at(x, y) == self.hot);
        let leaf = &mut body.page.leaf;
        // (The head lit may have another number after this: a card over it folds.)
        let lit = if let Some(Place::Page(n)) = self.hot { leaf.spots.get(n).map(|s| s.1.clone()).filter(|act| matches!(act, Act::Fold(_))) } else { None };
        let (paper, out) = (paper(&plan, end), |leaf: &Leaf| leaf.cards.iter().any(icons::Card::is_out));
        let was_out = out(leaf);
        let gone = leaf.tell(painter, plan, paper, held)?;
        // (An app's own look has just come out: it is to be seen.)
        let one = leaf.icons.as_ref().map(|places| places.rows).filter(|_| out(leaf) && !was_out);
        if let Some(lit) = lit {
            self.hot = leaf.spots.iter().position(|(_, act)| *act == lit).map(Place::Page);
        }
        // (It may be longer or shorter now.)
        if std::mem::replace(&mut body.page.most, end - high) != end - high {
            body.roll(body.page.roll.to())?;
        }
        body.fades()?;
        // (Under a pointer that rests there may be another thing now, or none.)
        if let (true, Some((x, y))) = (pointed, self.pointer) {
            self.hot = body.at(x, y);
        }
        if !gone.is_empty() {
            self.bin(gone);
        }
        self.dress(painter)?;
        // (And so is a box that has grown by itself: what it waited to know has come.)
        let one = one.or(high_box(&self.body).filter(|(top, end)| was.is_some_and(|was| end - top > was)));
        if let Some(one) = one {
            self.bring_in_sight(one)?;
        }
        self.hint(painter)?;
        self.light()
    }

    /// Another page: it comes from the side its name is on, and the one there leaves the other way.
    fn turn(&mut self, painter: &Painter, chosen: &Settings, tab: usize) -> Result<()> {
        if tab == self.tab {
            return Ok(());
        }
        let way = self.body.px(if tab > self.tab { 22.0 } else { -22.0 });
        self.doing.begin(tab, chosen);
        self.bring(painter, chosen, tab, way)?;
        let body = &self.body;
        let seen = tab != Self::FOUND;
        if seen {
            body.marks[0].go(item(tab, body.scale, body.mac))?;
            body.marks[1].go(line(tab, body.scale, body.mac))?;
        }
        if seen != (self.tab != Self::FOUND) {
            body.marks.iter().try_for_each(|mark| mark.fade(seen as u8 as f32))?;
        }
        body.show_thumb()?;
        self.tab = tab;
        if seen { self.sought()? }
        Ok(())
    }

    /// Page `tab`, made now, comes in over its last `way` px as the one there leaves the other way.
    fn bring(&mut self, painter: &Painter, chosen: &Settings, tab: usize, way: f32) -> Result<()> {
        self.put_list_away()?;
        if let Some(picker) = self.picker.take() {
            picker.leave()?;
            self.bin(picker);
        }
        let body = &mut self.body;
        let new = Page::new(painter, &self.window, &body.view, &body.texts, (body.scale, body.size), (tab, self.picked.as_deref(), &self.doing), chosen)?;
        for part in [&new.head, &new.leaf.back] {
            part.enter(0.0, way)?;
        }
        let old = std::mem::replace(&mut body.page, new);
        body.fades()?;
        for part in [&old.head, &old.leaf.back] {
            part.exit(0.0, -way)?;
        }
        self.bin(old);
        self.hint(painter)?;
        self.dress(painter)
    }

    /// The language is another: all that has words comes in again as a page turned to does, but in its place, and
    /// the page rolled as it was.
    pub fn reword(&mut self, painter: &Painter, chosen: &Settings) -> Result<()> {
        unsafe { _ = SetWindowTextW(self.window.hwnd(), &windows::core::HSTRING::from(title())) };
        let body = &mut self.body;
        let new = names(painter, &body.texts, (body.scale, body.mac), &body.side)?;
        new.enter(0.0, 0.0)?;
        let (old, down) = (std::mem::replace(&mut body.names, new), body.page.roll.to());
        old.leave()?;
        self.bin(old);
        self.bring(painter, chosen, self.tab, 0.0)?;
        self.body.page.roll.put(down.min(self.body.page.most))?;
        self.say_sought()?;
        self.light()
    }

    /// The light goes where it belongs now.
    fn light(&mut self) -> Result<()> {
        let pressed = |place| self.held == Some(Held::Thing(place)) || matches!(self.held, Some(Held::Slider(_)));
        self.body.shine(self.hot.map(|place| (place, pressed(place))))
    }

    /// The pointer is there, or gone.
    fn point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        self.pointer = at;
        // (Under the card a colour is picked on there is nothing to click.)
        self.hot = at.filter(|(x, y)| !self.picker.as_ref().is_some_and(|picker| picker.holds(*x, *y))).and_then(|(x, y)| self.body.at(x, y));
        self.light()
    }

    /// That slider goes to the pointer, a whole number at a time.
    fn slide(&self, dial: Dial, x: f32, chosen: &Settings) -> Said {
        let Some((at, _)) = self.body.page.leaf.spots.iter().find(|(_, act)| *act == Act::Slide(dial)) else { return Said::Nothing };
        let side = self.body.px(KNOB);
        let part = ((x - self.body.px(SIDE) - at.x - side / 2.0) / (at.w - side)).clamp(0.0, 1.0);
        let (least, most, _) = dial.range();
        let value = least + (part * (most - least) as f32).round() as u8;
        self.done(dial.whose(), dial.to(value, &self.seen(dial.whose(), chosen), false))
    }

    /// A click on that place, or Enter.
    fn press(&mut self, painter: &Painter, chosen: &Settings, place: Place) -> Result<Said> {
        match place {
            Place::Seek => self.seeking(true)?,
            Place::Side(tab) => {
                // (Come to by its name, the widgets' page has every card folded.)
                if tab != self.tab {
                    self.doing.unfold(None);
                }
                self.turn(painter, chosen, tab)?;
            }
            Place::Top(0) => {
                self.point(None)?;
                unsafe { _ = ShowWindow(self.window.hwnd(), SW_MINIMIZE) };
            }
            Place::Top(_) => return Ok(Said::Close),
            Place::Page(n) => {
                if let Some((_, Act::Icons(ask))) = self.body.page.leaf.spots.get(n) {
                    own_icons::ask(ask.clone(), self.window.hwnd());
                    return Ok(Said::Nothing);
                }
                if let Some((at, Act::Free(of))) = self.body.page.leaf.spots.get(n) {
                    let (at, of) = (*at, *of);
                    return self.pick_colour(painter, chosen, of, at);
                }
                if let Some((at, Act::Languages)) = self.body.page.leaf.spots.get(n) {
                    let at = *at;
                    self.ask_language(painter, chosen, at)?;
                    return Ok(Said::Nothing);
                }
                if let Some((_, Act::Go(to))) = self.body.page.leaf.spots.get(n) {
                    let to = *to;
                    self.go(painter, chosen, to)?;
                    return Ok(Said::Nothing);
                }
                if let Some((_, Act::Pick(app))) = self.body.page.leaf.spots.get(n) {
                    let app = app.clone();
                    self.pick(painter, chosen, &app)?;
                    return Ok(Said::Nothing);
                }
                if let Some((_, Act::Fold(of))) = self.body.page.leaf.spots.get(n) {
                    let of = *of;
                    self.fold(painter, chosen, of)?;
                    return Ok(Said::Nothing);
                }
                if let Some((_, Act::Carry(ask))) = self.body.page.leaf.spots.get(n) {
                    return Ok(Said::Carry(*ask));
                }
                if let Some((_, Act::Ai(ask))) = self.body.page.leaf.spots.get(n) {
                    return self.ai(painter, chosen, *ask);
                }
                if let Some((_, Act::Mind(ask))) = self.body.page.leaf.spots.get(n) {
                    return self.mind(painter, chosen, *ask);
                }
                if self.body.page.leaf.spots.get(n).is_some_and(|(_, act)| *act == Act::Update) {
                    crate::program::update::press();
                }
                if self.body.page.leaf.spots.get(n).is_some_and(|(_, act)| *act == Act::Notes) {
                    crate::program::update::read_notes();
                }
                if self.body.page.leaf.spots.get(n).is_some_and(|(_, act)| *act == Act::Restart) {
                    crate::program::update::restart();
                }
                if self.body.page.leaf.spots.get(n).is_some_and(|(_, act)| *act == Act::Themes) {
                    return Ok(Said::Themes);
                }
                if self.body.page.leaf.spots.get(n).is_some_and(|(_, act)| *act == Act::Latest(latest::Ask::Open)) {
                    return Ok(Said::Latest);
                }
                if self.body.page.leaf.spots.get(n).is_some_and(|(_, act)| *act == Act::Admin) {
                    crate::program::admin::press();
                }
                if let Some((_, Act::Become(to))) = self.body.page.leaf.spots.get(n).filter(|(_, act)| *act != Act::Become(chosen.clone())) {
                    if self.tab == Self::LUMBI && to.has(Widget::Lumbi) && !chosen.has(Widget::Lumbi) { crate::lumbi::models(to); }
                    return Ok(Said::Chosen(to.clone(), true));
                }
            }
        }
        Ok(Said::Nothing)
    }

    /// The button came up, or the pointer is somebody else's.
    fn let_go(&mut self, painter: &Painter, chosen: &Settings) -> Result<Said> {
        let held = self.held.take();
        self.light()?;
        match held {
            // (Carried to a monitor of another scale, it takes its size there only now: under the hand it would
            // jump back and forth between the two.)
            Some(Held::Window(..)) if self.window.scale() != self.body.scale => self.renew(painter, chosen)?,
            Some(Held::Slider(dial)) => return Ok(self.done(dial.whose(), Said::Chosen(self.seen(dial.whose(), chosen), true))),
            Some(Held::Colour(_)) => {
                let whose = self.picker.as_ref().map_or(Whose::All, |picker| picker.of.whose());
                return Ok(self.done(whose, Said::Chosen(self.seen(whose, chosen), true)));
            }
            _ => {}
        }
        Ok(Said::Nothing)
    }

    /// Something happened in the window. What the loop has to do about it.
    pub fn hear(&mut self, e: &Event, painter: &Painter, chosen: &Settings) -> Result<Said> {
        let said = self.heard(e, painter, chosen)?;
        self.hint(painter)?;
        Ok(said)
    }

    fn heard(&mut self, e: &Event, painter: &Painter, chosen: &Settings) -> Result<Said> {
        let (h, trial) = (self.window.hwnd(), TRIAL.load(Relaxed));
        if let Some(said) = self.on_list(e, chosen)? {
            return Ok(said);
        }
        match *e {
            // (In a trial the clicks are posted: Windows holds no pointer for them.)
            Event::Move(..) if self.held.is_some() && !trial && unsafe { GetCapture() } != h => return self.let_go(painter, chosen),
            Event::Move(_, x, y) => match self.held {
                // At once: a spring would lag behind the hand.
                Some(Held::Window(from_x, from_y)) => {
                    let at = self.window.at();
                    self.window.put(at.left + (x - from_x) as i32, at.top + (y - from_y) as i32);
                }
                Some(Held::Slider(dial)) => return Ok(self.slide(dial, x, chosen)),
                Some(Held::Colour(track)) => return self.drag_colour(track, x, y, chosen),
                _ => self.point(Some((x, y)))?,
            },
            // (Moves posted by a trial have no pointer behind them: Windows says at once that it left.)
            Event::Out(_) if !trial => self.point(None)?,
            // With that card out, the press is its own; and anywhere else, it puts it away and does no more.
            Event::Press(_, x, y) if let Some(picker) = &self.picker => {
                let (on, track) = (picker.holds(x, y), picker.hit(x, y));
                if !on {
                    self.put_away(painter, chosen)?;
                } else if let Some(track) = track {
                    self.held = Some(Held::Colour(track));
                    if !trial {
                        unsafe { SetCapture(h) };
                    }
                    return self.drag_colour(track, x, y, chosen);
                }
            }
            Event::Char(_, unit) if let Some(picker) = &mut self.picker => {
                if let Some(is) = picker.typed(unit)? {
                    return Ok(self.paint(is, chosen, true));
                }
            }
            Event::Press(_, x, y) => {
                self.point(Some((x, y)))?;
                self.seeking(self.hot == Some(Place::Seek) || self.tab == Self::FOUND)?;
                let held = self.hot.map(|place| match place {
                    Place::Page(n) if let Act::Slide(dial) = self.body.page.leaf.spots[n].1 => Held::Slider(dial),
                    place => Held::Thing(place),
                });
                self.held = Some(held.unwrap_or(Held::Window(x, y)));
                if !trial {
                    unsafe { SetCapture(h) };
                }
                self.light()?;
                if let Some(Held::Slider(dial)) = self.held {
                    return Ok(self.slide(dial, x, chosen));
                }
            }
            Event::Click(_, x, y) => {
                let held = self.held;
                unsafe { _ = ReleaseCapture() };
                let said = self.let_go(painter, chosen)?;
                self.point(Some((x, y)))?;
                return match (held, self.hot) {
                    (Some(Held::Thing(down)), Some(up)) if down == up => self.press(painter, chosen, up),
                    _ => Ok(said),
                };
            }
            Event::Wheel(.., notches) => {
                self.put_away(painter, chosen)?;
                self.body.roll(self.body.page.roll.to() - notches * self.body.px(ROW * 1.5))?;
                self.point(self.pointer)?;
            }
            Event::Key(_, CLOSE) => return Ok(Said::Close),
            // (Enter and Tab are done with it as Esc is. The rest is typed.)
            Event::Key(_, key) if self.picker.is_some() => {
                if matches!(key, ESC | 0x0D | 0x09) {
                    self.put_away(painter, chosen)?;
                }
            }
            Event::Key(_, ESC) if self.tab == Self::FOUND => self.turn(painter, chosen, self.seek.before)?,
            Event::Key(_, ESC) if self.typing() && self.doing.undo() => self.tell(painter, chosen)?,
            Event::Key(_, ESC) => return Ok(Said::Close),
            Event::Char(_, seek::FIND) => self.seeking(true)?,
            Event::Char(_, unit) if self.seek.on || !self.typing() || self.doing.line(chosen).is_none() => self.look_for(painter, chosen, unit)?,
            Event::Char(_, unit) => self.typed(painter, chosen, unit)?,
            Event::Key(_, key) => return self.key(painter, chosen, key),
            Event::Display(_) if self.held.is_none() && self.window.scale() != self.body.scale => self.renew(painter, chosen)?,
            _ => {}
        }
        Ok(Said::Nothing)
    }

    /// The hand takes the colour being picked to there.
    fn drag_colour(&mut self, track: Track, x: f32, y: f32, chosen: &Settings) -> Result<Said> {
        let Some(picker) = &mut self.picker else { return Ok(Said::Nothing) };
        let is = picker.drag(track, x, y)?;
        Ok(self.paint(is, chosen, false))
    }

    /// Tab and the arrows move the light over all there is to click, Enter and Space press it; on the slider
    /// left and right move it.
    fn key(&mut self, painter: &Painter, chosen: &Settings, key: usize) -> Result<Said> {
        let spots = &self.body.page.leaf.spots;
        let hot = if let Some(Place::Page(n)) = self.hot { spots.get(n) } else { None };
        if let (Some((_, Act::Slide(dial))), 0x25 | 0x27 /* left, right */) = (hot, key) {
            let (dial, seen) = (*dial, self.seen(dial.whose(), chosen));
            let ((least, most, step), is) = (dial.range(), dial.of(&seen));
            return Ok(self.done(dial.whose(), dial.to(if key == 0x25 { is.saturating_sub(step).max(least) } else { (is + step).min(most) }, &seen, true)));
        }
        let back = match key {
            // (A space among other letters is one of them.)
            0x20 if self.seek.on => return Ok(Said::Nothing),
            0x20 if self.doing.line(chosen).is_some_and(|line| !line.text().is_empty()) => return Ok(Said::Nothing),
            // With a box open and nothing else lit by the keys, it is what the box is for.
            0x0D if self.typing() && self.doing.adding().is_some() && self.hot.is_none_or(|hot| self.pointer.is_some_and(|(x, y)| self.body.at(x, y) == Some(hot))) => return match self.doing.enter(chosen) { Act::Mind(ask) => self.mind(painter, chosen, ask), Act::Ai(ask) => self.ai(painter, chosen, ask), _ => Ok(Said::Nothing) },
            // With two lines in the box, Tab goes from the first to the second, and back with Shift; after them, on to the buttons.
            0x09 if self.typing() && !self.keyed() && self.doing.next_line(shifted(), chosen) => return self.tell(painter, chosen).map(|_| Said::Nothing),
            // The first of what was found, if the keys lit no other.
            0x0D if self.tab == Self::FOUND && !self.keyed() => return self.press(painter, chosen, Place::Page(0)),
            0x0D | 0x20 => return self.hot.map_or(Ok(Said::Nothing), |place| self.press(painter, chosen, place)),
            0x09 => shifted(),
            0x25 | 0x26 => true,
            0x27 | 0x28 => false,
            _ => return Ok(Said::Nothing),
        };
        let names = (0..entries().len()).map(Place::Side).collect::<Vec<_>>();
        let all: Vec<Place> = std::iter::once(Place::Seek).chain(names).chain((0..spots.len()).map(Place::Page)).chain((0..2).map(Place::Top)).collect();
        // From nowhere, the page shown.
        let next = match self.hot.filter(|_| self.tab != Self::FOUND || self.keyed()).and_then(|hot| all.iter().position(|p| *p == hot)) {
            Some(n) => all[(n + if back { all.len() - 1 } else { 1 }) % all.len()],
            None if self.tab == Self::FOUND => if spots.is_empty() { Place::Seek } else { Place::Page(0) },
            None => Place::Side(self.tab),
        };
        // It has to be seen.
        if let Place::Page(n) = next {
            let (at, to, high) = (spots[n].0, self.body.page.roll.to(), self.body.size.1 - self.body.px(HEAD + EDGE));
            self.body.roll(to.clamp((at.y + at.h - high).max(0.0), at.y.max((at.y + at.h - high).max(0.0))))?;
        }
        self.hot = Some(next);
        self.light()?;
        Ok(Said::Nothing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is clicked, a page keeps the same plates in the same order (`Leaf::tune` pairs them), and the
    /// click made what it said.
    #[test]
    fn a_choice_moves_the_plates_and_brings_none() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let plan = |tab, chosen: &Settings| {
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(tab, chosen, 660.0).map(|_| plan)
        };
        for entry in entries() {
            let before = plan(entry.tab, &Settings::default())?;
            for (_, act) in &before.spots {
                let Act::Become(to) = act else { continue };
                let after = plan(entry.tab, to)?;
                assert_eq!(before.moving.len(), after.moving.len(), "{}", entry.name);
            }
        }
        Ok(())
    }

    /// Whatever is clicked, only what it changes is seen to change: no page comes through itself, which is a blink of all of it.
    #[test]
    fn no_choice_has_the_whole_page_blink() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        for look in [settings::Look::Islands, settings::Look::Base, settings::Look::Windows10] {
            // (With an order of the user's, for there to be one to put back.)
            let chosen = Settings { look, start_menu: StartMenu::Tile, order_cuts: Some((1, 1)), ..Settings::default() };
            for entry in entries() {
                let plan = |chosen: &Settings| {
                    let mut plan = Plan::new(&texts, 1.0);
                    plan.page(entry.tab, chosen, 660.0).map(|_| plan)
                };
                for (_, act) in &plan(&chosen)?.spots {
                    let Act::Become(to) = act else { continue };
                    // (Off, all that is Lumbi's goes to sleep: each part through what it was, in its place.)
                    if entry.tab == Tab::Lumbi && to.widgets != chosen.widgets { continue }
                    // (And with another look what is on the small card under them, which is the only one that does.)
                    if entry.tab == Tab::Style && to.look != chosen.look { continue }
                    let mut first = plan(&chosen)?;
                    first.ink();
                    let mut leaf = Leaf::new(&painter, first, 660.0, 700.0)?;
                    for chosen in [to, &chosen] {
                        let gone = leaf.tell(&painter, plan(chosen)?, 700.0, false)?;
                        assert!(gone.iter().all(|gone| !gone.is::<Leaf>()), "{look:?}, {}", entry.name);
                    }
                }
            }
        }
        Ok(())
    }

    /// On a light accent the words of what is chosen are dark, and none is on lumbak's own; and while an accent is being
    /// picked nothing is painted.
    #[test]
    fn what_is_written_on_a_light_accent_is_dark() -> Result<()> {
        use lumbak_core::accent::Accent;
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let plan = |tab, accent| {
            let mut plan = Plan { free: Some(Hue::Accent), ..Plan::new(&texts, 1.0) };
            plan.page(tab, &Settings { accent, start_menu: StartMenu::Tile, ..Settings::default() }, 660.0)?;
            plan.ink();
            Ok::<_, windows::core::Error>(plan)
        };
        let yellow = Accent::Fixed([255, 230, 0]);
        let held = |tab| -> Result<_> {
            let (one, other) = (plan(tab, Accent::Own)?, plan(tab, yellow)?);
            Ok((one.inked.len(), one.fills == other.fills && one.words == other.words && other.inked.is_empty()))
        };
        assert_eq!([held(Tab::Look)?, held(Tab::Start)?], [(0, true); 2]);
        accent::follow(yellow, true);
        // Glass, its colour (the sign of none) and the typeface; of the bar its edge, when it hides, the monitors and what doesn't fit, and how many places its edges have; where the notifications are, and on which monitors they come; the hours and the calendar; of Start the kind, its mark, where its button is and its place.
        assert_eq!([plan(Tab::Look, yellow)?.inked.len(), plan(Tab::Content, yellow)?.inked.len(), plan(Tab::Notices, yellow)?.inked.len(), plan(Tab::Clock, yellow)?.inked.len(), plan(Tab::Start, yellow)?.inked.len()], [2, 5, 2, 2, 4]);
        let start = plan(Tab::Start, yellow)?;
        let dark = accent::ink(accent::now(), accent::WORDS);
        let mark: Vec<_> = start.over.iter().filter(|(at, _)| start.inked.iter().any(|lit| lit.has(at.x, at.y))).collect();
        assert!(!mark.is_empty() && mark.iter().all(|(_, tint)| *tint == dark));
        // And a page that shows goes from one to the other, by itself.
        accent::follow(Accent::Own, true);
        let mut leaf = Leaf::new(&painter, plan(Tab::Look, Accent::Own)?, 660.0, 700.0)?;
        assert!(leaf.tell(&painter, plan(Tab::Look, yellow)?, 700.0, true)?.is_empty());
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 700, bottom: 700 }, PANE)?;
        window.hold(leaf.back.visual())?;
        accent::follow(yellow, true);
        let gone = leaf.tell(&painter, plan(Tab::Look, yellow)?, 700.0, false)?;
        assert!(!gone.is_empty() && gone.iter().all(|gone| !gone.is::<Leaf>()));
        Ok(())
    }

    /// The bar's colour is chosen where the bar has our glass, and isn't there in Windows' looks. Under the hand that picks it or
    /// drags how much of it there is, nothing is painted.
    #[test]
    fn the_bars_colour_is_only_of_our_looks_and_follows_the_hand() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let plan = |chosen: &Settings, free| {
            let mut plan = Plan { free, ..Plan::new(&texts, 1.0) };
            plan.page(Tab::Look, chosen, 660.0).map(|_| plan)
        };
        for (look, _) in looks() {
            let plan = plan(&Settings { look, ..Settings::default() }, None)?;
            let there = [Act::Slide(Dial::Ground), Act::Free(Hue::Ground)].map(|act| plan.spots.iter().any(|(_, there)| *there == act));
            assert_eq!(there, [!look.flat(); 2], "{look:?}");
        }
        let held = |tint, bar_tint_strength| plan(&Settings { bar_tint: icon_look::Tint::Fixed(tint), bar_tint_strength, ..Settings::default() }, Some(Hue::Ground));
        let (one, other) = (held([200, 30, 60], 0)?, held([10, 90, 40], 100)?);
        assert!(one.fills == other.fills && one.words == other.words && one.over == other.over);
        assert_eq!((Dial::Ground.said(0), Dial::Ground.range()), ("0 %".into(), (0, 100, 5)));
        Ok(())
    }

    /// How wide the Start menu is, is only of the one of blocks (macOS has a size of its own); and of one made on a wider monitor it says no more than there is.
    #[test]
    fn the_start_menu_of_blocks_has_a_width() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let blocks = lumbak_core::blocks::Menu::of(lumbak_core::blocks::Style::Work.laid(), 60);
        for (look, _) in looks() {
            for (start_blocks, some) in [(Default::default(), false), (blocks.clone(), !look.flat() && look != settings::Look::Macos)] {
                let mut plan = Plan::new(&texts, 1.0);
                plan.page(Tab::Start, &Settings { look, start_blocks, ..Settings::default() }, 660.0)?;
                assert_eq!(plan.spots.iter().any(|(_, act)| *act == Act::Slide(Dial::Wide)), some, "{look:?}");
            }
        }
        let chosen = Settings { start_blocks: blocks, ..Settings::default() };
        let (least, most, _) = Dial::Wide.range();
        assert!((7..=12).contains(&least) && most >= 12 && Dial::Wide.of(&chosen) == most);
        assert!(matches!(Dial::Wide.to(9, &chosen, true), Said::Chosen(to, true) if to.start_blocks.columns == 9 && to.start_blocks.ready() == chosen.start_blocks.ready()));
        // (And for somebody to look at.)
        if std::env::var_os("LUMBAK_SHOTS").is_some() {
            accent::tell(&painter, &Settings::default(), true)?;
            let page = entries().iter().position(|e| e.tab == Tab::Start).unwrap_or_default();
            let doing = Doing::new();
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let _body = Body::new(&painter, &window, (page, None, &doing), &chosen)?;
            lumbak_compose::shot_of(&window, 700)?.keep("wide-settings").map_err(windows::core::Error::from)?;
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): the page with nothing chosen, one of the ready ones, one picked, and in one of
    /// Windows' looks.
    #[test]
    fn how_the_bars_colour_is_chosen() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        accent::tell(&painter, &Settings::default(), true)?;
        let page = entries().iter().position(|e| e.tab == Tab::Look).unwrap_or_default();
        let fixed = icon_look::Tint::Fixed;
        for (name, look, bar_tint, bar_tint_strength) in [("auto", settings::Look::Islands, icon_look::Tint::Own, 50), ("blue", settings::Look::Base, fixed([16, 38, 92]), 85), ("picked", settings::Look::Islands, fixed([255, 230, 0]), 100), ("ten", settings::Look::Windows10, fixed([0; 3]), 100)] {
            let doing = Doing::new();
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let _body = Body::new(&painter, &window, (page, None, &doing), &Settings { look, bar_tint, bar_tint_strength, ..Settings::default() })?;
            lumbak_compose::shot_of(&window, 700)?.keep(&format!("ground-page-{name}")).map_err(windows::core::Error::from)?;
        }
        Ok(())
    }

    /// Each kind of Start menu wakes what it has, and a click there changes that one thing.
    #[test]
    fn the_start_page_wakes_what_the_kind_has() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        // The three cards, and: the marks and their colours, only of a tile; the two ends of the apps, of any button; the two places and the key; the parts (the greeting is
        // only the pill's).
        for (start_menu, awake) in [(StartMenu::Tile, 6 + 9 + 2 + 2 + 1 + 5 + 3), (StartMenu::Pill, 2 + 1 + 6 + 3), (StartMenu::Windows, 2)] {
            let chosen = Settings { start_menu, ..Settings::default() };
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(Tab::Start, &chosen, 660.0)?;
            assert_eq!(plan.spots.len(), 3 + awake, "{start_menu:?}");
            // (One of the two places is the one there is, and one of the two ends; and one of the marks, and one of their colours.)
            let others = plan.spots.iter().filter(|(_, act)| *act != Act::Become(chosen.clone())).count();
            assert_eq!(others, 2 + awake - match start_menu { StartMenu::Tile => 4, StartMenu::Pill | StartMenu::Windows => 1 });
        }
        Ok(())
    }

    /// In macOS' look the two buttons are circles at the left, the close one first; and the names go on under the search, all in
    /// the window and none over another.
    #[test]
    fn as_macos_the_buttons_are_at_the_left() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let mut open = None;
        let chosen = |look| Settings { look, ..Settings::default() };
        TRIAL.store(true, Relaxed);
        Sheet::open(&mut open, &engine, &painter, &chosen(settings::Look::Islands), RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, 0)?;
        let sheet = open.as_mut().unwrap();
        let middle = |at: Shape| (at.x + at.w / 2.0, at.y + at.h / 2.0);
        let (x, _) = middle(sheet.body.top(1));
        assert!(x > sheet.body.size.0 / 2.0);
        sheet.tell(&painter, &chosen(settings::Look::Macos))?;
        let body = &sheet.body;
        let (close, less) = (middle(body.top(1)), middle(body.top(0)));
        assert!(close.0 < less.0 && less.0 < body.px(SIDE));
        assert!(body.at(close.0, close.1) == Some(Place::Top(1)) && body.at(less.0, less.1) == Some(Place::Top(0)));
        let mut under = seek::place(body.scale, true);
        for n in 0..Sheet::PAGES {
            let at = item(n, body.scale, true);
            assert!(at.y >= under.y + under.h && at.y + at.h < body.size.1, "{n}");
            under = at;
        }
        sheet.tell(&painter, &chosen(settings::Look::Islands))?;
        assert!(!sheet.body.mac && !matches!(sheet.body.at(close.0, close.1), Some(Place::Top(_))));
        Ok(())
    }

    /// The pages that are otherwise with macOS' look, to look at (`LUMBAK_SHOTS`).
    #[test]
    fn what_macos_has_can_be_seen() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        accent::tell(&painter, &Settings::default(), true)?;
        for (name, tab) in [("style", Tab::Style), ("look", Tab::Look), ("content", Tab::Content), ("start", Tab::Start), ("switcher", Tab::Switcher), ("clock", Tab::Clock), ("notices", Tab::Notices), ("widgets", Tab::Widgets)] {
            let (page, doing) = (entries().iter().position(|e| e.tab == tab).unwrap_or_default(), Doing::new());
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1400 }, PANE)?;
            let _body = Body::new(&painter, &window, (page, None, &doing), &Settings { look: settings::Look::Macos, ..Settings::default() })?;
            lumbak_compose::shot_of(&window, 700)?.keep(&format!("mac-page-{name}")).map_err(windows::core::Error::from)?;
        }
        Ok(())
    }

    /// Where the Start button is, to look at (`LUMBAK_SHOTS`): on a bar below, at a side, with Windows' own Start, and asleep.
    #[test]
    fn where_the_start_button_is_can_be_seen() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        accent::tell(&painter, &Settings::default(), true)?;
        let page = entries().iter().position(|e| e.tab == Tab::Start).unwrap_or_default();
        let own = Settings { start_menu: StartMenu::Tile, ..Settings::default() };
        for (name, chosen) in [
            ("below", own.clone()),
            ("side", Settings { position: Edge::Left, start_side: StartSide::End, ..own.clone() }),
            ("windows", Settings { start_menu: StartMenu::Windows, ..own.clone() }),
            ("ten", Settings { look: settings::Look::Windows10, ..own }),
        ] {
            let doing = Doing::new();
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let _body = Body::new(&painter, &window, (page, None, &doing), &chosen)?;
            lumbak_compose::shot_of(&window, 700)?.keep(&format!("start-settings-{name}")).map_err(windows::core::Error::from)?;
        }
        Ok(())
    }

    /// Each folder of the search has its way out, which takes only that one; and hidden files are asked about once there is one.
    #[test]
    fn the_folders_of_the_search_come_and_go() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let search = Search { folders: vec![r"D:\".into(), r"C:\Made up\Work".into()], leave_out: vec![r"D:\Old".into()], ..Search::default() };
        let chosen = Settings { start_menu: StartMenu::Tile, search: search.clone(), ..Settings::default() };
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(Tab::Start, &chosen, 660.0)?;
        let to: Vec<Search> = plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to.search.clone()) } else { None }).filter(|to| *to != search).collect();
        assert_eq!(to, [
            Search { folders: vec![r"C:\Made up\Work".into()], ..search.clone() },
            Search { folders: vec![r"D:\".into()], ..search.clone() },
            Search { leave_out: Vec::new(), ..search.clone() },
            Search { hidden: true, ..search.clone() },
            Search { windows: false, ..search },
        ]);
        let asks = plan.spots.iter().filter_map(|(_, act)| if let Act::Icons(own_icons::Ask::Folder(out)) = act { Some(*out) } else { None }).collect::<Vec<_>>();
        assert_eq!(asks, [false, true]);
        Ok(())
    }

    /// The group of the search, to look at (`LUMBAK_SHOTS`).
    #[test]
    fn the_search_group_can_be_seen() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let page = entries().iter().position(|e| e.tab == Tab::Start).unwrap();
        let search = Search { folders: vec![r"D:\".into(), r"C:\Made up\A folder with a name that is long\And another in it\That is not short\Work".into()], leave_out: vec![r"D:\Old".into()], ..Search::default() };
        for (name, start_menu) in [("own", StartMenu::Tile), ("windows", StartMenu::Windows)] {
            let doing = Doing::new();
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let mut body = Body::new(&painter, &window, (page, None, &doing), &Settings { start_menu, search: search.clone(), ..Settings::default() })?;
            body.roll(9999.0)?;
            lumbak_compose::shot_of(&window, 700)?.keep(&format!("search-page-{name}")).map_err(windows::core::Error::from)?;
        }
        Ok(())
    }

    fn a_mailbox() -> Vec<lumbak_core::mail::Mailbox> { lumbak_core::mail::Mailbox::of("ana@example.com", "").into_iter().collect() }

    /// The notifications' page, to look at (`LUMBAK_SHOTS`): with a mailbox there is more of it.
    #[test]
    fn the_notifications_page_can_be_seen() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let page = entries().iter().position(|e| e.tab == Tab::Notices).unwrap();
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let doing = Doing::new();
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let _body = Body::new(&painter, &window, (page, None, &doing), &Settings { mail_boxes: a_mailbox(), ..Settings::default() })?;
            lumbak_compose::shot_of(&window, 700)?.keep(&format!("notices-page-{language:?}")).map_err(windows::core::Error::from)?;
        }
        Ok(())
    }

    /// Windows' pins go with the pins: without those there is nothing to choose, but in Windows' looks, which always have them.
    #[test]
    fn windows_pins_can_be_chosen_where_there_are_pins() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let offered = |look, start_pins| -> Result<bool> {
            let chosen = Settings { look, start_pins, ..Settings::default() };
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(Tab::Start, &chosen, 660.0)?;
            Ok(plan.spots.iter().any(|(_, act)| *act == Act::Become(Settings { start_windows: false, ..chosen.clone() })))
        };
        let (islands, ten) = (settings::Look::Islands, settings::Look::Windows10);
        assert_eq!([offered(islands, true)?, offered(islands, false)?, offered(ten, false)?], [true, false, true]);
        Ok(())
    }

    /// In Windows' looks what they don't read takes no click, and all that they read does.
    #[test]
    fn what_a_look_does_not_read_is_asleep() -> Result<()> {
        [settings::Look::Windows10, settings::Look::Windows81, settings::Look::Windows7, settings::Look::WindowsVista].into_iter().try_for_each(asleep_in)
    }

    /// And Base reads all that Islands does, whatever is chosen: every page offers the same clicks.
    #[test]
    fn base_has_all_the_options_of_the_islands() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let clicks = |tab, look| -> Result<Vec<Act>> {
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(tab, &Settings { look, ..Settings::default() }, 660.0)?;
            // (As if all were of one look.)
            Ok(plan.spots.into_iter().map(|(_, act)| if let Act::Become(to) = act { Act::Become(Settings { look: settings::Look::Islands, ..to }) } else { act }).collect())
        };
        for entry in entries() {
            let (islands, base) = (clicks(entry.tab, settings::Look::Islands)?, clicks(entry.tab, settings::Look::Base)?);
            assert!(islands == base, "{}", entry.name);
        }
        // Each look offered is one click.
        let mut plan = Plan::new(&texts, 1.0);
        plan.page(Tab::Style, &Settings::default(), 660.0)?;
        let cards: Vec<_> = plan.spots.iter().filter(|(_, act)| matches!(act, Act::Become(_))).collect();
        assert!(looks().iter().zip(cards).all(|((look, _), (_, act))| matches!(act, Act::Become(to) if to.look == *look)));
        Ok(())
    }

    /// And macOS', whose two bars have their parts where they are, with a button in the Dock and the calendar with the clock.
    #[test]
    fn what_macos_does_not_read_is_asleep() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let from = Settings { look: settings::Look::Macos, start_menu: StartMenu::Pill, ..Settings::default() };
        for entry in entries().into_iter().filter(|e| e.tab != Tab::Style) {
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(entry.tab, &from, 660.0)?;
            for to in plan.spots.iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to) } else { None }) {
                let asleep = |s: &Settings| (s.window_marks, s.app_names, s.clock_in_status, s.calendar_on_clock, s.start_place, s.start_side, s.start_greeting);
                assert!(asleep(to) == asleep(&from) && to.position != Edge::Top, "{}", entry.name);
            }
        }
        Ok(())
    }

    fn asleep_in(look: settings::Look) -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let mut order = Settings::default().order;
        order.reverse();
        let from = Settings { look, order, ..Settings::default() };
        let mut read = from.clone();
        for entry in entries().into_iter().filter(|e| e.tab != Tab::Style) {
            let mut doing = Doing::new();
            doing.unfold(Some(Of::Widget(Widget::Load)));
            let mut plan = Plan { doing: Some(&doing), ..Plan::new(&texts, 1.0) };
            plan.page(entry.tab, &from, 660.0)?;
            for (_, act) in &plan.spots {
                // (The icons, the widgets' cards, the AI accounts and the updater's button are every look's.)
                if matches!(act, Act::Icons(_) | Act::Pick(_) | Act::Fold(_) | Act::Languages | Act::Update | Act::Restart | Act::Themes | Act::Latest(_) | Act::Admin | Act::Carry(_) | Act::Free(..) | Act::Ai(_) | Act::Slide(Dial::Icons(..))) {
                    continue;
                }
                let Act::Become(to) = act else { panic!("{}: the corners", entry.name) };
                let asleep = |s: &Settings| ((s.islands_glass, s.pointer_light), (s.corners, s.overflow), (s.quiet_banners, s.pill_media, s.pill_waves, s.pill_artist), s.window_marks, (s.clock_date, s.calendar_on_clock, s.clock_in_status, s.notifications), (s.start_menu, s.start_icon, s.start_place, s.start_side, s.start_key), (s.start_pins, s.start_user, s.start_power, s.start_greeting), (s.order, s.lock_bar), s.resume_apps);
                assert!(asleep(to) == asleep(&from), "{}", entry.name);
                // What a click would change, all together.
                read.screens = if to.screens != from.screens { to.screens } else { read.screens };
                read.alt_tab = if to.alt_tab != from.alt_tab { to.alt_tab } else { read.alt_tab };
                read.load_look = if to.load_look != from.load_look { to.load_look } else { read.load_look };
                read.load_values = if to.load_values != from.load_values { to.load_values.clone() } else { read.load_values };
                read.widgets.retain(|w| to.has(*w)); // (each has its own switch)
                read.hide_automatically |= to.hide_automatically;
                read.apps_by_monitor |= to.apps_by_monitor;
                read.clock_seconds |= to.clock_seconds;
                read.load_history &= to.load_history;
                read.drag_previews &= to.drag_previews;
            }
        }
        assert!(read.screens != from.screens && read.alt_tab != from.alt_tab && read.load_look != from.load_look && read.load_values != from.load_values);
        assert!(read.hide_automatically && read.apps_by_monitor && read.clock_seconds && read.widgets.is_empty() && !read.load_history && !read.drag_previews);
        Ok(())
    }

    /// Working with administrators' windows has its switch only where there is something to turn on, whatever it says.
    #[test]
    fn administrators_windows_have_a_switch_only_for_who_can_use_it() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        for stand in [Stand::Hidden, Stand::Off, Stand::On, Stand::Asking(true), Stand::Asking(false), Stand::Old, Stand::Stale, Stand::Failed] {
            crate::program::admin::stands(stand);
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(Tab::System, &Settings::default(), 660.0)?;
            assert_eq!(plan.spots.iter().filter(|(_, act)| *act == Act::Admin).count(), (stand != Stand::Hidden) as usize, "{stand:?}");
        }
        crate::program::admin::stands(Stand::Hidden);
        Ok(())
    }

    /// With one bar there is nothing to share out: that switch takes no click.
    #[test]
    fn each_monitors_own_windows_sleep_with_one_bar() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let offered = |screens| -> Result<bool> {
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(Tab::Content, &Settings { screens, ..Settings::default() }, 660.0)?;
            Ok(plan.spots.iter().any(|(_, act)| matches!(act, Act::Become(to) if to.apps_by_monitor)))
        };
        assert_eq!([offered(settings::Screens::All)?, offered(settings::Screens::MainOnly)?], [true, false]);
        Ok(())
    }

    /// Every text has the room it takes, with the window's own letters (in whole px, as it has them), in each language.
    #[test]
    fn no_text_is_cut() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [(19.0, 600), (13.0, 600), (13.0, 400), (GLYPH, 400), (12.0, 600), (13.0, 600), (13.0, 400)].map(|(size, weight)| Text::new(&painter, size, weight, WHITE).unwrap());
        let mut cut = Vec::new();
        for (language, look) in crate::lang::measured().into_iter().flat_map(|l| [settings::Look::Islands, settings::Look::Base, settings::Look::Macos, settings::Look::Windows10, settings::Look::Windows81].map(|look| (l.0, look))) {
            crate::lang::choose(language);
            for entry in entries() {
                let mut plan = Plan::new(&texts, 1.0);
                plan.word(Pen::Dim, entry.about, 0.0, 0.0, SIZE.0 - SIDE - CORNER - 2.0 * TOP.0 - 2.0 * EDGE)?;
                plan.word(Pen::Face, entry.name, 0.0, 0.0, SIDE - 24.0 - 48.0)?;
                plan.page(entry.tab, &Settings { look, ..Settings::default() }, SIZE.0 - SIDE)?;
                plan.page(entry.tab, &Settings { look, clock_in_status: true, notifications: settings::News::Clock, mail_boxes: a_mailbox(), ..Settings::default() }, SIZE.0 - SIDE)?;
                for told in [carry::Told::Kept, carry::Told::NotKept, carry::Told::Brought, carry::Told::Back, carry::Told::NotRead, carry::Told::NotOurs, carry::Told::Reported, carry::Told::NotReported] {
                    if entry.tab == Tab::System {
                        carry::tells(told, Some(""));
                        plan.page(entry.tab, &Settings { look, ..Settings::default() }, SIZE.0 - SIDE)?;
                    }
                }
                for told in [crate::acts::bar_pins::Told::Brought(0), crate::acts::bar_pins::Told::Brought(1), crate::acts::bar_pins::Told::Brought(88), crate::acts::bar_pins::Told::NotRead].into_iter().filter(|_| entry.tab == Tab::Content) {
                    crate::acts::bar_pins::tells(told);
                    plan.page(entry.tab, &Settings { look, ..Settings::default() }, SIZE.0 - SIDE)?;
                }
                for (pen, what, _, _, room) in &plan.words {
                    let wide = plan.wide(*pen, what)?;
                    if !crate::lang::fits(what, wide, *room) {
                        cut.push(format!("{} px in {room}: {what}", wide.round()));
                    }
                }
            }
        }
        cut.sort();
        cut.dedup();
        assert!(cut.is_empty(), "{}", cut.join("\n"));
        Ok(())
    }

    /// The options of our Alt+Tab take a click only when it is ours that comes up: then each does what it says.
    #[test]
    fn the_switchers_options_sleep_with_windows_own() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        let clicks = |chosen: &Settings| -> Result<Vec<Settings>> {
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(Tab::Switcher, chosen, 660.0)?;
            Ok(plan.spots.into_iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to) } else { None }).collect())
        };
        // (And the task view's two and the charms' one, whoever's Alt+Tab is.)
        let made = clicks(&Settings::default())?;
        assert_eq!(made.len(), 5 + 2 + 1, "only the kinds");
        assert_eq!([made[5].win_tab, made[6].win_tab], [WinTab::Lumbak, WinTab::Windows]);
        assert!(!made[7].charms && made[6].charms);
        let ours = Settings { alt_tab: AltTab::Icons, ..Settings::default() };
        let own = |s: &Settings| (s.alt_tab_keys, s.alt_tab_search, s.alt_tab_minimized, s.alt_tab_here, s.alt_tab_apps, s.alt_tab_size, s.alt_tab_behind, s.alt_tab_docked);
        let made = clicks(&ours)?;
        assert_eq!(made.len(), 5 + 7 + 3 + 2 + 1);
        // Seven switches and the two other sizes: nine ways of being another, each once.
        let others: Vec<_> = made[5..].iter().map(own).filter(|o| *o != own(&ours)).collect();
        assert!(others.len() == 9 && others.iter().enumerate().all(|(n, o)| !others[..n].contains(o)));
        Ok(())
    }

    /// A page is its parts one under another: no card of rows is over another.
    #[test]
    fn the_parts_of_a_page_stand_one_under_another() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = [0; 7].map(|_| Text::new(&painter, 13.0, 400, WHITE).unwrap());
        for entry in entries() {
            let mut plan = Plan::new(&texts, 1.0);
            plan.page(entry.tab, &Settings::default(), 660.0)?;
            let cards: Vec<Shape> = plan.fills.iter().filter(|(s, _)| s.r == 16.0).map(|(s, _)| *s).collect();
            for pair in cards.windows(2) {
                assert!(pair[1].y >= pair[0].y + pair[0].h, "{}", entry.name);
            }
        }
        Ok(())
    }
}
