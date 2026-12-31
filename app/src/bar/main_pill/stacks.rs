//! The notifications of one app together, in the panels of our own looks (`home.rs`: the main pill's and `Bar::aside`): the newest on
//! its card, under it the edges of those behind, and on it, under when it came, a small key that says how many more they are, unfolds them
//! and folds them again. And in the place of the stack of an app that has just been turned off, that it was, with what undoes it.
//!
//! What opens it closes it from the same place. A panel that grows up has its foot still, so there the key is on the last card of the stack,
//! which comes out where the first was; in one that hangs, the first card is still, and has it. Beside a bar
//! at a side a panel is where it is folded, and grows to the side with more room (`Bar::stretched`). For all of that nothing else gives
//! way: an unfolded stack has the room that is left, and what doesn't fit is told in a number, and seen with the wheel (`Bar::stacks_roll`). Which go together and how many show is
//! `lumbak_core::stacks`'. Which are unfolded is forgotten as the panel shuts.
//!
//! **Nothing opens by itself under the pointer.** A card with more to it than a line (its text, its buttons, a box to answer in) has an arrow, which
//! shows all of it and puts it away again, from the same place too. Of a stack that unfolds the newest comes out so, for it to be answered
//! at once; folded, its one key is all it has. Where there isn't room for all that is open, those opened first are lines again.
use crate::bar::main_pill::home::{self, Home, Key, Part, Pieces, RAISED, Told, Way};
use crate::bar::*;
use lumbak_compose::Swing;
use lumbak_core::stacks;

/// How far the edge of each one behind sticks out, how much narrower than the one before it is at each side, and how bright.
const STEP: f32 = 5.0;
const IN: f32 = 10.0;
const FAINT: [u8; 2] = [24, 15];
const LOOSE: [u8; 2] = [44, 26];
/// How many are seen behind, and the room of their edges.
const BEHIND: usize = 2;
const EDGES: f32 = 10.0;
/// The key: how high, from its side to what it says, between that and its arrow, and from it to the sides of its card.
const HIGH: f32 = 22.0;
const PAD: f32 = 7.0;
const BETWEEN: f32 = 5.0;
const ASIDE: (f32, f32) = (10.0, 7.0);
/// How long one that goes back takes to fade: to be seen on its way.
const BACK: u32 = 170;

/// A stack as last told.
#[derive(Default)]
pub(in crate::bar) struct Pile {
    /// Who sends them, by name: what its cross clears goes by it too (`Note::sender`).
    who: String,
    app: String,
    /// Their places among the panel's, and Windows' ids: first the one on top.
    notes: Vec<usize>,
    ids: Vec<u32>,
    /// Its app was turned off, and that can still be undone.
    off: bool,
    /// It is unfolded; how many show under the first; and how many do unfolded, as things are.
    open: bool,
    shown: usize,
    fits: usize,
    /// How many newer ones the wheel has gone past: they are the last of `ids`, so that the first is the one on top. And it has just gone.
    past: usize,
    rolled: bool,
}

impl Pile {
    pub(in crate::bar) fn is_off(&self) -> bool {
        self.off
    }

    fn folded(&self) -> bool {
        self.ids.len() > 1 && !self.open
    }

    /// Which of its cards that show has its key, in a panel that grows `up` or doesn't: the one that is still as it unfolds.
    fn keyed(&self, up: bool) -> usize {
        if up { self.shown } else { 0 }
    }

    /// The card on which the key is that says that id, if it is this one's.
    pub(in crate::bar) fn key_on(&self, id: u32, up: bool) -> Option<u32> {
        self.ids.get(self.keyed(up)).copied().filter(|_| self.ids.first() == Some(&id))
    }
}

impl Bar {
    /// The panels with stacks, open.
    fn stacked(&self) -> Option<Panel> {
        self.open.filter(|panel| !self.flat() && (*panel == Panel::Home && !self.in_blocks() || matches!(panel, Panel::Month | Panel::Widget(Widget::Notes))))
    }

