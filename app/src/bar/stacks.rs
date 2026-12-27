//! The notifications of one app together, in the panels of our own looks (`home.rs`: the main pill's and `Bar::aside`): the newest on
//! its card, under it the edges of those behind, and a key that says how many they are, unfolds them and folds them again. And in the
//! place of the stack of an app that has just been turned off, that it was, with what undoes it.
//!
//! What opens it closes it from the same place. A panel that grows up has its foot still, and the key is at the foot of the stack,
//! under all its cards; one that hangs has its head still, and the key stays under the first card, with the rest under it. Beside a bar
//! at a side a panel is where it is folded, and grows to the side with more room (`Bar::stretched`). For all of that nothing else gives
//! way: an unfolded stack has the room that is left, and what doesn't fit is told in a number. Which go together and how many show is
//! `lumbak_core::stacks`'. Which are unfolded is forgotten as the panel shuts.
use super::home::{self, Home, Key, Part, Pieces, RAISED, Told, Way};
use super::*;
use lumbak_compose::Swing;
use lumbak_core::stacks;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;

/// How far the edge of each one behind sticks out, how much narrower than the one before it is at each side, and how bright.
const STEP: f32 = 4.0;
const IN: f32 = 10.0;
const FAINT: [u8; 2] = [14, 12];
/// How many are seen behind, and the room of their edges.
const BEHIND: usize = 2;
const EDGES: f32 = 9.0;
/// The key: how high, and from its side to what it says, which is under the words of the cards.
const HIGH: f32 = 26.0;
const PAD: f32 = 13.0;
/// How long one that goes back takes to fade: to be seen on its way.
const BACK: u32 = 170;

/// How long the pointer rests on a card before it opens, and out of the panel before those that are open fold, ms.
const REST: u32 = 220;
const GONE: u32 = 320;

/// The pointer is still on that card, or out of the panel (none), in a moment: that is said to the loop, unless this is dropped before.
pub(super) struct Wait {
    timer: usize,
    of: Option<u32>,
}

impl Wait {
    fn new(of: Option<u32>) -> Wait {
        unsafe extern "system" fn over(_: HWND, _: u32, _: usize, _: u32) {
            crate::post(crate::WM_CARD);
        }
        Wait { timer: unsafe { SetTimer(None, 0, if of.is_some() { REST } else { GONE }, Some(over)) }, of }
    }
}

impl Drop for Wait {
    fn drop(&mut self) {
        unsafe { _ = KillTimer(None, self.timer) };
    }
}

/// A stack as last told.
#[derive(Default)]
pub(super) struct Pile {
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
}

impl Pile {
    pub(super) fn is_off(&self) -> bool {
        self.off
    }

    fn folded(&self) -> bool {
        self.ids.len() > 1 && !self.open
    }
}

/// What the key says of so many that don't show.
fn others(many: usize) -> String {
    let word = if many == 1 { crate::say("notification", "notificación") } else { crate::say("notifications", "notificaciones") };
    format!("+{many} {word}")
}

fn fewer(many: usize) -> String {
    let word = crate::say("See fewer", "Ver menos");
    if many == 0 { word.into() } else { format!("{word}  ·  {}", crate::say(format!("{many} more"), format!("{many} más"))) }
}

impl Bar {
    /// The panels with stacks, open.
    fn stacked(&self) -> Option<Panel> {
        self.open.filter(|panel| !self.flat() && (*panel == Panel::Home && !self.in_blocks() || matches!(panel, Panel::Month | Panel::Widget(Widget::Notes))))
    }

    pub(super) fn pieces(&self, panel: Panel) -> &Pieces {
        match panel {
            Panel::Month => &self.dates,
            Panel::Widget(Widget::Notes) => &self.news.pieces,
            _ => &self.home,
        }
    }

    fn pieces_mut(&mut self, panel: Panel) -> &mut Pieces {
        if panel == Panel::Home { &mut self.home } else { self.aside_of(panel) }
    }

    /// Whether what is over the notifications shows: with any; with none while they are quiet, for it is where that is turned off;
    /// and until the panel shuts after that, for what was clicked not to go from under the pointer.
    pub(super) fn tops(&self, panel: Panel, home: &Home, any: bool) -> bool {
        let there = |is: fn(&Key) -> bool| self.open == Some(panel) && self.pieces(panel).parts.iter().any(|p| is(&p.key));
        any || home.quiet == Some(true) || home.quiet.is_some() && there(|k| matches!(k, Key::Quiet(_))) && !there(|k| matches!(k, Key::Note(..) | Key::Off(_)))
    }

    /// The first so many stacks of what `home` has, for that panel.
    pub(super) fn piles(&self, panel: Panel, home: &Home, most: usize) -> Vec<Pile> {
        let (unfolded, answered) = (&self.pieces(panel).unfolded, self.answering_to());
        let senders: Vec<&str> = home.notes.iter().map(|n| n.5).collect();
        let mut piles: Vec<Pile> = stacks::of(&senders).into_iter().map(|mut notes| {
            let who = senders[notes[0]].to_string();
            let open = self.open == Some(panel) && unfolded.contains(&who);
            if !open {
                stacks::on_top(&mut notes, answered.and_then(|id| home.notes.iter().position(|n| n.0 == id)));
            }
            Pile { app: home.notes[notes[0]].1.into(), ids: notes.iter().map(|n| home.notes[*n].0).collect(), off: home.off.is_some_and(|off| off.who == who), who, notes, open, ..Pile::default() }
        }).collect();
        // (Windows may have let go of them all as it was turned off.)
        if let Some(off) = home.off.filter(|_| !piles.iter().any(|p| p.off)) {
            piles.insert(off.place.min(piles.len()), Pile { who: off.who.into(), app: off.app.into(), off: true, ..Pile::default() });
        }
        piles.truncate(most);
        piles
    }

