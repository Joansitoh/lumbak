//! The foot of Windows 10's notifications panel: the line with its links, the quick actions, four a row, and how bright
//! the screen is. Folded, only the first row shows. It stands on the panel's foot, and what it takes the list gives.
//!
//! All the rows are on one strip, painted once: folding moves it, and what is under them cuts it.
use super::notes::{Below, LINKS, SIDE, WIDE};
use super::*;
use lumbak_compose::{Roll, View, leave, rise};
use lumbak_core::action_center::{COLUMNS, Foot, ROWS, rows, tiles};
use lumbak_core::quick::Tile;
use lumbak_core::settings::Settings;
use std::any::Any;

// Windows 10's: the line and a tile's height, the air between two and under the last, where a tile has its glyph and how
// far from its foot its name ends.
const LINE: f32 = 40.0;
const TILE: f32 = 64.0;
const GAP: f32 = 2.0;
const AIR: f32 = 8.0;
const GLYPH: (f32, f32) = (10.0, 9.0);
const NAME: (f32, f32) = (8.0, 7.0);
/// What the slider has under the tiles, and how far its middle is over the panel's foot; the sun's, and where the slider
/// goes from and to. Tighter than a real one (89, 54, 56 and 83 to 331 in a picture of it), which the owner found too
/// loose: the sun over the tiles' glyphs, the slider to the tiles' right end.
const BRIGHT: f32 = 60.0;
const SLIDER: f32 = 32.0;
const SUN: f32 = 30.0;
const ALONG: (f32, f32) = (58.0, 376.0);
/// The tiles there is room for until the PC says which it has: what the user starts with takes three rows.
const GUESS: usize = 3 * COLUMNS;
/// ms to fold or unfold.
const FOLD: i64 = 160;
const FAST: i64 = 83;

/// A tile, and over it 12 % of white what the pointer adds, to be 20 %.
const REST: Color = Color { A: 31, ..WHITE };
const LIT: Color = Color { A: 23, ..WHITE };

/// A quick action: its ground, the colour over it while it is on, and what is painted on both.
struct Button {
    tile: Tile,
    ground: Plate,
    lit: Plate,
    words: Surface,
}

pub(super) struct Actions {
    scale: f32,
    /// How high the panel is.
    tall: f32,
    glyph: Text,
    name: Text,
    accent: Tint,
    /// The room there may be for all of it, and the strip with the line and the tiles.
    view: View,
    strip: Roll,
    buttons: Vec<Button>,
    /// "Expand" and "Collapse".
    fold: [Surface; 2],
    clear: Surface,
    light: Light,
    /// The sun and the slider, and the place of its screen among the PC's: with none it is out of sight.
    dim: View,
    _sun: Surface,
    slider: Slider,
    bright: Option<usize>,
    /// The screen the panel is on, by Windows' id.
    screen: String,
    /// How it is laid out: the rows that show, unfolded, and with the slider.
    laid: (usize, bool, bool),
    /// Nobody has seen it yet: what it shows is there at once.
    new: bool,
}

/// What a tile has painted on it: the status panel's, but for the names Windows 10 has of its own.
fn says(tile: Tile, wifi: bool) -> (&'static str, &'static str) {
    let (glyph, name) = crate::bar::quick::told(tile);
    (glyph, match tile {
        Tile::Network if wifi => "Wi-Fi",
        Tile::Quiet => crate::say("Focus assist", "Asistente de concentración"),
        Tile::Settings => crate::say("All settings", "Toda la configuración"),
        Tile::Cast => crate::say("Connect", "Conectar"),
        Tile::Snip => crate::say("Screen snip", "Recorte de pantalla"),
        _ => name,
    })
}

impl Actions {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// In the panel `body`, `tall` px high, on the monitor `screen` (by Windows' id). `colours`: of what is on, and of the links.
    pub fn new(painter: &Painter, scale: f32, (accent, link): (Tint, Color), body: &Rise, tall: f32, screen: String) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let laid = (rows(GUESS, unfolded()), unfolded(), false);
        let most = foot(scale, true).high(ROWS);
        let view = View::new(painter, px(WIDE), most)?;
        view.place(0.0, tall - most)?;
        body.hold(view.visual())?;
        let (strip, light) = (view.roll()?, Light::new(painter, LIT)?);
        light.plates.iter().try_for_each(|plate| strip.hold(plate.visual()))?;
        let link = Text::plain(painter, px(12.0), 400, link)?;
        let word = |what: &str, x: &dyn Fn(f32) -> f32| -> Result<Surface> {
            let on = words(painter, &link, what)?;
            let (w, h) = (on.size().0 as f32, on.size().1 as f32);
            on.place(x(w), (px(LINE) - h) / 2.0)?;
            on.visual().SetOpacity(0.0)?;
            strip.hold(on.visual())?;
            Ok(on)
        };
        let fold = [word(crate::say("Expand", "Expandir"), &|_| px(SIDE))?, word(crate::say("Collapse", "Contraer"), &|_| px(SIDE))?];
        fold[laid.1 as usize].visual().SetOpacity(1.0)?;
        let clear = word(crate::say("Clear all notifications", "Borrar todas las notificaciones"), &|w| px(LINKS) - w)?;