    pub(in crate::bar) fn pieces(&self, panel: Panel) -> &Pieces {
        match panel {
            Panel::Month => &self.dates,
            Panel::Widget(Widget::Notes) => &self.news.pieces,
            _ => &self.home,
        }
    }

    pub(in crate::bar) fn pieces_mut(&mut self, panel: Panel) -> &mut Pieces {
        if panel == Panel::Home { &mut self.home } else { self.aside_of(panel) }
    }

    /// Whether what is over the notifications shows: with any; with none while they are quiet, for it is where that is turned off (and otherwise if there is room, as the panel sees);
    /// and until the panel shuts after that, for what was clicked not to go from under the pointer.
    pub(in crate::bar) fn tops(&self, panel: Panel, home: &Home, any: bool) -> bool {
        let there = |is: fn(&Key) -> bool| self.open == Some(panel) && self.pieces(panel).parts.iter().any(|p| is(&p.key));
        any || home.quiet == Some(true) || home.quiet.is_some() && there(|k| matches!(k, Key::Quiet(_))) && !there(|k| matches!(k, Key::Note(..) | Key::Off(_)))
    }

    /// The first so many stacks of what `home` has, for that panel, but for those that the wheel has gone past.
    pub(in crate::bar) fn piles(&self, panel: Panel, home: &Home, most: usize) -> Vec<Pile> {
        let (pieces, answered) = (self.pieces(panel), self.answering_to());
        let unfolded = &pieces.unfolded;
        let senders: Vec<&str> = home.notes.iter().map(|n| n.5).collect();
        let mut piles: Vec<Pile> = stacks::of(&senders).into_iter().map(|mut notes| {
            let who = senders[notes[0]].to_string();
            let open = self.open == Some(panel) && unfolded.contains(&who);
            if !open {
                stacks::on_top(&mut notes, answered.and_then(|id| home.notes.iter().position(|n| n.0 == id)));
            }
            let past = pieces.past.iter().find(|p| open && p.0 == who).map_or(0, |p| p.1.min(notes.len() - 1));
            notes.rotate_left(past);
            Pile { past, app: home.notes[notes[0]].1.into(), ids: notes.iter().map(|n| home.notes[*n].0).collect(), off: home.off.is_some_and(|off| off.who == who), who, notes, open, ..Pile::default() }
        }).collect();
        // (Windows may have let go of them all as it was turned off.)
        if let Some(off) = home.off.filter(|_| !piles.iter().any(|p| p.off)) {
            piles.insert(off.place.min(piles.len()), Pile { who: off.who.into(), app: off.app.into(), off: true, ..Pile::default() });
        }
        // (Never past the last that show.)
        let skipped = if self.open == Some(panel) { pieces.skipped.get().min(piles.len().saturating_sub(pieces.piles.len().max(1))) } else { 0 };
        pieces.skipped.set(skipped);
        pieces.every.replace(piles.iter().map(|p| p.ids.len()).collect());
        piles.drain(..skipped);
        piles.truncate(most);
        piles
    }

    /// What `fits` of the stacks of that panel, told how much less room there is, and of what else gives way to them; and how high the line
    /// under them is, that tells how many more there are. Not where that would leave no room for one of them, or for the rest.
    pub(in crate::bar) fn with_rest(&self, panel: Panel, gap: f32, fits: impl Fn(f32) -> (usize, bool)) -> ((usize, bool), f32) {
        let (pieces, plain, line) = (self.pieces(panel), fits(0.0), self.px(HIGH) + gap);
        let less = if plain.0 > 0 && pieces.every.borrow().len() > plain.0 { fits(line) } else { (0, false) };
        let there = less.0 > 0 && less.1 == plain.1;
        pieces.line.set(there);
        if there { (less, line) } else { (plain, 0.0) }
    }

    /// How high it is folded.
    pub(in crate::bar) fn pile_high(&self, pile: &Pile) -> f32 {
        self.px(home::NOTE) + if pile.ids.len() > 1 && !pile.off { self.px(EDGES) } else { 0.0 }
    }

