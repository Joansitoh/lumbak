//! A panel that comes out of a pill and stays joined to it, the pill still there (`lumbak_core::stem`). Neither shows what it is made
//! of, only what it holds: under both there is one glass, blurred or liquid as they are, cut to the outline of the two and with one
//! line around it. Where they are at any moment is what their own springs say, so what is in them and what is around them go as one.
use crate::water::Cut;
use crate::{Glass, Look, Screen, Shape};
use lumbak_core::stem::{Body, joins, outline};
use std::time::{Duration, Instant};
use windows::UI::Color;
use windows::core::Result;
use windows_numerics::Vector2;

/// From one outline it is told to the next: what is between two of them, the compositor knows.
const STEP: Duration = Duration::from_millis(14);
/// And how many at most, for a spring that never says it is there.
const MOST: u32 = 90;
/// How round it is where the two meet, px at 100 %.
const JOIN: f32 = 12.0;

pub struct Stem {
    cut: Cut,
    join: f32,
    /// Where the two were going when it was last told, and until when it moves.
    told: Option<[Shape; 2]>,
    until: Instant,
}

fn body(screen: &Screen, at: Shape) -> Body {
    let Shape { x, y, w, h, r } = screen.lay(at);
    Body { from: x, to: x + w, top: y, foot: y + h, round: r.min(w / 2.0) }
}

impl Stem {
    /// Whether a panel there is over enough of its pill.
    pub fn joins(screen: &Screen, pill: Shape, panel: Shape) -> bool {
        joins(&body(screen, pill), &body(screen, panel))
    }

    /// What a panel begins as: nothing yet, along the side of its pill that looks into the screen.
    pub fn begins(screen: &Screen, pill: Shape) -> Shape {
        screen.turn(Shape { h: 0.0, ..screen.lay(pill) })
    }

    /// In place of what the two are made of: with their tint and look, right under the panel, which is under its pill.
    pub fn new(screen: &Screen, [pill, panel]: [&Glass; 2], tint: Color, look: Look) -> Result<Self> {
        let cut = Cut::new(screen, panel, tint, None)?;
        let mut stem = Stem { cut, join: (JOIN * screen.scale).round(), told: None, until: Instant::now() };
        stem.follow(screen, [pill, panel])?;
        // (It is there before they are gone.)
        stem.cut.glass.shadow(false, 1)?;
        stem.look(screen, look)?;
        pill.shadow(false, 160)?;
        [pill, panel].into_iter().try_for_each(|glass| glass.lend(true))?;
        Ok(stem)
    }

    pub fn look(&self, screen: &Screen, look: Look) -> Result<()> {
        self.cut.glass.look(screen, look)
    }

    /// The two may have been told to go somewhere else.
    pub fn follow(&mut self, screen: &Screen, glasses: [&Glass; 2]) -> Result<()> {
        let to = glasses.map(Glass::to);
        if self.told == Some(to) {
            return Ok(());
        }
        let now = Instant::now();
        let there = |n: u32| {
            let at = glasses.map(|glass| glass.at(now + STEP * n));
            at.iter().zip(&to).all(|(at, to)| at.numbers().into_iter().zip(to.numbers()).all(|(a, b)| (a.1 - b.1).abs() < 0.2))
        };
        // (From the end: it goes past its place and back.)
        let many = (1..=MOST).rev().take_while(|n| there(*n)).last().unwrap_or(MOST);
        let lasts = STEP * many;
        // Each moment: the two, laid out for the bottom, and the box that has them both, on the screen.
        let mut most: Option<Body> = None;
        let mut boxes = Vec::new();
        let mut frames = Vec::new();
        for n in 0..=many {
            let [pill, panel] = if n == many { to } else { glasses.map(|glass| glass.at(now + STEP * n)) }.map(|at| body(screen, at));
            let all = Body { from: pill.from.min(panel.from), to: pill.to.max(panel.to), top: pill.top.min(panel.top), foot: pill.foot, round: panel.round.max(pill.round) };
            let whole = |all: &Body| screen.turn(Shape { x: all.from, y: all.top, w: all.to - all.from, h: all.foot - all.top, r: all.round });
            most = Some(most.map_or(all, |most| Body { from: most.from.min(all.from), to: most.to.max(all.to), top: most.top.min(all.top), foot: most.foot.max(all.foot), round: most.round.max(all.round) }));
            let (part, at) = (n as f32 / many as f32, whole(&all));
            boxes.push((part, at));
            frames.push((part, (pill, panel, at)));
            if n == many && let Some(most) = &most {
                self.cut.glass.goes(&boxes, lasts, whole(most))?;
            }
        }
        self.cut.tell(&frames, lasts, false, |(pill, panel, at), inside| {
            let put = |(x, y): (f32, f32)| {
                let p = screen.turn(Shape { x, y, w: 0.0, h: 0.0, r: 0.0 });
                Vector2 { X: p.x - at.x, Y: p.y - at.y }
            };
            vec![outline(pill, panel, self.join, inside).map(put).into()]
        })?;
        (self.told, self.until) = (Some(to), now + lasts);
        Ok(())
    }

    /// The two are where they were going.
    pub fn over(&self) -> bool {
        Instant::now() >= self.until
    }

    /// The pill, with nothing out of it any more, has what it is made of again.
    pub fn ends(self, pill: &Glass) -> Result<()> {
        pill.lend(false)?;
        pill.shadow(true, 160)
    }
}
