//! The steps of a job in Lumbi's panel: each with its sign, which turns into another in its place while the words stay.
use super::*;
use lumbak_compose::arc;
use lumbak_core::lumbi::job::{Line, Sign};

/// How high a step is.
pub(super) const STEP: f32 = 24.0;
/// The most steps seen at once of the job that goes on; and from a row's side to its words, past its sign.
pub(super) const MOST: usize = 6;
pub(super) const WORDS: f32 = 26.0;

pub(in crate::bar) struct Step { words: Surface, mark: Surface, why: Option<Surface>, says: String, sign: Sign }

/// How well the words of a step are seen.
fn bright(sign: Sign) -> f32 { match sign { Sign::Goes | Sign::Asks => 1.0, Sign::Done | Sign::Failed => 0.72, Sign::Waits => 0.5 } }

/// Which of so many lines are seen, and how many before them aren't: those around the one that goes on.
pub(super) fn seen(lines: &[Line], most: usize) -> (usize, &[Line]) {
    if lines.len() <= most || most < 2 { return (0, &lines[..lines.len().min(most)]) }
    let on = lines.iter().rposition(|l| l.sign != Sign::Waits).map_or(0, |n| n + 1);
    let end = (on + 1).clamp(most, lines.len());
    // (One of the rows says how many there were.)
    let from = if end == most { 0 } else { end - most + 1 };
    (from, &lines[from..end])
}

impl Bar {
    /// The sign of a step, by itself: a surface as high as the row and as wide.
    fn step_mark(&self, painter: &Painter, sign: Sign) -> Result<Surface> {
        let side = self.px(16.0);
        let mark = Surface::new(painter, side as u32, side as u32)?;
        let (mid, dim) = (side / 2.0, Color { A: 150, ..WHITE });
        mark.paint(|dc| match sign {
            Sign::Waits => fill(dc, Shape { x: mid - self.px(2.0), y: mid - self.px(2.0), w: self.px(4.0), h: self.px(4.0), r: self.px(2.0) }, dim),
            Sign::Asks => fill(dc, Shape { x: mid - self.px(4.0), y: mid - self.px(4.0), w: self.px(8.0), h: self.px(8.0), r: self.px(4.0) }, WHITE),
            Sign::Goes => {
                arc(dc, (mid, mid), side * 0.36, (0.0, 1.0), self.px(2.0), Color { A: 50, ..WHITE })?;
                arc(dc, (mid, mid), side * 0.36, (0.0, 0.3), self.px(2.0), WHITE)
            }
            Sign::Done | Sign::Failed => middle(dc, &Text::glyphs(painter, self.px(11.0), WHITE)?, if sign == Sign::Done { "\u{E73E}" } else { "\u{E711}" }, (0.0, 0.0), side),
        })?;
        mark.place(0.0, ((self.px(STEP) - side) / 2.0).round())?;
        // (Only while it goes on: what turns has the screen drawn all the time.)
        if sign == Sign::Goes { mark.spin(true)?; }
        Ok(mark)
    }

    /// A step as it is now: the same one as before, unless it says something else.
    pub(super) fn step_row(&mut self, painter: &Painter, was: Option<Row>, key: &str, line: &Line) -> Result<Row> {
        let (high, wide, words) = (self.px(STEP), self.inner(), self.px(WORDS));
        let across = |pen: &Text, text: &str| -> Result<(f32, f32)> { pen.measure(text) };
        let mut row = match was {
            Some(row) => row,
            None => {
                let mut row = self.words(OF, key, (high, high, 0.0), |_| Ok(()))?;
                let (w, h) = across(&self.face, &line.words)?;
                let room = (wide - words).min(w.ceil() + 1.0).max(1.0);
                let said = Surface::new(painter, room as u32, high as u32)?;
                said.paint(|dc| self.face.draw(dc, &line.words, 0.0, ((high - h) / 2.0).round(), room))?;
                said.place(words, 0.0)?;
                said.visual().SetOpacity(bright(line.sign))?;
                let mark = self.step_mark(painter, line.sign)?;
                let on = row.piece.surface.visual().Children()?;
                on.InsertAtTop(said.visual())?;
                on.InsertAtTop(mark.visual())?;
                row.has = Has::Step(Box::new(Step { words: said, mark, why: None, says: String::new(), sign: line.sign }));
                row
            }
        };
        let Has::Step(step) = &mut row.has else { return Ok(row) };
        let on = row.piece.surface.visual().Children()?;
        if step.sign != line.sign {
            let new = self.step_mark(painter, line.sign)?;
            on.InsertAtTop(new.visual())?;
            if matches!(line.sign, Sign::Done | Sign::Failed) { new.pop()?; } else { new.enter(0.0, 0.0)?; }
            let old = std::mem::replace(&mut step.mark, new);
            old.leave()?;
            self.bin(old);
            step.words.fade(bright(line.sign))?;
            step.sign = line.sign;
        }
        if step.says != line.why {
            if let Some(old) = step.why.take() {
                old.leave()?;
                self.bin(old);
            }
            step.says.clone_from(&line.why);
            // (After the words, if there is room for some of it.)
            let at = words + across(&self.face, &line.words)?.0.ceil() + self.px(10.0);
            let room = wide - at;
            if !line.why.is_empty() && room > self.px(40.0) {
                let h = across(&self.dim, &line.why)?.1;
                let why = Surface::new(painter, room as u32, high as u32)?;
                why.paint(|dc| self.dim.draw(dc, &line.why, 0.0, ((high - h) / 2.0).round(), room))?;
                why.place(at, 0.0)?;
                on.InsertAtTop(why.visual())?;
                why.enter(self.px(6.0), 0.0)?;
                step.why = Some(why);
            }
        }
        Ok(row)
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_steps_seen_are_those_around_the_one_that_goes_on() {
        let lines = |done: usize, waits: usize| (0..done + waits).map(|n| Line { words: n.to_string(), sign: if n < done { Sign::Done } else { Sign::Waits }, why: String::new() }).collect::<Vec<_>>();
        let of = |done, waits, most| { let all = lines(done, waits); let (before, some) = seen(&all, most); (before, some.iter().map(|l| l.words.clone()).collect::<Vec<_>>().join("")) };
        assert_eq!(of(2, 3, 6), (0, "01234".into()));
        assert_eq!(of(0, 8, 6), (0, "012345".into()));
        assert_eq!(of(9, 0, 6), (4, "45678".into()));
        // (What comes next is seen too.)
        assert_eq!(of(6, 3, 6), (2, "23456".into()));
        assert_eq!(of(3, 0, 0), (0, String::new()));
    }
}