        let dim = View::new(painter, px(WIDE), tall)?;
        dim.visual().SetOpacity(0.0)?;
        body.hold(dim.visual())?;
        let sun = words(painter, &Text::plain_glyphs(painter, px(20.0), WHITE)?, "\u{E706}")?;
        sun.place(px(SUN) - sun.size().0 as f32 / 2.0, tall - px(SLIDER) - sun.size().1 as f32 / 2.0)?;
        let slider = Slider::new(painter, scale, accent, px(ALONG.0), px(ALONG.1 - ALONG.0), tall - px(SLIDER))?;
        let on = dim.visual().Children()?;
        on.InsertAtTop(sun.visual())?;
        slider.plates().try_for_each(|plate| on.InsertAtTop(plate.visual()))?;

        let actions = Actions { scale, tall, glyph: Text::plain_glyphs(painter, px(16.0), WHITE)?, name: Text::plain(painter, px(11.0), 400, WHITE)?, accent, view, strip, buttons: Vec::new(), fold, clear, light, dim, _sun: sun, slider, bright: None, screen, laid, new: true };
        actions.settle()?;
        Ok(actions)
    }

    fn foot(&self) -> Foot {
        foot(self.scale, self.laid.2)
    }

    /// The room it takes of the panel, now or when it has moved.
    pub fn high(&self) -> f32 {
        self.foot().high(self.laid.0)
    }

    /// The least it can take.
    pub fn least(scale: f32) -> f32 {
        foot(scale, false).high(1)
    }

    /// ms for what makes room for it to do it in.
    pub fn takes(&self) -> i64 {
        if self.new { 0 } else { FOLD }
    }

    /// The strip and what cuts it go where they are to be.
    fn settle(&self) -> Result<()> {
        let (under, down) = (self.foot().under, self.high() - foot(self.scale, true).high(ROWS));
        self.view.cut(under, self.takes())?;
        if self.new { self.strip.put(down) } else { self.strip.glide(down, FOLD) }
    }

    /// There are notifications to clear, or none.
    pub fn clears(&self, some: bool, new: bool) -> Result<()> {
        let seen = if some { 1.0 } else { 0.0 };
        if new { self.clear.visual().SetOpacity(seen) } else { self.clear.fade(seen) }
    }

    /// Where a tile is on the strip.
    fn cell(&self, n: usize) -> Shape {
        let (foot, gap) = (self.foot(), self.px(GAP));
        let from = |column: usize| ((self.px(WIDE - 2.0 * SIDE) + gap) / COLUMNS as f32 * column as f32).round();
        let (row, column) = (n / COLUMNS, n % COLUMNS);
        Shape { x: self.px(SIDE) + from(column), y: foot.line + foot.row(row), w: from(column + 1) - from(column) - gap, h: foot.tile, r: 0.0 }
    }

    /// The PC is like this. `held`: the pointer has the slider, which is already where that is. What went, to be kept
    /// until it has gone.
    fn show(&mut self, painter: &Painter, q: &Quick, chosen: &Settings, held: bool) -> Result<Vec<Button>> {
        let mut gone = Vec::new();
        // (Until the PC has been read once nobody knows which there are: their room is kept.)
        if q.known {
            let there = tiles(&q.state, &chosen.quick_wide, &chosen.quick_small);
            if !self.buttons.iter().map(|b| b.tile).eq(there.iter().copied()) {
                for old in &self.buttons {
                    old.words.leave()?;
                    old.ground.show(0.0, FAST)?;
                    old.lit.show(0.0, FAST)?;
                }
                let new = there.into_iter().enumerate().map(|(n, tile)| self.button(painter, n, tile, q.state.wifi.is_some())).collect::<Result<_>>()?;
                gone = std::mem::replace(&mut self.buttons, new);
            }
            for button in &self.buttons {
                button.lit.show(if q.state.on(button.tile) == Some(true) { 1.0 } else { 0.0 }, if self.new { 1 } else { FAST })?;
            }
        }
        // The slider is of the screen the panel is on, or of whichever takes it.
        let was = self.bright;
        self.bright = q.screens.iter().position(|s| s.0 == self.screen).or((!q.screens.is_empty()).then_some(0));
        if let Some(n) = self.bright.filter(|_| !held) {
            self.slider.slide(f32::from(q.screens[n].2) / 100.0, was.is_none())?;
        }
        match (was, self.bright) {
            (None, Some(_)) if self.new => self.dim.visual().SetOpacity(1.0)?,
            (None, Some(_)) => rise(self.dim.visual(), self.px(AIR))?,
            (Some(_), None) => leave(self.dim.visual())?,
            _ => {}
        }
        let laid = (rows(if self.buttons.is_empty() { GUESS } else { self.buttons.len() }, unfolded()), unfolded(), self.bright.is_some());
        let before = std::mem::replace(&mut self.laid, laid);
        if before.1 != laid.1 {
            self.fold[laid.1 as usize].fade(1.0)?;
            self.fold[before.1 as usize].fade(0.0)?;
        }
        if before != laid {
            self.settle()?;
        }
        Ok(gone)
    }

    /// It has been laid out, and is seen from now on.
    pub fn seen(&mut self) {
        self.new = false;
    }

    fn button(&self, painter: &Painter, n: usize, tile: Tile, wifi: bool) -> Result<Button> {
        let (at, (glyph, name)) = (self.cell(n), says(tile, wifi));
        let (ground, lit) = (Plate::new(painter, at, REST)?.hidden()?, Plate::new(painter, at, self.accent)?.hidden()?);
        // (Under the pointer's light, and that under the words.)
        let all = self.strip.visual().Children()?;
        all.InsertAtBottom(lit.visual())?;
        all.InsertAtBottom(ground.visual())?;
        let words = Surface::new(painter, at.w as u32, at.h as u32)?;
        let (x, room) = (self.px(NAME.0), at.w - self.px(12.0));
        let high = self.name.high(name, room, 2)?;
        words.paint(|dc| {
            self.glyph.draw(dc, glyph, self.px(GLYPH.0), self.px(GLYPH.1), f32::MAX)?;
            self.name.write(dc, name, (x, (at.h - self.px(NAME.1) - high).round()), room, 2)
        })?;
        words.place(at.x, at.y)?;
        all.InsertAtTop(words.visual())?;
        ground.show(1.0, if self.new { 1 } else { FAST })?;
        if !self.new {
            words.enter(0.0, 0.0)?;
        }
        Ok(Button { tile, ground, lit, words })
    }

    /// How far down the panel the strip starts.
    fn top(&self) -> f32 {
        self.tall - self.high()
    }

    /// What can be clicked, and where in the panel, when it has moved. `some`: there are notifications to clear.
    pub fn spots(&self, some: bool) -> Vec<(Shape, Spot)> {
        let (top, middle) = (self.top(), self.px(LINE / 2.0));
        let fold = around(&self.fold[self.laid.1 as usize], self.px(SIDE), middle, self.scale);
        let shown = self.laid.0 * COLUMNS;
        let mut spots: Vec<(Shape, Spot)> = self.buttons.iter().take(shown).enumerate().map(|(n, b)| (self.cell(n), Spot::Tile(b.tile))).collect();
        // (With one row there is nothing to unfold.)
        if self.buttons.len() > COLUMNS {
            spots.push((fold, Spot::Fold));
        }
        if some {
            spots.push((around(&self.clear, self.px(LINKS) - self.clear.size().0 as f32, middle, self.scale), Spot::Clear));
        }
        spots.iter_mut().for_each(|(at, _)| at.y += top);
        spots.extend(self.bright.map(|n| (self.slider.answers(), Spot::Bright(n))));
        spots
    }

    /// The slider, if there is one.
    pub fn slider(&self) -> Option<&Slider> {
        self.bright.map(|_| &self.slider)
    }

    /// The pointer is there. (The slider shows by itself that it follows it.)
    pub fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        let top = self.top();
        let mine = |spot: &Spot| matches!(spot, Spot::Fold | Spot::Clear | Spot::Tile(_));
        self.light.go(on.filter(|(_, spot)| mine(spot)).map(|(at, _)| Shape { y: at.y - top, ..at }))
    }
}

