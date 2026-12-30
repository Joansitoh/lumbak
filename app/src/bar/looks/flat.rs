//! The looks Windows had (docs/WINDOWS10.md, docs/WINDOWS81.md, docs/WINDOWS7.md, docs/VISTA.md): one flat bar from side to side on the
//! screen's edge, in place of the pills. What tells one from another is its skin (`skin.rs`), and what only one of them has is in
//! files of its own (`marks81.rs`, `aero.rs`, `titles.rs`).
//! There is a single sheet of glass, the ground; the boxes that hold the apps, the tray, the clock and the
//! load go over it and are nothing by themselves ([`Glass::bare`]). What tells what is open, in front, under the
//! pointer or pressed is all plates on the ground: the compositor fades and moves them, and nothing is painted.
//!
//! Where each thing goes is `lumbak_core::flat`'s. A bar is of one look for life: another one chosen, the bars are
//! made again (`run/options.rs`). The rest of the bar asks here what changes with the look: how round a corner is
//! ([`Bar::round`]), what glass a panel is ([`Bar::glass_of`]), from where to where an app goes ([`Bar::slot`]).
use crate::bar::looks::skin::{Dye, Kind, Mark, Skin, Under};
use crate::bar::*;
use lumbak_compose::Shade;
use lumbak_core::flat::{self, Parts, Row, Span};
use lumbak_platform::colours::Colours;
use std::cell::Cell;
use windows::Win32::Globalization::{DATE_SHORTDATE, GetDateFormatEx};

/// The bar; its panels; what says something over it (names and previews); and its menus: Windows 10's.
pub(in crate::bar) const GROUND: Color = Color { A: 240, R: 0x10, G: 0x10, B: 0x10 };
pub(in crate::bar) const BOARD: Color = Color { A: 240, R: 0x1F, G: 0x1F, B: 0x1F };
pub(in crate::bar) const NOTE: Color = Color { A: 255, R: 0x1F, G: 0x1D, B: 0x1C };
pub(in crate::bar) const MENU: Color = Color { A: 255, R: 0x2B, G: 0x2B, B: 0x2B };
/// The line around what comes out of the bar, of those with white words.
pub(in crate::bar) const RIM: Color = Color { A: 26, ..WHITE };
/// Under an app in front (and at the end of its button, with several windows), and in front and pressed: how much of
/// the first.
const FRONT: Color = Color { A: 26, ..WHITE };
const FRONT_END: Color = Color { A: 17, ..WHITE };
const PRESSED_FRONT: f32 = 0.3;
/// Under the pointer: this one as a whole on the desktop's strip, and so much of it as the skin says on a button.
const WASH: Color = Color { A: 51, ..WHITE };
/// How long a light takes to come or go, and a line of an app, ms.
const FAST: i64 = 83;
const LINE: i64 = 167;
/// How far a panel comes up as it opens, and what is smaller.
pub(in crate::bar) const UP: f32 = 40.0;
pub(in crate::bar) const UP_LITTLE: f32 = 8.0;

/// How far what comes up from the bar comes.
pub(in crate::bar) const RISE: f32 = 40.0;
/// From the sides of a widget's block to what it says.
const ASIDE: f32 = 10.0;
/// A window's card among the previews, its picture as high as a window of 16 to 9 asks; and its title's band.
// ponytail: one height for all. Windows has each picture as high as its window.
pub(in crate::bar) const CARD: (f32, f32) = (213.0, 156.0);
pub(in crate::bar) const NAME: f32 = 37.0;
/// How wide the bar is at a side of the screen. (How high at the others: its look's `Measures`.)
pub(in crate::bar) const WIDE: f32 = 62.0;
pub(in crate::bar) const ICONS: &str = "Segoe MDL2 Assets";

pub(in crate::bar) struct Flat {
    pub skin: &'static Skin,
    pub(in crate::bar) ground: Glass,
    /// The shadow of what stands over the desktop, and what else is only Windows 7's.
    pub shade: Option<Shade>,
    pub aero: Option<aero::Aero>,
    /// The apps, row under row (`rows.rs`).
    pub rows: rows::Rows,

    colours: Colours,
    /// The lights under the pointer: the one that comes takes the next, so that the last one can still go. And
    /// what is lit now, and whether the button is down on it.
    // ponytail: a pointer that crosses five things in 83 ms cuts the end of the first one's.
    washes: [Plate; 5],
    turn: usize,
    pub lit: (Option<Hit>, bool),
    /// Under what a panel came out of, and what that is.
    out: Plate,
    pub from: Option<Hit>,
    /// Start's mark; none, if it is Windows 7's orb.
    start: Option<Logo>,
    /// The lines of its edge and before the desktop's strip.
    _lines: [Option<Plate>; 2],
    /// The bar's own small icons beside Start: Windows Vista's.
    _own: Vec<Surface>,
    /// The notifications button's glyph, and whether it is the one of when there are some.
    notes: Surface,
    some: bool,
    /// Where it is: what it is beside may grow.
    noted: Cell<f32>,
    /// The system signs' glyphs, the arrow's, and the words of the bar.
    pub glyph: Text,
    pub arrow: Text,
    pub word: Text,
    /// The clock's two lines, and how wide it is.
    pub says: [String; 2],
    pub clock: f32,
    /// Each app's icon for the band over its windows' pictures.
    pub icons: Vec<Option<Icon>>,
    /// The colour each is lit in, as it is on the bar: Windows 7's.
    pub hues: Vec<lumbak_core::aero::Rgb>,
    /// Windows 10's own panels, the one that is open (`flyout.rs`).
    pub flyout: Option<flyout::Flyout>,
    /// The main monitor's: the others have no tray, signs nor notifications button.
    main: bool,
}

/// The panels that have a glass of their own on one bar.
pub(in crate::bar) const BOARDS: [Panel; 8] = [Panel::Home, Panel::Quick, Panel::Month, Panel::Widget(Widget::Load), Panel::Widget(Widget::Ai), Panel::Widget(Widget::Devices), Panel::Widget(Widget::Notes), Panel::Widget(Widget::Lumbi)];

/// Start's mark, white and as it is under the pointer.
enum Logo {
    Panes([Plate; 4]),
    /// One picture over the other, and the colour of that.
    Drawn { on: [Surface; 2], lit: Color },
}

