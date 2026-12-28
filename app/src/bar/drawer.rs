//! The tray's icons: on the status pill, before the system's signs, those the user has there; behind an
//! arrow at their left the ones kept away, in a drawer: a glass that grows out of the arrow with them in
//! rows, and goes back into it. An icon is dragged from one to the other, or to another place in its own.
//!
//! Each icon is a surface painted once, when it comes or its picture changes. The one in the user's hand is
//! moved by the compositor to where the pointer is, and the others slide to make room: a drag paints nothing.
//! What a press and its moves mean is all in [`Bar::tray_down`], [`Bar::tray_move`] and [`Bar::tray_up`]; where
//! an icon lands is decided by `lumbak_core::drawer`. Closed, the drawer is nothing: no surface and no timer.
use super::*;
use lumbak_compose::Pin;
use lumbak_core::drawer::{self, COLUMNS, Place};

/// The way from Windows 7's to lumbak's settings: what the quick settings' own button does.
const CUSTOMIZE: Hit = Hit::Quick(Spot::Settings, 0.0);

/// What an icon takes of the drawer, and around them.
const BOX: f32 = 36.0;
const EDGE: f32 = 8.0;
/// The same of a flat bar's.
const FLAT_BOX: f32 = 32.0;
const FLAT_EDGE: f32 = 4.0;
/// Windows 7's has three to a row on a white sheet, that far from its edge.
const COLUMNS_7: usize = 3;
const AROUND_7: f32 = 6.0;
/// Its corners run along with those of the light under an icon.
const ROUND: f32 = 12.0;
/// The plate under an icon in the hand: a white one has to be seen over a white window.
const HAND: f32 = 34.0;
/// How far the pointer goes with the button down before it is a drag and no click.
const FAR: f32 = 6.0;
/// How far out of the drawer or over the pill an icon still counts as over it.
const NEAR: f32 = 5.0;
/// Between the drawer and the sides of the screen.
const AIR: f32 = 8.0;
/// As dark as the menu: there to be read.
const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
const LIGHT: Color = Color { A: 30, ..WHITE };
const HELD: Color = Color { A: 214, R: 34, G: 38, B: 48 };
/// Where the drawer goes, from each edge (`Edge`): up, down, to the right and to the left.
pub(super) const ARROW: [skin::Drawing; 4] = [skin::Drawing::Glyph("\u{E70E}"), skin::Drawing::Glyph("\u{E70D}"), skin::Drawing::Glyph("\u{E76C}"), skin::Drawing::Glyph("\u{E76B}")];

/// An icon of the tray as the loop knows it. `key` tells it from any other.
#[derive(Clone)]
pub struct Sign {
    pub key: String,
    pub icon: Arc<Icon>,
}

/// An icon as painted, and where it is going within what holds it.
struct Cell {
    sign: Sign,
    surface: Surface,
    at: (f32, f32),
}

/// What the button went down on, until it comes up.
struct Held {
    key: String,
    start: (f32, f32),
    /// From the icon's middle to the pointer: it is held by where it was taken.
    grab: (f32, f32),
    hold: Hold,
}

enum Hold {
    /// It may still be a click.
    Down,
    /// In the hand: where it was, where it would land now, and what goes with the pointer.
    Drag { from: Place, to: Place, hand: Surface },
    /// The drag ended before the button came up (Esc, its program gone): that is no click either.
    Spent,
}

/// What a move with the button down came to.
#[derive(PartialEq)]
pub enum Moved {
    /// No icon is dragged.
    Not,
    /// One has just been taken.
    Taken,
    Goes,
}

/// An icon was let go somewhere else than where it was: in the drawer or on the bar, before that other one
/// or last.
pub struct Stowed {
    pub key: String,
    pub away: bool,
    pub before: Option<String>,
}

pub(super) struct Tray {
    /// Those on the bar, and those kept away.
    signs: [Vec<Sign>; 2],
    cells: Vec<Cell>,
    arrow: Surface,
    /// Whether the arrow is there.
    out: bool,
    /// The arrow and the icons, and the system's signs: each at its end of the pill while that changes width.
    left: Pin,
    right: Pin,
    drawer: Option<Drawer>,
    held: Option<Held>,
    /// One let go, on its way to its place there.
    landing: Option<(String, Surface)>,
}

