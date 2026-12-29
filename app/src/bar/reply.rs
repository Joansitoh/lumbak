//! What a notification carries besides its text, on its card in both looks: its buttons, and the box to answer in.
//! The buttons and the box's ground are painted with the card; what is typed is on a line of its own on it, written as
//! in the Start menu's field ([`written`]). The box has the keyboard from a click on it until Esc, a click elsewhere or
//! the panel's going; what was typed stays in it until then. In the panels where a card opens under the pointer (`stacks.rs`)
//! no click is needed: the box of the one that is open has the caret, and is written in from the first letter.
use super::start::written;
use super::*;
use lumbak_core::field::Field;
use lumbak_core::toast::{Button, Extra};
use lumbak_platform::notes::Note;

/// The most that is typed in one, in bytes.
pub const LONG: usize = 2000;
/// Beside what is typed, and the caret.
const PAD: f32 = 12.0;
const CARET: (f32, f32) = (2.0, 18.0);
/// The arrow with nothing to send, and what is typed while it is being sent.
const DIM: f32 = 0.4;
const SEND: &str = "\u{E724}";
const ESC: usize = 0x1B;
const ENTER: usize = 0x0D;

/// How a look lays them out, px: how high each is, from one row's top to the next's, between two, how round, and
/// whether each is only as wide as its words (or they share all there is).
pub(super) struct Rows {
    pub high: f32,
    pub step: f32,
    pub gap: f32,
    pub round: f32,
    pub loose: bool,
}

/// How many rows they take.
pub(super) fn rows(extra: &Extra) -> usize {
    usize::from(extra.reply.is_some()) + usize::from(!extra.buttons.is_empty())
}

/// What a button of a notification says.
pub fn label(button: &Button) -> &str {
    if button.label.is_empty() { crate::say("Dismiss", "Descartar") } else { &button.label }
}

/// What they say, to know when a card has to be painted again.
pub(super) fn says(extra: &Extra) -> String {
    extra.buttons.iter().map(label).chain(extra.reply.as_ref().map(|r| &r.hint[..])).collect::<Vec<_>>().join("\n")
}

/// The parts of notification `id` in `room` px from that point, each over the ones before: the box, its arrow, and
/// under them the buttons.
pub(super) fn parts(id: u32, extra: &Extra, (x, mut y): (f32, f32), room: f32, rows: &Rows, words: &Text) -> Result<Vec<(Shape, Spot)>> {
    let mut parts = Vec::new();
    if extra.reply.is_some() {
        let all = Shape { x, y, w: room, h: rows.high, r: rows.round };
        parts.extend([(all, Spot::Answer(id)), (Shape { x: x + room - rows.high, w: rows.high, ..all }, Spot::Send(id))]);
        y += rows.step;
    }
    let share = (room + rows.gap) / extra.buttons.len().max(1) as f32;
    let mut left = x;
    for (n, button) in extra.buttons.iter().enumerate() {
        // (As the tiles: what doesn't divide in whole px is spread among them.)
        let end = x + (share * (n + 1) as f32).round() - rows.gap;
        let w = if rows.loose { (words.measure(label(button))?.0 + 2.0 * rows.high * 0.4).round().min((share - rows.gap).floor()) } else { end - left };
        parts.push((Shape { x: left, y, w, h: rows.high, r: rows.round }, Spot::Act(id, n)));
        left += w + rows.gap;
    }
    Ok(parts)
}

/// Those, on the card. `edge`: with a line of that colour around each.
pub(super) fn paint(dc: &Context, extra: &Extra, parts: &[(Shape, Spot)], words: &Text, ground: Color, edge: Option<Color>) -> Result<()> {
    for (at, spot) in parts {
        if let Spot::Act(..) | Spot::Answer(_) = spot {
            fill(dc, *at, ground)?;
            let thin = (at.h / 24.0).round().max(1.0);
            let sides = [Shape { h: thin, ..*at }, Shape { y: at.y + at.h - thin, h: thin, ..*at }, Shape { w: thin, ..*at }, Shape { x: at.x + at.w - thin, w: thin, ..*at }];
            edge.map_or(Ok(()), |edge| sides.into_iter().try_for_each(|side| fill(dc, side, edge)))?;
        }
        if let Spot::Act(_, n) = spot
            && let Some(button) = extra.buttons.get(*n)
        {
            let ((w, h), room) = (words.measure(label(button))?, at.w - at.h * 0.5);
            words.draw(dc, label(button), at.x + ((at.w - w.min(room)) / 2.0).round(), at.y + ((at.h - h) / 2.0).round(), room)?;
        }
    }
    Ok(())
}