impl Below for Actions {
    fn high(&self) -> f32 {
        self.high()
    }

    fn takes(&self) -> i64 {
        self.takes()
    }

    fn clears(&self, some: bool, new: bool) -> Result<()> {
        self.clears(some, new)
    }

    fn show(&mut self, painter: &Painter, q: &Quick, chosen: &Settings, held: bool) -> Result<Option<Box<dyn Any>>> {
        let gone = self.show(painter, q, chosen, held)?;
        Ok((!gone.is_empty()).then(|| Box::new(gone) as _))
    }

    fn seen(&mut self) {
        self.seen();
    }

    fn spots(&self, some: bool) -> Vec<(Shape, Spot)> {
        self.spots(some)
    }

    fn bar(&self) -> Option<Shape> {
        self.slider().map(Slider::bar)
    }

    fn slide(&self, part: f32, at_once: bool) -> Result<()> {
        self.slider().map_or(Ok(()), |slider| slider.slide(part, at_once))
    }

    fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        self.point(on)
    }
}

/// All the rows show, not only the first.
fn unfolded() -> bool {
    UNFOLDED.load(Relaxed)
}

fn foot(scale: f32, bright: bool) -> Foot {
    let px = |v: f32| (v * scale).round();
    Foot { line: px(LINE), tile: px(TILE), gap: px(GAP), under: px(if bright { BRIGHT } else { AIR }) }
}
