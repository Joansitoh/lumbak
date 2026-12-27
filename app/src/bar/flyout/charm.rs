//! The foot of Windows 8.1's pane (docs/WINDOWS81.md, section 3): six tiles, three a row, each a sign over its name, and
//! the way to Windows' settings under them. Over the volume's, the brightness' and the power's comes a white box with its
//! slider or its choices, made when it is asked for and dropped when it has gone; a click anywhere else puts it away.
use super::notes::{Below, SIDE};
use super::volume81::{LIT as SHADE, TRACK};
use super::white::Tall;
use super::*;
use lumbak_compose::{View, leave, rise};
use lumbak_core::charm::{Does, Foot, One};
use lumbak_core::quick::{Place, Tile};
use lumbak_core::settings::Settings;
use std::any::Any;

pub const WIDE: f32 = 345.0;
/// The band at the top, with the title: as high as the other panes of 8.1 have it.
pub const TOP: f32 = 72.0;
/// A tile, between two, what is over them, and the line under them with the link.
const TILE: f32 = 88.0;
const GAP: f32 = 2.0;
const OVER: f32 = 12.0;
const UNDER: f32 = 48.0;
/// The middle of a tile's sign, and of its name.
const SIGN: f32 = 34.0;
const NAME: f32 = 68.0;
/// The box of a slider: how wide, the middle of its number, where the slider goes from and to, and what is under it; the
/// volume's has the speaker there.
const BOX: f32 = 69.0;
const NUMBER: f32 = 20.0;
const LINE: (f32, f32) = (36.0, 151.0);
const LEFT: f32 = 14.0;
const SPEAKER: f32 = 44.0;
/// The power's: a row, what is over the first and under the last, and how wide.
const ROW: f32 = 36.0;
const ENDS: f32 = 4.0;
const WAYS: f32 = 150.0;
/// How far up a box comes.
const RISES: f32 = 8.0;

const LIT: Color = Color { A: 26, ..WHITE };
/// What the PC hasn't.
const ASLEEP: Color = Color { A: 110, ..WHITE };

/// A tile, as it is painted: awake or not, its sign and its name.
type Says = (bool, String, String);

/// What stands over a tile.
struct Pop {
    of: One,
    at: Shape,
    /// The slider and its number.
    line: Option<(Tall, Digits)>,
    light: Light,
    speaker: Option<Said<char>>,
    /// Where they are in the pane.
    spots: Vec<(Shape, Spot)>,
    _still: (Plate, Vec<Surface>),
    view: View,
}

pub(super) struct Charm {
    scale: f32,
    /// Where the foot starts, down the pane.
    top: f32,
    tall: f32,
    /// The white box's ground, its words and the accent on it.
    colours: [Color; 3],
    glyph: Text,
    name: Text,
    tiles: Vec<Said<Says>>,
    /// The volume's name is its number.
    count: Digits,
    clear: Surface,
    settings: Surface,
    light: Light,
    /// What each does now, by its place, and of which screen the brightness is.
    does: [Option<Does>; 6],
    bright: Option<usize>,
    screen: String,
    /// What is to stand over its tile, and what does.
    wants: Option<One>,
    pop: Option<Pop>,
    /// All of the pane, over the list too, for that.
    front: View,
    new: bool,
}

fn shape(at: Place) -> Shape {
    Shape { x: at.x, y: at.y, w: at.w, h: at.h, r: 0.0 }
}

fn foot(scale: f32) -> Foot {
    let px = |v: f32| (v * scale).round();
    Foot { wide: px(WIDE), side: px(SIDE), tile: px(TILE), gap: px(GAP), over: px(OVER), under: px(UNDER) }
}

/// How high the foot is.
pub fn high(scale: f32) -> f32 {
    foot(scale).high()
}