    /// The room for any one of the cards that show to be all there, or for one more of a stack: what else is in the panel leaves it, for
    /// there to be a way to see it and answer it.
    pub(in crate::bar) fn one_whole(&self, piles: &[Pile], home: &Home, inner: f32) -> Result<f32> {
        let another = if piles.iter().any(|p| p.ids.len() > 1) { self.px(home::NOTE + 6.0) } else { 0.0 };
        piles.iter().filter(|p| !p.off).filter_map(|p| p.notes.first()).try_fold(another, |most: f32, n| Ok(most.max(self.whole_high(&home.notes[*n], inner)? - self.px(home::NOTE))))
    }

    /// How much of the height of that panel isn't counted to place it beside a bar at a side, and how far up it goes for that: what is
    /// unfolded of its stacks, and a day over its month or under it.
    pub(in crate::bar) fn stretched(&self, panel: Panel) -> (f32, f32) {
        if !self.stands() || !matches!(panel, Panel::Home | Panel::Month | Panel::Widget(Widget::Notes)) {
            return (0.0, 0.0);
        }
        let (more, up) = self.pieces(panel).grown;
        let (day, over) = self.days.open.filter(|day| day.panel == panel).map_or((0.0, 0.0), |day| day.grown);
        (more + day, if up { more } else { 0.0 } + over)
    }

    /// Whether a panel of that size with all of it folded grows up as something of it unfolds, and how much there is to grow.
    pub(in crate::bar) fn growth(&self, panel: Panel, size: (f32, f32)) -> (bool, f32) {
        if !self.stands() {
            return (!self.screen.hangs(), if panel == Panel::Home { self.home_tall() } else { self.tallest() } - size.1);
        }
        let part = self.part_of(panel) as usize;
        let (row, from, air) = if self.apart() { (self.shapes(), 2, self.above()) } else { (self.in_row(), part, self.px(AROUND)) };
        let at = self.beside(row[from], self.above(), self.over_part(Some(panel), row[part]), size, air);
        let (over, under) = (at.y - air, self.screen.size().1 - air - at.y - size.1);
        // (With one unfolded already, the way it went.)
        let (grown, went) = self.pieces(panel).grown;
        let up = if grown > 0.0 && self.open == Some(panel) { went } else { over > under };
        (up, if up { over } else { under })
    }