/// The box on a card: what is over its ground.
pub(super) struct Answer {
    scale: f32,
    pen: Text,
    hint: String,
    /// The room of what is typed, px.
    wide: f32,
    /// While it has the keyboard.
    lit: Plate,
    line: Surface,
    caret: Plate,
    arrow: Surface,
    /// That it wasn't sent, at the line's end.
    sorry: Option<Surface>,
    /// Nothing has been written on it.
    new: bool,
}

impl Answer {
    /// On `card`, at `at` there. `pen`: what is typed is written with it, and `glyph` the arrow; `edge`: a line of that
    /// colour around it while it is open, and the caret as what is typed.
    pub fn new(painter: &Painter, card: &Surface, at: Shape, hint: &str, (pen, glyph): (&Text, &Text), scale: f32, edge: Option<Tint>) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let (wide, side) = (at.w - px(PAD) - at.h, at.h);
        // (A white box is as light as it gets.)
        let ink = pen.colour();
        let lit = Plate::new(painter, at, Color { A: if ink == WHITE { 17 } else { 0 }, ..WHITE })?.hidden()?;
        if let Some(colour) = edge {
            lit.edge_of(painter, px(2.0), colour)?;
        }
        let line = Surface::new(painter, wide as u32, at.h as u32)?;
        line.place(at.x + px(PAD), at.y)?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: ((at.h - px(CARET.1)) / 2.0).round(), w: px(CARET.0), h: px(CARET.1), r: px(1.0) }, if edge.is_some() { ink.into() } else { accent::LIVE })?;
        caret.visual().SetOpacity(0.0)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        let arrow = Surface::new(painter, side as u32, side as u32)?;
        let (w, h) = glyph.measure(SEND)?;
        arrow.paint(|dc| glyph.draw(dc, SEND, ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX))?;
        arrow.place(at.x + at.w - side, at.y)?;
        arrow.visual().SetOpacity(DIM)?;
        let on = card.visual().Children()?;
        on.InsertAtTop(lit.visual())?;
        on.InsertAtTop(line.visual())?;
        on.InsertAtTop(arrow.visual())?;
        let answer = Answer { scale, pen: pen.clone(), hint: hint.into(), wide, lit, line, caret, arrow, sorry: None, new: true };
        answer.write(&Field::default())?;
        Ok(answer)
    }

    /// What is typed, on its line; or the hint, dimmer.
    fn write(&self, field: &Field) -> Result<()> {
        let ink = self.pen.colour();
        // (The one of the Start menu's field is white.)
        let own = ink != WHITE;
        written(&self.line, &self.caret, &self.pen, field, if own { "" } else { &self.hint }, self.scale)?;
        if !own || !field.text().is_empty() {
            return Ok(());
        }
        let (pen, (wide, high)) = (self.pen.tinted(Color { A: 140, ..ink }), self.line.size());
        let h = pen.measure(&self.hint)?.1;
        self.line.paint(|dc| pen.draw(dc, &self.hint, 0.0, ((high as f32 - h) / 2.0).round(), wide as f32))
    }

    /// It says what is typed, and is as the draft is. What went is given back, to be kept until it has gone.
    fn follow(&mut self, painter: &Painter, draft: &Draft) -> Result<Option<Surface>> {
        self.new = false;
        let gone = self.sorry.take();
        if let Some(gone) = &gone {
            gone.leave()?;
        }
        let mut wide = self.wide;
        if draft.failed {
            let (word, pen) = (crate::say("Not sent", "No se ha enviado"), self.pen.tinted(Color { A: 168, ..self.pen.colour() }));
            let (w, h) = pen.measure(word)?;
            let sorry = Surface::new(painter, w as u32, h as u32)?;
            sorry.paint(|dc| pen.draw(dc, word, 0.0, 0.0, f32::MAX))?;
            sorry.place(self.wide - w, (self.line.size().1 as f32 - h) / 2.0)?;
            self.line.visual().Children()?.InsertAtTop(sorry.visual())?;
            sorry.enter(0.0, 0.0)?;
            wide -= w + (PAD * self.scale).round();
            self.sorry = Some(sorry);
        }
        self.line.resize(wide as u32, self.line.size().1)?;
        self.write(&draft.field)?;
        self.arrow.fade(if draft.field.text().is_empty() || draft.way == Way::Sending { DIM } else { 1.0 })?;
        self.line.fade(if draft.way == Way::Sending { DIM } else { 1.0 })?;
        let on = matches!(draft.way, Way::Open | Way::Ready);
        self.lit.show(if on { 1.0 } else { 0.0 }, 120)?;
        if on { self.caret.blink()? } else { self.caret.fade(0.0)? }
        Ok(gone)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// It has the keyboard.
    Open,
    /// Its card is open under the pointer: it has it from the first letter on, and holds nothing back until then.
    Ready,
    Left,
    /// The app is being told: nothing changes in it until it answers.
    Sending,
}