impl Charm {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// In the pane `body`, `tall` px high, on the monitor `screen` (by Windows' id). `colours`: a white box's ground, its
    /// words, and the accent on it.
    pub fn new(painter: &Painter, scale: f32, colours: [Color; 3], body: &Rise, tall: f32, screen: String) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let (light, name) = (Light::new(painter, LIT)?, Text::plain(painter, px(12.0), 400, WHITE)?);
        light.plates.iter().try_for_each(|plate| body.hold(plate.visual()))?;
        let link = |what: &str, x: &dyn Fn(f32) -> f32, middle: f32| -> Result<Surface> {
            let on = words(painter, &name, what)?;
            on.place(x(on.size().0 as f32), middle - (on.size().1 as f32 / 2.0).round())?;
            body.hold(on.visual())?;
            Ok(on)
        };
        let clear = link(crate::say("Clear all", "Borrar todo"), &|w| px(WIDE - SIDE) - w, px(TOP / 2.0))?;
        clear.visual().SetOpacity(0.0)?;
        let settings = link(crate::say("Change PC settings", "Cambiar configuración de PC"), &|w| ((px(WIDE) - w) / 2.0).round(), tall - px(UNDER / 2.0))?;
        let count = Digits::new(painter, &name, "0123456789", 3)?;
        body.hold(count.visual())?;
        let tiles = One::ALL
            .iter()
            .map(|_| {
                let on = Surface::new(painter, foot(scale).cell(0).w as u32, px(TILE) as u32)?;
                body.hold(on.visual())?;
                Ok(Said { says: Says::default(), on })
            })
            .collect::<Result<_>>()?;
        let front = View::new(painter, px(WIDE), tall)?;
        body.hold(front.visual())?;
        Ok(Charm { scale, top: tall - high(scale), tall, colours, glyph: Text::plain_glyphs(painter, px(28.0), WHITE)?, name, tiles, count, clear, settings, light, does: [None; 6], bright: None, screen, wants: None, pop: None, front, new: true })
    }

    fn cell(&self, n: usize) -> Shape {
        let at = shape(foot(self.scale).cell(n));
        Shape { y: at.y + self.top, ..at }
    }

    /// What a tile says, awake or not.
    fn says(&self, one: One, q: &Quick) -> (String, String) {
        let (sign, name) = match one {
            One::Network if q.network.name.is_empty() => return (lumbak_platform::status::network_glyph(q.network).into(), crate::say("Offline", "Sin conexión").into()),
            One::Network => return (lumbak_platform::status::network_glyph(q.network).into(), q.network.name.clone()),
            One::Volume => return q.sound.map_or(("\u{E74F}".into(), crate::say("Unavailable", "No disponible").into()), |(sign, _)| (sign.into(), String::new())),
            One::Bright if q.known && self.bright.is_none() => ("\u{E706}", crate::say("Unavailable", "No disponible")),
            One::Bright => ("\u{E706}", crate::say("Brightness", "Brillo")),
            One::Notes if q.state.quiet == Some(true) => ("\u{E708}", crate::say("Do not disturb", "No molestar")),
            One::Notes => ("\u{EA8F}", crate::say("Notifications", "Notificaciones")),
            One::Power => ("\u{E7E8}", crate::say("Power", "Iniciar/Apagar")),
            One::Keyboard => ("\u{E765}", crate::say("Keyboard", "Teclado")),
        };
        (sign.into(), name.into())
    }

    /// That tile says that from now on. What it said is given back, to be kept until it has gone.
    fn say(&mut self, painter: &Painter, n: usize, says: Says) -> Result<Option<Surface>> {
        if self.tiles[n].says == says {
            return Ok(None);
        }
        let (at, (awake, sign, name)) = (self.cell(n), &says);
        let on = Surface::new(painter, at.w as u32, at.h as u32)?;
        let ink = if *awake { WHITE } else { ASLEEP };
        let (glyph, pen) = (self.glyph.tinted(ink), self.name.tinted(ink));
        let ((gw, gh), (w, h), side) = (glyph.measure(sign)?, pen.measure(name)?, self.px(6.0));
        on.paint(|dc| {
            glyph.draw(dc, sign, ((at.w - gw) / 2.0).round(), self.px(SIGN) - (gh / 2.0).round(), f32::MAX)?;
            pen.draw(dc, name, ((at.w - w) / 2.0).round().max(side), self.px(NAME) - (h / 2.0).round(), at.w - 2.0 * side)
        })?;
        on.place(at.x, at.y)?;
        // (Under what stands over a tile.)
        let was = &self.tiles[n].on;
        was.visual().Parent()?.Children()?.InsertAbove(on.visual(), was.visual())?;
        change(&mut self.tiles[n], says, on, self.new).map(Some)
    }

    /// The number under the speaker, in the middle of its tile.
    fn number(&self, part: f32) -> Result<()> {
        let (at, said) = (self.cell(1), format!("{:.0}", part * 100.0));
        self.count.show(&said)?;
        self.count.place(at.x + ((at.w - self.count.wide(&said)) / 2.0).round(), at.y + self.px(NAME) - (self.count.high() / 2.0).round())
    }

    fn pop(&self, painter: &Painter, of: One) -> Result<Pop> {
        let ([ground, ink, accent], px) = (self.colours, |v: f32| self.px(v));
        let ways = [
            (crate::say("Lock", "Bloquear"), Spot::Lock),
            (crate::say("Sleep", "Suspender"), Spot::Leave(0)),
            (crate::say("Shut down", "Apagar"), Spot::Leave(2)),
            (crate::say("Restart", "Reiniciar"), Spot::Leave(1)),
        ];
        let size = match of {
            One::Power => (px(WAYS), 2.0 * px(ENDS) + px(ROW) * ways.len() as f32),
            One::Volume => (px(BOX), px(LINE.1 + SPEAKER)),
            _ => (px(BOX), px(LINE.1 + LEFT)),
        };
        let n = One::ALL.iter().position(|one| *one == of).unwrap_or_default();
        let at = shape(foot(self.scale).over(n, size));
        // (On a screen too low for it, over its own tile.)
        let at = Shape { y: (at.y + self.top).max(0.0), ..at };
        let view = View::new(painter, at.w, at.h)?;
        view.place(at.x, at.y)?;
        self.front.visual().Children()?.InsertAtTop(view.visual())?;
        let on = view.visual().Children()?;
        let whole = Plate::new(painter, Shape { x: 0.0, y: 0.0, ..at }, ground)?;
        whole.edge(px(1.0).max(1.0), accent)?;
        on.InsertAtTop(whole.visual())?;
        let light = Light::new(painter, SHADE)?;
        light.plates.iter().try_for_each(|plate| on.InsertAtTop(plate.visual()))?;
        let (mut spots, mut still, mut line, mut speaker) = (Vec::new(), Vec::new(), None, None);
        if of == One::Power {
            let pen = Text::plain(painter, px(14.0), 400, ink)?;
            for (n, (what, spot)) in ways.into_iter().enumerate() {
                let (word, y) = (words(painter, &pen, what)?, px(ENDS) + px(ROW) * n as f32);
                word.place(px(16.0), y + ((px(ROW) - word.size().1 as f32) / 2.0).round())?;
                on.InsertAtTop(word.visual())?;
                still.push(word);
                spots.push((Shape { x: px(1.0), y, w: at.w - 2.0 * px(1.0), h: px(ROW), r: 0.0 }, spot));
            }
        } else {
            let slider = Tall::new(painter, self.scale, [TRACK, accent], ((at.w / 2.0).round(), px(LINE.0)), px(LINE.1 - LINE.0))?;
            let count = Digits::new(painter, &Text::plain(painter, px(12.0), 400, ink)?, "0123456789", 3)?;
            on.InsertAtTop(slider.track.visual())?;
            on.InsertAtTop(slider.knob.visual())?;
            on.InsertAtTop(count.visual())?;
            spots.push((slider.answers(), if of == One::Volume { Spot::Volume } else { Spot::Bright(self.bright.unwrap_or_default()) }));
            if of == One::Volume {
                let side = px(36.0);
                spots.push((Shape { x: ((at.w - side) / 2.0).round(), y: px(LINE.1 + SPEAKER / 2.0) - side / 2.0, w: side, h: side, r: 0.0 }, Spot::Mute));
                speaker = Some(Said { says: ' ', on: Surface::new(painter, 1, 1)? });
            }
            line = Some((slider, count));
        }
        spots.iter_mut().for_each(|(spot, _)| (spot.x, spot.y) = (spot.x + at.x, spot.y + at.y));
        rise(view.visual(), px(RISES))?;
        Ok(Pop { of, at, line, light, speaker, spots, _still: (whole, still), view })
    }

    /// Its slider and number show `part`, 0 to 1.
    fn show_part(&self, part: f32, at_once: bool) -> Result<()> {
        let Some(Pop { line: Some((slider, count)), at, .. }) = &self.pop else { return Ok(()) };
        slider.slide(part, at_once)?;
        let said = format!("{:.0}", part * 100.0);
        count.show(&said)?;
        count.place(((at.w - count.wide(&said)) / 2.0).round(), self.px(NUMBER) - (count.high() / 2.0).round())
    }

    /// The speaker in the volume's box says how it is.
    fn speaks(&mut self, painter: &Painter, sign: char) -> Result<Option<Surface>> {
        let (ink, side) = (self.colours[1], self.px(36.0));
        let Some(Pop { speaker: Some(speaker), view, at, .. }) = &mut self.pop else { return Ok(None) };
        if speaker.says == sign {
            return Ok(None);
        }
        let (on, pen, mut one) = (Surface::new(painter, side as u32, side as u32)?, Text::plain_glyphs(painter, (16.0 * self.scale).round(), ink)?, [0; 4]);
        let what = &*sign.encode_utf8(&mut one);
        let (w, h) = pen.measure(what)?;
        on.paint(|dc| pen.draw(dc, what, ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX))?;
        on.place(((at.w - side) / 2.0).round(), ((LINE.1 + SPEAKER / 2.0) * self.scale).round() - side / 2.0)?;
        view.visual().Children()?.InsertAtTop(on.visual())?;
        let new = speaker.says == ' ';
        change(speaker, sign, on, new).map(Some)
    }
}