    /// Those that are unfolded have the room there is, in a panel of that `size` with all of them folded and `gap` px from one card to the
    /// next, but for what one card needs to be all there: so none comes or goes as one opens. How much higher all of it makes it.
    pub(in crate::bar) fn give_room(&mut self, panel: Panel, home: &Home, piles: &mut [Pile], size: (f32, f32), gap: f32) -> Result<f32> {
        let (up, room) = self.growth(panel, size);
        let (opening, answered) = (self.open != Some(panel), self.answering_to().filter(|id| home.notes.iter().any(|n| n.0 == *id)));
        let (note, inner) = (self.px(home::NOTE), size.0 - if self.centered(panel) { 0.0 } else { 2.0 * self.px(home::EDGE) });
        let pieces = self.pieces_mut(panel);
        if opening {
            pieces.whole.clear();
            pieces.past.clear();
        }
        let rolled = pieces.rolled.take();
        let (mut whole, asked, mut unfolded) = (std::mem::take(&mut pieces.whole), pieces.asked.take().filter(|_| !opening), std::mem::take(&mut pieces.unfolded));
        // How much higher that one is with all of it there.
        let more = |id: u32| home.notes.iter().find(|n| n.0 == id).map_or(Ok(0.0), |n| Ok::<f32, windows::core::Error>(self.whole_high(n, inner)? - note));
        // The one just opened has the room first, and before it one that is being answered.
        for id in [asked, answered].into_iter().flatten() {
            whole.retain(|one| *one != id);
            whole.push(id);
        }
        // (For any one of those that show to be opened; and what is open stays so as a stack unfolds.)
        let one = piles.iter().filter(|p| !p.off).flat_map(|p| p.ids.iter().take(if unfolded.contains(&p.who) { p.ids.len() } else { 1 })).try_fold(0.0, |most: f32, id| Ok::<f32, windows::core::Error>(most.max(more(*id)?)))?;
        let all = whole.iter().filter(|_| asked.is_none()).try_fold(0.0, |all, id| Ok::<f32, windows::core::Error>(all + more(*id)?))?;
        // (On a low screen, one more of a stack goes before that.)
        let free = if answered.is_none() && room - one.max(all) < note + gap { room - all } else { room - one.max(all) };
        let place = |who: &String| piles.iter().position(|p| p.who == *who);
        let order: Vec<usize> = unfolded.iter().filter(|_| !opening).filter_map(place).collect();
        let under: Vec<Vec<f32>> = piles.iter().map(|p| vec![note + gap; if p.off { 0 } else { p.ids.len().saturating_sub(1) }]).collect();
        let (shown, left) = stacks::shown(&under, &order, free);
        unfolded.retain(|who| !opening && place(who).is_some_and(|n| shown[n] > 0));
        for (n, pile) in piles.iter_mut().enumerate() {
            pile.shown = shown[n];
            pile.open = shown[n] > 0;
            pile.rolled = rolled.as_ref() == Some(&pile.who);
            // (Never past the last that show.)
            let back = (pile.past + pile.shown + 1).saturating_sub(pile.ids.len()).min(pile.past);
            pile.past -= back;
            pile.notes.rotate_right(back);
            pile.ids.rotate_right(back);
            pile.fits = if pile.open { shown[n] } else { stacks::shown(&under[n..=n], &[0], left).0[0] };
        }
        let used = free - left;
        // (Folded, a stack shows the first line of its newest.)
        let seen = |id: u32| piles.iter().any(|p| !p.off && if p.folded() { answered == Some(id) && p.ids[0] == id } else { p.ids.iter().take(p.shown + 1).any(|i| *i == id) });
        let (mut own, mut open) = (0.0, Vec::new());
        for id in whole.into_iter().rev().filter(|id| seen(*id)) {
            let more = more(id)?;
            // (One with nothing more to show, or with no room for it, stays a line.)
            if more > 0.0 && own + more <= room - used {
                own += more;
                open.insert(0, id);
            }
        }
        let grown = own + used;
        let pieces = self.pieces_mut(panel);
        (pieces.unfolded, pieces.grown, pieces.whole) = (unfolded, (grown, up), open);
        pieces.past = piles.iter().filter(|p| p.past > 0).map(|p| (p.who.clone(), p.past)).collect();
        Ok(grown)
    }

