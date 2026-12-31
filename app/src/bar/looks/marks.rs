//! The marks under the apps: a dot for each window (or one for all of them), the one in front's a line. They are
//! plates: they come out of their middle, stretch, make room for each other and go back into it, with nothing painted.
//! They are amber while one of the app's windows asks for the user.
use crate::bar::widget::AMBER;
use crate::bar::*;

/// What a mark is, by whether its app asks.
pub(in crate::bar) fn colour(asks: bool) -> Color {
    if asks { AMBER } else { WHITE }
}

/// How wide a mark is, its window in front or not; how high all are, and the air between two. (As v1's.)
const LINE: f32 = 14.0;
const DOT: f32 = 5.0;
const TALL: f32 = 3.0;
const AIR: f32 = 3.0;
/// The same three where three marks of these would be wider than their app.
const CLOSE: (f32, f32, f32) = (9.0, 4.0, 2.0);

impl Bar {
    /// Where the marks of the app in place `i` go, in its pill: in a row, under the middle of its icon. (At a side, in a
    /// column between that and the edge of the screen.)
    pub(in crate::bar) fn mark_places(&self, i: usize, marks: Marks) -> Vec<Shape> {
        if let Some(dots) = self.dots(i, marks) {
            return dots;
        }
        let (line, dot, air) = if self.slot() < 30.0 { CLOSE } else { (LINE, DOT, AIR) };
        let (slot, tall, air) = (self.px(self.slot()), self.px(TALL), self.px(air));
        let widths: Vec<f32> = (0..marks.count).map(|n| self.px(if marks.front == Some(n) { line } else { dot })).collect();
        let all = widths.iter().sum::<f32>() + air * (marks.count as f32 - 1.0);
        let mut x = self.tile_at(i) + ((slot - all) / 2.0).round();
        let place = |w| {
            let at = Shape { x, y: self.px(self.high()) - self.px(7.0), w, h: tall, r: tall / 2.0 };
            x += w + air;
            self.stood(at)
        };
        widths.into_iter().map(place).collect()
    }

    /// The apps, in their places, have these marks now.
    pub(in crate::bar) fn mark(&mut self, painter: &Painter, now: &[(String, Marks)]) -> Result<()> {
        if self.flat() {
            return self.mark_flat(painter, now);
        }
        for app in self.marks.split_off(self.marks.len().min(now.len())) {
            self.unmark(app)?;
        }
        self.marks.resize_with(now.len(), Vec::new);
        for (i, (app, marks)) in now.iter().enumerate() {
            // (How far something is takes their place.)
            let marks = &if self.underway(app) { Marks { count: 0, ..*marks } } else { *marks };
            let turns = self.shown.get(i).is_some_and(|was| was.1.asks != marks.asks);
            for (n, at) in self.mark_places(i, *marks).into_iter().enumerate() {
                if n == self.marks[i].len() {
                    let mark = Plate::new(painter, self.shut(at), colour(marks.asks))?;
                    mark.visual().SetOpacity(0.0)?;
                    self.apps.hold(mark.visual())?;
                    self.grow_dot(&mark)?;
                    self.marks[i].push(mark);
                }
                let mark = &self.marks[i][n];
                let was = mark.to();
                if was != at {
                    mark.go(at)?;
                }
                if turns {
                    mark.tint(colour(marks.asks))?;
                }
                if (was.w, was.h) != (at.w, at.h) || turns {
                    mark.fade(if marks.asks || marks.front == Some(n) { 1.0 } else { 0.6 })?;
                }
            }
            let gone = self.marks[i].split_off(marks.count);
            self.unmark(gone)?;
        }
        Ok(())
    }

    /// These go, each into its middle.
    fn unmark(&mut self, marks: Vec<Plate>) -> Result<()> {
        for mark in &marks {
            mark.go(self.shut(mark.to()))?;
            mark.fade(0.0)?;
        }
        if !marks.is_empty() {
            self.bin(marks);
        }
        Ok(())
    }
}
