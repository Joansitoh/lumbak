//! What was said, in Lumbi's panel: the person's at the right, its own at the left, the newest at the foot, by the box to type in.
//! It rolls, and always takes as much of the panel, so that nothing around it moves; only what is seen of it, or nearly, is
//! painted. A job's steps are over the line that folds them: that line stays under the pointer when they come and go. And in its place,
//! the list of the chats there are.
use super::rows::Turns;
use super::steps::{MOST, STEP, seen as around};
use super::*;
use lumbak_compose::{Roll, Swing, View};
use lumbak_core::lumbi::chats::{Chat, Turn};
use lumbak_core::lumbi::job::Line;
use lumbak_core::subview::{rolled, seen as shows};

/// How high it is, or as much as there is room for down to that.
const HIGH: (f32, f32) = (340.0, 120.0);
/// Under what is said, and under a line that belongs to what comes next.
const AIR: (f32, f32) = (14.0, 6.0);
/// How much of the line what the person said takes at most, and what is around it there.
const WIDE_: f32 = 0.86;
const PAD: (f32, f32) = (12.0, 8.0);
const FOLD: f32 = 24.0;
/// One of the list of chats, and the key to delete them all.
const CHAT: f32 = 52.0;
const ALL: f32 = 34.0;
/// A turn of the wheel, and how much of an end fades where it goes on.
const NOTCH: f32 = 68.0;
const SOFT: f32 = 28.0;
/// More lines than anything that is said has.
const LINES: usize = 4000;
/// The keys in the panel's head.
pub(super) const TOOL: f32 = 32.0;

/// A strip with its lines: of one chat, or the list.
struct Strip { roll: Roll, lines: Lines }

pub(in crate::bar) struct Talk {
    view: View,
    strip: Option<Strip>,
    /// Whether it is the list that is there; and of which chat it is.
    of: (bool, u32),
    size: (f32, f32),
    /// How long the strip is; and where the place is, from the panel's first line.
    long: f32,
    y: f32,
    /// The last thing said that it has told, whether something was asked, and whose steps were seen.
    last: u32,
    asked: bool,
    unfolded: Vec<u32>,
    /// From the strip's top.
    keys: Vec<(Shape, Key)>,
}

/// Something that was said: the words, and what is behind them if it was the person.
pub(in crate::bar) struct Said { pub(super) words: Surface, plate: Option<Plate>, says: String }

/// The line that folds the steps of a job.
pub(in crate::bar) struct Folds { arrow: Surface, open: bool }

/// The keys in the head: a new chat, and the list of them with what lights it. And the light under whatever key is pointed at, anywhere in the panel.
pub(in crate::bar) struct Tools { signs: [Surface; 3], light: Plate, under: start::Light }

enum What<'a> { You(&'a str), It(&'a str), Hint(&'static str), Before(usize), Step(&'a Line), Folds(&'a Turn, bool), Copy, Keys, Chat(&'a Chat), All }

/// A line of the strip: `id`, that of what was said, or 0 for what goes on now.
struct Item<'a> { key: String, id: u32, high: f32, air: f32, what: What<'a> }

/// How far up it is from its foot, once it `grew` that much: at the foot it stays there, and else what is read stays where it is. The
/// steps that come or go do it over their line.
fn up(was: f32, grew: f32, anew: bool, folds: bool) -> f32 {
    if anew || was < 1.0 { 0.0 } else if folds { was } else { was + grew }
}

/// When that was: the time if it is of today, or the day.
fn when(at: i64) -> String {
    let (then, now) = (crate::lang::local(at), crate::lang::local(crate::feeds::desk::now()));
    if (then.wYear, then.wMonth, then.wDay) == (now.wYear, now.wMonth, now.wDay) { crate::lang::time(Some(&then), false) } else { crate::lang::date(&then, windows::core::w!("d MMM")) }
}

/// Nothing else of it is told than its steps, or that it was stopped.
fn folds(turn: &Turn) -> bool { !turn.steps.is_empty() || turn.text.is_empty() || turn.end == Some(Phase::Stopped) }

