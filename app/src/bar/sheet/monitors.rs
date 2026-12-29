//! Which monitor new notifications come out on: the monitors in small, as they stand beside one another, to press one.
use super::*;
use lumbak_platform::wins::Place;

/// How high the box they are in is, and the air around them.
const HIGH: f32 = 118.0;
const AIR: f32 = 14.0;

#[cfg(not(test))]
pub(super) use lumbak_platform::wins::places;

/// (A test has two that aren't there, the main one at the left.)
#[cfg(test)]
pub(super) fn places() -> Vec<Place> {
    use lumbak_core::wins::Area;
    [(0, 1920, 1080), (1920, 2560, 1440)].iter().enumerate().map(|(n, (x, w, h))| Place { id: format!("made-up-{n}"), number: n as u32 + 1, at: Area { left: *x, top: 0, right: x + w, bottom: *h } }).collect()
}

impl Plan<'_> {
    /// In a box from `y` down, each of `all` with its number, and those chosen in the accent's colour; asleep they take no click. Where it ends.
    pub(super) fn monitors(&mut self, (all, awake): (&[Place], bool), chosen: &Settings, x: f32, y: f32, wide: f32) -> Result<f32> {
        let (high, air, gap) = (self.px(HIGH), self.px(AIR), self.px(3.0));
        self.fill(Shape { x, y, w: wide, h: high, r: self.px(16.0) }, RAISED);
        let edge = |of: &dyn Fn(&Place) -> i32, most: bool| all.iter().map(of).reduce(|a, b| if most { a.max(b) } else { a.min(b) }).unwrap_or_default() as f32;
        let (left, top, right, foot) = (edge(&|p| p.at.left, false), edge(&|p| p.at.top, false), edge(&|p| p.at.right, true), edge(&|p| p.at.bottom, true));
        let k = ((wide - 2.0 * air) / (right - left).max(1.0)).min((high - 2.0 * air) / (foot - top).max(1.0));
        let from = (x + ((wide - k * (right - left)) / 2.0).round(), y + ((high - k * (foot - top)) / 2.0).round());
        // (The one chosen may not be there: then it is the main one, at the desktop's corner.)
        let main = |p: &Place| (p.at.left, p.at.top) == (0, 0);
        let there = all.iter().any(|p| p.id == chosen.notices_on);
        for one in all {
            let at = |v: i32, zero: f32| (k * (v as f32 - zero)).round();
            let (l, t) = (at(one.at.left, left), at(one.at.top, top));
            let shape = Shape { x: from.0 + l, y: from.1 + t, w: at(one.at.right, left) - l - gap, h: at(one.at.bottom, top) - t - gap, r: self.px(6.0) };
            let lit = chosen.notices_on == settings::ALL || if there { one.id == chosen.notices_on } else { main(one) };
            self.fill(shape, if lit { Color { A: if awake { 150 } else { 50 }, ..accent::now() } } else { Color { A: 30, ..WHITE } });
            let said = one.number.to_string();
            let pen = if awake { Pen::Face } else { Pen::Faint };
            let w = self.wide(pen, &said)?;
            self.word(pen, &said, shape.x + ((shape.w - w) / 2.0).round(), shape.y + (shape.h / 2.0).round(), f32::MAX)?;
            if awake {
                self.spots.push((shape, Act::Become(Settings { notices_on: one.id.clone(), ..chosen.clone() })));
            }
        }
        Ok(y + high)
    }
}
