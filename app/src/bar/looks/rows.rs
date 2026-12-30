//! The apps of a flat bar that don't fit in their room, as Windows 10 has them (docs/WINDOWS10.md): they go to further
//! rows of the same list, one row shows at a time, and two small arrows at its end go from one to another. How many go in a
//! row is `lumbak_core::flat`'s.
//!
//! The tiles, and the marks under them, are on two strips in one window as high as the bar (`compose::View`), row under row:
//! to go to another row is one new target for each strip, and Windows moves them. All that asks where an app is
//! gets its place along the bar, which is the same in every row; which app is at a place goes by the row in sight. (On a
//! bar at a side the rows stand too: each is a column, the next one is at its right, and the strips go sideways.)
use crate::bar::*;
use lumbak_compose::{Roll, View};
use lumbak_core::flat::{self as places, Span};
use lumbak_core::titles::Lane;

/// How long from one row to another, ms: another notch before that takes it on from where it is.
const TURN: i64 = 200;
/// The arrows' glyphs, their size, and how much is seen of the one with nowhere to go.
const SIGNS: [&str; 2] = ["\u{E70E}", "\u{E70D}"];
/// The same of a bar at a side, where the rows are columns, one beside another.
const ASIDE: [&str; 2] = ["\u{E76B}", "\u{E76C}"];
const SIGN: f32 = 8.0;
const DIM: f32 = 0.35;

pub(in crate::bar) struct Rows {
    _view: View,
    /// The marks' strip, and the tiles' over it.
    strips: [Roll; 2],
    /// The arrows, how much of each is seen, and where they are.
    signs: [Surface; 2],
    seen: [f32; 2],
    x: f32,
    /// How many apps there are to be, and of them the small icons there are first where each window has a button; how many go in a row as they are placed now, and the row that shows.
    apps: usize,
    quick: usize,
    each: usize,
    pub sight: usize,
    /// Where each is along its row.
    pub lane: Lane,
    /// What a wheel of small steps has turned towards the next notch.
    part: f32,
}

impl Rows {
    /// On that ground, over what is on it until now.
    pub fn new(painter: &Painter, ground: &Glass, (long, high): (f32, f32), lane: Lane, scale: f32, edge: Edge) -> Result<Rows> {
        let (wide, tall) = edge.pair((long, high));
        let view = View::new(painter, wide, tall)?;
        ground.hold(view.visual())?;
        let signs = if edge.stands() { ASIDE } else { SIGNS };
        let glyph = Text::named(painter, crate::bar::looks::flat::ICONS, (SIGN * scale).round(), 400, WHITE)?;
        let sign = |n: usize| -> Result<Surface> {
            let (w, h) = edge.pair((places::arrows(scale), (high / 2.0).floor()));
            let sign = Surface::new(painter, w as u32, h as u32)?;
            let (gw, gh) = glyph.measure(signs[n])?;
            sign.paint(|dc| glyph.draw(dc, signs[n], ((w - gw) / 2.0).round(), ((h - gh) / 2.0).round(), f32::MAX))?;
            sign.visual().SetOpacity(0.0)?;
            ground.hold(sign.visual())?;
            Ok(sign)
        };
        let strip = || if edge.stands() { view.roll_aside() } else { view.roll() };
        Ok(Rows { strips: [strip()?, strip()?], _view: view, signs: [sign(0)?, sign(1)?], seen: [0.0; 2], x: 0.0, apps: 0, quick: 0, each: 1, sight: 0, lane, part: 0.0 })
    }

    /// Whether that row, the one before the one in sight or the next, is there.
    fn leads(&self, next: bool) -> bool {
        if next { (self.sight + 1) * self.each < self.apps } else { self.sight > 0 }
    }

    pub fn apps(&self) -> (usize, usize) {
        (self.apps, self.quick)
    }

    /// Hold a mark; under every tile.
    pub fn hold_mark(&self, plate: &Plate) -> Result<()> {
        self.strips[0].hold(plate.visual())
    }

    /// And the light that goes over the marks.
    pub fn hold_light(&self, light: &lumbak_compose::Glow) -> Result<()> {
        self.strips[0].hold(light.visual())
    }
}

impl crate::bar::looks::flat::Flat {
    /// That app's row is the one to be in sight, when the bar is laid out again. Whether it was another.
    pub(in crate::bar) fn bring(&mut self, n: usize) -> bool {
        let row = n / self.rows.each;
        std::mem::replace(&mut self.rows.sight, row) != row
    }

    /// For a trial: what shows.
    pub(in crate::bar) fn turned(&self) -> String {
        let r = &self.rows;
        format!("{} to a row; row {} of {}; arrows {:?}", r.each, r.sight + 1, r.apps.div_ceil(r.each).max(1), r.seen)
    }
}

impl Bar {
    /// How many apps go in a row: all, but on a flat bar.
    pub(in crate::bar) fn each(&self) -> usize {
        self.flat.as_ref().map_or(usize::MAX, |f| f.rows.each)
    }