    /// How high it is folded.
    pub(super) fn pile_high(&self, pile: &Pile) -> f32 {
        self.px(home::NOTE) + if pile.ids.len() > 1 && !pile.off { self.px(EDGES) + self.px(HIGH) } else { 0.0 }
    }

    /// The room for any one of the cards that show to be all there, or for one more of a stack: what else is in the panel leaves it, for
    /// there to be a way to see it and answer it.
    pub(super) fn one_whole(&self, piles: &[Pile], home: &Home, inner: f32) -> Result<f32> {
        let another = if piles.iter().any(|p| p.ids.len() > 1) { self.px(home::NOTE + 6.0) } else { 0.0 };
        piles.iter().filter(|p| !p.off).filter_map(|p| p.notes.first()).try_fold(another, |most: f32, n| Ok(most.max(self.whole_high(&home.notes[*n], inner)? - self.px(home::NOTE))))
    }

    /// How much of the height of that panel isn't counted to place it beside a bar at a side, and how far up it goes for that: what is
    /// unfolded of its stacks.
    pub(super) fn stretched(&self, panel: Panel) -> (f32, f32) {
        if !self.stands() || !matches!(panel, Panel::Home | Panel::Month | Panel::Widget(Widget::Notes)) {
            return (0.0, 0.0);
        }
        let (more, up) = self.pieces(panel).grown;
        (more, if up { more } else { 0.0 })
    }