impl Bar {
    fn lumbi_chat(&self) -> Option<&Talk> {
        self.widgets[OF as usize].rows.iter().find_map(|row| if let Has::Talk(talk) = &row.has { Some(&**talk) } else { None })
    }

    /// For the tests: the lines that are painted, and how far down it is rolled.
    #[cfg(test)]
    pub(super) fn lumbi_lines(&self) -> impl Iterator<Item = &Row> { self.lumbi_chat().and_then(|t| t.strip.as_ref()).into_iter().flat_map(|s| &s.lines.rows) }
    #[cfg(test)]
    pub(super) fn lumbi_scrolled(&self) -> Option<f32> { self.lumbi_chat()?.strip.as_ref().map(|s| s.roll.to()) }

    /// Where each key of the panel is, from its first line's corner: those that roll, as much as is seen of them.
    pub(in crate::bar) fn lumbi_keys(&self) -> Vec<(Shape, Key)> {
        let mut keys = self.lumbi.as_ref().map_or(Vec::new(), |face| face.keys.clone());
        if let Some(talk) = self.lumbi_chat() && let Some(strip) = &talk.strip {
            keys.extend(talk.keys.iter().filter_map(|(at, key)| shows((at.y, at.h), strip.roll.to(), talk.size.1, false).map(|(y, h)| (Shape { y: talk.y + y, h, ..*at }, *key))));
        }
        keys
    }

    /// The light goes under that key of the panel, or out. (The box to type in has its caret.)
    pub(in crate::bar) fn point_lumbi(&mut self, key: Option<Key>) -> Result<()> {
        let pad = self.px(8.0);
        let at = key.filter(|key| *key != Key::Field).and_then(|key| self.lumbi_keys().into_iter().rev().find(|k| k.1 == key)).map(|(at, key)| match key {
            // (These are lit past what they say, and the bin short of its line's end.)
            Key::Wake => Shape { x: at.x - pad, w: at.w + 2.0 * pad, ..at },
            Key::Steps(_) => Shape { x: at.x - pad / 2.0, w: at.w + pad, r: self.round(8.0), ..at },
            Key::Delete(Some(_)) if at.r == 0.0 => Shape { x: at.x + pad, y: at.y + pad.min(at.h / 4.0), w: at.w - 2.0 * pad, h: at.h - 2.0 * pad.min(at.h / 4.0), r: self.round(8.0) },
            _ => at,
        });
        let tools = self.widgets[OF as usize].rows.iter_mut().find_map(|row| if let Has::Tools(tools) = &mut row.has { Some(tools) } else { None });
        tools.map_or(Ok(()), |tools| tools.under.go(at))
    }

    /// How high what is said is, with that much room for the rest of the panel.
    pub(super) fn chat_high(&self, room: f32) -> f32 { self.px(HIGH.0).min(room).max(self.px(HIGH.1)).floor() }

    /// The wheel, over it. False: it isn't there, or there is no more of it.
    pub fn lumbi_rolls(&mut self, painter: &Painter, state: &Lumbi, (x, y): (f32, f32), notches: f32) -> Result<bool> {
        if self.opened() != Some(PANEL) { return Ok(false) }
        let (at, by) = (self.panel_at(PANEL), -notches * self.px(NOTCH));
        if x < at.x || x >= at.x + at.w || y < at.y || y >= at.y + at.h { return Ok(false) }
        let Some((roll, long, high)) = self.lumbi_chat().and_then(|t| t.strip.as_ref().filter(|_| t.long > t.size.1).map(|s| (&s.roll, t.long, t.size.1))) else { return Ok(false) };
        roll.go(rolled(roll.to(), by, long, high))?;
        self.lumbi_panel(state, painter)?;
        Ok(true)
    }