impl Logo {
    fn new(painter: &Painter, ground: &Glass, mark: &Mark, scale: f32, (h, light): (f32, Color), edge: Edge) -> Result<Logo> {
        let px = |v: f32| (v * scale).round();
        match *mark {
            Mark::Panes(left, side, gap) => {
                // Whole px, so that the cross between the panes is sharp: one of the two sides may be a px more.
                let (side, gap) = (px(side), px(gap).max(1.0));
                let (left, top, first) = (px(left), ((h - side) / 2.0).round(), ((side - gap) / 2.0).floor());
                let pane = |i: usize| -> Result<Plate> {
                    let (from, long) = ([0.0, first + gap], [first, side - first - gap]);
                    let ((x, y), (w, h)) = (edge.pair((left + from[i % 2], top + from[i / 2])), edge.pair((long[i % 2], long[i / 2])));
                    let plate = Plate::new(painter, Shape { x, y, w, h, r: 0.0 }, WHITE)?;
                    ground.hold(plate.visual())?;
                    Ok(plate)
                };
                Ok(Logo::Panes([pane(0)?, pane(1)?, pane(2)?, pane(3)?]))
            }
            Mark::Drawn(path, (x, y)) => {
                let one = |tint: Color| -> Result<Surface> {
                    let on = Surface::new(painter, (px(x) * 2.0 + 26.0 * scale) as u32, h as u32)?;
                    on.paint(|dc| logo(dc, path, (px(x), px(y)), 24.0 * scale, tint))?;
                    ground.hold(on.visual())?;
                    Ok(on)
                };
                let on = [one(WHITE)?, one(light)?];
                on[1].visual().SetOpacity(0.0)?;
                Ok(Logo::Drawn { on, lit: light })
            }
        }
    }

    /// The pointer is on it, or not.
    fn glow(&self, on: bool, light: Color) -> Result<()> {
        match self {
            Logo::Panes(panes) => panes.iter().try_for_each(|pane| pane.tint(if on { light } else { WHITE })),
            Logo::Drawn { on: faces, .. } => {
                faces[1].fade(if on { 1.0 } else { 0.0 })?;
                faces[0].fade(if on { 0.0 } else { 1.0 })
            }
        }
    }

    /// The light is of another colour. (What is drawn in it is painted again: only when Windows' colours change.)
    fn recolour(&mut self, mark: &Mark, scale: f32, on: bool, light: Color) -> Result<()> {
        if let (Logo::Drawn { on: faces, lit }, Mark::Drawn(path, (x, y))) = (&mut *self, mark)
            && *lit != light
        {
            *lit = light;
            return faces[1].paint(|dc| logo(dc, path, ((x * scale).round(), (y * scale).round()), 24.0 * scale, light));
        }
        if on { self.glow(true, light) } else { Ok(()) }
    }
}

/// The shadow of Windows 7's glass: how far it goes out of it, and how dark it begins.
const SHADE: (f32, f32) = (15.0, 0.55);

impl Flat {
    pub fn new(engine: &Engine, painter: &Painter, screen: &Screen, skin: &'static Skin) -> Result<Flat> {
        let (scale, r, edge) = (screen.scale, screen.rect, screen.edge);
        let px = |v: f32| (v * scale).round();
        // (All as if it lay on the bottom of the screen, and each thing on it turned to where the bar is.)
        let (width, h) = (screen.long(), px(standing::high(Some(skin), false, edge.stands())));
        let turned = |at: Shape| {
            let ((x, y), (w, h)) = (edge.pair((at.x, at.y)), edge.pair((at.w, at.h)));
            Shape { x, y, w, h, r: at.r }
        };
        let colours = accent::colours();
        // (Under the edge of the screen: it comes up from there.)
        let below = screen.turn(Shape { x: 0.0, y: screen.deep() + px(8.0), w: width, h, r: 0.0 });
        let ground = Dye { skin, colours, shade: None }.bar(engine, screen, below)?;
        let aero = if skin.aero() { Some(aero::Aero::new(engine, painter, screen, &ground, skin, (width, h))?) } else { None };
        let shade = if skin.aero() { Some(Shade::new(painter, px(SHADE.0), SHADE.1, px(6.0))?) } else { None };
        let nowhere = Shape { x: 0.0, y: 0.0, w: 0.0, h, r: 0.0 };
        let plate = |at: Shape, tint: Color| -> Result<Plate> {
            let plate = Plate::new(painter, turned(at), tint)?;
            ground.hold(plate.visual())?;
            Ok(plate)
        };
        // (What is lit is a white wash, or a small box of light.)
        let light = |tint: Color| -> Result<Plate> {
            let plate = plate(nowhere, tint)?.hidden()?;
            if skin.aero() { plate.coated(&aero::HOT) } else { Ok(plate) }
        };
        let out = light(FRONT)?;
        let wash = || light(WASH);
        let washes = [wash()?, wash()?, wash()?, wash()?, wash()?];
        let start = skin.mark.as_ref().map(|mark| Logo::new(painter, &ground, mark, scale, (h, accent::colour(colours.light)), edge)).transpose()?;
        let thin = px(1.0).max(1.0);
        // (The outer edge: away from the screen's.)
        let outer = Shape { x: 0.0, y: if edge == Edge::Top { h - thin } else { 0.0 }, w: width, h: thin, r: 0.0 };
        let lines = [skin.line.map(|tint| plate(outer, tint)).transpose()?, skin.strip.map(|tint| plate(Shape { x: width - px(skin.sizes.strip), y: 0.0, w: thin, h, r: 0.0 }, tint)).transpose()?];
        let button = edge.pair((px(skin.sizes.notes), h));
        let notes = Surface::new(painter, button.0 as u32, button.1 as u32)?;
        ground.hold(notes.visual())?;
        let main = r.left == 0 && r.top == 0;
        let row = skin.sizes.row(Parts { width, scale, apps: 0, quick: 0, widgets: [0.0; flat::WIDGETS], tray: 0, signs: 0, clock: 0.0, main });
        let (x, y) = edge.pair((row.notes.x, 0.0));
        notes.place(x, y)?;
        let glyph = Text::named(painter, ICONS, px(16.0), 400, WHITE)?;
        if main {
            skin.bell[0].on(&notes, &glyph, scale)?;
        }
        let (arrow, word) = (Text::named(painter, ICONS, px(skin.arrow.1), 400, WHITE)?, Text::named(painter, "Segoe UI", px(12.0), 400, WHITE)?);
        let mut own = Vec::new();
        let rows = rows::Rows::new(painter, &ground, (width, h), row.lane, scale, edge)?;
        if skin.titled() {
            titles::own_icons(painter, &ground, &row, h, scale)?.into_iter().for_each(|icon| own.push(icon));
        }
        if let Some(aero) = &aero {
            aero.lights().try_for_each(|light| rows.hold_light(light))?;
        }
        Ok(Flat { skin, ground, shade, aero, rows, colours, washes, turn: 0, lit: (None, false), out, from: None, start, _lines: lines, _own: own, noted: Cell::new(row.notes.x), notes, some: false, glyph, arrow, word, says: Default::default(), clock: 0.0, icons: Vec::new(), hues: Vec::new(), flyout: None, main })
    }

