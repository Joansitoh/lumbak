//! The rows of a job in Lumbi's panel: a step with its sign, which turns into another in its place while the words stay; and the
//! last jobs, with the row that shows them. That row is on the side of the box that doesn't move when they come.
use super::*;
use lumbak_compose::arc;
use lumbak_core::lumbi::job::{Job, Line, Sign};

/// How high a step is, the row that shows the last jobs, and one of them with the air under it.
pub(super) const STEP: f32 = 24.0;
pub(super) const PAST: f32 = 32.0;
const JOB: f32 = 36.0;
const AIR: f32 = 4.0;
/// The most steps seen at once, of the job that goes on and of an old one, and lines of what that answered.
pub(super) const MOST: usize = 6;
const ALL: usize = 12;
const TOLD: usize = 3;
/// From a row's side to its words, past its sign; and how far in are the steps of an old job.
const WORDS: f32 = 26.0;
const INSIDE: f32 = 12.0;

pub(in crate::bar) struct Step { words: Surface, mark: Surface, why: Option<Surface>, says: String, sign: Sign }

/// The row that shows the last jobs: what points at them, the key to forget them, and whether they are shown.
pub(in crate::bar) struct Opens { arrow: Surface, forget: Surface, open: bool }

/// How well the words of a step are seen.
fn bright(sign: Sign) -> f32 { match sign { Sign::Goes | Sign::Asks => 1.0, Sign::Done | Sign::Failed => 0.72, Sign::Waits => 0.5 } }