/// The drawer while it is open.
struct Drawer {
    at: Shape,
    /// Where its middle was asked for: it stays there while icons come and go.
    middle: f32,
    /// A drag opened it, not a click.
    by_drag: bool,
    /// The icon the light is under.
    lit: Option<usize>,
    light: Plate,
    cells: Vec<Cell>,
    /// With no icon in it: what it is for.
    hint: Option<Surface>,
    /// In Windows 7's band: the way to the settings, the line under it while the pointer is there, and where it is.
    link: Option<(Surface, Plate, Shape)>,
    glass: Glass,
}

impl Tray {
    /// The arrow is one of `signs`, which `glyph` writes, `cell` is what it and each icon take along the bar, and across it
    /// there are `abreast`.
    pub(super) fn new(painter: &Painter, (glyph, signs): (&Text, [skin::Drawing; 4]), (cell, high): (f32, f32), abreast: usize, scale: f32, edge: Edge) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let (w, h) = edge.pair((px(cell), px(high) / abreast as f32));
        let arrow = Surface::new(painter, w as u32, h as u32)?;
        signs[edge as usize].on(&arrow, glyph, scale)?;
        arrow.visual().SetOpacity(0.0)?;
        let all = edge.pair((px(cell), px(high)));
        let (left, right) = (Pin::new(painter, all)?, Pin::new(painter, all)?);
        left.visual().Children()?.InsertAtTop(arrow.visual())?;
        Ok(Tray { signs: Default::default(), cells: Vec::new(), arrow, out: false, left, right, drawer: None, held: None, landing: None })
    }

    /// Stand in the status pill, with the system's signs.
    pub(super) fn on(&self, status: &Glass, system: &Surface, high: f32) -> Result<()> {
        self.right.visual().Children()?.InsertAtTop(system.visual())?;
        self.left.on(status, high)?;
        self.right.on(status, high)
    }

    /// What the pill shows of the tray, for when it is a panel instead.
    pub(super) fn ends(&self) -> [&windows::UI::Composition::SpriteVisual; 2] {
        [self.left.visual(), self.right.visual()]
    }

    pub(super) fn look(&self, screen: &Screen, look: Look) -> Result<()> {
        self.drawer.as_ref().map_or(Ok(()), |d| d.glass.look(screen, look))
    }

    /// A flat bar's drawer, if it is open, is of that colour now.
    pub fn recolour(&self, to: Color) -> Result<()> {
        self.drawer.as_ref().map_or(Ok(()), |d| d.glass.tint(to))
    }

    /// Where the drawer is, for the pointer.
    pub(super) fn at(&self) -> Option<Shape> {
        self.drawer.as_ref().map(|d| d.at)
    }

    /// Go along with the pill, which has just been told where to go: `from` its middle, so `wide`.
    pub(super) fn follow(&self, status: &Glass, from: f32, wide: f32, system: f32) -> Result<()> {
        self.left.go(from, status.swing())?;
        self.right.go(from + wide - system, status.swing())
    }

    pub(super) fn dragging(&self) -> bool {
        matches!(self.held, Some(Held { hold: Hold::Drag { .. }, .. }))
    }

    /// Of a group, the one in the hand, and where the others make room for it.
    fn gap(&self, away: bool) -> (Option<usize>, Option<usize>) {
        match &self.held {
            Some(Held { hold: Hold::Drag { from, to, .. }, .. }) => ((from.away == away).then_some(from.at), (to.away == away).then_some(to.at)),
            _ => (None, None),
        }
    }

    fn room(&self, away: bool) -> usize {
        let (taken, hole) = self.gap(away);
        drawer::room(self.signs[away as usize].len(), taken, hole)
    }

    /// How many of a group stay when the one in the hand is out of it.
    fn others(&self, away: bool) -> usize {
        self.signs[away as usize].len() - self.gap(away).0.is_some() as usize
    }

    /// How many cells of the pill go to the arrow and the icons.
    pub(super) fn wide(&self) -> usize {
        self.out as usize + self.room(false)
    }

    fn find(&self, key: &str) -> Option<Place> {
        [false, true].into_iter().find_map(|away| Some(Place { away, at: self.signs[away as usize].iter().position(|s| s.key == key)? }))
    }

    /// The hand is empty, and what was in it on its way back.
    fn let_go(&mut self) -> bool {
        let Some(held) = &mut self.held else { return false };
        match std::mem::replace(&mut held.hold, Hold::Spent) {
            Hold::Drag { hand, .. } => {
                self.landing = Some((held.key.clone(), hand));
                true
            }
            _ => false,
        }
    }
}

/// How long what is let go is on its way to its place, in ms.
const LANDS: u32 = 120;