    /// The place of all that, `y` from the panel's first line, told again.
    pub(super) fn chat_row(&mut self, painter: &Painter, board: &mut Board, state: &Lumbi, asks: &[(Key, &'static str)], (y, high): (f32, f32)) -> Result<Row> {
        let size = (self.inner(), high);
        let mut row = match board.take("talk").filter(|row| matches!(&row.has, Has::Talk(talk) if talk.size == size)) {
            Some(row) => row,
            None => {
                let mut row = self.words(OF, "talk", (high, 1.0, 0.0), |_| Ok(()))?;
                let view = View::new(painter, size.0, high)?;
                row.piece.surface.visual().Children()?.InsertAtTop(view.visual())?;
                // (The letters or the screen may be others since the last time.)
                if let Some(face) = &mut self.lumbi { face.highs.clear(); }
                row.has = Has::Talk(Box::new(Talk { view, strip: None, of: (false, 0), size, long: 0.0, y, last: 0, asked: false, unfolded: Vec::new(), keys: Vec::new() }));
                row
            }
        };
        if let Has::Talk(talk) = &mut row.has {
            talk.y = y;
            self.chat_told(painter, talk, state, asks)?;
        }
        Ok(row)
    }

    fn chat_told(&mut self, painter: &Painter, talk: &mut Talk, state: &Lumbi, asks: &[(Key, &'static str)]) -> Result<()> {
        let ((wide, high), all) = (talk.size, &state.chats.all);
        let of = (state.looks, all.now().map_or(all.coming() - 1, |chat| chat.id));
        // Another chat, or the list: one strip goes and another comes.
        let fresh = talk.strip.is_none() || talk.of != of;
        if fresh {
            let strip = Strip { roll: talk.view.roll()?, lines: Lines::new(painter, wide)? };
            strip.lines.stand.visual().SetOpacity(1.0)?;
            strip.roll.hold(strip.lines.stand.visual())?;
            if let Some(old) = talk.strip.take() {
                leave(old.roll.visual())?;
                arrive(strip.roll.visual())?;
                self.bin(old);
            }
            (talk.strip, talk.of, talk.long, talk.last) = (Some(strip), of, 0.0, 0);
        }
        let Some(strip) = &mut talk.strip else { return Ok(()) };
        let items = if state.looks { self.chats_list(state)? } else { self.said_lines(state, asks, wide)? };
        let mut long = 0.0;
        let places: Vec<f32> = items.iter().map(|item| { let y = long; long += item.high + item.air; y }).collect();
        if items.last().is_some_and(|last| !matches!(last.what, What::Keys)) { long -= items.last().map_or(0.0, |last| last.air); }

        // Where it is rolled to: the list from its top, a chat from its foot, and shorter than its place it stands there.
        let (said, asked) = (all.turns().iter().filter(|t| t.you).map(|t| t.id).max().unwrap_or(0), !asks.is_empty());
        let at = strip.roll.to();
        let to = if state.looks { if fresh { 0.0 } else { at.min((long - high).max(0.0)) } } else {
            let up = up(talk.long - high - at, long - talk.long, fresh || said > talk.last || asked && !talk.asked, talk.unfolded != state.unfolded);
            long - high - up.clamp(0.0, (long - high).max(0.0))
        };
        let now = if fresh { to } else { strip.roll.now() };
        let (from, end) = (now.min(to) - high / 2.0, now.max(to) + 1.5 * high);

        let (mut keys, last) = (Vec::new(), talk.last);
        // (What was already there comes with no show when it is rolled to; but the steps that were just asked for.)
        let was = |item: &Item| fresh || item.id > 0 && item.id <= last && (talk.unfolded.contains(&item.id) || !state.unfolded.contains(&item.id));
        self.in_block(OF, &mut strip.lines, wide, |bar| {
            let mut board = bar.begin_lines(OF);
            let near: Vec<_> = items.iter().zip(places).filter(|(item, y)| y + item.high > from && *y < end).collect();
            let mut skip = match board.take("skip") { Some(row) => row, None => bar.words(OF, "skip", (0.0, 1.0, 0.0), |_| Ok(()))? };
            skip.takes(near.first().map_or(0.0, |(_, y)| *y));
            skip.new = false;
            board.push(skip);
            for (item, y) in near {
                let mut row = bar.chat_line(painter, &mut board, state, asks, (item, item.id > last), (y, &mut keys))?;
                row.takes(item.high + item.air);
                if row.new && was(item) {
                    row.piece.put(0.0, -y)?;
                    row.new = false;
                }
                board.push(row);
            }
            bar.end_lines(OF, board).map(drop)
        })?;
        // (As its lines go, so that one that stays where it is on the screen does.)
        if fresh { strip.roll.put(to)?; } else if (to - at).abs() >= 0.5 { strip.roll.go_as(to, Swing::alone())?; }
        talk.view.fades(&strip.roll, long, high, self.px(SOFT))?;
        (talk.keys, talk.long, talk.asked) = (keys, long, asked);
        talk.last = all.turns().iter().map(|t| t.id).max().unwrap_or(0);
        talk.unfolded.clone_from(&state.unfolded);
        Ok(())
    }

    /// How high those words are, of the person or not. What was said for good is measured once.
    fn said_high(&mut self, id: u32, text: &str, you: bool, wide: f32) -> Result<f32> {
        let known = self.lumbi.as_ref().and_then(|face| face.highs.get(&id)).filter(|_| id > 0);
        if let Some(high) = known { return Ok(*high) }
        let high = self.said_pen().high(text, if you { self.bubble(wide) } else { wide }, LINES)? + if you { 2.0 * self.px(PAD.1) } else { 0.0 };
        if id > 0 && let Some(face) = &mut self.lumbi { face.highs.insert(id, high); }
        Ok(high)
    }

    /// What is said is read, and is as light as that.
    fn said_pen(&self) -> Text { self.dim.tinted(WHITE) }

    /// How wide the person's words may be.
    fn bubble(&self, wide: f32) -> f32 { (wide * WIDE_).floor() - 2.0 * self.px(PAD.0) }

    /// The lines of the chat that is open, and of what goes on in it.
    fn said_lines<'a>(&mut self, state: &'a Lumbi, asks: &[(Key, &str)], wide: f32) -> Result<Vec<Item<'a>>> {
        let (air, close, step) = (self.px(AIR.0), self.px(AIR.1), self.px(STEP));
        let mut all = Vec::new();
        for turn in state.chats.all.turns() {
            let id = turn.id;
            if !turn.you && folds(turn) {
                let open = state.unfolded.contains(&id);
                if open { all.extend(turn.steps.iter().enumerate().map(|(n, line)| Item { key: format!("did {id} {n}"), id, high: step, air: 0.0, what: What::Step(line) })); }
                all.push(Item { key: format!("did {id}"), id, high: self.px(FOLD), air: if turn.text.is_empty() { air } else { close }, what: What::Folds(turn, open) });
            }
            if turn.text.is_empty() { continue }
            let high = self.said_high(id, &turn.text, turn.you, wide)?;
            all.push(Item { key: format!("{} {id}", if turn.you { "you" } else { "it" }), id, high, air, what: if turn.you { What::You(&turn.text) } else { What::It(&turn.text) } });
        }
        if let Some(job) = state.job.as_ref().filter(|job| job.end.is_none()) {
            let (before, lines) = around(job.lines(), MOST);
            if before > 0 { all.push(Item { key: format!("before {} {before}", job.id), id: 0, high: step, air: 0.0, what: What::Before(before) }); }
            all.extend(lines.iter().enumerate().map(|(n, line)| Item { key: format!("step {} {} {}", job.id, before + n, line.words), id: 0, high: step, air: 0.0, what: What::Step(line) }));
            if !lines.is_empty() && let Some(last) = all.last_mut() { last.air = air; }
        }
        let mut now = vec![(true, state.live.as_ref().and_then(|live| live.hearing())), (false, state.telling())];
        if state.live.as_ref().is_some_and(|live| live.over()) { now.reverse(); }
        for (you, text) in now {
            let Some(text) = text else { continue };
            all.push(Item { key: if you { "you now" } else { "it now" }.into(), id: 0, high: self.said_high(0, text, you, wide)?, air, what: if you { What::You(text) } else { What::It(text) } });
        }
        if state.answered().is_some() {
            if let Some(last) = all.last_mut() { last.air = close; }
            all.push(Item { key: "copy".into(), id: 0, high: self.px(rows::COPY), air: 0.0, what: What::Copy });
        }
        if !asks.is_empty() { all.push(Item { key: "keys".into(), id: 0, high: self.px(TALL), air: 0.0, what: What::Keys }); }
        if all.is_empty() {
            let hint = crate::say("Try “volume 40”, “open Paint” or “timer 5 min”.", "Prueba «volumen 40», «abre Paint» o «temporizador 5 min».");
            all.push(Item { key: "hint".into(), id: 0, high: self.dim.high(hint, wide, LINES)?, air: 0.0, what: What::Hint(hint) });
        }
        Ok(all)
    }

    /// The chats there are, the last one first, and the key to delete them.
    fn chats_list<'a>(&self, state: &'a Lumbi) -> Result<Vec<Item<'a>>> {
        let mut all: Vec<_> = state.chats.all.list().map(|chat| Item { key: format!("chat {} {} {}", chat.id, chat.when(), state.chats.all.is_open(chat.id)), id: chat.id, high: self.px(CHAT), air: self.px(4.0), what: What::Chat(chat) }).collect();
        all.push(if all.is_empty() {
            let none = crate::say("There are no chats yet", "Todavía no hay ningún chat");
            Item { key: "hint".into(), id: 0, high: self.dim.high(none, self.inner(), LINES)?, air: 0.0, what: What::Hint(none) }
        } else { Item { key: "all".into(), id: 0, high: self.px(ALL), air: 0.0, what: What::All } });
        Ok(all)
    }