    /// The stacks, one after another from `y` down, each piece as in the rest of the panel; and where they end.
    pub(in crate::bar) fn show_piles(&self, (painter, panel): (&Painter, Panel), home: &Home, piles: &[Pile], icons: &mut Icons, ((edge, mut y, inner), gap): ((f32, f32, f32), f32), told: &mut Told) -> Result<f32> {
        let pieces = self.pieces(panel);
        let up = pieces.grown.1;
        let loose = self.centered(panel);
        let under = |id: u32, y: f32, h: f32, told: &mut Told| if loose { self.backed(painter, id, Shape { x: edge, y, w: inner, h, r: self.card_round() }, told) } else { Ok(()) };
        for pile in piles {
            if pile.off {
                // (By nobody's id: one at a time can be undone.)
                under(0, y, self.px(home::NOTE), told)?;
                self.off_card(pile, icons, (edge, y, inner), told)?;
                y += self.px(home::NOTE) + gap;
                continue;
            }
            let many = pile.ids.len() > 1;
            for (n, note) in pile.notes[..=pile.shown].iter().map(|n| &home.notes[*n]).enumerate() {
                let id = note.0;
                let cross = if pile.folded() { Spot::Forget(id) } else { Spot::Dismiss(id) };
                let keyed = many && n == pile.keyed(up);
                let whole = self.whole_high(note, inner)?;
                // (One arrow on each card: a stack's own is for the newest too, where that has it.)
                let arrow = whole > self.px(home::NOTE) && !pile.folded() && (up || !keyed);
                let card = home::Card { cross, open: pieces.whole.contains(&id), up, near: pieces.near == Some(id), block: false, keyed: keyed || arrow };
                under(id, y, if card.open { whole } else { self.px(home::NOTE) }, told)?;
                let open = card.open;
                let high = self.note(painter, note, card, icons, (edge, y, inner), told)?;
                // (On the part of its card that is still as that opens.)
                let (mut right, low) = (edge + inner - self.px(ASIDE.0), y + if up { high } else { self.px(home::NOTE) });
                if keyed {
                    right = self.pile_key(pile, up, (right, low), told)? - self.px(4.0);
                }
                if arrow {
                    self.note_key((id, open), up, (right, low), told)?;
                }
                y += high;
                if many && n == pile.shown {
                    if pile.folded() {
                        self.behind(pile, (edge, y, inner), told)?;
                    }
                    y += self.px(EDGES);
                }
                y += gap;
            }
        }
        if pieces.line.get() {
            let (every, first) = (pieces.every.borrow(), pieces.skipped.get());
            let (over, under): (usize, usize) = (every[..first].iter().sum(), every[first + piles.len()..].iter().sum());
            // (As wide whatever it says, for the pointer to be still on it.)
            let (says, arrow) = if under > 0 { (format!("+{under}"), "\u{E70D}") } else { (format!("+{over}"), "\u{E70E}") };
            let sign = self.glyph.tinted(self.dim.colour());
            let words = self.dim.measure(&format!("+{}", every.iter().sum::<usize>()))?.0.ceil();
            let wide = words + 2.0 * self.px(PAD + BETWEEN) + self.px(BETWEEN) + sign.measure(arrow)?.0.ceil();
            let at = (edge + ((inner - wide) / 2.0).round(), y);
            if loose {
                self.backed(painter, u32::MAX, Shape { x: at.0, y, w: wide, h: self.px(HIGH), r: self.round(HIGH / 2.0) }, told)?;
            }
            told.show(Key::Rest(says.clone()), at, (wide, self.px(HIGH)), format!("{wide} {arrow}"), &mut |dc, spots| self.number(dc, spots, wide, (&says, arrow), Spot::Rest))?;
            y += self.px(HIGH) + gap;
        }
        Ok(y)
    }

    /// A key so `wide`, of a number, if there is one, and an arrow.
    fn number(&self, dc: &Context, spots: &mut home::Spots, wide: f32, (says, arrow): (&str, &str), spot: Spot) -> Result<()> {
        let px = |v: f32| self.px(v);
        let (key, middle, sign) = (Shape::of(wide, px(HIGH), self.round(HIGH / 2.0)), |high: f32| ((px(HIGH) - high) / 2.0).round(), self.glyph.tinted(self.dim.colour()));
        let ((w, h), (gw, gh)) = (self.dim.measure(says)?, sign.measure(arrow)?);
        fill(dc, key, home::RAISED)?;
        spots.push((key, spot));
        // (With no number, the arrow alone in the middle.)
        let from = ((wide - gw - if says.is_empty() { 0.0 } else { w + px(BETWEEN) }) / 2.0).round();
        self.dim.draw(dc, says, from, middle(h), w.ceil())?;
        sign.draw(dc, arrow, if says.is_empty() { from } else { from + w.ceil() + px(BETWEEN) }, middle(gh), f32::MAX)
    }

    /// Under a card: the edges of those behind it.
    fn behind(&self, pile: &Pile, (edge, y, inner): (f32, f32, f32), told: &mut Told) -> Result<()> {
        let (px, seen) = (|v: f32| self.px(v), (pile.ids.len() - 1).min(BEHIND));
        // (With no panel under them, as much as the glass of the cards.)
        let faint = if self.is_menu() { LOOSE } else { FAINT };
        told.show(Key::Behind(pile.who.clone()), (edge, y), (inner, px(EDGES)), seen.to_string(), &mut |dc, _| {
            // (Only what sticks out: the cards let through what is behind.)
            (0..seen).try_for_each(|n| {
                let (aside, foot, high) = (px(IN) * (n + 1) as f32, px(STEP) * (n + 1) as f32, px(32.0));
                fill(dc, Shape { x: aside, y: foot - high, w: inner - 2.0 * aside, h: high, r: self.card_round() }, Color { A: faint[n], ..WHITE })
            })
        })
    }