/// `cells` become those of `signs` that have a slot: the ones there slide to theirs, one that comes fades in,
/// one that goes fades out (they are given back), and only one whose picture is another is painted.
fn sync(painter: &Painter, landing: Option<&str>, cells: &mut Vec<Cell>, signs: &[Sign], (size, small): ((f32, f32), f32), slot: impl Fn(usize) -> Option<(f32, f32)>, hold: impl Fn(&Surface) -> Result<()>) -> Result<Vec<Surface>> {
    let mut before = std::mem::take(cells);
    let paint = |surface: &Surface, p: &Icon| {
        let (w, h) = ((p.w as f32).min(small), (p.h as f32).min(small));
        surface.paint(|dc| picture(dc, &p.bgra, (p.w, p.h), (((size.0 - w) / 2.0).round(), ((size.1 - h) / 2.0).round()), (w, h)))
    };
    for (i, sign) in signs.iter().enumerate() {
        let Some(at) = slot(i) else { continue };
        let there = before.iter().position(|c| c.sign.key == sign.key).map(|n| before.swap_remove(n));
        let surface = match there {
            Some(cell) => {
                if cell.at != at {
                    cell.surface.slide(at.0, at.1)?;
                }
                if !Arc::ptr_eq(&cell.sign.icon, &sign.icon) {
                    paint(&cell.surface, &sign.icon)?;
                }
                cell.surface
            }
            None => {
                let surface = Surface::new(painter, size.0 as u32, size.1 as u32)?;
                paint(&surface, &sign.icon)?;
                surface.place(at.0, at.1)?;
                hold(&surface)?;
                // One let go comes once what was in the hand is over its place, so it is never seen twice.
                if landing == Some(&*sign.key) { surface.enter_after(LANDS, 0.0, 0.0)? } else { surface.enter(0.0, 0.0)? }
                surface
            }
        };
        cells.push(Cell { sign: sign.clone(), surface, at });
    }
    before.into_iter().map(|cell| cell.surface.leave().map(|()| cell.surface)).collect()
}