    /// One of those lines, as it is now; and its keys, from `y`. `new`: until now it was what goes on.
    fn chat_line(&mut self, painter: &Painter, board: &mut Board, state: &Lumbi, asks: &[(Key, &'static str)], (item, new): (&Item, bool), (y, keys): (f32, &mut Vec<(Shape, Key)>)) -> Result<Row> {
        let (high, wide) = (item.high, self.inner());
        let was = board.take(&item.key);
        Ok(match &item.what {
            What::You(text) | What::It(text) => {
                let you = matches!(item.what, What::You(_));
                let was = was.or_else(|| board.take(if you { "you now" } else { "it now" }).filter(|_| new));
                self.said_row(painter, was, &item.key, text, you, high)?
            }
            What::Hint(text) => match was { Some(row) => row, None => self.words(OF, &item.key, (high, high, 0.0), |dc| self.dim.write(dc, text, (0.0, 0.0), wide, LINES))? },
            What::Before(before) => match was {
                Some(row) => row,
                None => {
                    let says = crate::say(format!("{before} steps before"), format!("{before} pasos antes"));
                    self.words(OF, &item.key, (high, high, 0.0), |dc| self.dim.draw(dc, &says, self.px(steps::WORDS), ((high - self.dim.measure(&says)?.1) / 2.0).round(), wide))?
                }
            },
            What::Step(line) => self.step_row(painter, was, &item.key, line)?,
            What::Folds(turn, open) => {
                let (row, at) = self.folds_row(painter, was, &item.key, turn, *open)?;
                if !turn.steps.is_empty() { keys.push((Shape { y, ..at }, Key::Steps(turn.id))); }
                row
            }
            What::Copy => {
                let (row, at) = self.copy_row(painter, was, state.copied.is_some())?;
                keys.push((Shape { y, ..at }, Key::Copy));
                row
            }
            What::Keys => {
                let (row, own) = self.keys_row(board, "asks", asks, 2, 0.0)?;
                keys.extend(own.into_iter().map(|(at, key)| (Shape { y, ..at }, key)));
                row
            }
            What::Chat(chat) => {
                let (sure, open) = (state.sure == Some(Some(chat.id)), state.chats.all.is_open(chat.id));
                let at = Shape { x: 0.0, y: 0.0, w: wide, h: high, r: self.round(10.0) };
                let (mut row, end) = match was {
                    Some(row) => (row, self.deletes(high)?),
                    None => {
                        let (pad, end) = (self.px(PAD.0), self.deletes(high)?);
                        let mut row = self.words(OF, &item.key, (high, high, 0.0), |dc| {
                            fill(dc, at, Color { A: 14, ..WHITE })?;
                            let (h, h2) = (self.face.measure("A")?.1, self.dim.measure("0")?.1);
                            let top = ((high - h - h2) / 2.0).round();
                            self.face.draw(dc, chat.title(), pad, top, end.x - 2.0 * pad)?;
                            let when = when(chat.when());
                            let when = if open { format!("{} · {when}", crate::say("Open now", "Abierto ahora")) } else { when };
                            self.dim.draw(dc, &when, pad, top + h, end.x - 2.0 * pad)
                        })?;
                        // (The one that goes on when the list is shut, by Windows' own mark of what is chosen.)
                        let mark = if open {
                            let mark = Plate::new(painter, Shape { x: 0.0, y: ((high - self.px(20.0)) / 2.0).round(), w: self.px(3.0), h: self.px(20.0), r: self.px(1.5) }, accent::LIVE)?;
                            row.piece.surface.visual().Children()?.InsertAtTop(mark.visual())?;
                            Some(mark)
                        } else { None };
                        row.has = Has::Turns(Box::new(Turns { words: [self.sign_of(painter, &row, high)?, self.sure_of(painter, &row, end)?], switch: None, _mark: mark, on: sure }.set()?));
                        (row, end)
                    }
                };
                row.turn(sure)?;
                keys.push((Shape { y, ..at }, Key::Chat(chat.id)));
                // (The word is wider than the sign, and begins further in: what is pressed is what is seen.)
                keys.push((if sure { Shape { y: y + end.y, ..end } } else { Shape { x: wide - high, y, w: high, h: high, r: 0.0 } }, Key::Delete(Some(chat.id))));
                row
            }
            What::All => {
                let says = [crate::say("Delete all chats", "Eliminar todos los chats"), crate::say("Press again to delete them all", "Pulsa otra vez para eliminarlos todos")];
                let sure = state.sure == Some(None);
                let at = Shape { x: 0.0, y: 0.0, w: wide, h: high, r: self.round(10.0) };
                let mut row = match was {
                    Some(row) => row,
                    None => {
                        let mut row = self.words(OF, &item.key, (high, high, 0.0), |_| Ok(()))?;
                        let one = |n: usize| -> Result<Surface> {
                            let word = Surface::new(painter, wide as u32, high as u32)?;
                            word.paint(|dc| {
                                fill(dc, at, if n == 1 { SURE } else { Color { A: 18, ..WHITE } })?;
                                let (w, h) = self.face.measure(says[n])?;
                                self.face.draw(dc, says[n], ((wide - w) / 2.0).round().max(0.0), ((high - h) / 2.0).round(), wide)
                            })?;
                            row.piece.surface.visual().Children()?.InsertAtTop(word.visual())?;
                            Ok(word)
                        };
                        row.has = Has::Turns(Box::new(Turns { words: [one(0)?, one(1)?], switch: None, _mark: None, on: sure }.set()?));
                        row
                    }
                };
                row.turn(sure)?;
                keys.push((Shape { y, ..at }, Key::Delete(None)));
                row
            }
        })
    }

    /// Where the word to delete a chat is, in its line.
    fn deletes(&self, high: f32) -> Result<Shape> {
        let (w, h) = self.dim.measure(crate::say("Delete?", "¿Eliminar?"))?;
        let (pad, air) = (self.px(10.0), self.px(8.0));
        let tall = h + 2.0 * self.px(6.0);
        Ok(Shape { x: self.inner() - air - w - 2.0 * pad, y: ((high - tall) / 2.0).round(), w: w + 2.0 * pad, h: tall, r: self.round(8.0) })
    }

    /// The bin at the end of that line.
    fn sign_of(&self, painter: &Painter, row: &Row, high: f32) -> Result<Surface> {
        let sign = Surface::new(painter, high as u32, high as u32)?;
        sign.paint(|dc| middle(dc, &Text::glyphs(painter, self.px(14.0), Color { A: 190, ..WHITE })?, "\u{E74D}", (0.0, 0.0), high))?;
        sign.place(self.inner() - high, 0.0)?;
        row.piece.surface.visual().Children()?.InsertAtTop(sign.visual())?;
        Ok(sign)
    }

    /// And what it turns into, that does it.
    fn sure_of(&self, painter: &Painter, row: &Row, at: Shape) -> Result<Surface> {
        let word = Surface::new(painter, at.w as u32, at.h as u32)?;
        word.paint(|dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, SURE)?;
            self.dim.tinted(WHITE).draw(dc, crate::say("Delete?", "¿Eliminar?"), self.px(10.0), self.px(6.0), at.w)
        })?;
        word.place(at.x, at.y)?;
        row.piece.surface.visual().Children()?.InsertAtTop(word.visual())?;
        Ok(word)
    }