impl Below for Charm {
    fn high(&self) -> f32 {
        high(self.scale)
    }

    fn takes(&self) -> i64 {
        0
    }

    fn clears(&self, some: bool, new: bool) -> Result<()> {
        let seen = if some { 1.0 } else { 0.0 };
        if new { self.clear.visual().SetOpacity(seen) } else { self.clear.fade(seen) }
    }

    fn show(&mut self, painter: &Painter, q: &Quick, _: &Settings, held: bool) -> Result<Option<Box<dyn Any>>> {
        let mut gone: Vec<Box<dyn Any>> = Vec::new();
        // The brightness is of the screen the pane is on, or of whichever takes it.
        self.bright = q.screens.iter().position(|s| s.0 == self.screen).or((!q.screens.is_empty()).then_some(0));
        self.does = One::ALL.map(|one| one.does(&q.state, self.bright.is_some()));
        for (n, one) in One::ALL.into_iter().enumerate() {
            let (sign, name) = self.says(one, q);
            // (Until the PC has been read once nobody knows that it hasn't.)
            let awake = self.does[n].is_some() || !q.known && one == One::Bright;
            gone.extend(self.say(painter, n, (awake, sign, name))?.map(|old| Box::new(old) as _));
        }
        self.count.visual().SetOpacity(if q.sound.is_some() { 1.0 } else { 0.0 })?;
        let on = |one: One| One::ALL.iter().position(|o| *o == one).and_then(|n| self.does[n]) == Some(Does::Over);
        self.wants = self.wants.filter(|one| on(*one));
        let new = self.wants != self.pop.as_ref().map(|pop| pop.of);
        if new {
            if let Some(old) = self.pop.take() {
                leave(old.view.visual())?;
                gone.push(Box::new(old));
            }
            self.pop = self.wants.map(|of| self.pop(painter, of)).transpose()?;
        }
        if let Some((sign, level)) = q.sound {
            if !held {
                self.number(f32::from(level) / 100.0)?;
            }
            gone.extend(self.speaks(painter, sign)?.map(|old| Box::new(old) as _));
        }
        let level = match self.wants {
            Some(One::Volume) => q.sound.map(|(_, level)| level),
            Some(One::Bright) => self.bright.map(|n| q.screens[n].2),
            _ => None,
        };
        if let Some(level) = level.filter(|_| !held) {
            self.show_part(f32::from(level) / 100.0, new)?;
        }
        Ok((!gone.is_empty()).then(|| Box::new(gone) as _))
    }