    /// The app in that place of the row in sight.
    pub(in crate::bar) fn in_sight(&self, column: usize) -> Option<usize> {
        let f = self.flat.as_ref()?;
        Some(f.rows.sight * f.rows.each + column).filter(|n| column < f.rows.each && *n < self.shown.len())
    }

    /// The place of the last app of the row in sight, if apps go on after it.
    pub fn last_in_sight(&self) -> Option<usize> {
        self.in_sight(self.each().saturating_sub(1))
    }

    /// Whether that app is in the row in sight.
    pub(in crate::bar) fn sighted(&self, n: usize) -> bool {
        self.flat.as_ref().is_none_or(|f| n / f.rows.each == f.rows.sight)
    }

    /// Whether that arrow has anywhere to go.
    pub(in crate::bar) fn leads(&self, next: bool) -> bool {
        self.flat.as_ref().is_some_and(|f| f.rows.leads(next))
    }

    /// Hold a tile, over the others: in the apps' pill, or on the strip of a flat bar.
    pub(in crate::bar) fn hold_tile(&self, tile: &windows::UI::Composition::SpriteVisual) -> Result<()> {
        match &self.flat {
            Some(f) => f.rows.strips[1].hold(tile),
            None => self.apps.hold(tile),
        }
    }

    /// A tile goes from its place `from` to `to`: along its row on a spring; to another row it leaves where it is and
    /// comes in there. What is left of it, to be binned.
    pub(in crate::bar) fn reseat_tile(&self, tile: &Surface, from: (f32, f32), to: (f32, f32)) -> Result<Option<Surface>> {
        if self.pair(from).1 == self.pair(to).1 {
            tile.slide(to.0, to.1)?;
            return Ok(None);
        }
        let left = tile.twin()?;
        left.place(from.0, from.1)?;
        self.hold_tile(left.visual())?;
        left.leave()?;
        tile.put(to.0, to.1)?;
        tile.enter(0.0, 0.0)?;
        Ok(Some(left))
    }

    /// There are to be so many apps: those there are now take the places they have among so many.
    pub(in crate::bar) fn room_for(&mut self, apps: &[(String, Marks)]) -> Result<()> {
        let titled = self.titled();
        if let Some(f) = &mut self.flat {
            f.rows.apps = apps.len();
            f.rows.quick = if titled { apps.iter().take_while(|app| app.1.count == 0).count() } else { 0 };
        }
        self.lay_rows()
    }

    /// Before a flat bar is laid out: its apps go to the rows there is room for, the row in sight comes, and the arrows
    /// are there or not.
    pub(in crate::bar) fn lay_rows(&mut self) -> Result<()> {
        let Some(f) = &self.flat else { return Ok(()) };
        let (row, was) = (self.row(f), f.rows.lane);
        if f.skin.titled() {
            titles::room(self.screen.input(), row.room, self.screen.scale);
        }
        let Some(f) = &mut self.flat else { return Ok(()) };
        // (The row that has what was first in sight.)
        f.rows.sight = (f.rows.sight * f.rows.each / row.each).min(row.rows - 1);
        (f.rows.each, f.rows.lane) = (row.each, row.lane);
        if was != row.lane {
            self.resettle(was)?;
        }
        // The names over an app go with it, and what is lit is what is under the pointer now.
        if self.peek.as_ref().is_some_and(|p| matches!(p.on, Hit::App(n) if !self.sighted(n))) {
            self.peek_away()?;
        }
        let each = row.each;
        if let Some((Some(Hit::App(n)), down)) = self.flat.as_ref().map(|f| f.lit)
            && !self.sighted(n)
        {
            self.glow(self.in_sight(n % each).map(Hit::App), down)?;
        }
        if matches!(self.flat.as_ref().and_then(|f| f.lit.0), Some(Hit::Turn(next)) if !self.leads(next)) {
            self.glow(None, false)?; // an arrow that got to the end
        }
        let down = self.px(self.high());
        let Some(f) = &mut self.flat else { return Ok(()) };
        let rows = &mut f.rows;
        for strip in rows.strips.iter().filter(|s| s.to() != rows.sight as f32 * down) {
            strip.glide(rows.sight as f32 * down, TURN)?;
        }
        let seen = [false, true].map(|next| if row.rows == 1 { 0.0 } else if rows.leads(next) { 1.0 } else { DIM });
        if row.rows > 1 && row.arrows.x != rows.x {
            // (Out of sight, they come where they are to be.)
            let there = rows.seen != [0.0; 2];
            for (n, sign) in rows.signs.iter().enumerate() {
                let (x, y) = self.screen.edge.pair((row.arrows.x, (n as f32 * down / 2.0).floor()));
                if there { sign.slide(x, y)? } else { sign.put(x, y)? }
            }
            rows.x = row.arrows.x;
        }
        for (n, sign) in rows.signs.iter().enumerate().filter(|(n, _)| rows.seen[*n] != seen[*n]) {
            sign.fade(seen[n])?;
        }
        rows.seen = seen;
        Ok(())
    }