    /// What one of the two said. (Other words in the same line are written over it: they are still coming.)
    fn said_row(&self, painter: &Painter, was: Option<Row>, key: &str, text: &str, you: bool, high: f32) -> Result<Row> {
        let (wide, pad) = (self.inner(), if you { (self.px(PAD.0), self.px(PAD.1)) } else { (0.0, 0.0) });
        let tall = high - 2.0 * pad.1;
        if was.as_ref().is_some_and(|row| matches!(&row.has, Has::Said(said) if said.says == text)) && let Some(mut row) = was {
            row.key = key.into();
            return Ok(row)
        }
        // (In more than a line it is as wide as it may be.)
        let (pen, room) = (self.said_pen(), if you { self.bubble(wide) } else { wide });
        let w = if you && tall <= 1.5 * pen.measure("0")?.1 { pen.measure(text)?.0.min(room) } else { room };
        let (x, at) = (wide - pad.0 - w, Shape { x: wide - w - 2.0 * pad.0, y: 0.0, w: w + 2.0 * pad.0, h: high, r: self.round(14.0) });
        let mut row = match was {
            Some(row) => row,
            None => {
                let mut row = self.words(OF, key, (high, 1.0, 0.0), |_| Ok(()))?;
                let on = row.piece.surface.visual().Children()?;
                let plate = if you { Some(Plate::new(painter, at, Color { A: 40, ..WHITE })?) } else { None };
                if let Some(plate) = &plate { on.InsertAtTop(plate.visual())?; }
                let words = Surface::new(painter, w.max(1.0) as u32, tall.max(1.0) as u32)?;
                words.place(x, pad.1)?;
                on.InsertAtTop(words.visual())?;
                row.has = Has::Said(Box::new(Said { words, plate, says: String::new() }));
                row
            }
        };
        row.key = key.into();
        if let Has::Said(said) = &mut row.has {
            said.words.resize(w as u32, tall as u32)?;
            said.words.paint(|dc| pen.write(dc, text, (0.0, 0.0), room, LINES))?;
            if !said.says.is_empty() {
                said.words.slide(x, pad.1)?;
                if let Some(plate) = &said.plate { plate.go(at)?; }
            }
            said.says = text.into();
        }
        Ok(row)
    }

