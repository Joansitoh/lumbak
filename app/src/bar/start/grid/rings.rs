//! Blocks of small rings: how full the memory and the disk are, and the battery of each peripheral. A ring is the compositor's and
//! fills on a spring ([`Level`]); beside it two lines, painted again only when they say something else.
use super::*;
use crate::bar::widget::devices::sign;
use crate::bar::widget::{LOW, REST};
use lumbak_compose::{Level, Ring, Swing};
use lumbak_core::devices::Device;
use lumbak_core::load::{self as told, History};
use lumbak_core::settings::Load;

/// How big a ring is and its line, from one row to the next, from it to its words, and the least a ring and its words take.
const SIDE: f32 = 34.0;
const THICK: f32 = 3.0;
const STEP: f32 = 42.0;
const BY: f32 = 10.0;
const LEAST: f32 = 150.0;

/// What one tells.
struct Gauge {
    /// Which it is, whatever it says.
    key: String,
    /// In the ring, if anything is.
    sign: &'static str,
    words: [String; 2],
    /// How much of the ring is full. None: it isn't known, and there is no ring.
    part: Option<f32>,
    low: bool,
}

struct One {
    key: String,
    says: String,
    piece: Piece,
    level: Level,
    ring: Option<(bool, Ring)>,
}

pub(super) struct Gauges {
    pub stand: Stand,
    all: Vec<One>,
}

impl Gauges {
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        Ok(Gauges { stand: Stand::new(painter, wide)?, all: Vec::new() })
    }
}

impl Bar {
    /// The memory, and the disk Windows is on: how much of it is in use, and what is left.
    pub(in crate::bar) fn space_rings(&mut self, painter: &Painter, history: &History) -> Result<()> {
        if !self.has_block(Kind::Space) {
            return Ok(());
        }
        let say = crate::say::<&'static str>;
        let ram = history.last()[Load::Ram as usize].map(|v| Gauge { key: "ram".into(), sign: "\u{E950}", words: [format!("{v}%"), say("Memory", "Memoria").into()], part: Some(v as f32 / 100.0), low: v >= 95 });
        let disk = history.drives.iter().flatten().next().map(|d| Gauge { key: "disk".into(), sign: "\u{EDA2}", words: [told::space(d.free), say("Free", "Libres").into()], part: Some(d.used() as f32 / 100.0), low: d.used() >= 95 });
        self.gauges(painter, Kind::Space, ram.into_iter().chain(disk).collect(), "")
    }

    /// Each peripheral and its battery, those with least first.
    pub(in crate::bar) fn device_rings(&mut self, painter: &Painter, found: &[Device]) -> Result<()> {
        if !self.has_block(Kind::Devices) {
            return Ok(());
        }
        let low = self.chosen.devices_low;
        let told = lumbak_core::devices::told(found, &self.chosen.devices_kinds);
        let all = told.iter().enumerate().map(|(n, d)| {
            let says = match d.battery {
                Some(battery) if d.charging => format!("{battery}% · {}", crate::say("Charging", "Cargando")),
                Some(battery) if d.approx => format!("~{battery}%"),
                Some(battery) => format!("{battery}%"),
                None => crate::say("It doesn't say its battery", "No dice su batería").into(),
            };
            // (Two of the same model are told apart by their place.)
            Gauge { key: format!("{:?} {} {}", d.kind, d.name, told[..n].iter().filter(|o| o.name == d.name).count()), sign: sign(d.kind), words: [d.name.clone(), says], part: d.battery.map(|b| f32::from(b) / 100.0), low: d.is_low(low) }
        });
        self.gauges(painter, Kind::Devices, all.collect(), crate::say("No peripherals", "No hay periféricos"))
    }