    /// The marks of app `n`, whose tile was at `from`, if it is in another row now: new ones there, not seen until they are
    /// told what to show (`underline`). The old ones go out where they are, to be binned.
    pub(in crate::bar) fn rerow_marks(&mut self, n: usize, from: (f32, f32)) -> Result<Vec<Plate>> {
        let to = self.tile_to(n);
        let Some(f) = self.flat.as_ref().filter(|_| self.pair(from).1 != self.pair(to).1) else { return Ok(Vec::new()) };
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let new = self.marks[n].iter().map(|plate| plate.another(Shape { x: plate.to().x + dx, y: plate.to().y + dy, ..plate.to() })?.hidden()).collect::<Result<Vec<_>>>()?;
        new.iter().try_for_each(|plate| f.rows.hold_mark(plate))?;
        let old = std::mem::replace(&mut self.marks[n], new);
        old.iter().try_for_each(|plate| plate.show(0.0, TURN / 2))?;
        Ok(old)
    }

    /// The apps are in other places of their rows than `was`, or their buttons are as wide as they were not: each goes to its place, with its marks.
    fn resettle(&mut self, was: Lane) -> Result<()> {
        let (carried, down) = (self.carried(), self.px(self.high()));
        let edge = self.screen.edge;
        let before = move |n: usize| edge.pair((was.at(n).x, (n / was.each) as f32 * down));
        let wider = self.flat.as_ref().is_some_and(|f| f.rows.lane.button != was.button);
        let mut gone: Vec<Surface> = Vec::new();
        for (n, tile) in self.tiles.iter().enumerate().filter(|(n, _)| Some(*n) != carried && before(*n) != self.tile_to(*n)) {
            gone.extend(self.reseat_tile(tile, before(n), self.tile_to(n))?);
        }
        let mut old = Vec::new();
        for n in (0..self.marks.len()).filter(|n| wider || before(*n) != self.tile_to(*n)).collect::<Vec<_>>() {
            old.extend(self.rerow_marks(n, before(n))?);
            if let Some((_, marks)) = self.shown.get(n) {
                self.underline(n, *marks)?;
            }
        }
        if !gone.is_empty() || !old.is_empty() {
            self.bin((gone, old));
        }
        Ok(())
    }

    /// So many notches down the rows (up, less than none), one a notch. False if there is one row alone, or the user is at a menu,
    /// has something in the hand that is no app, or a folder open over its place in this one.
    pub(in crate::bar) fn turn_rows(&mut self, notches: f32) -> Result<bool> {
        let busy = self.carrying() && self.carried().is_none() || self.tray.dragging() || self.menu.is_some() || self.folded().is_some();
        let Some(f) = self.flat.as_mut().filter(|f| !busy && f.rows.apps > f.rows.each) else { return Ok(false) };
        let rows = &mut f.rows;
        // (A wheel of small steps adds them up; the other way, it begins again.)
        rows.part = if rows.part * notches < 0.0 { notches } else { rows.part + notches };
        let (whole, last) = (rows.part.trunc(), (rows.apps - 1) / rows.each);
        rows.part -= whole;
        let to = rows.sight.saturating_add_signed(whole as isize).min(last);
        if std::mem::replace(&mut rows.sight, to) != to {
            self.lay()?;
        }
        Ok(true)
    }

    /// Whether that point is on the apps' room on a flat bar: from Start to what is at the right, arrows and all.
    pub fn on_rows(&self, x: f32, y: f32) -> bool {
        let (Some(f), at) = (&self.flat, self.ground()) else { return false };
        let (row, along) = (self.row(f), self.along_at(x, y));
        x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h && along >= row.apps.x && along < row.arrows.end()
    }

    /// For a trial: the middle of that arrow, in px of the bar's window.
    pub fn turn_at(&self, next: bool) -> Option<(f32, f32)> {
        let (at, bar) = (self.span(Hit::Turn(next)).filter(|s: &Span| s.w > 0.0)?, self.ground());
        let ((x, y), (_, high)) = (self.pair((bar.x, bar.y)), self.pair((bar.w, bar.h)));
        Some(self.pair((x + at.x + at.w / 2.0, y + high * if next { 0.75 } else { 0.25 })))
    }

    /// And how many apps fit in one row, with no arrows.
    pub(in crate::bar) fn one_row(&self, f: &crate::bar::looks::flat::Flat) -> usize {
        let (_, quick) = f.rows.apps();
        let row = f.skin.sizes.row(places::Parts { apps: 0, ..self.parts(f) });
        if f.skin.titled() { quick + f.skin.sizes.fits(row.room, quick, self.screen.scale) } else { row.each }
    }
}