    /// The same of one alone, `open` or not: the arrow that shows all of it, or its first line.
    fn note_key(&self, (id, open): (u32, bool), up: bool, (right, low): (f32, f32), told: &mut Told) -> Result<()> {
        let px = |v: f32| self.px(v);
        let (arrow, sign) = (if up != open { "\u{E70E}" } else { "\u{E70D}" }, self.glyph.tinted(self.dim.colour()));
        let (w, h) = sign.measure(arrow)?;
        let wide = w.ceil() + 2.0 * px(PAD);
        told.show(Key::Whole(id, open), (right - wide, low - px(ASIDE.1) - px(HIGH)), (wide, px(HIGH)), arrow.to_string(), &mut |dc, spots| {
            let key = Shape::of(wide, px(HIGH), self.round(HIGH / 2.0));
            fill(dc, key, home::RAISED)?;
            spots.push((key, Spot::Whole(id)));
            sign.draw(dc, arrow, px(PAD), ((px(HIGH) - h) / 2.0).round(), f32::MAX)
        })
    }

    /// On a card, up to `right` and over its foot, `low`: how many more there are, and the arrow that shows them or puts them away. Where it begins.
    fn pile_key(&self, pile: &Pile, up: bool, (right, low): (f32, f32), told: &mut Told) -> Result<f32> {
        let px = |v: f32| self.px(v);
        let behind = pile.ids.len() - 1;
        let more = |many: usize| if many == 0 { String::new() } else { format!("+{many}") };
        let (says, other) = if pile.open { (more(behind - pile.shown - pile.past), more(behind)) } else { (more(behind), more(behind - pile.fits)) };
        // The arrow says which way they go; and it is as wide folded as it is unfolded, for the pointer to be still on it.
        let (arrow, opens) = (if up != pile.open { "\u{E70E}" } else { "\u{E70D}" }, pile.fits > 0);
        let sign = self.glyph.tinted(self.dim.colour());
        let ((w, h), (gw, _)) = (self.dim.measure(&says)?, sign.measure(arrow)?);
        let words = w.max(self.dim.measure(&other)?.0).ceil();
        let wide = words + 2.0 * px(PAD) + if opens { px(BETWEEN) + gw.ceil() } else { 0.0 };
        let at = (right - wide, low - px(ASIDE.1) - px(HIGH));
        let id = pile.ids[0];
        told.show(Key::More(pile.who.clone(), says.clone(), pile.open), at, (wide, px(HIGH)), format!("{id} {opens} {wide} {arrow}"), &mut |dc, spots| {
            if !opens {
                return self.dim.draw(dc, &says, px(PAD), ((px(HIGH) - h) / 2.0).round(), words);
            }
            self.number(dc, spots, wide, (&says, arrow), Spot::Group(id))
        })?;
        // (Over the cards that have come out since it was made.)
        let Some((key, cards)) = told.parts.split_last() else { return Ok(at.0) };
        if !key.new && cards.iter().any(|p| p.new && matches!(p.key, Key::Note(..))) {
            let (all, visual) = (told.stand.visual().Children()?, key.piece.surface.visual());
            all.Remove(visual)?;
            all.InsertAtTop(visual)?;
        }
        Ok(at.0)
    }