/// What is typed in a notification's box. One at a time has the keyboard (`Bar::draft`); the others with something in them wait (`Bar::drafts`).
pub(super) struct Draft {
    id: u32,
    field: Field,
    way: Way,
    failed: bool,
}

impl Draft {
    fn new(id: u32) -> Self { Draft { id, field: Field::long(LONG), way: Way::Left, failed: false } }

    fn writes(&self) -> bool { matches!(self.way, Way::Open | Way::Sending) }

    fn typed(&self) -> bool { !self.field.text().trim().is_empty() }
}

/// What a worker has to say of a box; `WM_REPLY` says that there is something.
pub enum Word {
    Pasted(String),
    /// The answer to that notification was taken by nobody.
    NotTaken(u32),
}

static WORDS: std::sync::Mutex<Vec<Word>> = std::sync::Mutex::new(Vec::new());

/// From any thread.
pub fn tell(word: Word) {
    WORDS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(word);
    crate::post(crate::WM_REPLY);
}

/// What they have said since the last time.
pub fn words() -> Vec<Word> {
    std::mem::take(&mut *WORDS.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
}

/// Whoever sent the notification `id`, which is being answered, may go on: then Windows has another of theirs, in place of that one or
/// beside it, and this is the one to answer now. (Of the same app and with the same title: what is typed goes to nobody else.) If that
/// one is just gone, it stays in the `list` with what was typed (`typed`: there is something): the next one may come a moment later.
/// Both are from the newest, and `held` is how they were.
pub fn goes_on(list: &mut Vec<Note>, held: &[Note], id: u32, typed: bool) -> Option<u32> {
    let at = held.iter().position(|n| n.id == id)?;
    let (was, there) = (&held[at], list.iter().any(|n| n.id == id));
    let older = if there { held } else { &held[at..] };
    let new = |n: &&Note| !older.iter().any(|o| o.id == n.id);
    let next = list.iter().find(|n| new(n) && n.app == was.app && n.title == was.title && n.extra.reply.is_some()).map(|n| n.id);
    if next.is_none() && !there && typed {
        let newer = list.iter().take_while(new).count();
        list.insert(newer, was.clone());
    }
    next
}

impl Bar {
    /// The box of that notification, if its card is there.
    fn answer_of(&mut self, id: u32) -> Option<&mut Answer> {
        if self.notice.is_some() {
            return self.notice.as_mut()?.answer(id);
        }
        match self.open {
            _ if self.in_blocks() || self.open == Some(Panel::Start) => self.start.as_mut()?.answer(id),
            Some(Panel::Home) => self.home.answer(id),
            Some(panel @ (Panel::Month | Panel::Widget(Widget::Notes))) => self.aside_of(panel).answer(id),
            _ => self.flyout_answer(id),
        }
    }

    /// Whether what is typed is for a notification's box.
    pub fn answering(&self) -> bool {
        self.draft.as_ref().is_some_and(Draft::writes)
    }

    /// The same, and whether the pointer may take it from there: nothing is typed in it yet.
    pub(super) fn answering_loose(&self) -> Option<bool> {
        self.draft.as_ref().filter(|d| d.writes()).map(|d| d.way == Way::Open && !d.typed())
    }

    /// Whether that letter (or Ctrl+V) is for the box of the card under the pointer, which nobody has clicked.
    pub fn answer_ready(&self, unit: u16) -> bool {
        (unit >= 0x20 && unit != 0x7F || unit == 0x16) && self.draft.as_ref().is_some_and(|d| d.way == Way::Ready) && !(self.noting() || self.calculating() || self.vaulting() || self.mail_writes() || self.naming())
    }

    /// It is written in from now on.
    pub fn answer_begins(&mut self) {
        if let Some(draft) = self.draft.as_mut().filter(|d| d.way == Way::Ready) { draft.way = Way::Open; }
    }

    /// And whose.
    pub(super) fn answering_to(&self) -> Option<u32> {
        self.draft.as_ref().filter(|d| d.writes()).map(|d| d.id)
    }

    /// The notification whose box has the keyboard, and whether there is something typed in it.
    pub fn typing_to(&self) -> Option<(u32, bool)> {
        self.draft.as_ref().filter(|d| d.way == Way::Open).map(|d| (d.id, d.typed()))
    }

    /// What is typed is for this notification from now on, of the same sender (`goes_on`). On a card the box stays as it is, and only
    /// what is over it changes.
    pub fn answer_goes_on(&mut self, id: u32) {
        let Some(draft) = &mut self.draft else { return };
        let was = std::mem::replace(&mut draft.id, id);
        if let Some(card) = &mut self.notice {
            card.renamed(was, id);
        }
    }

    /// Whether that key is. (Esc while it is being sent is the panel's; and of a box nobody has clicked, only Enter with something in it is its own.)
    pub fn answers(&self, key: usize) -> bool {
        self.draft.as_ref().is_some_and(|d| d.way == Way::Open || d.way == Way::Sending && key != ESC || d.way == Way::Ready && key == ENTER && d.typed())
    }

    /// The box, if it is there, is as the draft is.
    fn follow_draft(&mut self, painter: &Painter) -> Result<()> {
        let Some(draft) = self.draft.take() else { return Ok(()) };
        let gone = self.answer_of(draft.id).map(|answer| answer.follow(painter, &draft)).transpose()?.flatten();
        self.draft = Some(draft);
        if let Some(gone) = gone {
            self.bin(gone);
        }
        Ok(())
    }

    /// The cards have been laid out again: one that was made anew says what was typed in it. `there`: whether the panel still has that notification.
    pub(super) fn keep_draft(&mut self, painter: &Painter, there: impl Fn(u32) -> bool) -> Result<()> {
        self.drafts.retain(|d| there(d.id));
        if let Some(id) = self.draft.as_ref().map(|d| d.id) {
            if !there(id) {
                self.draft = None;
                self.start_caret(true)?;
            } else if self.answer_of(id).is_some_and(|answer| answer.new) {
                self.follow_draft(painter)?;
            }
        }
        self.ready_draft(painter)
    }

    /// The box of the card that is open under the pointer waits for what is typed, unless another is being written in. (Not in the Start menu:
    /// what is typed there is looked for, and would be sent to somebody.)
    fn ready_draft(&mut self, painter: &Painter) -> Result<()> {
        if self.answering() { return Ok(()) }
        let (under, is) = (self.card_open(), self.draft.as_ref().map(|d| (d.id, d.way == Way::Ready)));
        match under.filter(|id| self.open != Some(Panel::Home) && self.answer_of(*id).is_some()) {
            Some(id) if is == Some((id, true)) => Ok(()),
            Some(id) => {
                self.turn_to(painter, id)?;
                if let Some(draft) = &mut self.draft { draft.way = Way::Ready; }
                self.follow_draft(painter)
            }
            None if is.is_some_and(|is| is.1) => self.lay_by(painter),
            None => Ok(()),
        }
    }

    /// The draft is that notification's: with what was typed in it before, if anything was.
    fn turn_to(&mut self, painter: &Painter, id: u32) -> Result<()> {
        if self.draft.as_ref().is_some_and(|d| d.id != id) {
            self.lay_by(painter)?;
        }
        if self.draft.is_none() {
            let was = self.drafts.iter().position(|d| d.id == id).map(|at| self.drafts.swap_remove(at));
            self.draft = Some(was.unwrap_or_else(|| Draft::new(id)));
        }
        Ok(())
    }

    /// The box of that notification was clicked: it has the keyboard, and says what was typed in it before.
    pub fn answer(&mut self, painter: &Painter, id: u32) -> Result<()> {
        self.turn_to(painter, id)?;
        let Some(draft) = self.draft.as_mut().filter(|d| !d.writes()) else { return Ok(()) };
        draft.way = Way::Open;
        self.start_caret(false)?;
        self.follow_draft(painter)
    }

    /// The keyboard is no longer the box's.
    pub fn answer_left(&mut self, painter: &Painter) -> Result<()> {
        let Some(draft) = self.draft.as_mut().filter(|d| d.way == Way::Open) else { return Ok(()) };
        draft.way = Way::Left;
        // (One that was there only for what was typed goes.)
        crate::post(crate::WM_NOTES);
        self.start_caret(true)?;
        self.follow_draft(painter)
    }

    /// The keyboard is no box's. What was typed waits in its own.
    fn lay_by(&mut self, painter: &Painter) -> Result<()> {
        let Some(draft) = &mut self.draft else { return Ok(()) };
        draft.way = Way::Left;
        self.follow_draft(painter)?;
        self.drafts.extend(self.draft.take().filter(Draft::typed));
        self.start_caret(true)
    }

    /// Something was typed, or pasted.
    pub fn answer_typed(&mut self, painter: &Painter, units: impl Iterator<Item = u16>) -> Result<()> {
        self.answer_begins();
        let Some(draft) = self.draft.as_mut().filter(|d| d.way == Way::Open) else { return Ok(()) };
        let mut other = false;
        for unit in units {
            other |= draft.field.typed(unit);
        }
        if !other {
            return Ok(());
        }
        draft.failed = false;
        self.follow_draft(painter)
    }

    /// A key that isn't text: Esc leaves the box, and Enter gives the notification whose answer is to be sent.
    pub fn answer_key(&mut self, painter: &Painter, key: usize) -> Result<Option<u32>> {
        if key == ESC {
            self.answer_left(painter)?;
        }
        Ok(self.draft.as_ref().filter(|_| key == ENTER).map(|d| d.id))
    }

    /// What is typed for that notification is on its way. None: there is nothing to send, or it is already.
    pub fn answer_sent(&mut self, painter: &Painter, id: u32) -> Result<Option<String>> {
        let Some(draft) = self.draft.as_mut().filter(|d| d.id == id && d.way != Way::Sending && !d.field.text().trim().is_empty()) else { return Ok(None) };
        (draft.way, draft.failed) = (Way::Sending, false);
        let text = draft.field.text().to_string();
        self.follow_draft(painter)?;
        Ok(Some(text))
    }

    /// What was typed was taken: the box is empty, and is still written in.
    pub fn answer_anew(&mut self, painter: &Painter, id: u32) -> Result<()> {
        self.draft = None;
        self.answer(painter, id)
    }

    /// A worker says that.
    pub fn answer_told(&mut self, painter: &Painter, word: &Word) -> Result<()> {
        match word {
            Word::Pasted(text) => {
                // (It is one line: where the text had more, a space.)
                let line = text.split(['\r', '\n', '\t']).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
                self.answer_typed(painter, line.encode_utf16())
            }
            Word::NotTaken(id) => {
                let Some(draft) = self.draft.as_mut().filter(|d| d.id == *id && d.way == Way::Sending) else { return Ok(()) };
                (draft.way, draft.failed) = (Way::Open, true);
                self.follow_draft(painter)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_compose::Engine;
    use lumbak_core::toast::{Go, Reply};

    fn extra(buttons: usize, reply: bool) -> Extra {
        let go = || Go::App("made up".into());
        let buttons = (0..buttons).map(|n| Button { label: format!("A long enough button {n}"), go: go(), tone: Default::default() }).collect();
        Extra { buttons, reply: reply.then(|| Reply { input: "box".into(), hint: "Type".into(), go: go() }), ..Extra::default() }
    }

    #[test]
    fn what_is_typed_goes_on_with_the_same_sender() {
        let note = |id, title: &str| Note { id, app: "chat".into(), app_name: String::new(), title: title.into(), text: String::new(), when: std::time::UNIX_EPOCH, extra: std::sync::Arc::new(extra(0, true)) };
        let ids = |list: &[Note]| list.iter().map(|n| n.id).collect::<Vec<_>>();
        let held = [note(5, "Ann"), note(4, "Bob"), note(3, "Ann")];
        // Another in its place, and beside it.
        assert_eq!(goes_on(&mut vec![note(6, "Bob"), held[0].clone(), held[2].clone()], &held, 4, true), Some(6));
        assert_eq!(goes_on(&mut [&[note(6, "Bob")], &held[..]].concat(), &held, 4, false), Some(6));
        // Not somebody else's, nor one that was there before it, or already.
        assert_eq!(goes_on(&mut [&[note(6, "Cid")], &held[..]].concat(), &held, 4, true), None);
        assert_eq!(goes_on(&mut held.to_vec(), &held, 3, true), None);
        // It went first: it stays while there is something typed, and the next takes its place.
        let mut list = vec![note(6, "Cid"), held[0].clone(), held[2].clone()];
        assert_eq!((goes_on(&mut list.clone(), &held, 4, false), goes_on(&mut list, &held, 4, true)), (None, None));
        assert_eq!(ids(&list), [6, 5, 4, 3]);
        assert_eq!(goes_on(&mut vec![note(7, "Bob"), held[0].clone()], &list, 4, true), Some(7));
    }

    #[test]
    fn they_never_leave_their_room_nor_touch() -> Result<()> {
        let painter = Painter::new(&Engine::new()?)?;
        let words = Text::plain(&painter, 14.0, 400, WHITE)?;
        for loose in [false, true] {
            for n in 1..=5 {
                let rows = Rows { high: 32.0, step: 40.0, gap: 4.0, round: 0.0, loose };
                let all = parts(1, &extra(n, true), (12.0, 100.0), 341.0, &rows, &words)?;
                let buttons: Vec<Shape> = all.iter().filter(|p| matches!(p.1, Spot::Act(..))).map(|p| p.0).collect();
                assert!(buttons.len() == n && buttons.iter().all(|b| b.y == 140.0 && b.w > 0.0 && b.x + b.w <= 353.0), "{n} {loose}");
                assert!(buttons.windows(2).all(|b| b[1].x - (b[0].x + b[0].w) == 4.0), "{n} {loose}");
                assert!(loose || buttons[n - 1].x + buttons[n - 1].w == 353.0, "{n}");
            }
        }
        Ok(())
    }

    /// Nothing here is on any screen: only that Windows takes all that is asked of a box, from open to not sent.
    #[test]
    fn windows_takes_a_box_in_all_its_ways() -> Result<()> {
        let painter = Painter::new(&Engine::new()?)?;
        let (words, glyph) = (Text::plain(&painter, 14.0, 400, WHITE)?, Text::plain_glyphs(&painter, 14.0, WHITE)?);
        let card = Surface::new(&painter, 340, 120)?;
        let at = Shape { x: 12.0, y: 70.0, w: 316.0, h: 32.0, r: 0.0 };
        let mut answer = Answer::new(&painter, &card, at, "Type a reply", (&words, &glyph), 1.0, Some(accent::LIVE))?;
        let mut draft = Draft { id: 1, field: Field::long(LONG), way: Way::Open, failed: false };
        "hello ".repeat(60).encode_utf16().for_each(|unit| _ = draft.field.typed(unit));
        answer.follow(&painter, &draft)?;
        let whole = answer.line.size().0;
        draft.way = Way::Sending;
        answer.follow(&painter, &draft)?;
        (draft.way, draft.failed) = (Way::Open, true);
        answer.follow(&painter, &draft)?;
        assert!(answer.line.size().0 < whole && answer.sorry.is_some());
        draft.failed = false;
        assert!(answer.follow(&painter, &draft)?.is_some() && answer.line.size().0 == whole);
        Ok(())
    }

    #[test]
    fn windows_own_button_is_said_by_us() {
        assert!(!label(&Button { label: String::new(), go: Go::Dismiss, tone: Default::default() }).is_empty());
    }
}