    /// How a job ended, in how many steps; and where the key to see them is.
    fn folds_row(&self, painter: &Painter, was: Option<Row>, key: &str, turn: &Turn, open: bool) -> Result<(Row, Shape)> {
        let (high, side, many) = (self.px(FOLD), self.px(16.0), turn.steps.len());
        let end = turn.end.unwrap_or(Phase::Done);
        let says = match many {
            0 => status(end).to_string(),
            1 => format!("{} · {}", status(end), crate::say("1 step", "1 paso")),
            _ => format!("{} · {}", status(end), crate::say(format!("{many} steps"), format!("{many} pasos"))),
        };
        let (w, h) = self.dim.measure(&says)?;
        let x = self.px(steps::WORDS);
        let at = Shape { x: 0.0, y: 0.0, w: x + w + self.px(6.0) + side, h: high, r: 0.0 };
        let mut row = match was {
            Some(row) => row,
            None => {
                let mut row = self.words(OF, key, (high, high, 0.0), |dc| {
                    middle(dc, &Text::glyphs(painter, self.px(11.0), WHITE)?, if end == Phase::Done { "\u{E73E}" } else { "\u{E711}" }, (0.0, ((high - side) / 2.0).round()), side)?;
                    self.dim.draw(dc, &says, x, ((high - h) / 2.0).round(), f32::MAX)
                })?;
                if many > 0 {
                    let arrow = Surface::new(painter, side as u32, side as u32)?;
                    arrow.paint(|dc| middle(dc, &Text::glyphs(painter, self.px(9.0), WHITE)?, "\u{E70E}", (0.0, 0.0), side))?;
                    arrow.place(at.w - side, ((high - side) / 2.0).round())?;
                    row.piece.surface.visual().Children()?.InsertAtTop(arrow.visual())?;
                    if open { arrow.turn(180.0)?; }
                    row.has = Has::Folds(Box::new(Folds { arrow, open }));
                }
                row
            }
        };
        if let Has::Folds(folds) = &mut row.has && std::mem::replace(&mut folds.open, open) != open { folds.arrow.turn(if open { 180.0 } else { 0.0 })?; }
        Ok((row, at))
    }