    fn seen(&mut self) {
        self.new = false;
    }

    fn spots(&self, some: bool) -> Vec<(Shape, Spot)> {
        let mut spots = Vec::new();
        if let Some(pop) = &self.pop {
            spots.extend(&pop.spots);
            spots.push((pop.at, Spot::Ground));
        }
        for (n, (one, does)) in One::ALL.into_iter().zip(self.does).enumerate() {
            let spot = match does {
                Some(Does::Over) => Spot::Over(one),
                Some(Does::As(tile)) => Spot::Tile(tile),
                Some(Does::Open(at)) => Spot::Go(at),
                None => continue,
            };
            spots.push((self.cell(n), spot));
        }
        let (w, middle) = (self.settings.size().0 as f32, self.tall - self.px(UNDER / 2.0));
        spots.extend(Tile::Settings.page().map(|page| (around(&self.settings, ((self.px(WIDE) - w) / 2.0).round(), middle, self.scale), Spot::Go(page))));
        if let Some(pop) = &self.pop {
            // (Anywhere else puts it away, and does nothing more.)
            spots.push((Shape { x: 0.0, y: 0.0, w: self.px(WIDE), h: self.tall, r: 0.0 }, Spot::Over(pop.of)));
        } else if some {
            spots.push((around(&self.clear, self.px(WIDE - SIDE) - self.clear.size().0 as f32, self.px(TOP / 2.0), self.scale), Spot::Clear));
        }
        spots
    }