    /// In the place of its stack: whose notifications are off, and the way back.
    fn off_card(&self, pile: &Pile, icons: &mut Icons, (edge, y, inner): (f32, f32, f32), told: &mut Told) -> Result<()> {
        let (px, scale, soft) = (|v| self.px(v), self.screen.scale, self.soft());
        let high = px(home::NOTE);
        let icon = icons.get(&pile.app, px(home::FACE) as u32);
        told.show(Key::Off(pile.who.clone()), (0.0, y), (edge + inner, high), icon.is_some().to_string(), &mut |dc, spots| {
            fill(dc, Shape { x: edge, y: 0.0, w: inner, h: high, r: self.card_round() }, RAISED)?;
            match icon {
                Some(icon) => home::image(dc, icon, edge + px(home::INSET), px(home::INSET), px(home::FACE))?,
                None => _ = home::sign(dc, &self.glyph, scale, edge + px(home::INSET + 3.0), px(home::INSET + 4.0), "\u{EA8F}")?,
            }
            let (undo, off) = (crate::say("Undo", "Deshacer"), crate::say("Notifications are off", "Notificaciones desactivadas"));
            let x = edge + inner - px(home::INSET) - self.face.measure(undo)?.0 - px(26.0);
            spots.push((home::chip(dc, &self.face, scale, soft, x.round(), px(home::INSET + 4.0), undo)?, Spot::Allow));
            let ((_, th), (_, sh), from) = (self.face.measure(&pile.who)?, self.dim.measure(off)?, edge + px(home::WORDS));
            let (top, room) = (((high - th - sh) / 2.0).round(), x - from - px(8.0));
            self.face.draw(dc, &pile.who, from, top, room)?;
            self.dim.draw(dc, off, from, top + th, room)
        })
    }

    /// How each card that comes or goes does it, for `home::comes` and `home::goes`: out from behind the first of its stack, where that
    /// one was, or back there; and one that comes for a stack that is there takes its place at once.
    pub(in crate::bar) fn slides(&self, piles: &[Pile], parts: &mut [Part], old: &mut [Part], high: f32, swing: Swing) -> Result<()> {
        parts.iter().filter_map(|p| p.whole.as_ref()).try_for_each(|whole| whole.sash.go(whole.high, swing))?;
        let of = |part: &Part, ids: &[u32]| matches!(part.key, Key::Note(id, _) | Key::Pane(id) if ids.contains(&id));
        // (With the wheel they go along in their row: those that were there move, and the rest come and go at its ends.)
        for pile in piles.iter().filter(|p| !p.off && !p.rolled) {
            let Some(at) = parts.iter().position(|p| of(p, &pile.ids[..1])) else { continue };
            let (up, new) = (high - parts[at].y, parts[at].new);
            let was = if new { up } else { parts[at].piece.goes_up() };
            let own = |part: &Part| of(part, &pile.ids) || matches!(&part.key, Key::Behind(who) | Key::More(who, ..) if *who == pile.who);
            let there = old.iter().chain(parts.iter().filter(|p| !p.new)).any(own);
            for part in parts.iter_mut().filter(|p| p.new && there && of(p, &pile.ids[..1])) {
                part.way = Way::Over;
            }
            for part in parts.iter_mut().filter(|p| p.new && of(p, &pile.ids[1..])) {
                part.way = Way::From(was);
            }
            for part in old.iter_mut().filter(|p| of(p, &pile.ids)) {
                part.way = Way::Back(BACK);
                part.piece.go(part.x, up - self.px(STEP), swing)?;
            }
        }
        Ok(())
    }

    /// The stack whose first is that one unfolds, or folds: when its panel is next told.
    pub(in crate::bar) fn turn_pile(&mut self, id: u32) {
        let Some(panel) = self.stacked() else { return };
        let pieces = self.pieces_mut(panel);
        let Some((who, ids)) = pieces.piles.iter().find(|p| p.ids.first() == Some(&id)).map(|p| (p.who.clone(), p.ids.clone())) else { return };
        match pieces.unfolded.iter().position(|w| *w == who) {
            Some(at) => {
                pieces.unfolded.remove(at);
                pieces.past.retain(|p| p.0 != who);
                pieces.whole.retain(|one| !ids.contains(one));
            }
            None => {
                pieces.unfolded.push(who);
                pieces.asked = Some(id);
            }
        }
    }