    /// Start's mark has the accent: the pointer is on it, or its menu is open.
    fn start_lit(&self) -> bool {
        self.lit.0 == Some(Hit::Start) || self.from == Some(Hit::Start)
    }

    /// It takes it or loses it, if that is other than it was.
    fn start_follows(&self, was: bool) -> Result<()> {
        let is = self.start_lit();
        self.start.as_ref().filter(|_| was != is).map_or(Ok(()), |mark| mark.glow(is, self.light()))
    }

    /// What Start's mark is lit in.
    fn light(&self) -> Color {
        accent::colour(self.colours.light)
    }

    pub(in crate::bar) fn dye(&self) -> Dye<'_> {
        Dye { skin: self.skin, colours: self.colours, shade: self.shade.as_ref() }
    }
}

/// The time and the day as the user has Windows write them.
pub(in crate::bar) fn clock(seconds: bool) -> [String; 2] {
    let mut date = [0u16; 80];
    let n = unsafe { GetDateFormatEx(crate::lang::locale(), DATE_SHORTDATE, None, None, Some(&mut date), None) };
    // (It counts the 0 at the end.)
    [crate::lang::time(None, seconds), String::from_utf16_lossy(&date[..(n as usize).saturating_sub(1)])]
}

/// `at` before it has come up: its foot, by the bar, where it is, and its other side so much nearer to that.
pub(in crate::bar) fn low(screen: &Screen, at: Shape, by: f32) -> Shape {
    let at = screen.lay(at);
    let by = by.min(at.h / 2.0).round();
    screen.turn(Shape { y: at.y + by, h: at.h - by, ..at })
}

impl Bar {
    /// How high this bar is, in logical px. (Or, at a side, how wide.)
    pub(in crate::bar) fn high(&self) -> f32 {
        self.mac_strip().map_or_else(|| standing::high(self.skin(), self.base.is_some(), self.stands()), crate::bar::looks::mac::high)
    }

    /// This bar is a flat one.
    pub fn flat(&self) -> bool {
        self.flat.is_some()
    }