    /// The rings of that block are these; with none, `none` in their place.
    fn gauges(&mut self, painter: &Painter, kind: Kind, mut now: Vec<Gauge>, none: &str) -> Result<()> {
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let inside = open.grid.as_mut().and_then(|grid| grid.tiles.iter_mut().find(|t| t.kind == kind)).and_then(|t| t.inside.as_mut());
        let said = inside.map_or(Ok(()), |inside| {
            let Has::Rings(_, rings) = &mut inside.has else { return Ok(()) };
            if now.is_empty() {
                now.push(Gauge { key: String::new(), sign: "", words: [String::new(), none.into()], part: None, low: false });
            }
            let long = self.rings(painter, rings, inside.size, now)?;
            inside.takes(long)
        });
        self.start = Some(open);
        said
    }

    /// Those, in as many columns as there is room for; and how high they are.
    fn rings(&mut self, painter: &Painter, shown: &mut Gauges, (wide, room): (f32, f32), now: Vec<Gauge>) -> Result<f32> {
        let (side, step, by) = (self.px(SIDE), self.px(STEP), self.px(BY));
        let columns = (wide / self.px(LEAST)).floor().clamp(1.0, now.len() as f32);
        let (cell, rows) = ((wide / columns).floor(), (now.len() as f32 / columns).ceil());
        let high = rows * step - (step - side);
        let (top, first) = (((room - high) / 2.0).round().max(0.0), shown.all.is_empty());
        let mut old = std::mem::take(&mut shown.all);
        for (n, gauge) in now.into_iter().enumerate() {
            let (x, y) = (n as f32 % columns * cell, top + (n as f32 / columns).floor() * step);
            let known = old.iter().position(|o| o.key == gauge.key).map(|i| old.swap_remove(i));
            let new = known.is_none();
            let mut one = match known {
                Some(one) => one,
                None => One { key: gauge.key, says: String::new(), piece: shown.stand.piece(cell as u32, side as u32)?, level: Level::new(painter)?, ring: None },
            };
            let says = format!("{}\n{}\n{cell}\n{}", gauge.words[0], gauge.words[1], gauge.part.is_some());
            if one.says != says {
                // (With no ring there is only what is said, from the block's side.)
                let left = if gauge.part.is_some() || !gauge.sign.is_empty() { side + by } else { 0.0 };
                one.piece.surface.resize(cell as u32, side as u32)?;
                one.piece.surface.paint(|dc| {
                    let ((_, th), (_, dh), (gw, gh)) = (self.face.measure("0")?, self.dim.measure("0")?, self.glyph.measure(gauge.sign)?);
                    self.glyph.draw(dc, gauge.sign, ((side - gw) / 2.0).round(), ((side - gh) / 2.0).round(), f32::MAX)?;
                    let y = ((side - th - dh) / 2.0).round();
                    self.face.draw(dc, &gauge.words[0], left, y, cell - left - self.px(4.0))?;
                    self.dim.draw(dc, &gauge.words[1], left, y + th, cell - left - self.px(4.0))
                })?;
                one.says = says;
            }
            match gauge.part {
                Some(part) => {
                    if one.ring.as_ref().is_none_or(|r| r.0 != gauge.low) {
                        let tint = if gauge.low { LOW.into() } else { self.lit(true) };
                        let ring = Ring::new(painter, &one.level, side, THICK * self.screen.scale, tint, REST.into())?;
                        one.piece.surface.visual().Children()?.InsertAtTop(ring.visual())?;
                        if let Some(gone) = one.ring.replace((gauge.low, ring)) {
                            gone.1.leave()?;
                            self.bin(gone);
                        }
                    }
                    one.level.go(part)?;
                }
                None => if let Some(gone) = one.ring.take() {
                    gone.1.leave()?;
                    self.bin(gone);
                },
            }
            if new {
                one.piece.put(x, -y)?;
                if !first {
                    one.piece.surface.enter(0.0, self.px(8.0))?;
                }
            } else {
                one.piece.go(x, -y, Swing::alone())?;
            }
            shown.all.push(one);
        }
        for gone in old {
            gone.piece.surface.leave()?;
            self.bin(gone);
        }
        Ok(high)
    }
}
