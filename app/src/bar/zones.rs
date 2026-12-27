//! The three places an app can be taken to while the bar is loose (`arrange.rs`): with one in the hand each is marked, the one it
//! is in now more than the others, and one that has no apps yet says its name where they would be. They are plates over the bar:
//! nothing is painted but the names, once.
use super::sections::pill_of;
use super::*;
use lumbak_core::sections::Section;

/// How long one is that has no apps, across the screen and at a side; and how far out of its pill the mark of one that has is.
const EMPTY: (f32, f32) = (132.0, 84.0);
const AROUND: f32 = 4.0;
/// How much is seen of those the app isn't in.
const OTHER: f32 = 0.45;

pub(super) struct Zone {
    plate: Plate,
    name: Surface,
    empty: bool,
}

#[cfg(test)]
impl Zone {
    pub(super) fn at(&self) -> Shape {
        self.plate.to()
    }
}

impl Bar {
    /// From where and how long is the mark of each that has no apps: towards the others, and in the room there is, but as long
    /// as an app's place even where there is none.
    pub(super) fn empty_zones(&self) -> [Option<(f32, f32)>; 3] {
        let runs = self.runs();
        let most = self.px(if self.stands() { EMPTY.1 } else { EMPTY.0 });
        let within = |room: f32| most.min(room - 2.0 * self.px(AROUND)).max(self.step()).round();
        let (left, right) = (within(runs[1].0 - runs[0].0), within(runs[2].0 - runs[1].0 - runs[1].1));
        let zones = [(runs[0].0, left), (runs[1].0 - (most / 2.0).round(), most), (runs[2].0 - right, right)];
        std::array::from_fn(|n| Some(zones[n]).filter(|_| runs[n].1 == 0.0))
    }

    /// Where each is, and whether it has no apps.
    fn zone_places(&self) -> [(Shape, bool); 3] {
        let row = self.shapes();
        // (One bar goes from edge to edge: the marks are inside it.)
        let across = if self.base.is_some() { -self.px(3.0) } else { self.px(AROUND) };
        let zones = self.empty_zones();
        Section::ALL.map(|section| {
            let pill = row[pill_of(section)];
            let (from, long) = self.run(pill);
            let empty = zones[section as usize];
            let (from, long) = empty.unwrap_or((from - self.px(AROUND), long + 2.0 * self.px(AROUND)));
            let at = self.screen.lay(self.with_run(pill, (from, long)));
            let at = Shape { y: at.y - across, h: at.h + 2.0 * across, ..at };
            (self.screen.turn(Shape { r: self.corner(at.h / 2.0), ..at }), empty.is_some())
        })
    }

    /// They are there while an app is in the hand on the loose bar, and at no other time. (Told after everything that a drag
    /// does.)
    pub fn zones(&mut self, painter: &Painter) -> Result<()> {
        let Some(n) = self.carried().filter(|_| self.open == Some(Panel::Arrange)) else { return self.zones_away() };
        let (places, now) = (self.zone_places(), self.section_of(n));
        let new = self.parted.zones.is_none();
        if new {
            let names = if self.stands() {
                [crate::say("Top", "Arriba"), crate::say("Middle", "Centro"), crate::say("Bottom", "Abajo")]
            } else {
                [crate::say("Left side", "Izquierda"), crate::say("Middle", "Centro"), crate::say("Right side", "Derecha")]
            };
            let (tint, edge) = (Tint::Live(self.shade(false), 40), self.lit(false));
            let zone = |(name, (at, empty)): (&str, (Shape, bool))| -> Result<Zone> {
                let plate = Plate::new(painter, at, tint)?.hidden()?;
                plate.edge_of(painter, self.px(1.0).max(1.0), edge)?;
                let (w, h) = self.dim.measure(name)?;
                let empty = empty && w <= at.w;
                let word = Surface::new(painter, w.ceil() as u32 + 2, h.ceil() as u32)?;
                word.paint(|dc| self.face.draw(dc, name, 0.0, 0.0, f32::MAX))?;
                word.visual().SetOpacity(if empty { 1.0 } else { 0.0 })?;
                plate.visual().Children()?.InsertAtTop(word.visual())?;
                self.screen.over(plate.visual())?;
                Ok(Zone { plate, name: word, empty })
            };
            let [a, b, c] = std::array::from_fn(|i| zone((names[i], places[i])));
            self.parted.zones = Some([a?, b?, c?]);
        }
        for ((zone, (at, empty)), section) in self.parted.zones.iter_mut().flatten().zip(places).zip(Section::ALL) {
            if zone.plate.to() != at {
                zone.plate.go(at)?;
            }
            let (w, h) = zone.name.size();
            let empty = empty && w as f32 - 2.0 <= at.w;
            let middle = (((at.w - w as f32) / 2.0).round(), ((at.h - h as f32) / 2.0).round());
            if new { zone.name.place(middle.0, middle.1)? } else { zone.name.slide(middle.0, middle.1)? }
            if std::mem::replace(&mut zone.empty, empty) != empty {
                zone.name.fade(if empty { 1.0 } else { 0.0 })?;
            }
            zone.plate.show(if section == now { 1.0 } else { OTHER }, 160)?;
        }
        Ok(())
    }

    pub(super) fn zones_away(&mut self) -> Result<()> {
        let Some(zones) = self.parted.zones.take() else { return Ok(()) };
        zones.iter().try_for_each(|zone| zone.plate.show(0.0, 160))?;
        self.bin(zones);
        Ok(())
    }
}