    /// What this bar's look is made of, if it is a flat one.
    pub(in crate::bar) fn skin(&self) -> Option<&'static Skin> {
        self.flat.as_ref().map(|f| f.skin)
    }

    /// How round what comes out of a flat bar is.
    pub(in crate::bar) fn curve(&self, kind: Kind) -> f32 {
        self.skin().map_or(0.0, |s| self.px(s.round(kind)))
    }

    /// How far what comes out of a flat bar moves as it comes: `v`, or not at all.
    pub(in crate::bar) fn way(&self, v: f32) -> f32 {
        if self.skin().is_some_and(|s| s.slides) { self.px(v) } else { 0.0 }
    }

    /// Between the bar and the edge of the screen, when it is the taskbar.
    pub(in crate::bar) fn margin(&self) -> f32 {
        if self.apart() { 0.0 } else { MARGIN }
    }

    /// From one app to the next; what the button of one takes of that; and what a tray icon takes.
    pub(in crate::bar) fn slot(&self) -> f32 {
        self.skin().map_or(if self.is_dock() { crate::bar::looks::mac::SLOT } else { SLOT }, |s| s.sizes.every)
    }

    pub(in crate::bar) fn button(&self) -> f32 {
        self.skin().map_or_else(|| self.slot(), |s| s.sizes.button)
    }

    /// How wide what holds an app's icon is: its button, or with titles only as much as a small icon takes, at the button's left.
    pub(in crate::bar) fn tile_wide(&self) -> f32 {
        self.skin().and_then(|s| s.sizes.titles).map_or_else(|| self.button(), |t| t.quick)
    }

    /// And what one of the system's signs does.
    pub(in crate::bar) fn sign_wide(&self) -> f32 {
        self.skin().map_or(if self.is_menu() { crate::bar::looks::mac::CELL } else { SIGN }, |s| s.sizes.cell)
    }

    pub(in crate::bar) fn cell(&self) -> f32 {
        self.skin().map_or(if self.is_menu() { crate::bar::looks::mac::CELL } else { CELL }, |s| s.sizes.cell)
    }

    /// How big an app's icon is on the bar.
    pub(in crate::bar) fn icon(&self) -> f32 {
        self.skin().map_or(if self.is_dock() { crate::bar::looks::mac::ICON } else { ICON }, |s| s.icon)
    }

    /// The notifications' button, where it is between the tray and the signs.
    pub(in crate::bar) fn between(&self) -> f32 {
        self.flat.as_ref().filter(|f| f.main && f.skin.sizes.flag).map_or(0.0, |f| self.px(f.skin.sizes.notes))
    }

    /// From the left of the status pill to the first thing of the tray.
    pub(in crate::bar) fn before_tray(&self) -> f32 {
        if self.flat() { 0.0 } else { self.px(self.end_air() - 5.0) - self.fit.end }
    }

    /// Between the bar and what is over it.
    pub(in crate::bar) fn above(&self) -> f32 {
        self.px(self.skin().map_or(ABOVE, |s| s.gap))
    }

    /// It is Windows 8.1's: what has files of its own there.
    pub(in crate::bar) fn windows81(&self) -> bool {
        self.flat.as_ref().is_some_and(|f| f.skin.look == lumbak_core::settings::Look::Windows81)
    }

    /// The accent as words on white, or under white ones.
    pub(in crate::bar) fn link(&self) -> Color {
        self.flat.as_ref().map_or(accent::now(), |f| accent::colour(lumbak_core::tint::readable(f.colours.accent)))
    }

    /// So many px of a corner, as round as the options have those of all that is ours: none, on a flat bar.
    pub fn round(&self, v: f32) -> f32 {
        self.corner(self.apart_by(v))
    }

    /// How round what is drawn in px of its own is, of what it would be: 0 to 1.
    pub(in crate::bar) fn soft(&self) -> f32 {
        if self.flat() { 0.0 } else { self.chosen.corners as f32 / 20.0 }
    }

    /// So many px between two things, which on a flat bar touch.
    pub fn apart_by(&self, v: f32) -> f32 {
        if self.flat() { 0.0 } else { self.px(v) }
    }

    /// The colour of what is chosen or how full something is; and `light`, of a line on what is dark. To paint with.
    pub fn accent(&self, light: bool) -> Color {
        // (A subview of the quick settings has its theme's.)
        self.quick.inked.map_or_else(|| accent::shade(self.shade(light)), |(_, colour)| colour)
    }

    /// The same for a plate, which follows it by itself.
    pub fn lit(&self, light: bool) -> Tint {
        self.quick.inked.map_or_else(|| Tint::Live(self.shade(light), 255), |(tint, _)| tint)
    }

    pub fn shade(&self, light: bool) -> Accent {
        match (self.flat(), light) {
            (false, _) => Accent::Own,
            (_, false) => Accent::Filled,
            _ => Accent::Light,
        }
    }

    /// A glass for something that comes out of the bar: of the pills' kind with `tint`, or what a flat one has for `kind`.
    pub(in crate::bar) fn pane(&self, engine: &Engine, at: Shape, tint: Color, kind: Kind) -> Result<Glass> {
        if let Some(f) = &self.flat {
            return f.dye().glass(&f.ground, &self.screen, Shape { r: self.curve(kind), ..at }, kind);
        }
        let glass = Glass::new(engine, &self.screen, at, tint)?;
        glass.look(&self.screen, self.look)?;
        Ok(glass)
    }

    /// What such a sheet of a flat bar is of, and what is written on it. (With the pills, white on nothing.)
    pub(in crate::bar) fn plain(&self, kind: Kind) -> Color {
        self.flat.as_ref().map_or(Color::default(), |f| f.dye().tint(kind))
    }

    pub(in crate::bar) fn ink(&self, kind: Kind) -> Color {
        self.skin().map_or(WHITE, |s| s.ink(kind))
    }

    /// Where everything goes on the flat bar.
    pub(in crate::bar) fn row(&self, f: &Flat) -> Row {
        f.skin.sizes.row(self.parts(f))
    }

    pub(in crate::bar) fn parts(&self, f: &Flat) -> Parts {
        let wide = |widget: Widget| Some(self.widget_wide(widget)).filter(|w| *w > 0.0 && !self.is_gone(widget.part())).map_or(0.0, |w| w + self.px(2.0 * ASIDE));
        Parts {
            width: self.screen.long(),
            scale: self.screen.scale,
            apps: f.rows.apps().0,
            quick: f.rows.apps().1,
            widgets: Widget::ALL.map(|(widget, _)| wide(widget)),
            // (At a side they go two abreast.)
            tray: if self.is_gone(Part::Status) { 0 } else { self.tray.wide().div_ceil(self.abreast()) },
            signs: if self.is_gone(Part::Status) { 0 } else { self.system.chars().count().div_ceil(self.abreast()) },
            clock: if self.is_gone(Part::Clock) { 0.0 } else { f.clock },
            main: f.main,
        }
    }

    /// The boxes of the flat bar, as `Bar::shapes` has the pills: for the pill, nothing; and Start is with the apps.
    pub(in crate::bar) fn flat_shapes(&self, f: &Flat) -> crate::bar::Row {
        let (row, h) = (self.row(f), self.px(self.high()));
        let y = self.screen.deep() - self.px(self.lift) + self.sunk() - h;
        let at = |x: f32, end: f32| Shape { x, y, w: end - x, h, r: 0.0 };
        let [load, ai, devices, talk, notes, lumbi] = row.widgets.map(|s| at(s.x, s.end()));
        [load, at(0.0, 0.0), at(0.0, row.apps.end()), at(row.tray.x, row.signs.end()), at(row.clock.x, row.clock.end()), ai, devices, talk, notes, lumbi].map(|s| self.screen.turn(s))
    }

    /// The stretch of the flat bar that is `on`'s. (An app's is the same with its row in sight or not.)
    pub(in crate::bar) fn span(&self, on: Hit) -> Option<Span> {
        let f = self.flat.as_ref()?;
        let row = self.row(f);
        let cell = self.px(f.skin.sizes.cell);
        Some(match on {
            Hit::Start => row.start,
            Hit::App(n) => f.rows.lane.at(n),
            Hit::Turn(_) => row.arrows,
            Hit::Widget(widget) => row.widgets[widget as usize],
            Hit::Arrow => Span { w: cell, ..row.tray },
            Hit::Tray(n) => {
                let (x, w) = self.run(self.tray_cell(n));
                Span { x, w }
            }
            Hit::Sign(n) => Span { x: row.signs.x + cell * (n / self.abreast()) as f32, w: cell },
            Hit::System => row.signs,
            Hit::Clock => row.clock,
            Hit::Notes => row.notes,
            // (With no strip it is one of the small icons by Start.)
            Hit::Desktop if row.own.w > 0.0 => Span { w: (row.own.w / 2.0).round(), ..row.own },
            Hit::Switch if row.own.w > 0.0 => Span { x: row.own.x + (row.own.w / 2.0).round(), w: (row.own.w / 2.0).round() },
            Hit::Desktop => row.strip,
            _ => return None,
        })
    }

    /// What of the flat bar is at that point, or of its panels.
    pub(in crate::bar) fn flat_hit(&self, f: &Flat, x: f32, y: f32) -> Option<Hit> {
        if let Some(hit) = self.hit_notice(x, y).or_else(|| self.hit_flyout(x, y)).or_else(|| self.hit_board(x, y)) {
            return Some(hit);
        }
        // (From here on: along the bar, and across it.)
        let bar = self.ground();
        let ((x, y), h) = (self.pair((x - bar.x, y - bar.y)), self.px(self.high()));
        if f.aero.as_ref().is_some_and(|a| a.out(x, y)) {
            return Some(Hit::Start);
        }
        if y < 0.0 || y >= h {
            return None;
        }
        let row = self.row(f);
        if let Some(n) = row.widgets.iter().position(|s| s.has(x)) {
            return Some(Hit::Widget(Widget::ALL[n].0));
        }
        // (The px between two buttons is the one's before it: no place of the bar is dead.)
        match x {
            _ if x < 0.0 => None,
            _ if x < row.own.x => Some(Hit::Start),
            _ if row.own.has(x) => Some(if x < row.own.x + row.own.w / 2.0 { Hit::Desktop } else { Hit::Switch }),
            _ if row.apps.has(x) => row.lane.find(x, f.rows.sight).and_then(|column| self.in_sight(column)).map(Hit::App),
            _ if row.arrows.has(x) => Some(Hit::Turn(y >= (h / 2.0).floor())),
            _ if row.tray.has(x) => self.hit_tray((x - row.tray.x, y)),
            _ if row.signs.has(x) => {
                let (row, abreast) = (((x - row.signs.x) / self.px(f.skin.sizes.cell)) as usize, self.abreast());
                Some(row * abreast + (y / (h / abreast as f32)) as usize).filter(|n| *n < self.system.chars().count()).map(Hit::Sign)
            }
            _ if row.clock.has(x) => Some(Hit::Clock),
            _ if row.notes.has(x) => Some(Hit::Notes),
            _ if row.strip.has(x) => Some(Hit::Desktop),
            // (With no strip the screen's last px are the clock's.)
            _ if row.strip.w == 0.0 && x >= row.clock.x => Some(Hit::Clock),
            _ => None,
        }
    }

    // ---- Panels

    /// The panel that is open and has a glass of its own.
    pub(in crate::bar) fn board(&self) -> Option<Panel> {
        self.open.filter(|p| self.own_glass(*p) && BOARDS.contains(p))
    }

    /// What of such a panel is at that point.
    pub(in crate::bar) fn hit_board(&self, x: f32, y: f32) -> Option<Hit> {
        let panel = self.board()?;
        let at = self.panel_at(panel);
        if x < at.x || x >= at.x + at.w || y < at.y || y >= at.y + at.h {
            return None;
        }
        let (x, y) = (x - at.x, y - at.y);
        Some(match panel {
            Panel::Quick => home::spot_at(&self.quick.spots, x, y).map_or(Hit::System, |(spot, part)| Hit::Quick(spot, part)),
            Panel::Widget(Widget::Notes) => self.note_at(x, y),
            Panel::Widget(widget) => Hit::Widget(widget),
            _ => home::spot_at(&self.spots, x, y).map_or(if panel == Panel::Month { self.opens_month() } else { Hit::Pill }, |(spot, _)| Hit::Home(spot)),
        })
    }

    /// The glass a panel is, or is to be: its pill's; on one bar one of its own, and so the main pill's menu in the middle.
    pub(in crate::bar) fn glass_of(&self, panel: Panel) -> &Glass {
        let own = BOARDS.iter().position(|p| *p == panel).and_then(|n| self.boards[n].as_ref());
        own.unwrap_or(match panel {
            Panel::Quick => &self.status,
            Panel::Month if self.joined() => &self.status,
            Panel::Month => &self.clock,
            Panel::Widget(widget) => &self.widgets[widget as usize].glass,
            _ => &self.pill,
        })
    }

    /// Where a panel is while it is open.
    pub(in crate::bar) fn panel_at(&self, panel: Panel) -> Shape {
        let (row, part) = (self.shapes(), self.part_of(panel) as usize);
        if !self.own_glass(panel) {
            return row[part];
        }
        let (w, h) = match panel {
            Panel::Quick => self.quick_size(),
            Panel::Month => self.dates_size(),
            Panel::Widget(widget) => self.widgets[widget as usize].size,
            _ => self.home_size(),
        };
        // Over what it is about; but of a flat bar, only a widget's: the others in the corner at the bar's end, as Windows' own.
        let widget = matches!(panel, Panel::Widget(_));
        let middle = if self.flat() && !widget || self.cornered(panel) { f32::MAX } else { self.over_part(Some(panel), row[part]) };
        let r = if self.flat() { self.curve(Kind::Board) } else { self.corner(self.px(28.0)) };
        let (spare, (more, up)) = (self.month_spare(panel), self.stretched(panel));
        let air = if self.apart() { self.above() } else { self.px(AROUND) };
        let at = self.beside(row[2], self.above(), middle, (w, h + spare - more), air);
        Shape { y: self.grown_up(at, (more, up), h, air), h, r, ..at }
    }

    /// The panels go up or down to be as `to` says, and what they come out of is lit. (`self.open` is still what
    /// was.)
    pub(in crate::bar) fn turn_boards(&mut self, to: Option<Panel>) -> Result<()> {
        if !self.apart() {
            return Ok(());
        }
        self.flyout_away(to)?;
        for (n, panel) in BOARDS.into_iter().enumerate() {
            let (was, is) = (self.open == Some(panel), to == Some(panel));
            if was == is {
                continue;
            }
            // (It comes up from the bar; or out of its part of it, as a pill that grows does; or, a column with no panel, from the screen's side.)
            let from = |at: Shape| if self.centered(panel) { Shape { x: self.screen.size().0, ..at } } else if self.flat() { self.low(at, UP) } else { self.shapes()[self.part_of(panel) as usize] };
            match &self.boards[n] {
                Some(glass) if is => {
                    glass.raise()?;
                    glass.fade(1.0)?;
                    glass.look(&self.screen, self.look)?;
                    if panel == Panel::Quick {
                        self.unpanel(true)?;
                    } else if self.centered(panel) {
                        glass.shed(true, true)?;
                    }
                }
                Some(glass) => {
                    glass.go(from(glass.to()))?;
                    glass.fade(0.0)?;
                }
                None => {
                    let at = from(self.panel_at(panel));
                    let glass = match (&self.flat, &self.base) {
                        (Some(f), _) => f.dye().glass(&f.ground, &self.screen, at, Kind::Board)?,
                        (_, Some(b)) => b.ground.another_new(&self.screen, at, TINT)?,
                        _ => continue,
                    };
                    glass.look(&self.screen, self.look)?;
                    glass.appear()?;
                    match panel {
                        Panel::Home => self.home.stand.on(&glass)?,
                        Panel::Quick => self.quick.stand.on(&glass)?,
                        Panel::Month => self.dates.stand.on(&glass)?,
                        Panel::Widget(widget) => self.stand_of(widget).on(&glass)?,
                        _ => {}
                    }
                    if self.centered(panel) {
                        glass.shed(true, true)?;
                    }
                    self.boards[n] = Some(glass);
                    if panel == Panel::Quick {
                        self.unpanel(true)?;
                    }
                }
            }
        }
        let from = to.and_then(|panel| match panel {
            Panel::Home | Panel::Calendar | Panel::Month => Some(Hit::Clock),
            Panel::Quick => Some(Hit::System),
            Panel::Widget(widget) => Some(Hit::Widget(widget)),
            Panel::Start => Some(Hit::Start),
            Panel::Drawer => Some(Hit::Arrow),
            Panel::Volume => self.sound_sign(),
            Panel::Network => self.network_sign(),
            Panel::Power => self.power_sign(),
            Panel::Notes => Some(Hit::Notes),
            Panel::Folder => self.folder_hit(),
        });
        let at = from.and_then(|on| self.on_ground(on));
        if let Some(f) = &mut self.flat {
            if let Some(at) = at {
                if f.from.is_some() { f.out.go(at)? } else { f.out.put(at)? }
            }
            // (Windows 7's orb has its own light.)
            let own = f.aero.is_some() && from == Some(Hit::Start);
            f.out.show(if from.is_some() && !own { 1.0 } else { 0.0 }, FAST)?;
            let was = f.start_lit();
            f.from = from;
            f.start_follows(was)?;
            if let Some(a) = &f.aero {
                a.start(f.lit.0 == Some(Hit::Start), own)?;
            }
        }
        Ok(())
    }

    // ---- What is lit

    /// The box of a thing of the bar, within the ground.
    fn on_ground(&self, on: Hit) -> Option<Shape> {
        // (The strip's line is not of its button.)
        let line = if on == Hit::Desktop && self.flat.as_ref().is_some_and(|f| f.skin.strip.is_some()) { self.px(1.0).max(1.0) } else { 0.0 };
        let h = self.px(self.high());
        let half = (h / 2.0).floor();
        // What has only half of the bar's height, and whether it is the second one.
        let second = match on {
            Hit::Turn(next) => Some(next),
            _ if self.abreast() == 1 => None,
            Hit::Arrow => Some(false),
            Hit::Sign(n) => Some(n % 2 == 1),
            Hit::Tray(n) => {
                let (cell, bar) = (self.tray_cell(n), self.ground());
                Some(self.pair((cell.x - bar.x, cell.y - bar.y)).1 >= half)
            }
            _ => None,
        };
        let (y, h) = match second {
            Some(true) => (half, h - half),
            Some(false) => (0.0, half),
            None => (0.0, h),
        };
        let whole = self.span(on).map(|s| {
            let ((x, y), (w, h)) = (self.pair((s.x + line, y)), self.pair((s.w - line, h)));
            Shape { x, y, w, h, r: 0.0 }
        })?;
        Some(if self.skin()?.aero() { self.boxed(whole, on) } else { whole })
    }

    /// The flat bar goes to its place, and what is lit stays under its thing.
    pub(in crate::bar) fn lay_flat(&self) -> Result<()> {
        let Some(f) = &self.flat else { return Ok(()) };
        f.ground.go(self.ground())?;
        if let Some(a) = &f.aero {
            a.lay(&self.row(f), self.ground())?;
        }
        if let Some(at) = f.lit.0.and_then(|on| self.on_ground(on)) {
            f.washes[f.turn].go(at)?;
        }
        let x = self.row(f).notes.x;
        if f.noted.replace(x) != x {
            self.glide(&f.notes, x, 0.0)?;
        }
        // (The apps may be others while a folder is open: it is where it is now.)
        let from = if self.open == Some(Panel::Folder) { self.folder_hit() } else { f.from };
        if let Some(at) = from.and_then(|on| self.on_ground(on)) {
            f.out.go(at)?;
        }
        Ok(())
    }

    /// All of a bar from side to side.
    pub(in crate::bar) fn ground(&self) -> Shape {
        self.with_run(self.shapes()[2], (0.0, self.screen.long()))
    }

    /// What takes the pointer besides the boxes: what of Start is out of the bar, the whole bar, and the panel that is open.
    pub(in crate::bar) fn flat_reach(&self) -> [Shape; 3] {
        [self.flat.as_ref().and_then(|f| f.aero.as_ref()).and_then(|a| a.beyond(self.ground())).unwrap_or(self.ground()), self.ground(), self.flyout_at().or_else(|| self.board().map(|panel| self.panel_at(panel))).or_else(|| self.notice_at()).unwrap_or(self.ground())]
    }

    /// The pointer is on that, and the button is down on it or not.
    pub(in crate::bar) fn glow(&mut self, on: Option<Hit>, down: bool) -> Result<()> {
        // (What is in the drawer has the drawer's own light.)
        let on = on.filter(|on| !matches!(on, Hit::Tray(n) if self.in_drawer(*n)) && self.span(*on).is_some());
        let at = on.and_then(|on| self.on_ground(on));
        let still = matches!(on, Some(Hit::Turn(next)) if !self.leads(next));
        let Some(f) = &mut self.flat else { return Ok(()) };
        let start = f.start_lit();
        let was = std::mem::replace(&mut f.lit, (on, down));
        if was == (on, down) {
            return Ok(());
        }
        if was.0 != on {
            f.washes[f.turn].show(0.0, FAST)?;
            f.turn = (f.turn + 1) % f.washes.len();
            if let Some(at) = at {
                f.washes[f.turn].put(at)?;
            }
        }
        let much = match on {
            None => 0.0,
            _ if still => 0.0,
            // (These have lights of their own.)
            Some(Hit::App(n)) if f.skin.titled() && n < f.rows.apps().1 => f.skin.hover,
            Some(Hit::Start | Hit::App(_)) if f.aero.is_some() => 0.0,
            Some(Hit::Desktop) if f.aero.is_some() && !f.skin.titled() => 0.0,
            Some(Hit::Desktop) => 1.0,
            _ if down => f.skin.pressed,
            _ => f.skin.hover,
        };
        f.washes[f.turn].show(much, FAST)?;
        f.start_follows(start)?;
        self.light_up(was.0, on, down)?;
        for hit in [was.0, on].into_iter().flatten() {
            if let Hit::App(n) = hit
                && let Some((_, marks)) = self.shown.get(n)
            {
                self.underline(n, *marks)?;
            }
        }
        Ok(())
    }

    /// The button went down there, or came up.
    pub(in crate::bar) fn press_flat(&mut self, down: bool) -> Result<()> {
        let on = self.flat.as_ref().and_then(|f| f.lit.0);
        self.glow(on, down && on.is_some())
    }

    /// Whether the button is down on what is lit.
    pub(in crate::bar) fn pushed(&self) -> bool {
        self.flat.as_ref().is_some_and(|f| f.lit.1)
    }

    /// The apps, in their places, have these marks now: what says that one is open or in front.
    pub(in crate::bar) fn mark_flat(&mut self, painter: &Painter, now: &[(String, Marks)]) -> Result<()> {
        for app in self.marks.split_off(self.marks.len().min(now.len())) {
            app.iter().try_for_each(|plate| plate.show(0.0, FAST))?;
            self.bin(app);
        }
        for i in self.marks.len()..now.len() {
            let Some(f) = &self.flat else { break };
            if f.skin.under != Under::Line {
                let plates = match f.skin.under {
                    Under::Frames => self.new_frame(painter, f, self.tile_to(i))?,
                    Under::Titles => self.new_button(painter, f, i)?,
                    _ => self.sheets(painter, f, i)?,
                };
                self.marks.push(plates);
                continue;
            }
            let ((left, top), h, tall, line) = (self.tile_to(i), self.px(self.high()), self.px(flat::TALL), self.lit(true));
            let u = flat::under(0, false, self.screen.scale);
            let made = |s: Span, foot: bool, tint: Tint| -> Result<Plate> {
                let (y, h) = if foot { (h - tall, tall) } else { (0.0, h) };
                let at = self.stood(Shape { x: s.x, y, w: s.w, h, r: 0.0 });
                let plate = Plate::new(painter, Shape { x: left + at.x, y: top + at.y, ..at }, tint)?.hidden()?;
                f.rows.hold_mark(&plate)?;
                Ok(plate)
            };
            self.marks.push(vec![made(u.fill, false, FRONT.into())?, made(u.edge, false, FRONT_END.into())?, made(u.line, true, line)?, made(u.rest, true, line)?]);
        }
        now.iter().enumerate().try_for_each(|(i, (_, marks))| self.underline(i, *marks))
    }

    /// The plates of app `i` go to where they are with these windows: what is lit under it (and the end of its
    /// button), its line (and what is cut from that).
    pub(in crate::bar) fn underline(&self, i: usize, marks: Marks) -> Result<()> {
        if let Some(f) = self.flat.as_ref().filter(|f| f.skin.under != Under::Line) {
            return match f.skin.under {
                Under::Frames => self.framed(f, i, marks),
                Under::Titles => self.titled_frame(f, i, marks),
                _ => self.stack(i, marks),
            };
        }
        let (Some(f), Some([fill, edge, line, rest])) = (&self.flat, self.marks.get(i).map(Vec::as_slice)) else { return Ok(()) };
        let (hot, down) = (f.lit.0 == Some(Hit::App(i)), f.lit.1);
        let front = marks.front.is_some();
        let u = flat::under(marks.count, front || hot, self.screen.scale);
        let left = self.tile_at(i);
        for (plate, s) in [(fill, u.fill), (edge, u.edge), (line, u.line), (rest, u.rest)] {
            plate.go(self.with_run(plate.to(), (left + s.x, s.w)))?;
        }
        let lit = match (front, hot && down) {
            (false, _) => 0.0,
            (_, true) => PRESSED_FRONT,
            _ => 1.0,
        };
        fill.show(lit, FAST)?;
        edge.show(if marks.count > 1 { lit } else { 0.0 }, FAST)?;
        line.show(if marks.count > 0 { 1.0 } else { 0.0 }, LINE)?;
        rest.show(if marks.count > 1 { 0.5 } else { 0.0 }, LINE)
    }

    // ---- What it says

    /// The clock's lines: the time and the day under it, each in the middle of the other; or the time alone.
    pub(in crate::bar) fn tell_flat(&mut self) -> Result<()> {
        let now = clock(self.chosen.clock_seconds);
        if self.stands() {
            return self.tell_flat_standing(now);
        }
        let high = self.px(self.high());
        let Some(f) = &mut self.flat else { return Ok(()) };
        let space = (f.skin.sizes.beside * self.screen.scale).round();
        if now == f.says {
            return Ok(());
        }
        // (Every figure has the room of a 0, or it would twitch with the seconds.)
        let room = |text: &str| Ok::<_, windows::core::Error>(f.word.measure(&text.replace(|c: char| c.is_ascii_digit(), "0"))?.0);
        let wide = now.iter().zip(f.skin.lines).try_fold(0.0f32, |wide, (text, _)| Ok::<_, windows::core::Error>(wide.max(room(text)?)))?;
        let grows = f.clock != wide;
        if grows {
            f.clock = wide;
            self.time.resize(wide as u32, high as u32)?;
            self.time.place(space, 0.0)?;
        }
        let scale = self.screen.scale;
        self.time.paint(|dc| {
            now.iter().zip(f.skin.lines).try_for_each(|(text, y)| {
                let w = f.word.measure(text)?.0;
                f.word.draw(dc, text, ((wide - w) / 2.0).round(), (y * scale).round(), f32::MAX)
            })
        })?;
        f.says = now;
        if grows { self.lay() } else { Ok(()) }
    }

    /// Whether there is any notification nobody has looked at: the button is filled then.
    pub fn noted(&mut self, painter: &Painter, some: bool) -> Result<()> {
        if self.is_tab() {
            return Ok(());
        }
        let at = self.span(Hit::Notes);
        let Some(f) = self.flat.as_mut().filter(|f| f.main && f.some != some) else { return Ok(()) };
        f.some = some;
        let new = Surface::new(painter, f.notes.size().0, f.notes.size().1)?;
        f.skin.bell[usize::from(some)].on(&new, &f.glyph, self.screen.scale)?;
        let (x, y) = self.screen.edge.pair((at.map_or(0.0, |s| s.x), 0.0));
        new.place(x, y)?;
        f.ground.hold(new.visual())?;
        new.enter(0.0, 0.0)?;
        let old = std::mem::replace(&mut f.notes, new);
        old.leave()?;
        self.bin(old);
        Ok(())
    }

    /// Of a tray and the system's signs, what this bar shows: only the main monitor's has them.
    pub(in crate::bar) fn has_tray(&self) -> bool {
        self.flat.as_ref().is_none_or(|f| f.main)
    }

    /// The accent may be another, or whether Windows wants things solid: what doesn't follow by itself is told.
    pub fn recolour(&mut self) -> Result<()> {
        self.music.recolour()?;
        if self.chosen.start_tint == lumbak_core::icon_look::Tint::Accent {
            self.start_sign(!self.start_in_pill())?;
        }
        let Some(f) = &mut self.flat else { return Ok(()) };
        let now = accent::colours();
        if std::mem::replace(&mut f.colours, now) == now {
            return Ok(());
        }
        f.ground.tint(f.dye().ground())?;
        let (light, lit) = (f.light(), f.start_lit());
        if let (Some(start), Some(mark)) = (&mut f.start, &f.skin.mark) {
            start.recolour(mark, self.screen.scale, lit, light)?;
        }
        for glass in self.boards.iter().flatten() {
            glass.tint(f.dye().tint(Kind::Board))?;
        }
        let drawer = f.dye().tint(Kind::Drawer);
        self.tray.recolour(drawer)
    }

    /// The bar goes past its edge of the screen, for good: one of another look or language, or at the other edge, comes after it.
    pub fn sink(&mut self) -> Result<()> {
        self.open(None)?;
        self.away.over = true;
        self.lay()
    }

    /// Whether it is as these options have it: of that look, at that edge, and not on its way out for good.
    pub fn suits(&self, chosen: &lumbak_core::settings::Settings) -> bool {
        if let Some(suits) = self.tab_suits(chosen) {
            return suits && !self.away.over;
        }
        if let Some(suits) = self.strip_suits(chosen) {
            return suits && !self.away.over;
        }
        let own = |look| Skin::of(look).map(|s| s.look);
        let base = chosen.look == lumbak_core::settings::Look::Base;
        !self.away.over && self.skin().map(|s| s.look) == own(chosen.look) && self.base.is_some() == base && self.screen.edge == chosen.edge()
    }

    /// What it is made of, for `pretend`: each thing that can be pointed at, and its middle.
    pub(in crate::bar) fn flat_places(&self) -> Vec<(Hit, f32, f32)> {
        let Some(f) = &self.flat else { return Vec::new() };
        let bar = self.ground();
        let apps = (0..self.shown.len()).filter(|n| self.sighted(*n)).map(Hit::App);
        let tray = (0..self.tray.wide()).filter_map(|n| {
            let (abreast, across) = (self.abreast(), self.px(self.high()) / self.abreast() as f32);
            self.hit_tray((((n / abreast) as f32 + 0.5) * self.px(self.cell()), ((n % abreast) as f32 + 0.5) * across))
        });
        let signs = (0..self.system.chars().count()).map(Hit::Sign);
        let widgets = Widget::ALL.into_iter().map(|w| w.0).filter(|w| self.widget_wide(*w) > 0.0).map(Hit::Widget);
        let rest = [Some(Hit::Clock), f.main.then_some(Hit::Notes), Some(Hit::Desktop), self.titled().then_some(Hit::Switch)];
        [Hit::Start].into_iter().chain(apps).chain(tray).chain(signs).chain(widgets).chain(rest.into_iter().flatten()).filter_map(|on| self.on_ground(on).map(|s| (on, bar.x + s.x + s.w / 2.0, bar.y + s.y + s.h / 2.0))).collect()
    }
}