    /// The wheel over one of them goes along its stack, if that is unfolded and not all of it fits; and else along the stacks. False: there is
    /// none there. It is seen when its panel is next told. (What is being written in stays.)
    pub fn stacks_roll(&mut self, at: (f32, f32), notches: f32) -> bool {
        let (Some(panel), Some(Hit::Home(spot))) = (self.stacked(), self.hit(at.0, at.1)) else { return false };
        let id = if let Spot::Group(id) = spot { Some(id) } else { home::card_of(spot) };
        if id.is_none() && spot != Spot::Rest {
            return false;
        }
        let answering = self.answering();
        let pieces = self.pieces_mut(panel);
        let pile = id.and_then(|id| pieces.piles.iter().find(|p| p.ids.contains(&id))).filter(|p| p.open && p.ids.len() > p.shown + 1);
        pieces.notch -= notches;
        let by = std::mem::replace(&mut pieces.notch, 0.0);
        if by.abs() < 1.0 {
            pieces.notch = by;
            return true;
        }
        let goes = |from: usize| from.saturating_add_signed(by.trunc() as isize);
        if answering {
        } else if let Some(pile) = pile {
            let (who, to) = (pile.who.clone(), goes(pile.past));
            pieces.past.retain(|p| p.0 != who);
            pieces.past.push((who.clone(), to));
            pieces.rolled = Some(who);
        } else {
            pieces.skipped.set(goes(pieces.skipped.get()));
        }
        true
    }

    /// The key under them: as many stacks further as show, or from the last back to the first. When their panel is next told.
    pub fn turn_rest(&mut self) {
        let Some(panel) = self.stacked() else { return };
        let pieces = self.pieces(panel);
        let (first, shown) = (pieces.skipped.get(), pieces.piles.len());
        pieces.skipped.set(if first + shown < pieces.every.borrow().len() { first + shown } else { 0 });
    }

    /// All of that notification shows, or no more than its first line: when its panel is next told.
    pub fn turn_note(&mut self, id: u32) {
        let Some(panel) = self.stacked() else { return };
        let pieces = self.pieces_mut(panel);
        match pieces.whole.iter().position(|one| *one == id) {
            Some(at) => _ = pieces.whole.remove(at),
            None => pieces.asked = Some(id),
        }
    }

    /// What the arrow of that one does, in words.
    pub(in crate::bar) fn note_says(&self, id: u32) -> Option<&'static str> {
        let open = self.pieces(self.stacked()?).whole.contains(&id);
        Some(if open { crate::say("Show less", "Mostrar menos") } else { crate::say("Show more", "Mostrar más") })
    }

    /// What the key of that stack does, in words.
    pub(in crate::bar) fn pile_says(&self, id: u32) -> Option<&'static str> {
        let pile = self.pieces(self.stacked()?).piles.iter().find(|p| p.ids.first() == Some(&id))?;
        Some(if pile.open && pile.ids.len() > pile.shown + 1 {
            crate::say("See fewer. The wheel shows the rest", "Ver menos. Con la rueda ves el resto")
        } else if pile.open { crate::say("See fewer", "Ver menos") } else { crate::say("See all", "Ver todas") })
    }

    /// The notification that was opened last, of those of which all shows.
    pub(in crate::bar) fn card_open(&self) -> Option<u32> { self.pieces(self.stacked()?).whole.last().copied() }

    /// Whether a click on that card opens it, and is not for its app: another was being answered, and it has something to be answered with.
    pub fn note_opens(&mut self, id: u32) -> bool {
        let Some(panel) = self.stacked() else { return false };
        let pieces = self.pieces(panel);
        let more = !pieces.whole.contains(&id) && pieces.parts.iter().any(|p| matches!(p.key, Key::Note(of, rows) if of == id && rows > 0));
        if more {
            if pieces.piles.iter().any(|p| p.folded() && p.ids[0] == id) { self.turn_pile(id) } else { self.turn_note(id) }
        }
        more
    }

    /// The notification a right click there is for, and what clears it: itself, or with the rest of its stack where that is folded.
    pub fn note_at_hand(&self, beneath: Option<Hit>) -> Option<(u32, Spot)> {
        let Some(Hit::Home(spot)) = beneath else { return None };
        let id = if let Spot::Group(id) = spot { id } else { home::card_of(spot)? };
        if self.noticed() {
            return Some((id, Spot::Dismiss(id)));
        }
        let pile = self.pieces(self.stacked()?).piles.iter().find(|p| p.ids.contains(&id))?;
        Some((id, if pile.folded() { Spot::Forget(id) } else { Spot::Dismiss(id) }))
    }
}

#[cfg(test)]
mod tests;