    /// The keys in the panel's head, at its end; and where each is. They are off while something goes on, and a new chat while this
    /// one has nothing in it.
    pub(super) fn tools_row(&self, painter: &Painter, board: &mut Board, state: &Lumbi, top: f32) -> Result<(Row, [(Shape, Key); 3])> {
        let (side, wide) = (self.px(TOOL), self.inner());
        let at = |n: f32| Shape { x: wide - side * n - self.px(4.0) * (n - 1.0), y: top, w: side, h: side, r: self.round(8.0) };
        let row = match board.take("tools") {
            Some(row) => row,
            None => {
                let mut row = self.words(OF, "tools", (0.0, 1.0, 0.0), |_| Ok(()))?;
                let on = row.piece.surface.visual().Children()?;
                let light = Plate::new(painter, at(2.0), Color { A: 42, ..WHITE })?.hidden()?;
                on.InsertAtTop(light.visual())?;
                // (This is the panel's first row: what lights is under all that is written in it.)
                let under = start::Light::new(painter, Color { A: 30, ..WHITE })?;
                for plate in &under.plates { on.InsertAtBottom(plate.visual())?; }
                let sign = |sign: &str, at: Shape| -> Result<Surface> {
                    let one = Surface::new(painter, side as u32, side as u32)?;
                    one.paint(|dc| middle(dc, &self.glyph, sign, (0.0, 0.0), side))?;
                    one.place(at.x, at.y)?;
                    on.InsertAtTop(one.visual())?;
                    Ok(one)
                };
                row.has = Has::Tools(Box::new(Tools { signs: [sign("\u{E710}", at(3.0))?, sign("\u{E81C}", at(2.0))?, sign("\u{E921}", at(1.0))?], light, under }));
                row
            }
        };
        if let Has::Tools(tools) = &row.has {
            let off = [state.holds() || state.chats.all.now().is_none(), state.holds(), false];
            for (sign, off) in tools.signs.iter().zip(off) { sign.fade(if off { 0.4 } else { 1.0 })?; }
            tools.light.fade(if state.looks { 1.0 } else { 0.0 })?;
        }
        Ok((row, [(at(3.0), Key::New), (at(2.0), Key::Chats), (at(1.0), Key::Tuck)]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_at_its_foot_and_what_is_read_stays_where_it_is() {
        assert_eq!(up(0.0, 80.0, false, false), 0.0);
        assert_eq!(up(200.0, 80.0, false, false), 280.0);
        assert_eq!(up(200.0, 80.0, true, false), 0.0, "the person said something");
        // (The steps that come are over their line.)
        assert_eq!(up(200.0, 96.0, false, true), 200.0);
    }
}
