//! The three places a pill can be taken to while the bar is loose (`arrange.rs`): its left end, its middle and its right end. With
//! a pill in the hand each is marked, the one it would go to now more than the others, and one with nothing in it says its
//! name where its pills would be. They are plates over the bar: nothing is painted but the names, once.
use super::*;

/// How long the mark of an empty one is, across the screen and at a side; and how far around its pills that of another goes.
const EMPTY: (f32, f32) = (132.0, 84.0);
const AROUND: f32 = 4.0;
/// How much is seen of those the pill wouldn't go to.
const OTHER: f32 = 0.45;

pub(super) struct Zone {
    plate: Plate,
    name: Surface,
    named: bool,
}

#[cfg(test)]
impl Zone {
    pub(super) fn at(&self) -> Shape {
        self.plate.to()
    }
}

impl Bar {
    /// From where, along the bar, and how long each is; and whether it is empty. (An empty one is short where there is little
    /// room, and never over the others' pills.)
    fn zone_runs(&self) -> [((f32, f32), bool); 3] {
        let (row, order, (left, right)) = (self.shapes(), self.order(), self.cuts());
        let run = |parts: &[Part]| {
            let runs = parts.iter().filter(|part| self.has(**part)).map(|part| self.run(row[*part as usize]));
            runs.map(|(from, long)| (from, from + long)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        };
        let right = order.len() - right;
        let runs = [run(&order[..left]), run(&order[left..right]), run(&order[right..])];
        let (long, air, around) = (self.screen.long(), self.air().max(self.px(AROUND)), self.px(AROUND));
        let most = self.px(if self.stands() { EMPTY.1 } else { EMPTY.0 });
        let from = |n: usize| runs[n..].iter().flatten().next().map_or(long, |run| run.0);
        let to = |n: usize| runs[..n].iter().flatten().last().map_or(0.0, |run| run.1);
        let free = |room: f32| most.min(room - 2.0 * around).max(0.0);
        let (wide_left, wide_right) = (free(from(1) - air), free(long - air - to(2)));
        let empty = [(air, wide_left), (((long - most) / 2.0).round(), most), (long - air - wide_right, wide_right)];
        std::array::from_fn(|n| match runs[n] {
            Some((from, to)) => {
                let (from, to) = ((from - around).max(0.0), (to + around).min(long));
                ((from, to - from), false)
            }
            None => (empty[n], true),
        })
    }

    /// They are there while a pill of the loose bar is in the hand, and at no other time. (Told after everything that a drag
    /// does.)
    pub fn zones(&mut self, painter: &Painter) -> Result<()> {
        let Some(held) = self.held_part() else { return self.zones_away() };
        let (order, (left, right)) = (self.order(), self.cuts());
        let at = order.iter().position(|part| *part == held).unwrap_or(0);
        let now = if at < left { 0 } else { 1 + usize::from(at >= order.len() - right) };
        // (One bar goes from edge to edge: the marks are inside it.)
        let across = if self.base.is_some() { -self.px(3.0) } else { self.px(AROUND) };
        let pill = self.shapes()[held as usize];
        let places = self.zone_runs().map(|(run, empty)| {
            let at = self.screen.lay(self.with_run(pill, run));
            let at = Shape { y: at.y - across, h: at.h + 2.0 * across, ..at };
            (self.screen.turn(Shape { r: self.corner(at.h / 2.0), ..at }), empty)
        });
        let new = self.zones.is_none();
        if new {
            let names = if self.stands() {
                [crate::say("Top", "Arriba"), crate::say("Middle", "Centro"), crate::say("Bottom", "Abajo")]
            } else {
                [crate::say("Left side", "Izquierda"), crate::say("Middle", "Centro"), crate::say("Right side", "Derecha")]
            };
            let (tint, edge) = (Tint::Live(self.shade(false), 40), self.lit(false));
            let zone = |(name, (at, _)): (&str, (Shape, bool))| -> Result<Zone> {
                let plate = Plate::new(painter, at, tint)?.hidden()?;
                plate.edge_of(painter, self.px(1.0).max(1.0), edge)?;
                let (w, h) = self.dim.measure(name)?;
                let word = Surface::new(painter, w.ceil() as u32 + 2, h.ceil() as u32)?;
                word.paint(|dc| self.face.draw(dc, name, 0.0, 0.0, f32::MAX))?;
                word.visual().SetOpacity(0.0)?;
                plate.visual().Children()?.InsertAtTop(word.visual())?;
                self.screen.over(plate.visual())?;
                Ok(Zone { plate, name: word, named: false })
            };
            let [a, b, c] = std::array::from_fn(|i| zone((names[i], places[i])));
            self.zones = Some([a?, b?, c?]);
        }
        for (n, (zone, (at, empty))) in self.zones.iter_mut().flatten().zip(places).enumerate() {
            if zone.plate.to() != at {
                zone.plate.go(at)?;
            }
            let (w, h) = zone.name.size();
            let middle = (((at.w - w as f32) / 2.0).round(), ((at.h - h as f32) / 2.0).round());
            if new { zone.name.place(middle.0, middle.1)? } else { zone.name.slide(middle.0, middle.1)? }
            let named = empty && w as f32 <= at.w;
            if std::mem::replace(&mut zone.named, named) != named {
                zone.name.fade(if named { 1.0 } else { 0.0 })?;
            }
            zone.plate.show(if n == now { 1.0 } else { OTHER }, 160)?;
        }
        Ok(())
    }

    pub(super) fn zones_away(&mut self) -> Result<()> {
        let Some(zones) = self.zones.take() else { return Ok(()) };
        zones.iter().try_for_each(|zone| zone.plate.show(0.0, 160))?;
        self.bin(zones);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::arrange::Dropped;
    use super::super::fit::tests::Trial;
    use super::*;
    use lumbak_core::settings::{Look, Settings};

    /// A pill goes to an end with nothing in it and comes back: the marks are on the screen meanwhile, and not after.
    #[test]
    fn a_pill_is_taken_to_an_end_and_back() -> Result<()> {
        for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let what = format!("{look:?} {edge:?}");
            let mut t = Trial::with(Settings { look, position: edge, order_cuts: Some((0, 0)), ..Settings::default() })?;
            t.bar.busy(&t.painter, &Default::default(), &[])?;
            t.apps(3, 0)?;
            t.bar.arrange(&t.painter)?;
            let (long, part) = (t.bar.screen.long(), Part::Clock);
            for (to, cuts) in [(0.0, (1, 0)), (long, (0, 1)), (long / 2.0, (0, 0))] {
                assert!(t.bar.zones.is_none(), "{what}");
                let at = t.bar.shapes()[part as usize];
                let (x, y) = (at.x + at.w / 2.0, at.y + at.h / 2.0);
                t.bar.grasp(x, y);
                for along in [t.bar.along_at(x, y) + 9.0, to, to] {
                    t.bar.haul(&t.painter, along)?;
                    t.bar.zones(&t.painter)?;
                }
                let zones = t.bar.zones.as_ref().expect("marked");
                assert!(zones.iter().all(|zone| t.seen(zone.at())), "{what} to {to}");
                let runs = zones.each_ref().map(|zone| t.bar.run(zone.at()));
                assert!(runs.windows(2).all(|two| two[0].0 + two[0].1 <= two[1].0), "{what} to {to}: {runs:?}");
                let dropped = (t.bar.cuts(), t.bar.let_go()?);
                assert!(matches!(dropped.1, Some(Dropped::Part(_, now)) if now == cuts), "{what} to {to}: {:?}", dropped.0);
                t.bar.zones(&t.painter)?;
                let (from, wide) = t.bar.run(t.bar.shapes()[part as usize]);
                match cuts {
                    (1, 0) => assert_eq!(from, t.bar.air(), "{what}"),
                    (0, 1) => assert_eq!(from + wide, long - t.bar.air(), "{what}"),
                    _ => {}
                }
            }
        }
        Ok(())
    }
}
