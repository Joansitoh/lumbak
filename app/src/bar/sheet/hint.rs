//! What a button with no words of its own is for, over it once the pointer has rested there: the pages say which have one
//! ([`Plan::tips`]). It is painted when the pointer comes and seen a while later, which the compositor counts: there is no
//! timer, and passing over many shows none. Once one is seen it is the same for all: it goes along to the next button, with no wait.
use super::*;
use std::time::{Duration, Instant};

/// How long the pointer rests, ms.
const REST: u32 = 180;
/// How long after one left the next comes from where it was, for the pointer to go over what is between two buttons.
const AFTER: Duration = Duration::from_millis(350);
const HIGH: f32 = 28.0;
const PAD: f32 = 11.0;
/// From the button, and from the window's sides.
const AWAY: f32 = 6.0;
/// Over the page's words: nothing is seen through it.
const GROUND: Color = Color { A: 255, R: 52, G: 56, B: 70 };

pub(super) struct Hint {
    of: Shape,
    says: String,
    card: Surface,
    /// Its middle, and where its top is.
    at: (f32, f32),
    /// From when on it is seen.
    seen: Instant,
}

#[derive(Default)]
pub(super) struct Hints {
    now: Option<Hint>,
    /// Where the last one that was seen was, and when it left.
    last: Option<((f32, f32), Instant)>,
}

/// Where it goes in a window of `size`: over the button at `by`, or under it where there is no room.
fn place(by: Shape, (w, h): (f32, f32), size: (f32, f32), away: f32) -> (f32, f32) {
    let x = (by.x + (by.w - w) / 2.0).clamp(away, (size.0 - w - away).max(away)).round();
    let over = by.y - away - h;
    (x, if over < away { by.y + by.h + away } else { over }.round())
}

#[cfg(test)]
impl Hints {
    pub(super) fn is_seen(&self) -> bool {
        self.now.as_ref().is_some_and(|hint| hint.seen <= Instant::now())
    }
}

impl Sheet {
    /// What the pointer is on has something to say, or no longer.
    pub(super) fn hint(&mut self, painter: &Painter) -> Result<()> {
        let body = &self.body;
        let (side, down) = (body.px(SIDE), body.px(HEAD) - body.page.roll.to());
        let calm = self.held.is_none() && self.picker.is_none() && self.list.is_none();
        let on = self.pointer.filter(|(x, y)| calm && *x >= side && *y >= body.px(HEAD));
        let tip = on.and_then(|(x, y)| body.page.leaf.tips.iter().find(|(at, _)| at.has(x - side, y - down)));
        if self.hint.now.as_ref().map(|hint| (&hint.of, &hint.says)) == tip.map(|(at, says)| (at, says)) {
            return Ok(());
        }
        let now = Instant::now();
        // (Seen, or gone a moment ago: the new one goes on from there.)
        let from = match &self.hint.now {
            Some(old) => Some(old.at).filter(|_| old.seen <= now),
            None => self.hint.last.filter(|(_, left)| now - *left < AFTER).map(|(at, _)| at),
        };
        let new = tip.map(|(at, says)| -> Result<Hint> {
            let text = &body.texts[Pen::Face as usize];
            let ((wide, tall), pad, h) = (text.measure(says)?, body.px(PAD), body.px(HIGH));
            let w = wide.ceil() + 2.0 * pad;
            let card = Surface::new(painter, w as u32, h as u32)?;
            card.paint(|dc| {
                fill(dc, Shape::of(w, h, body.px(8.0)), GROUND)?;
                text.draw(dc, says, pad, ((h - tall) / 2.0).round(), f32::MAX)
            })?;
            let (x, y) = place(Shape { x: at.x + side, y: at.y + down, ..*at }, (w, h), body.size, body.px(AWAY));
            self.window.hold(card.visual())?;
            if let Some((mid, top)) = from {
                card.place(mid - w / 2.0, top)?;
                card.slide(x, y)?;
            } else {
                card.place(x, y)?;
                card.enter_after(REST, 0.0, body.px(4.0))?;
            }
            let seen = if from.is_some() { now } else { now + Duration::from_millis(REST.into()) };
            Ok(Hint { of: *at, says: says.clone(), card, at: (x + w / 2.0, y), seen })
        }).transpose()?;
        self.hint.last = from.map(|at| (at, now));
        let old = std::mem::replace(&mut self.hint.now, new);
        match (&self.hint.now, &old) {
            (Some(new), Some(old)) if from.is_some() => {
                old.card.slide(new.at.0 - old.card.size().0 as f32 / 2.0, new.at.1)?;
                new.card.cross(&old.card, 140)?;
            }
            (new, old) => {
                if let Some(new) = new.as_ref().filter(|_| from.is_some()) { new.card.enter(0.0, 0.0)? }
                old.iter().try_for_each(|old| old.card.leave())?;
            }
        }
        if let Some(old) = old { self.bin(old) }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_over_its_button_and_whole_in_the_window() {
        let (size, all) = ((50.0, 28.0), (400.0, 300.0));
        let by = |x: f32, y: f32| Shape { x, y, w: 30.0, h: 30.0, r: 0.0 };
        assert_eq!(place(by(200.0, 100.0), size, all, 6.0), (190.0, 66.0));
        assert_eq!(place(by(370.0, 100.0), size, all, 6.0).0, 344.0);
        assert_eq!(place(by(0.0, 10.0), size, all, 6.0), (6.0, 46.0));
    }
}