/// Which of so many lines are seen, and how many before them aren't: those around the one that goes on.
fn seen(lines: &[Line], most: usize) -> (usize, &[Line]) {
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
    fn step_row(&mut self, painter: &Painter, board: &mut Board, key: &str, line: &Line, left: f32) -> Result<Row> {
        let (high, wide) = (self.px(STEP), self.inner() - left);
        let words = left + self.px(WORDS);
        let across = |pen: &Text, text: &str| -> Result<(f32, f32)> { pen.measure(text) };
        let mut row = match board.take(key) {
            Some(row) => row,
            None => {
                let mut row = self.words(OF, key, (high, high, 0.0), |_| Ok(()))?;
                let (w, h) = across(&self.face, &line.words)?;
                let room = (wide - self.px(WORDS)).min(w.ceil() + 1.0).max(1.0);
                let said = Surface::new(painter, room as u32, high as u32)?;
                said.paint(|dc| self.face.draw(dc, &line.words, 0.0, ((high - h) / 2.0).round(), room))?;
                said.place(words, 0.0)?;
                said.visual().SetOpacity(bright(line.sign))?;
                let mark = self.step_mark(painter, line.sign)?;
                mark.lean(left)?;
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
            new.lean(left)?;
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
            let room = left + wide - at;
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

    /// Some lines of a job, as many as there is room for. How high they are.
    pub(super) fn step_rows(&mut self, painter: &Painter, board: &mut Board, of: &str, lines: &[Line], (left, room, most): (f32, f32, usize)) -> Result<f32> {
        let (high, left) = (self.px(STEP), self.px(left));
        let (before, lines) = seen(lines, ((room / high) as usize).min(most));
        let mut y = 0.0;
        if before > 0 {
            let key = format!("before {of} {before}");
            let row = match board.take(&key) {
                Some(row) => row,
                None => {
                    let says = crate::say(format!("{before} steps before"), format!("{before} pasos antes"));
                    self.words(OF, &key, (high, high, 0.0), |dc| self.dim.draw(dc, &says, left + self.px(WORDS), ((high - self.dim.measure(&says)?.1) / 2.0).round(), self.inner()))?
                }
            };
            board.push(row);
            y += high;
        }
        for (n, line) in lines.iter().enumerate() {
            let row = self.step_row(painter, board, &format!("{of} {} {}", before + n, line.words), line, left)?;
            board.push(row);
            y += high;
        }
        Ok(y)
    }

    /// The row that shows the last jobs, or no longer; and, while they are shown, where its key to forget them is.
    pub(super) fn past_row(&mut self, painter: &Painter, board: &mut Board, open: bool) -> Result<(Row, Shape)> {
        let (high, wide, side, pad) = (self.px(PAST), self.inner(), self.px(16.0), self.px(10.0));
        let forget = crate::say("Clear", "Borrar");
        let (w, h) = self.dim.measure(forget)?;
        let key = Shape { x: wide - side - self.px(8.0) - w.ceil() - 2.0 * pad, y: self.px(3.0), w: w.ceil() + 2.0 * pad, h: high - 2.0 * self.px(3.0), r: self.round(8.0) };
        let mut row = match board.take("past") {
            Some(row) => row,
            None => {
                let name = crate::say("Last jobs", "Últimos trabajos");
                let mut row = self.words(OF, "past", (high, high, 0.0), |dc| self.face.draw(dc, name, 0.0, ((high - self.face.measure(name)?.1) / 2.0).round(), wide))?;
                let arrow = Surface::new(painter, side as u32, side as u32)?;
                arrow.paint(|dc| middle(dc, &Text::glyphs(painter, self.px(10.0), WHITE)?, if self.past_under() { "\u{E70D}" } else { "\u{E70E}" }, (0.0, 0.0), side))?;
                arrow.place(wide - side, ((high - side) / 2.0).round())?;
                let word = Surface::new(painter, key.w as u32, key.h as u32)?;
                word.paint(|dc| {
                    fill(dc, Shape { x: 0.0, y: 0.0, ..key }, Color { A: 26, ..WHITE })?;
                    self.dim.draw(dc, forget, pad, ((key.h - h) / 2.0).round(), key.w)
                })?;
                word.place(key.x, key.y)?;
                word.visual().SetOpacity(0.0)?;
                let on = row.piece.surface.visual().Children()?;
                on.InsertAtTop(arrow.visual())?;
                on.InsertAtTop(word.visual())?;
                row.has = Has::Opens(Box::new(Opens { arrow, forget: word, open: false }));
                row
            }
        };
        if let Has::Opens(opens) = &mut row.has && std::mem::replace(&mut opens.open, open) != open {
            opens.arrow.turn(if open { 180.0 } else { 0.0 })?;
            opens.forget.fade(if open { 1.0 } else { 0.0 })?;
        }
        Ok((row, key))
    }

    /// The last jobs come under the row that shows them, and not over it: what grows is the other side of the panel.
    /// (At a side the widgets come before the apps, and so their panels hang from the top of the screen.)
    pub(super) fn past_under(&self) -> bool { self.screen.edge != Edge::Bottom }

    /// One of the last jobs: how it ended, what was asked and when.
    fn job_row(&self, painter: &Painter, board: &mut Board, job: &Job) -> Result<Row> {
        let key = format!("job {}", job.id);
        if let Some(row) = board.take(&key) { return Ok(row) }
        let (high, wide, side, pad) = (self.px(JOB - AIR), self.inner(), self.px(16.0), self.px(8.0));
        let when = match job.end {
            Some(Phase::Done) | None => job.when.clone(),
            Some(how) => format!("{} · {}", status(how), job.when),
        };
        self.words(OF, &key, (self.px(JOB), high, 0.0), |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, w: wide, h: high, r: self.round(8.0) }, Color { A: 18, ..WHITE })?;
            middle(dc, &Text::glyphs(painter, self.px(11.0), WHITE)?, if job.end == Some(Phase::Done) { "\u{E73E}" } else { "\u{E711}" }, (pad, ((high - side) / 2.0).round()), side)?;
            let ((w, h), tall, x) = (self.dim.measure(&when)?, self.face.measure(&job.order)?.1, pad + self.px(WORDS));
            self.dim.draw(dc, &when, wide - pad - w, ((high - h) / 2.0).round(), w + 1.0)?;
            self.face.draw(dc, &job.order, x, ((high - tall) / 2.0).round(), wide - x - w - 2.0 * pad)
        })
    }

    /// The last jobs, the one with that number with what it did and answered; from `y` on, in so much room. Where they end.
    pub(super) fn past_rows(&mut self, painter: &Painter, board: &mut Board, state: &Lumbi, keys: &mut Vec<(Shape, Key)>, (mut y, room): (f32, f32)) -> Result<f32> {
        let open = state.looks.flatten();
        let (tall, end, line) = (self.px(JOB), y + room, self.px(STEP));
        let inside = if open.is_some() { 3.0 * line } else { 0.0 };
        let most = (((room - inside) / tall) as usize).max(1);
        let jobs: Vec<&Job> = state.jobs().collect();
        // (The one that is open is there, however many.)
        let from = jobs.iter().position(|job| Some(job.id) == open).map_or(0, |n| (n + 1).saturating_sub(most));
        let jobs = &jobs[from..(from + most).min(jobs.len())];
        for (n, job) in jobs.iter().enumerate() {
            let row = self.job_row(painter, board, job)?;
            board.push(row);
            keys.push((Shape { x: 0.0, y, w: self.inner(), h: self.px(JOB - AIR), r: 0.0 }, Key::Job(job.id)));
            y += tall;
            if Some(job.id) != open { continue }
            let mut left = end - y - tall * (jobs.len() - n - 1) as f32;
            let (wide, x) = (self.inner() - self.px(INSIDE + WORDS), self.px(INSIDE + WORDS));
            // (The last one's is still what is told.)
            let answer = if state.job.as_ref().is_some_and(|last| last.id == job.id) { &state.answer } else { &job.answer };
            let told = if answer.is_empty() { 0.0 } else { self.dim.high(answer, wide, TOLD)? + self.px(8.0) };
            let some = self.step_rows(painter, board, &format!("was {}", job.id), &job.steps, (INSIDE, left - told, ALL))?;
            if some > 0.0 && told == 0.0 { board.last_takes(self.px(STEP) + self.px(8.0)); y += self.px(8.0); }
            left -= some;
            y += some;
            if told > 0.0 && told <= left {
                let key = format!("told {}", job.id);
                let row = match board.take(&key) {
                    Some(row) => row,
                    None => self.words(OF, &key, (told, told, 0.0), |dc| self.dim.write(dc, answer, (x, self.px(2.0)), wide, TOLD))?,
                };
                board.push(row);
                y += told;
            }
        }
        Ok(y)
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