impl Bar {
    /// The tray's icons are these, on the bar and kept away, and `system` the glyphs after them. Paints only
    /// what changed. One just let go arrives here, wherever the lists say it is.
    pub fn sign(&mut self, painter: &Painter, tray: [Vec<Sign>; 2], system: &str) -> Result<()> {
        let (tray, system) = if self.has_tray() { (tray, system) } else { Default::default() };
        let same = |a: &[Sign], b: &[Sign]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.key == b.key && Arc::ptr_eq(&a.icon, &b.icon));
        let still = system == self.system;
        if still && self.tray.landing.is_none() && same(&tray[0], &self.tray.signs[0]) && same(&tray[1], &self.tray.signs[1]) {
            return Ok(());
        }
        if !still {
            self.system = system.to_string();
            let (sign, h, abreast) = (self.px(SIGN), self.px(self.high()), self.abreast());
            let (w, high) = self.pair(((sign * system.chars().count().div_ceil(abreast) as f32).max(1.0), h));
            self.signs.resize(w as u32, high as u32)?;
            let glyph = self.flat.as_ref().map_or(&self.glyph, |f| &f.glyph);
            let across = h / abreast as f32;
            self.signs.paint(|dc| {
                let mut one = [0; 4];
                for (i, c) in system.chars().enumerate() {
                    let c = &*c.encode_utf8(&mut one);
                    let (w, gh) = glyph.measure(c)?;
                    let ((x, y), (cw, ch)) = (self.pair((sign * (i / abreast) as f32, across * (i % abreast) as f32)), self.pair((sign, across)));
                    glyph.draw(dc, c, x + ((cw - w) / 2.0).round(), y + ((ch - gh) / 2.0).round(), f32::MAX)?;
                }
                Ok(())
            })?;
        }
        self.tray.signs = tray;
        // The one in the hand may be at another place now, or have gone with its program.
        let now = self.tray.held.as_ref().and_then(|h| self.tray.find(&h.key));
        if let Some(Held { hold: Hold::Drag { from, to, .. }, .. }) = &mut self.tray.held {
            match now {
                Some(place) => {
                    *from = place;
                    let others = self.tray.signs[to.away as usize].len() - (place.away == to.away) as usize;
                    to.at = to.at.min(others);
                }
                None => _ = self.tray.let_go(),
            }
        }
        self.seat(painter)?;
        if let Some((key, hand)) = self.tray.landing.take() {
            if let Some((x, y)) = self.tray.find(&key).and_then(|p| self.tray_middle(p)) {
                let half = hand.size().0 as f32 / 2.0;
                hand.slide(x - half, y - half)?;
                hand.fade_after(2 * LANDS, 0.0)?; // with the icon under it, whole again
            } else {
                hand.fade(0.0)?;
            }
            self.bin(hand);
        }
        Ok(())
    }

    /// Every icon to its place: on the pill, whose width follows, and in the drawer, whose size does.
    fn seat(&mut self, painter: &Painter) -> Result<()> {
        let (cell, h, small, edge, side) = (self.px(self.cell()), self.px(self.high()), self.px(SMALL), self.edge_of(), self.side_of());
        let out = !self.tray.signs[1].is_empty() || self.tray.dragging();
        if out != std::mem::replace(&mut self.tray.out, out) {
            self.tray.arrow.fade(if out { 1.0 } else { 0.0 })?;
        }
        let landing = self.tray.landing.as_ref().map(|(key, _)| &**key);
        let (taken, hole) = self.tray.gap(false);
        // (After the arrow. At a side they may be two abreast.)
        let (screen, abreast) = (self.screen.edge, self.abreast());
        let across = h / abreast as f32;
        let slot = |i| drawer::slot(i, taken, hole).map(|n| {
            let n = n + out as usize;
            screen.pair((cell * (n / abreast) as f32, across * (n % abreast) as f32))
        });
        let left = self.tray.left.visual().Children()?;
        let mut gone = sync(painter, landing, &mut self.tray.cells, &self.tray.signs[0], (screen.pair((cell, across)), small), slot, |s| left.InsertAtTop(s.visual()))?;

        let ((taken, hole), others, dragging) = (self.tray.gap(true), self.tray.others(true), self.tray.dragging());
        // With nobody else in it, it says what it is for until the icon is let go.
        let empty = others == 0 && dragging;
        let says = crate::say("Drop it here to hide it", "Suéltalo aquí para ocultarlo");
        let (tw, th) = if empty { self.dim.measure(says)? } else { (0.0, 0.0) };
        let cells = self.tray.room(true).max(1);
        let (columns, band, aero) = (self.columns(), self.band(), self.aero());
        let (w, high) = if empty { (tw + if aero { 2.0 * edge + self.px(24.0) } else { self.px(32.0) }, side + 2.0 * edge + band) } else { (side * cells.min(columns) as f32 + 2.0 * edge, side * cells.div_ceil(columns) as f32 + 2.0 * edge + band) };
        // (Always as wide as a whole row, in 7.)
        let w = if aero { w.max(side * columns as f32 + 2.0 * edge) } else { w };
        let round = if self.flat() { self.curve(Kind::Drawer) } else { edge + self.px(ROUND) };
        let middle = self.tray.drawer.as_ref().map_or(0.0, |d| d.middle);
        let at = Shape { r: round, ..self.on_foot(self.floor(), middle, (w, high), self.px(AIR)) };
        let little = self.flat().then(|| self.way(flat::UP_LITTLE));
        if let Some(d) = &mut self.tray.drawer {
            let new = d.at.w == 0.0;
            d.at = at;
            // (A flat one comes up a little over the arrow, not out of it. Before it is told to go anywhere: a spring
            // stopped in the turn it began leaves the glass where that began.)
            if let Some(up) = little.filter(|_| new) {
                d.glass.put(flat::low(&self.screen, d.at, up))?;
            }
            d.glass.go(d.at)?;
            // (They hang from the glass's top left corner: as it grows they ride with it.)
            let slot = |i| drawer::slot(i, taken, hole).map(|n| (edge + side * (n % columns) as f32, edge + side * (n / columns) as f32));
            if let Some((words, _, at)) = &mut d.link {
                let (lw, lh) = (words.size().0 as f32, words.size().1 as f32);
                *at = Shape { x: ((w - lw) / 2.0).round(), y: high - self.screen.scale * flyout::INSIDE - ((band + lh) / 2.0).round(), w: lw, h: lh, r: 0.0 };
                if new { words.place(at.x, at.y)? } else { words.slide(at.x, at.y)? }
            }
            gone.extend(sync(painter, landing, &mut d.cells, &self.tray.signs[1], ((side, side), small), slot, |s| d.glass.hold(s.visual()))?);
            match (&d.hint, empty) {
                (None, true) => {
                    let hint = Surface::new(painter, tw as u32, th as u32)?;
                    let pen = if aero { &self.dim.tinted(flyout::GREY) } else { &self.dim };
                    hint.paint(|dc| pen.draw(dc, says, 0.0, 0.0, f32::MAX))?;
                    hint.place((w - tw) / 2.0, (high - band - th) / 2.0)?;
                    d.glass.hold(hint.visual())?;
                    hint.enter(0.0, 0.0)?;
                    d.hint = Some(hint);
                }
                (Some(hint), false) => {
                    hint.leave()?;
                    gone.extend(d.hint.take());
                }
                _ => {}
            }
        }
        gone.into_iter().for_each(|s| self.bin(s));
        self.shine_drawer(hole.filter(|_| !empty))?;
        self.lay()
    }

    /// The light goes under that cell of the drawer, or out: the icon the pointer is on, or where the one in
    /// the hand would land.
    fn shine_drawer(&mut self, lit: Option<usize>) -> Result<()> {
        let (side, edge, r, columns) = (self.side_of(), self.edge_of(), if self.aero() { self.px(3.0) } else { self.round(ROUND) }, self.columns());
        let Some(d) = self.tray.drawer.as_mut().filter(|d| d.lit != lit) else { return Ok(()) };
        if let Some(n) = lit {
            let at = Shape { x: edge + side * (n % columns) as f32, y: edge + side * (n / columns) as f32, w: side, h: side, r };
            if d.lit.is_some() { d.light.go(at)? } else { d.light.put(at)? } // (it was out: it appears there)
        }
        if lit.is_some() != d.lit.is_some() {
            d.light.fade(if lit.is_some() { 1.0 } else { 0.0 })?;
        }
        d.lit = lit;
        Ok(())
    }

    /// The pointer is on that.
    pub(super) fn point_drawer(&mut self, hit: Option<Hit>) -> Result<()> {
        if self.tray.dragging() {
            return Ok(());
        }
        let first = self.tray.signs[0].len();
        if let Some(Drawer { link: Some((_, line, at)), .. }) = &self.tray.drawer {
            let on = hit == Some(CUSTOMIZE);
            if on {
                line.put(flyout::underline(*at))?;
            }
            line.show(if on { 1.0 } else { 0.0 }, 100)?;
        }
        self.shine_drawer(match hit {
            Some(Hit::Tray(n)) => n.checked_sub(first),
            _ => None,
        })
    }

    /// The drawer grows out of its arrow, in place of any panel. By a drag, it is there for that one icon.
    pub fn drawer(&mut self, engine: &Engine, painter: &Painter) -> Result<()> {
        self.open(Some(Panel::Drawer))?;
        let from = self.arrow_box();
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: self.round(ROUND) }, LIGHT)?;
        let light = if self.aero() { light.coated(&flyout::HOT)? } else { light };
        light.visual().SetOpacity(0.0)?;
        let link = self.aero().then(|| -> Result<_> {
            let words = flyout::words(painter, &Text::plain(painter, self.px(12.0), 400, flyout::LINK)?, crate::say("Customize…", "Personalizar…"))?;
            let nowhere = Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 };
            Ok((words, Plate::new(painter, nowhere, flyout::LINK)?.hidden()?, nowhere))
        });
        let link = link.transpose()?;
        let glass = self.pane(engine, from, PANE, Kind::Drawer)?;
        glass.appear()?;
        glass.hold(light.visual())?;
        if let Some((words, line, _)) = &link {
            glass.hold(words.visual())?;
            glass.hold(line.visual())?;
        }
        self.tray.arrow.turn(180.0)?;
        let (start, long) = self.run(from);
        self.tray.drawer = Some(Drawer { at: Shape { w: 0.0, ..from }, middle: start + long / 2.0, by_drag: self.tray.dragging(), lit: None, light, cells: Vec::new(), hint: None, link, glass });
        self.seat(painter)?;
        // Under the hand: what is dragged was there before it.
        if let Some(Held { hold: Hold::Drag { hand, .. }, .. }) = &self.tray.held {
            hand.visual().Parent()?.Children()?.Remove(hand.visual())?;
            self.screen.over(hand.visual())?;
        }
        Ok(())
    }

    /// The drawer, if it is open, goes back into its arrow, and what was dragged to where it was.
    pub(super) fn drawer_away(&mut self) -> Result<()> {
        let Some(drawer) = self.tray.drawer.take() else { return Ok(()) };
        if self.tray.let_go() {
            crate::tray_changed(); // it lands in a turn of its own, when the lists are read again
        }
        self.tray.arrow.turn(0.0)?;
        for cell in &drawer.cells {
            cell.surface.leave()?;
        }
        drawer.glass.go(if self.flat() { self.low(drawer.at, flat::UP_LITTLE) } else { self.arrow_box() })?;
        drawer.glass.fade(0.0)?;
        self.bin(drawer);
        Ok(())
    }

    /// After a drop: whether the drawer has nothing more to do here. It is empty, or it only came for an icon
    /// that stayed on the bar. One that was put in it is seen there.
    pub fn drawer_done(&mut self, key: &str) -> bool {
        let (empty, on_bar) = (self.tray.signs[1].is_empty(), self.tray.find(key).is_none_or(|p| !p.away));
        self.tray.drawer.as_mut().is_some_and(|d| empty || (std::mem::take(&mut d.by_drag) && on_bar))
    }

    /// Whether that icon is one of the drawer's, which is open.
    pub fn in_drawer(&self, n: usize) -> bool {
        self.tray.drawer.is_some() && n >= self.tray.signs[0].len()
    }

    /// Whether what the pointer rests on may say what it is: not with a panel out, which would be under the
    /// words, but for what is in the drawer and the big player's buttons.
    pub fn tells(&self, on: Hit) -> bool {
        match self.open {
            _ if matches!(on, Hit::Quick(..) | Hit::Found(_)) => self.sign_says(on).is_some(),
            None => true,
            Some(Panel::Home | Panel::Month | Panel::Widget(Widget::Notes)) if matches!(on, Hit::Home(Spot::Tile(lumbak_core::quick::Tile::Quiet | lumbak_core::quick::Tile::Mail) | Spot::Clear | Spot::Settings)) => true,
            Some(_) if matches!(on, Hit::Home(spot @ Spot::Group(_)) if self.said_of(spot).is_some()) => true,
            // (Not what the panel grew out of, which is all of it where there is nothing else.)
            Some(Panel::Widget(widget)) => on != Hit::Widget(widget) && on == widget::button_of(widget).0,
            Some(Panel::Home) => matches!(on, Hit::Home(spot) if spot == Spot::Own || self.said_of(spot).is_some()),
            Some(Panel::Drawer) => matches!(on, Hit::Tray(n) if self.in_drawer(n)),
            _ => false,
        }
    }

    /// What an icon takes of the drawer, and around them all.
    fn side_of(&self) -> f32 {
        self.px(if self.flat() { FLAT_BOX } else { BOX })
    }

    /// Whether it is Windows 7's bar, with its glass.
    pub fn aero(&self) -> bool {
        self.skin().is_some_and(|s| s.aero())
    }

    /// The icons of a row; and how high what is under them is.
    fn columns(&self) -> usize {
        if self.aero() { COLUMNS_7 } else { COLUMNS }
    }

    fn band(&self) -> f32 {
        if self.aero() { self.px(flyout::BAND) } else { 0.0 }
    }

    fn edge_of(&self) -> f32 {
        if self.aero() {
            return self.px(flyout::INSIDE + AROUND_7);
        }
        self.px(if self.flat() { FLAT_EDGE } else { EDGE })
    }

    /// The arrow, as a round drop on the pill: the drawer comes out of it.
    fn arrow_box(&self) -> Shape {
        let ((x, y), cell) = (self.on_tray(0), self.px(self.cell()));
        Shape { x: (x - cell / 2.0).round(), y: (y - cell / 2.0).round(), w: cell, h: cell, r: cell / 2.0 }
    }

    /// The middle of the tray's cell in that place on the bar, its arrow among them.
    fn on_tray(&self, n: usize) -> (f32, f32) {
        let status = self.shapes()[3];
        self.cell_middle(n, self.run(status).0 + self.before_tray(), self.row_in(status))
    }

    /// The place of the cell so far from the first of them, along the bar and across it.
    fn tray_slot(&self, along: f32, across: f32) -> usize {
        let abreast = self.abreast();
        let column = (across / (self.px(self.high()) / abreast as f32)).max(0.0) as usize;
        (along / self.px(self.cell())).floor().max(0.0) as usize * abreast + column.min(abreast - 1)
    }

    /// The middle of an icon's place in the screen's window. In the drawer, only while that is open.
    fn tray_middle(&self, place: Place) -> Option<(f32, f32)> {
        let n = drawer::slot(place.at, self.tray.gap(place.away).0, self.tray.gap(place.away).1)?;
        if place.away {
            let (d, side) = (self.tray.at()?, self.side_of());
            let (column, row) = (n % self.columns(), n / self.columns());
            return Some((d.x + self.edge_of() + side * (column as f32 + 0.5), d.y + self.edge_of() + side * (row as f32 + 0.5)));
        }
        Some(self.on_tray(self.tray.out as usize + n))
    }

    /// Icon `n` of all of them: those on the bar and then those kept away.
    fn place_of(&self, n: usize) -> Place {
        let first = self.tray.signs[0].len();
        Place { away: n >= first, at: if n >= first { n - first } else { n } }
    }

    /// The box of tray icon `n` within the screen's window. (One whose drawer has closed: the arrow's.)
    pub(super) fn tray_cell(&self, n: usize) -> Shape {
        let place = self.place_of(n);
        let side = self.side_of();
        let (w, h) = if place.away { (side, side) } else { self.pair((self.px(self.cell()), self.px(self.high()) / self.abreast() as f32)) };
        self.tray_middle(place).map_or_else(|| self.arrow_box(), |(x, y)| Shape { x: x - w / 2.0, y: y - h / 2.0, w, h, r: 0.0 })
    }

    /// Where tray icon `n` is on the screen, for the program it belongs to.
    pub fn tray_box(&self, n: usize) -> RECT {
        let (cell, screen) = (self.tray_cell(n), self.screen.rect);
        let (left, top) = (screen.left + cell.x as i32, screen.top + cell.y as i32);
        RECT { left, top, right: left + cell.w as i32, bottom: top + cell.h as i32 }
    }

    /// What of the drawer is at that point: an icon, or nothing in particular.
    pub(super) fn hit_drawer(&self, x: f32, y: f32) -> Option<Hit> {
        let d = self.tray.at().filter(|d| x >= d.x && x < d.x + d.w && y >= d.y && y < d.y + d.h)?;
        let (side, edge, columns) = (self.side_of(), self.edge_of(), self.columns());
        let link = self.tray.drawer.as_ref().and_then(|d| d.link.as_ref()).map(|link| link.2);
        if link.is_some_and(|at| x >= d.x + at.x && x < d.x + at.x + at.w && y >= d.y + at.y && y < d.y + at.y + at.h) {
            return Some(CUSTOMIZE);
        }
        let (column, row) = (((x - d.x - edge) / side).floor(), ((y - d.y - edge) / side).floor());
        let n = row * columns as f32 + column;
        let on = column >= 0.0 && column < columns as f32 && row >= 0.0 && n < self.tray.signs[1].len() as f32;
        Some(if on { Hit::Tray(self.tray.signs[0].len() + n as usize) } else { Hit::Drawer })
    }

    /// What of the tray is that far into the status pill, along the bar and across it. None: it is past the icons.
    pub(super) fn hit_tray(&self, (along, across): (f32, f32)) -> Option<Hit> {
        match self.tray_slot(along - self.before_tray(), across).checked_sub(self.tray.out as usize) {
            None => Some(Hit::Arrow),
            Some(n) => (n < self.tray.signs[0].len()).then_some(Hit::Tray(n)),
        }
    }

    // ---- A press and its moves. Whoever adds another thing to drag to the bar puts it beside these three.

    /// The button went down there. True if it was on one of the tray's icons, which may be the start of a
    /// drag: then the pointer has to be ours until the button comes up.
    pub fn tray_down(&mut self, x: f32, y: f32) -> bool {
        self.tray.held = None;
        let Some(Hit::Tray(n)) = self.hit(x, y) else { return false };
        let place = self.place_of(n);
        let (Some(sign), Some((mx, my))) = (self.tray.signs[place.away as usize].get(place.at), self.tray_middle(place)) else { return false };
        self.tray.held = Some(Held { key: sign.key.clone(), start: (x, y), grab: (x - mx, y - my), hold: Hold::Down });
        true
    }

    /// The pointer moved. An icon pressed is taken once it has gone some way, and from there on goes along at
    /// once (a spring would lag behind the hand); the others make room where it would land.
    // ponytail: it stays on its monitor: each monitor's windows are its own.
    pub fn tray_move(&mut self, painter: &Painter, x: f32, y: f32) -> Result<Moved> {
        let (far, half) = (self.px(FAR), self.px(HAND) / 2.0);
        let Some(held) = &self.tray.held else { return Ok(Moved::Not) };
        let (hx, hy) = (x - held.grab.0 - half, y - held.grab.1 - half);
        match &held.hold {
            Hold::Spent => Ok(Moved::Goes),
            Hold::Down if (x - held.start.0).hypot(y - held.start.1) < far => Ok(Moved::Not),
            Hold::Down => {
                let Some(from) = self.tray.find(&held.key) else { return Ok(Moved::Not) };
                let icon = &self.tray.signs[from.away as usize][from.at].icon;
                let (side, small) = (2.0 * half, self.px(SMALL));
                let hand = Surface::new(painter, side as u32, side as u32)?;
                let (w, h) = ((icon.w as f32).min(small), (icon.h as f32).min(small));
                hand.paint(|dc| {
                    fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: self.round(ROUND) }, HELD)?;
                    picture(dc, &icon.bgra, (icon.w, icon.h), (((side - w) / 2.0).round(), ((side - h) / 2.0).round()), (w, h))
                })?;
                hand.place(hx, hy)?;
                self.screen.over(hand.visual())?;
                hand.enter(0.0, 0.0)?;
                if let Some(held) = &mut self.tray.held {
                    held.hold = Hold::Drag { from, to: from, hand };
                }
                self.press(None)?;
                self.seat(painter)?;
                Ok(Moved::Taken)
            }
            Hold::Drag { from, to, hand } => {
                hand.place(hx, hy)?;
                let (from, was) = (*from, *to);
                let now = self.tray_over(x, y).unwrap_or(from);
                if now != was {
                    if let Some(Held { hold: Hold::Drag { to, .. }, .. }) = &mut self.tray.held {
                        *to = now;
                    }
                    self.seat(painter)?;
                }
                Ok(Moved::Goes)
            }
        }
    }

    /// The button came up. None: it was no drag, so it is a click. Else what was let go and where, or nothing
    /// if it goes back to where it was (as anywhere that is neither the drawer nor the pill). The next
    /// [`Bar::sign`] takes it there.
    pub fn tray_up(&mut self) -> Option<(String, Option<Stowed>)> {
        let held = self.tray.held.take()?;
        let (from, to, hand) = match held.hold {
            Hold::Down => return None,
            Hold::Spent => return Some((held.key, None)),
            Hold::Drag { from, to, hand } => (from, to, hand),
        };
        let before = self.tray.signs[to.away as usize].iter().filter(|s| s.key != held.key).nth(to.at).map(|s| s.key.clone());
        self.tray.landing = Some((held.key.clone(), hand));
        let dropped = (to != from).then(|| Stowed { key: held.key.clone(), away: to.away, before });
        Some((held.key, dropped))
    }

    /// The button was found up, or the pointer went: what is in the hand goes back.
    pub fn tray_lost(&mut self) {
        if self.tray.let_go() {
            crate::tray_changed();
        }
        self.tray.held = None;
    }

    /// Where the icon in the hand would land with the pointer there: on the pill or in the drawer.
    fn tray_over(&self, x: f32, y: f32) -> Option<Place> {
        let (near, status) = (self.px(NEAR), self.shapes()[3]);
        let ((from, long), (along, deep)) = (self.run(status), self.screen.point((x, y)));
        if deep >= self.screen.lay(status).y - near && along >= from && along < from + long {
            // (The first cell is the arrow's.)
            let n = self.tray_slot(along - from - self.before_tray(), self.pair((x - status.x, y - status.y)).1);
            return Some(Place { away: false, at: n.max(1).min(self.tray.others(false) + 1) - 1 });
        }
        let d = self.tray.at().filter(|d| x >= d.x - near && x < d.x + d.w + near && y >= d.y - near && y < d.y + d.h + near)?;
        let edge = self.edge_of();
        Some(Place { away: true, at: drawer::landing(x - d.x - edge, y - d.y - edge, self.side_of(), self.columns(), self.tray.others(true)) })
    }

    /// Where the arrow, each icon that can be seen, the system's signs and the drawer are: for trials.
    pub(super) fn tray_places(&self) -> Vec<(String, (f32, f32))> {
        let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
        let mut all = vec![("arrow".to_string(), middle(self.arrow_box()))];
        all.extend(self.tray.at().map(|d| ("drawer".to_string(), middle(d))));
        for (away, signs) in [false, true].into_iter().zip(&self.tray.signs) {
            all.extend(signs.iter().enumerate().filter_map(|(at, s)| Some((s.key.clone(), self.tray_middle(Place { away, at })?))));
        }
        all
    }
}