/// Where things are on the first bar, for `pretend`.
pub(in crate::bar) static PLACES: std::sync::Mutex<Vec<(Hit, f32, f32)>> = std::sync::Mutex::new(Vec::new());

/// `pretend` asked for them.
pub fn tell(bar: &Bar) {
    *PLACES.lock().unwrap() = bar.flat_places();
    flyout::tell(bar);
}

/// The pointer passes over everything a flat bar has, goes along an app from side to side, presses the first one and lets go outside of it, has its name
/// and its menu shown, and opens and closes the panels: by messages to the bar's own window, nothing of the real
/// pointer's. Each step is said on stderr with its time, how much was painted in it and where the thing is. `ask` has the loop call [`tell`].
pub fn pretend(bar: windows::Win32::Foundation::HWND, edge: Edge, ask: fn()) {
    use std::time::Duration;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use crate::WM_MOUSELEAVE;
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP};
    let named = |on| match on {
        Hit::Start => "Start",
        Hit::App(_) => "an app",
        Hit::Widget(Widget::Load) => "the load",
        Hit::Widget(Widget::Ai) => "the plans",
        Hit::Widget(Widget::Devices) => "the peripherals",
        Hit::Widget(Widget::Talk) => "the call",
        Hit::Arrow => "the arrow",
        Hit::Tray(_) => "an icon of the tray",
        Hit::Sign(_) | Hit::System => "the signs",
        Hit::Clock => "the clock",
        Hit::Notes => "the notifications",
        Hit::Switch => "all the windows",
        _ => "the desktop",
    };
    let bar = bar.0 as isize;
    std::thread::spawn(move || {
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let send = |message, what: usize, (x, y): (f32, f32)| {
            let at = LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF));
            unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), at) };
        };
        let painted = || lumbak_compose::PAINTS.load(std::sync::atomic::Ordering::Relaxed);
        let from = std::time::Instant::now();
        let step = |what: String| eprintln!("{:5.1} s: {what}", from.elapsed().as_secs_f32());
        wait(3000); // the load has come
        ask();
        wait(60);
        let places = PLACES.lock().unwrap().clone();
        let at = |on: Hit| places.iter().find(|p| p.0 == on).map(|p| (p.1, p.2));
        for (on, x, y) in &places {
            let before = painted();
            send(WM_MOUSEMOVE, 0, (*x, *y));
            wait(250);
            step(format!("over {} at {x},{y}: painted {}", named(*on), painted() - before));
        }
        // From side to side of an app: Windows 7's light goes with the pointer.
        if let Some((x, y)) = at(Hit::App(1)) {
            let before = painted();
            for by in [-20.0, -10.0, 0.0, 10.0, 20.0, 10.0, 0.0, -10.0, -20.0] {
                send(WM_MOUSEMOVE, 0, (x + by, y));
                wait(120);
            }
            step(format!("along an app: painted {}", painted() - before));
        }
        if let Some(app) = at(Hit::App(0)) {
            let before = painted();
            send(WM_MOUSEMOVE, 0, app);
            wait(200);
            send(WM_LBUTTONDOWN, 1, app);
            wait(300);
            step(format!("pressed: painted {}", painted() - before));
            let off = edge.towards(-200.0);
            send(WM_MOUSEMOVE, 1, (app.0 + off.0, app.1 + off.1));
            send(WM_LBUTTONUP, 0, (app.0 + off.0, app.1 + off.1));
            wait(200);
            send(WM_MOUSEMOVE, 0, app);
            wait(1200);
            step("its name".into());
            send(WM_RBUTTONUP, 0, app);
            wait(1200);
            step("its menu".into());
            // Another comes in its place: a widget's, and the bar's own.
            for on in [Hit::Widget(Widget::Load), Hit::Clock] {
                let Some(to) = at(on) else { continue };
                send(WM_RBUTTONUP, 0, to);
                wait(1200);
                step(format!("the menu over {}", named(on)));
            }
            send(WM_RBUTTONUP, 0, app);
            wait(400);
        }
        for on in [Hit::Clock, Hit::System, Hit::Widget(Widget::Load), Hit::Arrow, Hit::Start, Hit::Notes, Hit::Desktop] {
            let Some(to) = at(if on == Hit::System { Hit::Sign(0) } else { on }) else { continue };
            for what in ["opened", "closed"] {
                send(WM_MOUSEMOVE, 0, to);
                send(WM_LBUTTONDOWN, 1, to);
                send(WM_LBUTTONUP, 0, to);
                wait(1500);
                step(format!("{} {what}", named(on)));
            }
        }
        send(WM_MOUSELEAVE, 0, (0.0, 0.0));
    });
}