    fn bar(&self) -> Option<Shape> {
        let pop = self.pop.as_ref()?;
        let bar = pop.line.as_ref()?.0.bar();
        Some(Shape { x: pop.at.x + bar.x, y: pop.at.y + bar.y, ..bar })
    }

    fn slide(&self, part: f32, at_once: bool) -> Result<()> {
        if self.wants == Some(One::Volume) {
            self.number(part)?;
        }
        self.show_part(part, at_once)
    }

    fn point(&mut self, on: Option<(Shape, Spot)>) -> Result<()> {
        // (A slider shows by itself that it follows the pointer; and what only puts a box away isn't lit.)
        let on = on.filter(|(at, spot)| !matches!(spot, Spot::Volume | Spot::Bright(_) | Spot::Ground) && at.h < self.tall);
        let own = self.pop.as_ref().map(|pop| (pop.at, on.filter(|on| pop.spots.contains(on))));
        if let (Some(pop), Some((of, own))) = (&mut self.pop, own) {
            pop.light.go(own.map(|(at, _)| Shape { x: at.x - of.x, y: at.y - of.y, ..at }))?;
        }
        let mine = |(at, spot): &(Shape, Spot)| matches!(spot, Spot::Over(_) | Spot::Tile(_) | Spot::Go(_) | Spot::Clear) && at.h < self.tall;
        self.light.go(on.filter(mine).map(|(at, _)| at))
    }

    fn over(&mut self, one: One) {
        self.wants = if self.wants == Some(one) { None } else { Some(one) };
    }
}