    /// Whether a panel of that size with all of it folded grows up as something of it unfolds, and how much there is to grow.
    fn growth(&self, panel: Panel, size: (f32, f32)) -> (bool, f32) {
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
    /// next. How much higher they make it.
    pub(super) fn give_room(&mut self, panel: Panel, home: &Home, piles: &mut [Pile], size: (f32, f32), gap: f32) -> Result<f32> {
        let (up, room) = self.growth(panel, size);
        let (opening, answered) = (self.open != Some(panel), self.answering_to());
        // The cards that are all there: how much higher each is. One that is being answered is, before any other.
        let pieces = self.pieces_mut(panel);
        let (mut full, asked) = (std::mem::take(&mut pieces.full), pieces.asked.take());
        if opening {
            (pieces.rested, pieces.wait) = (None, None);
        }
        full.retain(|id| Some(*id) != answered);
        if let Some(id) = answered {
            full.insert(0, id);
        }
        let mut grown = Vec::new();
        for note in full.iter().filter(|_| !opening).filter_map(|id| home.notes.iter().find(|n| n.0 == *id)) {
            grown.push((note.0, self.whole_high(note, size.0 - 2.0 * self.px(home::EDGE))? - self.px(home::NOTE)));
        }
        if let Some((id, slack)) = asked {
            only(&mut grown, piles, (id, slack), up, answered);
        }
        let note = self.px(home::NOTE);
        let pieces = self.pieces_mut(panel);
        let mut unfolded = std::mem::take(&mut pieces.unfolded);
        let place = |who: &String| piles.iter().position(|p| p.who == *who);
        let order: Vec<usize> = unfolded.iter().filter(|_| !opening).filter_map(place).collect();
        // What of that doesn't fit, or has left no room for itself in its stack, is as the rest: from the last asked for.
        let first = |id: u32| piles.iter().any(|p| !p.off && p.ids.first() == Some(&id));
        let (under, shown, left, firsts) = loop {
            let more = |id: &u32| grown.iter().find(|g| g.0 == *id).map_or(0.0, |g| g.1);
            let firsts: f32 = grown.iter().filter(|g| first(g.0)).map(|g| g.1).sum();
            let under: Vec<Vec<f32>> = piles.iter().map(|p| p.ids.iter().skip(1).filter(|_| !p.off).map(|id| note + more(id) + gap).collect()).collect();
            let (shown, left) = stacks::shown(&under, &order, room - firsts);
            let seen = |id: u32| piles.iter().zip(&shown).any(|(p, shown)| !p.off && p.ids.iter().take(shown + 1).any(|i| *i == id));
            match grown.iter().rposition(|g| if first(g.0) { firsts > room } else { !seen(g.0) }) {
                Some(at) => _ = grown.remove(at),
                None => break (under, shown, left, firsts),
            }
        };
        unfolded.retain(|who| !opening && place(who).is_some_and(|n| shown[n] > 0));
        for (n, pile) in piles.iter_mut().enumerate() {
            pile.shown = shown[n];
            pile.open = shown[n] > 0;
            pile.fits = if pile.open { shown[n] } else { stacks::shown(&under[n..=n], &[0], left).0[0] };
        }
        let more = firsts + under.iter().zip(&shown).flat_map(|(under, shown)| &under[..*shown]).sum::<f32>();
        (pieces.unfolded, pieces.grown) = (unfolded, (more, up));
        pieces.full = grown.into_iter().map(|g| g.0).collect();
        Ok(more)
    }

    /// The stacks, one after another from `y` down, each piece as in the rest of the panel; and where they end.
    pub(super) fn show_piles(&self, (painter, panel): (&Painter, Panel), home: &Home, piles: &[Pile], icons: &mut Icons, ((edge, mut y, inner), gap): ((f32, f32, f32), f32), told: &mut Told) -> Result<f32> {
        let pieces = self.pieces(panel);
        let up = pieces.grown.1;
        for pile in piles {
            if pile.off {
                self.off_card(pile, icons, (edge, y, inner), told)?;
                y += self.px(home::NOTE) + gap;
                continue;
            }
            let many = pile.ids.len() > 1;
            for (n, note) in pile.notes[..=pile.shown].iter().map(|n| &home.notes[*n]).enumerate() {
                let id = note.0;
                let cross = if pile.folded() { Spot::Forget(id) } else { Spot::Dismiss(id) };
                let card = home::Card { cross, open: pieces.full.contains(&id), up, near: pieces.near == Some(id), block: false };
                y += self.note(painter, note, card, icons, (edge, y, inner), told)?;
                // (The key is under the first, or under the last: where it was with the stack folded.)
                if many && if up { n == pile.shown } else { n == 0 } {
                    self.pile_key(pile, up, (edge, y, inner), told)?;
                    y += self.px(EDGES) + self.px(HIGH);
                }
                y += gap;
            }
        }
        Ok(y)
    }

    /// Under a card: the edges of those behind, while they are, and the key.
    fn pile_key(&self, pile: &Pile, up: bool, (edge, y, inner): (f32, f32, f32), told: &mut Told) -> Result<()> {
        let px = |v: f32| self.px(v);
        let hidden = pile.ids.len() - 1 - pile.shown;
        if pile.folded() {
            let seen = hidden.min(BEHIND);
            told.show(Key::Behind(pile.who.clone()), (edge, y), (inner, px(EDGES)), seen.to_string(), &mut |dc, _| {
                // (Only what sticks out: the cards let through what is behind.)
                (0..seen).try_for_each(|n| {
                    let (aside, foot, high) = (px(IN) * (n + 1) as f32, px(STEP) * (n + 1) as f32, px(24.0));
                    fill(dc, Shape { x: aside, y: foot - high, w: inner - 2.0 * aside, h: high, r: self.round(12.0) }, Color { A: FAINT[n], ..WHITE })
                })
            })?;
        }
        let dim = &self.dim;
        let behind = pile.ids.len() - 1;
        let (says, other) = if pile.open { (fewer(hidden), others(behind)) } else { (others(behind), fewer(behind - pile.fits)) };
        // The arrow says which way they go; and it is as wide folded as it is unfolded, for the pointer to be still on it.
        let arrow = if up != pile.open { "\u{E70E}" } else { "\u{E70D}" };
        let sign = self.glyph.tinted(dim.colour());
        let ((w, h), (gw, gh)) = (dim.measure(&says)?, sign.measure(arrow)?);
        let wide = (w.max(dim.measure(&other)?.0) + 2.0 * px(PAD) + px(8.0) + gw).ceil().min(inner);
        let at = (edge + px(home::WORDS) - px(PAD), y + px(EDGES));
        let (id, opens) = (pile.ids[0], pile.fits > 0);
        told.show(Key::More(pile.who.clone(), says.clone()), at, (wide, px(HIGH)), format!("{id} {opens} {wide} {arrow}"), &mut |dc, spots| {
            let room = wide - 2.0 * px(PAD) - px(8.0) - gw;
            dim.draw(dc, &says, px(PAD), ((px(HIGH) - h) / 2.0).round(), room)?;
            if opens {
                sign.draw(dc, arrow, px(PAD) + w.min(room).ceil() + px(8.0), ((px(HIGH) - gh) / 2.0).round(), f32::MAX)?;
                spots.push((Shape { x: 0.0, y: 0.0, w: wide, h: px(HIGH), r: self.round(HIGH / 2.0) }, Spot::Group(id)));
            }
            Ok(())
        })
    }

    /// In the place of its stack: whose notifications are off, and the way back.
    fn off_card(&self, pile: &Pile, icons: &mut Icons, (edge, y, inner): (f32, f32, f32), told: &mut Told) -> Result<()> {
        let (px, scale, soft) = (|v| self.px(v), self.screen.scale, if self.flat() { 0.0 } else { 1.0 });
        let high = px(home::NOTE);
        let icon = icons.get(&pile.app, px(home::FACE) as u32);
        told.show(Key::Off(pile.who.clone()), (0.0, y), (edge + inner, high), icon.is_some().to_string(), &mut |dc, spots| {
            fill(dc, Shape { x: edge, y: 0.0, w: inner, h: high, r: px(home::ROUND) * soft }, RAISED)?;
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
    pub(super) fn slides(&self, piles: &[Pile], parts: &mut [Part], old: &mut [Part], high: f32, swing: Swing) -> Result<()> {
        parts.iter().filter_map(|p| p.whole.as_ref()).try_for_each(|whole| whole.sash.go(whole.high, swing))?;
        let of = |part: &Part, ids: &[u32]| matches!(part.key, Key::Note(id, _) if ids.contains(&id));
        for pile in piles.iter().filter(|p| !p.off) {
            let Some(at) = parts.iter().position(|p| of(p, &pile.ids[..1])) else { continue };
            let (up, new) = (high - parts[at].y, parts[at].new);
            let was = if new { up } else { parts[at].piece.goes_up() };
            let own = |part: &Part| of(part, &pile.ids) || matches!(&part.key, Key::Behind(who) | Key::More(who, _) if *who == pile.who);
            let there = old.iter().chain(parts.iter().filter(|p| !p.new)).any(own);
            if new && there {
                parts[at].way = Way::Over;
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
    pub(super) fn turn_pile(&mut self, id: u32) {
        let Some(panel) = self.stacked() else { return };
        let pieces = self.pieces_mut(panel);
        let Some(who) = pieces.piles.iter().find(|p| p.ids.first() == Some(&id)).map(|p| p.who.clone()) else { return };
        match pieces.unfolded.iter().position(|w| *w == who) {
            Some(at) => _ = pieces.unfolded.remove(at),
            None => pieces.unfolded.push(who),
        }
    }

    /// The pointer has moved, to there: a card it stays on opens, and those that are open fold once it is out of the panel. (Not for what
    /// comes under it by itself: one that opens would open another.)
    pub(super) fn rest_on_card(&mut self, at: Option<(f32, f32)>) {
        let Some(panel) = self.stacked() else { return };
        let (glass, answered) = (self.panel_at(panel), self.answering_to());
        let inside = at.is_some_and(|(x, y)| x >= glass.x && x < glass.x + glass.w && y >= glass.y && y < glass.y + glass.h);
        let pieces = self.pieces_mut(panel);
        let to = match pieces.near {
            Some(id) => (pieces.rested != Some(id)).then_some(Some(id)),
            None => (!inside && pieces.full.iter().any(|id| Some(*id) != answered)).then_some(None),
        };
        if pieces.wait.as_ref().map(|wait| wait.of) != to {
            pieces.wait = to.map(Wait::new);
        }
    }

    /// It stayed: whether anything is to change, when its panel is next told.
    pub fn note_rested(&mut self) -> bool {
        let waits = [&mut self.home, &mut self.dates, &mut self.news.pieces].map(|pieces| pieces.wait.take());
        let Some(wait) = waits.into_iter().flatten().next() else { return false };
        if self.stacked().is_none() || self.menu.is_some() {
            return false;
        }
        match wait.of {
            Some(id) => self.open_note(id),
            None => self.notes_fold(),
        }
        true
    }

    /// All of that notification shows, and the others are a line again: when its panel is next told.
    pub(super) fn open_note(&mut self, id: u32) {
        let Some(panel) = self.stacked() else { return };
        let Some(card) = self.home_spot(Spot::Note(id)) else { return };
        let (low, y) = (self.px(home::NOTE), self.pointer.map_or(card.y + card.h / 2.0, |at| at.1));
        let pieces = self.pieces_mut(panel);
        // How far it can go towards what is still of the panel, and have the pointer on it: what it is higher already is no more way.
        let slack = if pieces.grown.1 { y - card.y } else { card.y + card.h - y } - (card.h - low);
        pieces.full.retain(|full| *full != id);
        pieces.full.insert(0, id);
        (pieces.asked, pieces.rested) = (Some((id, slack)), Some(id));
    }

    /// Each is a line again.
    pub(super) fn notes_fold(&mut self) {
        let Some(panel) = self.stacked() else { return };
        let pieces = self.pieces_mut(panel);
        pieces.full.clear();
        pieces.rested = None;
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

/// Of those that are all there, and how much higher each is, only the one asked for; and one that is being answered. But a card between it and
/// what is still of the panel, whose foot that is with `up`, takes it along as it folds: not so far that the pointer is left on another.
fn only(grown: &mut Vec<(u32, f32)>, piles: &[Pile], (id, slack): (u32, f32), up: bool, answered: Option<u32>) {
    let own = grown.iter().find(|g| g.0 == id).map_or(0.0, |g| g.1);
    if own == 0.0 {
        // (It hides nothing.)
        return grown.retain(|g| g.0 != id);
    }
    let place = |id: u32| piles.iter().flat_map(|p| &p.ids).position(|i| *i == id);
    let mut goes = 0.0;
    grown.retain(|(other, more)| {
        if *other == id || Some(*other) == answered {
            return true;
        }
        if up != (place(*other) > place(id)) {
            return false;
        }
        let stays = goes + more - own > slack;
        goes += if stays { 0.0 } else { *more };
        stays
    });
}

#[cfg(test)]
mod tests {
    use super::super::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::edge::Edge;
    use lumbak_core::month::Date;
    use lumbak_core::settings::{Look, News, Settings};
    use lumbak_core::toast::{Extra, Go, Reply};

    const PLACES: [(News, Panel); 3] = [(News::Pill, Panel::Home), (News::Own, Panel::Widget(Widget::Notes)), (News::Clock, Panel::Month)];
    const SCREEN: (i32, i32) = (1920, 1080);

    /// What there is, told to a bar that isn't there: an id and the number of the app that sent it. Every third can be answered.
    struct Told<'a> {
        notes: &'a [(u32, usize)],
        quiet: bool,
        off: Option<(usize, usize)>,
    }

    fn tell(t: &mut Seen, panel: Panel, Told { notes, quiet, off }: Told) -> Result<()> {
        let extra = |id: u32| Extra { reply: id.is_multiple_of(3).then(|| Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("answer".into()) }), ..Extra::default() };
        let held: Vec<(u32, String, String, Extra)> = notes.iter().map(|(id, app)| (*id, Seen::app(*app), format!("Made-up app {app}"), extra(*id))).collect();
        let title = |id: u32| ["Somebody", "Nobody in particular"][id as usize % 2];
        let all: Vec<home::Noted> = held.iter().map(|(id, app, who, extra)| (*id, &app[..], title(*id), if id.is_multiple_of(3) { "This is a made-up message that has a lot more to say than what there is room for on one line, and goes on for a while" } else { "This is a made-up message" }, extra, &who[..], std::time::SystemTime::now())).collect();
        let from: Vec<&str> = all.iter().map(|n| n.1).collect();
        t.bar.heard(&t.painter, &mut t.icons, &from, 0)?;
        let whose = off.map(|(app, place)| (format!("Made-up app {app}"), Seen::app(app), place));
        let off = whose.as_ref().map(|(who, app, place)| home::Off { who, app, place: *place });
        let home = Home { greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 27 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &all, quiet: Some(quiet), off, volume: None };
        if panel == Panel::Home { t.bar.head(&t.painter, &home, &mut t.icons) } else { t.bar.aside(&t.painter, panel, &home, &mut t.icons) }
    }

    fn has(notes: &[(u32, usize)]) -> Told<'_> {
        Told { notes, quiet: false, off: None }
    }

    fn open(look: Look, position: Edge, (notifications, panel): (News, Panel), scale: f32, notes: &[(u32, usize)]) -> Result<Seen> {
        open_as(Settings { look, position, notifications, calendar_on_clock: true, ..Settings::default() }, panel, scale, notes)
    }

    fn open_as(chosen: Settings, panel: Panel, scale: f32, notes: &[(u32, usize)]) -> Result<Seen> {
        let mut t = Seen::on(chosen, scale, SCREEN)?;
        t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
        t.painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
        tell(&mut t, panel, has(notes))?;
        t.bar.open(Some(panel))?;
        tell(&mut t, panel, has(notes))?;
        Ok(t)
    }

    fn everywhere() -> impl Iterator<Item = (Look, Edge, (News, Panel))> {
        [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.into_iter().flat_map(move |edge| PLACES.map(|place| (look, edge, place))))
    }

    fn cards(t: &Seen) -> Vec<u32> {
        let mut cards: Vec<(Shape, u32)> = t.bar.spots.iter().filter_map(|(at, spot)| if let Spot::Note(id) = spot { Some((*at, *id)) } else { None }).collect();
        cards.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        assert!(cards.windows(2).all(|two| two[0].0.y + two[0].0.h <= two[1].0.y), "one over another");
        cards.into_iter().map(|card| card.1).collect()
    }

    fn there(t: &Seen, spot: Spot) -> bool {
        t.bar.spots.iter().any(|s| s.1 == spot)
    }

    fn whole(t: &Seen, panel: Panel) -> bool {
        let at = t.bar.panel_at(panel);
        at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SCREEN.0 as f32 && at.y + at.h <= SCREEN.1 as f32
    }

    /// The owner's rule: what unfolds a stack is on the screen where what folds it is, and with the panel still whole on it.
    #[test]
    fn its_key_stays_under_the_pointer_at_every_edge() -> Result<()> {
        let notes = [(12, 0), (11, 1), (10, 0), (8, 0), (7, 2), (5, 0)];
        for (look, edge, place) in everywhere() {
            for scale in [1.0, 1.25, 1.5] {
                let of = format!("{look:?} {edge:?} {:?} {scale}", place.0);
                let mut t = open(look, edge, place, scale, &notes)?;
                // (On a low screen not all of them fit with the rest of the panel.)
                let first = cards(&t);
                assert!(first == [12, 11, 7] || scale == 1.5 && first.starts_with(&[12]), "{of} {first:?}");
                let (key, panel) = (t.bar.home_spot(Spot::Group(12)), t.bar.panel_at(place.1));
                assert!(key.is_some() && there(&t, Spot::Forget(12)) && !there(&t, Spot::Group(11)), "{of}");
                // (Beside a bar at a side it grows to one side of where it is: on a low screen that may be too little for any more.)
                let low = scale == 1.5 && matches!(edge, Edge::Left | Edge::Right);
                assert!(!there(&t, Spot::Answer(12)), "{of}");
                t.bar.open_note(12);
                tell(&mut t, place.1, has(&notes))?;
                assert!(low || there(&t, Spot::Answer(12)), "{of}");
                t.bar.notes_fold();
                tell(&mut t, place.1, has(&notes))?;
                t.bar.unfold_app(12);
                tell(&mut t, place.1, has(&notes))?;
                let (seen, wider) = (cards(&t), t.bar.panel_at(place.1));
                assert!(seen.len() > first.len() && seen.starts_with(&[12, 10]) && seen.ends_with(&first[1..]), "{of} {seen:?}");
                assert!(wider.h > panel.h && whole(&t, place.1) && t.bar.glass_of(place.1).to() == wider, "{of} {wider:?}");
                assert_eq!(t.bar.home_spot(Spot::Group(12)), key, "{of}");
                assert!(there(&t, Spot::Dismiss(12)) && there(&t, Spot::Dismiss(10)) && !there(&t, Spot::Forget(12)), "{of}");
                if scale == 1.0 {
                    looked_at(&t, &format!("stacks-open-{look:?}-{edge:?}-{:?}", place.0))?;
                }
                // Nothing is painted for what is there.
                tell(&mut t, place.1, has(&notes))?;
                assert!(t.bar.pieces(place.1).parts.iter().all(|part| !part.new), "{of}");
                t.bar.unfold_app(12);
                tell(&mut t, place.1, has(&notes))?;
                assert!(t.bar.home_spot(Spot::Group(12)) == key && t.bar.panel_at(place.1) == panel && cards(&t) == first, "{of}");
                if scale == 1.0 {
                    looked_at(&t, &format!("stacks-{look:?}-{edge:?}-{:?}", place.0))?;
                }
                // It isn't kept.
                t.bar.unfold_app(12);
                t.bar.open(None)?;
                tell(&mut t, place.1, has(&notes))?;
                assert_eq!(cards(&t), first, "{of}");
            }
        }
        Ok(())
    }

    /// A card opens by itself under the pointer, which is still on it whatever else is open: with its box to answer in, and nothing painted
    /// again; and out of the panel they are lines again.
    #[test]
    fn a_card_opens_under_the_pointer() -> Result<()> {
        let notes = [(12, 0), (11, 1), (9, 2), (6, 0), (3, 1)];
        for (look, edge, place) in everywhere() {
            for scale in [1.0, 1.5] {
                let of = format!("{look:?} {edge:?} {:?} {scale}", place.0);
                let mut t = open(look, edge, place, scale, &notes)?;
                let shut = t.bar.panel_at(place.1);
                // (Where there isn't room for two, one at a time.)
                for (n, (id, down)) in [(12, 0.5), (9, 0.1), (12, 0.9), (9, 0.9), (11, 0.5), (12, 0.1)].into_iter().enumerate() {
                    let Some(at) = t.bar.home_spot(Spot::Note(id)).filter(|_| t.bar.pieces(place.1).rested != Some(id)) else { continue };
                    let over = (at.x + 4.0, at.y + at.h * down);
                    t.bar.point(Some(over))?;
                    assert!(t.bar.pieces(place.1).wait.is_some(), "{of} {n}");
                    assert!(t.bar.note_rested() && !t.bar.note_rested());
                    tell(&mut t, place.1, has(&notes))?;
                    assert!(t.bar.beneath(over.0, over.1) == Some(Hit::Home(Spot::Note(id))) && whole(&t, place.1), "{of} {n}: not under the pointer");
                    assert!(t.bar.pieces(place.1).parts.iter().all(|part| !part.new), "{of} {n}");
                    // (The second has no more to it than a line: it changes nothing.)
                    assert!(id == 11 || there(&t, Spot::Answer(id)) || scale > 1.0, "{of} {n}");
                    // What came under the pointer by itself opens nothing.
                    t.bar.point_again()?;
                    assert!(t.bar.pieces(place.1).wait.is_none(), "{of} {n}");
                    if scale == 1.0 && n < 2 {
                        looked_at(&t, &format!("whole-{look:?}-{edge:?}-{:?}-{id}", place.0))?;
                    }
                }
                t.bar.point(Some((shut.x + 30.0, shut.y + 30.0)))?;
                t.bar.point(None)?;
                assert!(t.bar.note_rested() || scale > 1.0, "{of}");
                tell(&mut t, place.1, has(&notes))?;
                assert!(t.bar.panel_at(place.1) == shut && !there(&t, Spot::Answer(12)), "{of}");
                // It isn't kept.
                t.bar.open_note(12);
                tell(&mut t, place.1, has(&notes))?;
                t.bar.open(None)?;
                tell(&mut t, place.1, has(&notes))?;
                assert!(!there(&t, Spot::Answer(12)), "{of}");
            }
        }
        Ok(())
    }

    /// With the pointer on a card its keys are there, and when it came isn't; only on that one.
    #[test]
    fn a_card_has_its_keys_under_the_pointer() -> Result<()> {
        use lumbak_core::{blocks::{Menu, Style}, quick::Tile, settings::StartMenu};
        // (With a Start menu of blocks in the main pill too, which isn't open: that one is what the pill's panel is, and lights its own.)
        let blocks = Menu::of(Style::Work.laid(), 6);
        for (n, (start_menu, start_blocks)) in [(StartMenu::default(), Menu::default()), (StartMenu::Pill, blocks)].into_iter().enumerate() {
            for (at, (notifications, panel)) in PLACES.into_iter().enumerate().skip(n) {
                let chosen = Settings { start_menu, start_blocks: start_blocks.clone(), notifications, calendar_on_clock: true, ..Settings::default() };
                let mut t = open_as(chosen, panel, 1.0, &[(3, 0), (2, 1)])?;
                for (what, spot, near) in [("card", Spot::Dismiss(3), Some(3)), ("head", Spot::Tile(Tile::Quiet), None)] {
                    let key = t.bar.home_spot(spot).unwrap();
                    t.bar.point(Some((key.x + key.w / 2.0, key.y + key.h / 2.0)))?;
                    assert!(t.bar.pieces(panel).lights() == Some(spot) && t.bar.pieces(panel).near == near, "{at} {n}");
                    looked_at(&t, &format!("whole-near-{at}-{n}-{what}"))?;
                }
                t.bar.point(None)?;
                assert_eq!(t.bar.pieces(panel).near, None);
            }
        }
        Ok(())
    }

    /// Two unfolded: each folds where it is, whichever was the first.
    #[test]
    fn one_folds_with_another_unfolded() -> Result<()> {
        let notes = [(22, 0), (20, 1), (19, 0), (17, 1), (16, 2)];
        for (edge, place) in Edge::ALL.into_iter().flat_map(|edge| PLACES.map(|place| (edge, place))) {
            let mut t = open(Look::Islands, edge, place, 1.0, &notes)?;
            for id in [22, 20, 22, 20] {
                let key = t.bar.home_spot(Spot::Group(id));
                t.bar.unfold_app(id);
                tell(&mut t, place.1, has(&notes))?;
                assert!(key.is_some() && t.bar.home_spot(Spot::Group(id)) == key && whole(&t, place.1), "{edge:?} {:?} {id}", place.0);
            }
        }
        Ok(())
    }

    /// Where there isn't room for all, what is there stays, and the rest are told in a number; with none at all, the key only tells it.
    #[test]
    fn what_does_not_fit_is_a_number() -> Result<()> {
        let many: Vec<(u32, usize)> = (0..40).map(|n| (100 - n, 0)).chain([(1, 1), (2, 2)]).collect();
        for scale in [1.0, 2.0] {
            for (look, edge, place) in everywhere() {
                let of = format!("{look:?} {edge:?} {:?} {scale}", place.0);
                let mut t = open(look, edge, place, scale, &many)?;
                let (folded, key) = (cards(&t), t.bar.home_spot(Spot::Group(100)));
                assert!(folded.starts_with(&[100]) && whole(&t, place.1), "{of}");
                t.bar.unfold_app(100);
                tell(&mut t, place.1, has(&many))?;
                let seen = cards(&t);
                assert!(seen.len() < 42 && whole(&t, place.1) && t.bar.home_spot(Spot::Group(100)) == key, "{of} {seen:?}");
                assert_eq!(key.is_some(), seen.len() > folded.len(), "{of}");
                let left = 40 - 1 - (seen.len() - folded.len());
                let said = if key.is_some() { fewer(left) } else { others(39) };
                assert!(t.bar.pieces(place.1).parts.iter().any(|p| matches!(&p.key, Key::More(_, says) if *says == said)), "{of} {said}");
                if scale == 2.0 {
                    looked_at(&t, &format!("stacks-many-{look:?}-{edge:?}-{:?}", place.0))?;
                }
            }
        }
        Ok(())
    }

    /// One that comes goes on top of its stack, in its place; but not over one that is being answered, which keeps its box.
    #[test]
    fn one_that_comes_goes_on_top_but_of_what_is_answered() -> Result<()> {
        for (look, edge, place) in everywhere() {
            let of = format!("{look:?} {edge:?} {:?}", place.0);
            let mut t = open(look, edge, place, 1.0, &[(9, 0), (8, 1), (7, 0)])?;
            t.bar.open_note(9);
            tell(&mut t, place.1, has(&[(9, 0), (8, 1), (7, 0)]))?;
            let high = t.bar.panel_at(place.1).h;
            tell(&mut t, place.1, has(&[(10, 0), (9, 0), (8, 1), (7, 0)]))?;
            assert_eq!(cards(&t), [10, 8], "{of}");
            let way = |id: u32| t.bar.pieces(place.1).parts.iter().find(|p| matches!(p.key, Key::Note(of, _) if of == id)).map(|p| (p.new, p.way));
            assert!(matches!(way(10), Some((true, Way::Over))) && matches!(way(8), Some((false, Way::Own))), "{of}");
            assert!(t.bar.panel_at(place.1).h < high, "{of}: this one isn't all there");

            tell(&mut t, place.1, has(&[(9, 0), (8, 1), (7, 0)]))?;
            t.bar.open_note(9);
            tell(&mut t, place.1, has(&[(9, 0), (8, 1), (7, 0)]))?;
            t.bar.answer(&t.painter, 9)?;
            t.bar.answer_typed(&t.painter, "Hi".encode_utf16())?;
            tell(&mut t, place.1, has(&[(10, 0), (9, 0), (8, 1), (7, 0)]))?;
            assert!(cards(&t) == [9, 8] && there(&t, Spot::Answer(9)) && t.bar.answering(), "{of}");
            assert!(t.bar.answer_sent(&t.painter, 9)?.as_deref() == Some("Hi"), "{of}");
            // Unfolded, those out from behind the first come from where it was; and they go back.
            t.bar.answer_told(&t.painter, &reply::Word::NotTaken(9))?;
            t.bar.answer_left(&t.painter)?;
            tell(&mut t, place.1, has(&[(10, 0), (9, 0), (8, 1), (7, 0)]))?;
            t.bar.unfold_app(10);
            tell(&mut t, place.1, has(&[(10, 0), (9, 0), (8, 1), (7, 0)]))?;
            assert_eq!(cards(&t), [10, 9, 7, 8], "{of}");
            let from = t.bar.pieces(place.1).parts.iter().filter(|p| p.new && matches!(p.way, Way::From(_))).count();
            assert_eq!(from, 2, "{of}");
        }
        Ok(())
    }

    /// The key that quiets them is after the word, the same with any and with none; and while they are quiet it is there with none. Turned off
    /// there, it stays until the panel shuts.
    #[test]
    fn they_can_be_heard_again_with_none() -> Result<()> {
        const KEY: Spot = Spot::Tile(lumbak_core::quick::Tile::Quiet);
        let quiet = |notes, quiet| Told { notes, quiet, off: None };
        for (look, edge, place) in everywhere() {
            let of = format!("{look:?} {edge:?} {:?}", place.0);
            let mut t = open(look, edge, place, 1.0, &[(1, 0)])?;
            let across = |t: &Seen| t.bar.home_spot(KEY).map(|at| at.x);
            let at = across(&t);
            assert!(at.is_some() && there(&t, Spot::Clear) && t.bar.tells(Hit::Home(KEY)) && t.bar.said_of(KEY).is_some(), "{of}");
            tell(&mut t, place.1, quiet(&[(1, 0)], true))?;
            assert!(across(&t) == at && t.bar.pieces(place.1).parts.iter().filter(|p| p.new).all(|p| p.key == Key::Quiet(true)), "{of}: only its sign changes");
            looked_at(&t, &format!("stacks-quiet-{look:?}-{edge:?}-{:?}", place.0))?;
            if place.0 == News::Own {
                continue; // (with none that pill goes, and its panel with it)
            }
            tell(&mut t, place.1, quiet(&[], true))?;
            let key = t.bar.home_spot(KEY);
            assert!(across(&t) == at && !there(&t, Spot::Clear) && whole(&t, place.1), "{of}");
            looked_at(&t, &format!("stacks-quiet-none-{look:?}-{edge:?}-{:?}", place.0))?;
            tell(&mut t, place.1, quiet(&[], false))?;
            assert_eq!(t.bar.home_spot(KEY), key, "{of}");
            t.bar.open(None)?;
            tell(&mut t, place.1, quiet(&[], false))?;
            assert!(!there(&t, KEY), "{of}");
        }
        // With none, and a pill of their own that isn't there, it is in the main one's.
        let mut t = open(Look::Islands, Edge::Bottom, (News::Own, Panel::Home), 1.0, &[])?;
        assert!(!there(&t, KEY));
        tell(&mut t, Panel::Home, quiet(&[], true))?;
        assert!(there(&t, KEY));
        tell(&mut t, Panel::Home, quiet(&[(1, 0)], true))?;
        assert!(!there(&t, KEY));
        Ok(())
    }

    /// The stack of an app that was turned off is one card with the way back, in its place also when Windows has let go of all it had.
    #[test]
    fn an_app_turned_off_can_be_heard_again_from_its_place() -> Result<()> {
        for (look, edge, place) in everywhere() {
            let of = format!("{look:?} {edge:?} {:?}", place.0);
            let notes = [(5, 0), (4, 1), (3, 1), (2, 2)];
            let mut t = open(look, edge, place, 1.0, &notes)?;
            let off = |notes| Told { notes, quiet: false, off: Some((1, 1)) };
            tell(&mut t, place.1, off(&notes))?;
            assert_eq!(cards(&t), [5, 2], "{of}");
            let undo = t.bar.home_spot(Spot::Allow);
            let between = |t: &Seen| t.bar.home_spot(Spot::Note(5)).zip(t.bar.home_spot(Spot::Note(2))).zip(t.bar.home_spot(Spot::Allow)).is_some_and(|((a, b), it)| a.y < it.y && it.y < b.y);
            assert!(between(&t) && !there(&t, Spot::Group(4)), "{of}");
            looked_at(&t, &format!("stacks-off-{look:?}-{edge:?}-{:?}", place.0))?;
            tell(&mut t, place.1, off(&[(5, 0), (2, 2)]))?;
            // (A pill of their own is shorter with an app less, and its panel follows it a little.)
            assert!(between(&t) && (place.0 == News::Own || t.bar.home_spot(Spot::Allow) == undo), "{of}");
            tell(&mut t, place.1, has(&notes))?;
            assert_eq!(cards(&t), [5, 4, 2], "{of}");
        }
        Ok(())
    }

    /// A right click anywhere on one is for it, or for its stack; on the rest of the panel, for the bar.
    #[test]
    fn its_menu_is_its_own() -> Result<()> {
        for (look, edge, place) in everywhere() {
            let of = format!("{look:?} {edge:?} {:?}", place.0);
            let mut t = open(look, edge, place, 1.0, &[(6, 0), (5, 1), (4, 0)])?;
            let on = |t: &Seen, spot: Spot| {
                let at = t.bar.home_spot(spot).unwrap();
                t.bar.note_at_hand(t.bar.beneath(at.x + at.w / 2.0, at.y + at.h / 2.0))
            };
            t.bar.open_note(6);
            tell(&mut t, place.1, has(&[(6, 0), (5, 1), (4, 0)]))?;
            for spot in [Spot::Forget(6), Spot::Answer(6), Spot::Group(6)] {
                assert!(on(&t, spot) == Some((6, Spot::Forget(6))), "{of} {spot:?}");
            }
            assert!(on(&t, Spot::Note(5)) == Some((5, Spot::Dismiss(5))) && on(&t, Spot::Clear).is_none(), "{of}");
            t.bar.unfold_app(6);
            tell(&mut t, place.1, has(&[(6, 0), (5, 1), (4, 0)]))?;
            assert!(on(&t, Spot::Note(4)) == Some((4, Spot::Dismiss(4))) && on(&t, Spot::Dismiss(6)) == Some((6, Spot::Dismiss(6))), "{of}");
        }
        Ok(())
    }
}
