//! What a button with no words of its own is for, over it once the pointer has rested there: the pages say which have one
//! ([`Plan::tips`]). It is painted when the pointer comes and seen a while later, which the compositor counts: there is no
//! timer, and passing over many shows none.
use super::colour::within;
use super::*;

/// How long the pointer rests, ms.
const REST: u32 = 400;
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
}

/// Where it goes in a window of `size`: over the button at `by`, or under it where there is no room.
fn place(by: Shape, (w, h): (f32, f32), size: (f32, f32), away: f32) -> (f32, f32) {
    let x = (by.x + (by.w - w) / 2.0).clamp(away, (size.0 - w - away).max(away)).round();
    let over = by.y - away - h;
    (x, if over < away { by.y + by.h + away } else { over }.round())
}

impl Sheet {
    /// What the pointer is on has something to say, or no longer.
    pub(super) fn hint(&mut self, painter: &Painter) -> Result<()> {
        let body = &self.body;
        let (side, down) = (body.px(SIDE), body.px(HEAD) - body.page.roll.to());
        let calm = self.held.is_none() && self.picker.is_none() && self.list.is_none();
        let on = self.pointer.filter(|(x, y)| calm && *x >= side && *y >= body.px(HEAD));
        let tip = on.and_then(|(x, y)| body.page.leaf.tips.iter().find(|(at, _)| within(*at, x - side, y - down)));
        if self.hint.as_ref().map(|hint| (&hint.of, &hint.says)) == tip.map(|(at, says)| (at, says)) {
            return Ok(());
        }
        let new = tip.map(|(at, says)| -> Result<Hint> {
            let text = &body.texts[Pen::Face as usize];
            let ((wide, tall), pad, h) = (text.measure(says)?, body.px(PAD), body.px(HIGH));
            let w = wide.ceil() + 2.0 * pad;
            let card = Surface::new(painter, w as u32, h as u32)?;
            card.paint(|dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, w, h, r: body.px(8.0) }, GROUND)?;
                text.draw(dc, says, pad, ((h - tall) / 2.0).round(), f32::MAX)
            })?;
            let (x, y) = place(Shape { x: at.x + side, y: at.y + down, ..*at }, (w, h), body.size, body.px(AWAY));
            card.place(x, y)?;
            self.window.hold(card.visual())?;
            card.enter_after(REST, 0.0, body.px(4.0))?;
            Ok(Hint { of: *at, says: says.clone(), card })
        }).transpose()?;
        if let Some(old) = std::mem::replace(&mut self.hint, new) {
            old.card.leave()?;
            self.bin(old);
        }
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
