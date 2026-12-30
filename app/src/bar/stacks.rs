//! The notifications of one app together, in the panels of our own looks (`home.rs`: the main pill's and `Bar::aside`): the newest on
//! its card, under it the edges of those behind, and on it, under when it came, a small key that says how many more they are, unfolds them
//! and folds them again. And in the place of the stack of an app that has just been turned off, that it was, with what undoes it.
//!
//! What opens it closes it from the same place. A panel that grows up has its foot still, so there the key is on the last card of the stack,
//! which comes out where the first was; in one that hangs, the first card is still, and has it. Beside a bar
//! at a side a panel is where it is folded, and grows to the side with more room (`Bar::stretched`). For all of that nothing else gives
//! way: an unfolded stack has the room that is left, and what doesn't fit is told in a number. Which go together and how many show is
//! `lumbak_core::stacks`'. Which are unfolded is forgotten as the panel shuts.
//!
//! A card is all there while the pointer is on it, and nothing takes it from under the pointer: those that are open between it and the end of
//! the list that is still go on so until the pointer leaves, and only those at its other side fold. Where there isn't room for all, the
//! furthest fold too, and what they leave is kept free (`stacks::stay`).
use super::home::{self, Home, Key, Part, Pieces, RAISED, Told, Way};
use super::*;
use lumbak_compose::Swing;
use lumbak_core::stacks;
use std::time::Instant;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;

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
const PAD: f32 = 9.0;
const BETWEEN: f32 = 5.0;
const ASIDE: (f32, f32) = (10.0, 7.0);
/// How long one that goes back takes to fade: to be seen on its way.
const BACK: u32 = 170;

/// How long the pointer is still on a card before it opens, and out of the list before the one that is open folds, ms.
const REST: u32 = 50;
const GONE: u32 = 160;
/// And on another card while a box that was clicked has nothing in it yet: enough for a hand on its way to the keys.
const SLOW: u32 = 400;
/// So long after a card opens, a click on one of its buttons is on the card: it was aimed at what was there before.
const AIMED: Duration = Duration::from_millis(350);

/// The pointer is still on that card, or out of the list (none), in a moment: that is said to the loop, unless this is dropped before.
pub(super) struct Wait {
    timer: usize,
    of: Option<u32>,
    /// Where it was, up and down, and since when it is on that card.
    y: f32,
    since: Instant,
}

impl Wait {
    fn new(of: Option<u32>, y: f32, since: Instant, still: u32) -> Wait {
        unsafe extern "system" fn over(_: HWND, _: u32, _: usize, _: u32) {
            crate::post(crate::WM_CARD);
        }
        Wait { timer: unsafe { SetTimer(None, 0, still, Some(over)) }, of, y, since }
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

    /// Which of its cards that show has its key, in a panel that grows `up` or doesn't: the one that is still as it unfolds.
    fn keyed(&self, up: bool) -> usize {
        if up { self.shown } else { 0 }
    }

    /// The card on which the key is that says that id, if it is this one's.
    pub(super) fn key_on(&self, id: u32, up: bool) -> Option<u32> {
        self.ids.get(self.keyed(up)).copied().filter(|_| self.ids.first() == Some(&id))
    }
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

    /// Whether what is over the notifications shows: with any; with none while they are quiet, for it is where that is turned off (and otherwise if there is room, as the panel sees);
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
        self.px(home::NOTE) + if pile.ids.len() > 1 && !pile.off { self.px(EDGES) } else { 0.0 }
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
    /// next, but for what one card needs to be all there: so none comes or goes as one opens. How much higher all of it makes it.
    pub(super) fn give_room(&mut self, panel: Panel, home: &Home, piles: &mut [Pile], size: (f32, f32), gap: f32) -> Result<f32> {
        let (up, room) = self.growth(panel, size);
        let (opening, answered) = (self.open != Some(panel), self.answering_to().filter(|id| home.notes.iter().any(|n| n.0 == *id)));
        let (note, inner) = (self.px(home::NOTE), size.0 - if self.centered(panel) { 0.0 } else { 2.0 * self.px(home::EDGE) });
        let pieces = self.pieces_mut(panel);
        if opening {
            (pieces.full, pieces.slack, pieces.rested, pieces.wait, pieces.asked) = (None, 0.0, None, None, None);
            pieces.stay.clear();
        }
        let (was, held, asked, mut unfolded) = (pieces.full, pieces.slack, pieces.asked.take(), std::mem::take(&mut pieces.unfolded));
        let mut stay = std::mem::take(&mut pieces.stay);
        // How much higher that one is with all of it there.
        let more = |id: u32| home.notes.iter().find(|n| n.0 == id).map_or(Ok(0.0), |n| Ok::<f32, windows::core::Error>(self.whole_high(n, inner)? - note));
        // (One that is being answered stays as it is, whatever the pointer is on.)
        let target = if opening { None } else { answered.or(asked.unwrap_or(was)) };
        // (Another one from now on, or none.)
        let turned = !opening && if answered.is_some() { answered != was } else { asked.is_some() };
        let kept = match answered {
            Some(id) => more(id)?,
            None => piles.iter().filter(|p| !p.off).flat_map(|p| p.ids.iter().take(if unfolded.contains(&p.who) { p.ids.len() } else { 1 })).try_fold(0.0, |most: f32, id| Ok::<f32, windows::core::Error>(most.max(more(*id)?)))?,
        };
        // (On a low screen, one more of a stack goes before that.)
        let free = if answered.is_none() && room - kept < note + gap { room } else { room - kept };
        let place = |who: &String| piles.iter().position(|p| p.who == *who);
        let order: Vec<usize> = unfolded.iter().filter(|_| !opening).filter_map(place).collect();
        let under: Vec<Vec<f32>> = piles.iter().map(|p| vec![note + gap; if p.off { 0 } else { p.ids.len().saturating_sub(1) }]).collect();
        let (mut shown, mut left) = stacks::shown(&under, &order, free);
        // (What is open already stays so as one unfolds: that has what is left.)
        let whole = stay.iter().chain(&was).try_fold(held, |all, id| Ok::<f32, windows::core::Error>(all + more(*id)?))?;
        let free = if !turned && whole > room - (free - left) { (shown, left) = stacks::shown(&under, &order, room - whole); room - whole } else { free };
        unfolded.retain(|who| !opening && place(who).is_some_and(|n| shown[n] > 0));
        for (n, pile) in piles.iter_mut().enumerate() {
            pile.shown = shown[n];
            pile.open = shown[n] > 0;
            pile.fits = if pile.open { shown[n] } else { stacks::shown(&under[n..=n], &[0], left).0[0] };
        }
        let used = free - left;
        let seen = |id: u32| piles.iter().any(|p| !p.off && p.ids.iter().take(p.shown + 1).any(|i| *i == id));
        let (full, own) = match target.filter(|id| seen(*id)) {
            // (One with nothing more to show, or with no room for it, stays a line.)
            Some(id) => Some((id, more(id)?)).filter(|(_, own)| *own > 0.0 && *own <= room - used).map_or((None, 0.0), |(id, own)| (Some(id), own)),
            None => (None, 0.0),
        };
        stay.retain(|id| seen(*id));
        let mut opened = stay.clone();
        opened.extend(was.filter(|id| !stay.contains(id) && seen(*id)));
        let slack = if !turned {
            let mut left = room - used - own;
            for n in 0..stay.len() {
                left -= more(stay[n])?;
                if left < 0.0 { stay.truncate(n); break }
            }
            held
        } else if let Some(id) = target {
            // From the nearest on, those between it and what is still of the panel.
            let at = |id: u32| piles.iter().flat_map(|p| &p.ids).position(|i| *i == id);
            stay = opened.iter().copied().filter(|one| *one != id && up == (at(*one) > at(id))).collect();
            stay.sort_by_key(|one| at(*one).map_or(0, |n| n.abs_diff(at(id).unwrap_or(0))));
            let highs = stay.iter().map(|one| more(*one)).collect::<Result<Vec<f32>>>()?;
            let (stays, slack) = stacks::stay(&highs, held, if opened.contains(&id) { 0.0 } else { own }, room - used - own);
            stay.truncate(stays);
            slack
        } else {
            stay.clear();
            0.0
        };
        let own = stay.iter().try_fold(own, |all, id| Ok::<f32, windows::core::Error>(all + more(*id)?))?;
        let slack = if piles.is_empty() { 0.0 } else { slack.min(room - used - own).max(0.0) };
        let pieces = self.pieces_mut(panel);
        if full != was {
            // (One that was open has nothing new under the pointer.)
            pieces.since = full.filter(|id| !opened.contains(id)).map(|_| Instant::now());
        }
        let grown = own + slack + used;
        (pieces.unfolded, pieces.grown, pieces.full, pieces.stay, pieces.slack) = (unfolded, (grown, up), full, stay, slack);
        Ok(grown)
    }

    /// The stacks, one after another from `y` down, each piece as in the rest of the panel; and where they end.
    pub(super) fn show_piles(&self, (painter, panel): (&Painter, Panel), home: &Home, piles: &[Pile], icons: &mut Icons, ((edge, mut y, inner), gap): ((f32, f32, f32), f32), told: &mut Told) -> Result<f32> {
        let pieces = self.pieces(panel);
        let up = pieces.grown.1;
        // (What is kept free for a card not to go from under the pointer, at the end of them that is still.)
        y += if up { 0.0 } else { pieces.slack };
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
                let card = home::Card { cross, open: pieces.full == Some(id) || pieces.stay.contains(&id), up, near: pieces.near == Some(id), block: false, keyed };
                under(id, y, if card.open { self.whole_high(note, inner)? } else { self.px(home::NOTE) }, told)?;
                let high = self.note(painter, note, card, icons, (edge, y, inner), told)?;
                if keyed {
                    // (On the part of its card that is still as that opens.)
                    let low = y + if up { high } else { self.px(home::NOTE) };
                    self.pile_key(pile, up, (edge + inner, low), told)?;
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
        Ok(y + if up { pieces.slack } else { 0.0 })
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

    /// On a card, whose right side and foot are those: how many more there are, and the arrow that shows them or puts them away.
    fn pile_key(&self, pile: &Pile, up: bool, (right, low): (f32, f32), told: &mut Told) -> Result<()> {
        let px = |v: f32| self.px(v);
        let behind = pile.ids.len() - 1;
        let more = |many: usize| if many == 0 { String::new() } else { format!("+{many}") };
        let (says, other) = if pile.open { (more(behind - pile.shown), more(behind)) } else { (more(behind), more(behind - pile.fits)) };
        // The arrow says which way they go; and it is as wide folded as it is unfolded, for the pointer to be still on it.
        let (arrow, opens) = (if up != pile.open { "\u{E70E}" } else { "\u{E70D}" }, pile.fits > 0);
        let sign = self.glyph.tinted(self.dim.colour());
        let ((w, h), (gw, gh)) = (self.dim.measure(&says)?, sign.measure(arrow)?);
        let words = w.max(self.dim.measure(&other)?.0).ceil();
        let wide = words + 2.0 * px(PAD) + if opens { px(BETWEEN) + gw.ceil() } else { 0.0 };
        let at = (right - px(ASIDE.0) - wide, low - px(ASIDE.1) - px(HIGH));
        let id = pile.ids[0];
        told.show(Key::More(pile.who.clone(), says.clone(), pile.open), at, (wide, px(HIGH)), format!("{id} {opens} {wide} {arrow}"), &mut |dc, spots| {
            let (key, middle) = (Shape { x: 0.0, y: 0.0, w: wide, h: px(HIGH), r: self.round(HIGH / 2.0) }, |high: f32| ((px(HIGH) - high) / 2.0).round());
            if !opens {
                return self.dim.draw(dc, &says, px(PAD), middle(h), words);
            }
            fill(dc, key, home::RAISED)?;
            spots.push((key, Spot::Group(id)));
            // (With no number, the arrow alone in the middle.)
            let from = ((wide - gw - if says.is_empty() { 0.0 } else { w + px(BETWEEN) }) / 2.0).round();
            self.dim.draw(dc, &says, from, middle(h), words)?;
            sign.draw(dc, arrow, if says.is_empty() { from } else { from + w.ceil() + px(BETWEEN) }, middle(gh), f32::MAX)
        })?;
        // (Over the cards that have come out since it was made.)
        let Some((key, cards)) = told.parts.split_last() else { return Ok(()) };
        if !key.new && cards.iter().any(|p| p.new && matches!(p.key, Key::Note(..))) {
            let (all, visual) = (told.stand.visual().Children()?, key.piece.surface.visual());
            all.Remove(visual)?;
            all.InsertAtTop(visual)?;
        }
        Ok(())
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
    pub(super) fn slides(&self, piles: &[Pile], parts: &mut [Part], old: &mut [Part], high: f32, swing: Swing) -> Result<()> {
        parts.iter().filter_map(|p| p.whole.as_ref()).try_for_each(|whole| whole.sash.go(whole.high, swing))?;
        let of = |part: &Part, ids: &[u32]| matches!(part.key, Key::Note(id, _) | Key::Pane(id) if ids.contains(&id));
        for pile in piles.iter().filter(|p| !p.off) {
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
    pub(super) fn turn_pile(&mut self, id: u32) {
        let Some(panel) = self.stacked() else { return };
        let pieces = self.pieces_mut(panel);
        let Some(who) = pieces.piles.iter().find(|p| p.ids.first() == Some(&id)).map(|p| p.who.clone()) else { return };
        match pieces.unfolded.iter().position(|w| *w == who) {
            Some(at) => _ = pieces.unfolded.remove(at),
            None => pieces.unfolded.push(who),
        }
        // (Where the key goes to another card, that is the one under the pointer now.)
        if pieces.grown.1 {
            (pieces.full, pieces.rested) = (None, None);
        }
    }

    /// What the key of that stack does, in words.
    pub(super) fn pile_says(&self, id: u32) -> Option<&'static str> {
        let pile = self.pieces(self.stacked()?).piles.iter().find(|p| p.ids.first() == Some(&id))?;
        Some(if pile.open { crate::say("See fewer", "Ver menos") } else { crate::say("See all", "Ver todas") })
    }

    /// From the top of the first card to the foot of the last, on the screen.
    fn listed(&self, panel: Panel) -> Option<(f32, f32)> {
        let at = self.panel_at(panel);
        let cards = || self.spots.iter().filter(|s| matches!(s.1, Spot::Note(_))).map(|s| s.0);
        Some((at.y + cards().map(|s| s.y).reduce(f32::min)?, at.y + cards().map(|s| s.y + s.h).reduce(f32::max)?))
    }

    /// The pointer has moved, to there: the card it is still on opens, and the one that is open folds once it is out of the list. (Not for
    /// what comes under it by itself: one that opens would open another.)
    pub(super) fn rest_on_card(&mut self, at: Option<(f32, f32)>) {
        let Some(panel) = self.stacked() else { return };
        // (Past the end that moves, what is on the panel there would go from under the pointer: nothing folds until it leaves the panel.)
        let (glass, up) = (self.panel_at(panel), self.pieces(panel).grown.1);
        let inside = |x: f32, y: f32| x >= glass.x && x < glass.x + glass.w && y >= glass.y && y < glass.y + glass.h;
        let among = at.zip(self.listed(panel)).is_some_and(|((x, y), (from, to))| y >= from && y < to || inside(x, y) && if up { y < from } else { y >= to });
        let (loose, step) = (self.answering_loose(), self.px(stacks::STILL));
        let pieces = self.pieces_mut(panel);
        let to = match pieces.near {
            // (With something typed it stays, and so it does with the pointer out of the list.)
            _ if loose == Some(false) => None,
            None if loose.is_some() => None,
            Some(id) => (pieces.rested != Some(id)).then_some(Some(id)),
            None => (!among && (pieces.full.is_some() || !pieces.stay.is_empty() || pieces.slack > 0.0)).then_some(None),
        };
        let Some(of) = to else {
            pieces.wait = None;
            return;
        };
        let (y, now) = (at.map_or(f32::MAX, |at| at.1), Instant::now());
        // (On its way over a card it isn't still on it: the wait begins again, but not for ever.)
        let since = match pieces.wait.as_ref().filter(|wait| wait.of == of) {
            Some(wait) if of.is_none() || stacks::rests((y - wait.y) / step, now - wait.since) => return,
            Some(wait) => wait.since,
            None => now,
        };
        pieces.wait = Some(Wait::new(of, y, since, if loose.is_some() { SLOW } else if of.is_some() { REST } else { GONE }));
    }

    /// It stayed: whether anything is to change, when its panel is next told.
    pub fn note_rested(&mut self, painter: &Painter) -> Result<bool> {
        let waits = [&mut self.home, &mut self.dates, &mut self.news.pieces].map(|pieces| pieces.wait.take());
        let Some(wait) = waits.into_iter().flatten().next() else { return Ok(false) };
        if self.stacked().is_none() || self.menu.is_some() || self.answering_loose() == Some(false) {
            return Ok(false);
        }
        self.answer_left(painter)?;
        match wait.of {
            Some(id) => self.open_note(id),
            None => self.notes_fold(),
        }
        Ok(true)
    }

    /// The notification whose card is open, if it is still the one the pointer was on.
    pub(super) fn card_open(&self) -> Option<u32> { self.pieces(self.stacked()?).full }

    /// Whether a click on that card opens it, and is not for its app: another was being answered, and it has something to be answered with.
    pub fn note_opens(&mut self, id: u32) -> bool {
        let Some(panel) = self.stacked() else { return false };
        let pieces = self.pieces(panel);
        let more = pieces.full != Some(id) && pieces.parts.iter().any(|p| matches!(p.key, Key::Note(of, rows) if of == id && rows > 0));
        if more { self.open_note(id); }
        more
    }

    /// All of that notification shows, and the ones past it are lines again: when its panel is next told.
    pub(super) fn open_note(&mut self, id: u32) {
        let Some(panel) = self.stacked() else { return };
        let pieces = self.pieces_mut(panel);
        (pieces.asked, pieces.rested) = (Some(Some(id)), Some(id));
    }

    /// What a click there is for: a button that has only just come under the pointer is not what was aimed at, but its card.
    pub fn aimed_at(&self, spot: Spot) -> Spot {
        let card = home::card_of(spot).filter(|_| matches!(spot, Spot::Act(..) | Spot::Answer(_) | Spot::Copy(_)));
        let pieces = self.stacked().map(|panel| self.pieces(panel));
        match card.filter(|id| pieces.is_some_and(|p| p.full == Some(*id) && p.since.is_some_and(|at| at.elapsed() < AIMED))) {
            Some(id) => Spot::Note(id),
            None => spot,
        }
    }

    /// All of them are lines again: when its panel is next told.
    pub(super) fn notes_fold(&mut self) {
        let Some(panel) = self.stacked() else { return };
        let pieces = self.pieces_mut(panel);
        (pieces.asked, pieces.rested) = (Some(None), None);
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
        let home = Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 27 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &all, quiet: Some(quiet), off, volume: None };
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
                    let was = t.bar.pieces(place.1).stay.contains(&id);
                    assert!(t.bar.pieces(place.1).wait.is_some(), "{of} {n}");
                    assert!(t.bar.note_rested(&t.painter)? && !t.bar.note_rested(&t.painter)?);
                    tell(&mut t, place.1, has(&notes))?;
                    assert!(t.bar.beneath(over.0, over.1) == Some(Hit::Home(Spot::Note(id))) && whole(&t, place.1), "{of} {n}: not under the pointer");
                    assert!(t.bar.pieces(place.1).parts.iter().all(|part| !part.new), "{of} {n}");
                    // (The second has no more to it than a line: it changes nothing.)
                    assert!(id == 11 || there(&t, Spot::Answer(id)) || scale > 1.0, "{of} {n}");
                    // (A click that was on its way when it opened is not for a button of it.)
                    if t.bar.pieces(place.1).full == Some(id) && !was {
                        // (That it opened is written down; just now, however busy the PC is.)
                        assert!(t.bar.pieces_mut(place.1).since.replace(Instant::now()).is_some(), "{of} {n}");
                        assert_eq!([Spot::Act(id, 2), Spot::Act(3, 0), Spot::Dismiss(id)].map(|spot| t.bar.aimed_at(spot)), [Spot::Note(id), Spot::Act(3, 0), Spot::Dismiss(id)]);
                        t.bar.pieces_mut(place.1).since = Instant::now().checked_sub(AIMED);
                        assert_eq!(t.bar.aimed_at(Spot::Act(id, 2)), Spot::Act(id, 2));
                    }
                    // What came under the pointer by itself opens nothing.
                    t.bar.point_again()?;
                    assert!(t.bar.pieces(place.1).wait.is_none(), "{of} {n}");
                    if scale == 1.0 && n < 2 {
                        looked_at(&t, &format!("whole-{look:?}-{edge:?}-{:?}-{id}", place.0))?;
                    }
                }
                t.bar.point(Some((shut.x + 30.0, shut.y + 30.0)))?;
                t.bar.point(None)?;
                assert!(t.bar.note_rested(&t.painter)? || scale > 1.0, "{of}");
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

    /// The box of the card under the pointer is written in with no click. While it says something the pointer goes over the others and nothing
    /// changes; a click on another turns to it, and each keeps what was typed. One that was only clicked lets go of the keyboard.
    #[test]
    fn it_is_answered_with_no_click_and_nobody_waits_for_another() -> Result<()> {
        let notes = [(12, 0), (9, 1), (6, 2)];
        for (look, edge, place) in everywhere() {
            let of = format!("{look:?} {edge:?} {:?}", place.0);
            let mut t = open(look, edge, place, 1.0, &notes)?;
            let goes = |t: &mut Seen, id: u32| -> Result<bool> {
                let at = t.bar.home_spot(Spot::Note(id)).unwrap();
                t.bar.point(Some((at.x + 4.0, at.y + at.h / 2.0)))?;
                let rested = t.bar.note_rested(&t.painter)?;
                tell(t, place.1, has(&notes))?;
                Ok(rested)
            };
            let types = |t: &mut Seen, text: &str| t.bar.answer_typed(&t.painter, text.encode_utf16());
            assert!(!t.bar.answer_ready(97), "{of}");
            if place.1 == Panel::Home {
                // (What is typed there is looked for: it takes its click.)
                assert!(goes(&mut t, 12)? && !t.bar.answer_ready(97) && !t.bar.answers(0x0D), "{of}");
                continue;
            }
            assert!(goes(&mut t, 12)? && t.bar.answer_ready(97) && !t.bar.answering() && !t.bar.answers(0x1B), "{of}");
            assert!(!t.bar.answer_ready(0x0D) && !t.bar.answer_ready(0x1B), "{of}");
            assert!(goes(&mut t, 9)? && t.bar.answer_ready(97), "{of}");
            types(&mut t, "One")?;
            assert_eq!(t.bar.typing_to(), Some((9, true)), "{of}");
            // Written in: the pointer turns to no other, and a click does.
            assert!(!goes(&mut t, 12)? && t.bar.typing_to() == Some((9, true)) && there(&t, Spot::Answer(9)), "{of}");
            t.bar.answer_left(&t.painter)?;
            assert!(t.bar.note_opens(12) && !t.bar.note_opens(9), "{of}");
            tell(&mut t, place.1, has(&notes))?;
            assert!(there(&t, Spot::Answer(12)) && t.bar.card_open() == Some(12) && t.bar.answer_ready(97), "{of}");
            types(&mut t, "Two")?;
            t.bar.answer_left(&t.painter)?;
            assert!(goes(&mut t, 9)?, "{of}");
            assert_eq!(t.bar.answer_sent(&t.painter, 9)?.as_deref(), Some("One"), "{of}");
            t.bar.answer_told(&t.painter, &reply::Word::NotTaken(9))?;
            t.bar.answer_left(&t.painter)?;
            assert!(goes(&mut t, 12)?, "{of}");
            assert_eq!(t.bar.answer_sent(&t.painter, 12)?.as_deref(), Some("Two"), "{of}");
            t.bar.answer_anew(&t.painter, 12)?;
            // Clicked, with nothing in it: out of the list it stays, and another has it.
            tell(&mut t, place.1, has(&notes))?;
            t.bar.point(None)?;
            assert!(!t.bar.note_rested(&t.painter)? && t.bar.typing_to() == Some((12, false)), "{of}");
            assert!(goes(&mut t, 6)? && !t.bar.answering() && t.bar.answer_ready(97), "{of}");
        }
        Ok(())
    }

    /// How many of its cards are all there.
    fn open_ones(t: &Seen, panel: Panel) -> usize {
        t.bar.pieces(panel).parts.iter().filter(|p| p.whole.as_ref().is_some_and(|whole| whole.high > t.bar.px(home::NOTE))).count()
    }

    /// Where each card is and how much of it shows, on the way or not.
    fn on_the_way(t: &Seen, panel: Panel) -> Vec<(u32, f32, f32)> {
        let of = |part: &Part| if let Key::Note(id, _) = part.key { Some((id, part.piece.is_up(), part.whole.as_ref().map_or(t.bar.px(home::NOTE), |whole| whole.sash.is_high()))) } else { None };
        t.bar.pieces(panel).parts.iter().filter_map(of).collect()
    }

    /// One opens after another, down and up again: the end of each that is towards what is still of the panel doesn't move, so nor does what
    /// the pointer goes to; those past it are lines again, and out of the panel all of them.
    #[test]
    fn what_the_pointer_goes_to_stays_where_it_is() -> Result<()> {
        let notes = [(12, 0), (9, 1), (6, 2), (3, 3)];
        for (look, edge, place) in everywhere() {
            let of = format!("{look:?} {edge:?} {:?}", place.0);
            let mut t = open(look, edge, place, 1.0, &notes)?;
            let shut = t.bar.panel_at(place.1);
            let ends = |t: &Seen, id: u32| t.bar.home_spot(Spot::Note(id)).map(|at| (at.y, at.y + at.h)).unwrap();
            let seen = cards(&t);
            assert!(seen.len() > 1, "{of}");
            for id in seen.iter().chain(seen.iter().rev().skip(1)).copied() {
                let (from, to) = ends(&t, id);
                t.bar.point(Some((shut.x + 200.0, (from + to) / 2.0)))?;
                assert!(t.bar.note_rested(&t.painter)?, "{of} {id}");
                tell(&mut t, place.1, has(&notes))?;
                let (now, up) = (ends(&t, id), t.bar.pieces(place.1).grown.1);
                let place_in = |id: u32| notes.iter().position(|n| n.0 == id);
                assert!(now.0 <= from && now.1 >= to, "{of} {id}: from {from} {to} to {now:?}");
                assert!(t.bar.pieces(place.1).slack > 0.0 || if up { now.1 == to } else { now.0 == from }, "{of} {id}");
                assert!(t.bar.pieces(place.1).stay.iter().all(|one| up == (place_in(*one) > place_in(id))), "{of} {id}");
            }
            t.bar.point(None)?;
            _ = t.bar.note_rested(&t.painter)?;
            tell(&mut t, place.1, has(&notes))?;
            assert!(open_ones(&t, place.1) == 0 && t.bar.panel_at(place.1) == shut, "{of}");
        }
        Ok(())
    }

    /// The pointer goes up and down over many of them, and stops here and there before what moves has arrived: it opens none on its way, the one
    /// under it stays all where it was, what moves goes on from where it is, and out of the panel all is as it was.
    #[test]
    fn a_fast_pointer_never_loses_its_card() -> Result<()> {
        let notes = [(30, 0), (27, 1), (24, 2), (21, 3), (20, 4), (18, 0), (15, 1)];
        for (look, edge, place) in everywhere() {
            let of = format!("{look:?} {edge:?} {:?}", place.0);
            let mut t = open(look, edge, place, 1.0, &notes)?;
            let shut = t.bar.panel_at(place.1);
            t.bar.unfold_app(30);
            tell(&mut t, place.1, has(&notes))?;
            let unfolded = cards(&t);
            // (Made up, and the same each time.)
            let mut chance = 7u32;
            let (mut opened, mut y) = (0, shut.y + shut.h / 2.0);
            for n in 0..260 {
                chance = chance.wrapping_mul(1_103_515_245).wrapping_add(12345) & 0x7FFF_FFFF;
                let glass = t.bar.panel_at(place.1);
                // (Sweeps of some rows, at some 40 px from one place to the next.)
                y += if n / 13 % 2 == 0 { 41.0 } else { -37.0 };
                y = y.clamp(glass.y + 2.0, glass.y + glass.h - 2.0);
                t.bar.point(Some((glass.x + 200.0, y)))?;
                let waits = t.bar.pieces(place.1).wait.as_ref().map(|wait| (wait.of, wait.y));
                assert!(waits.is_none_or(|(of, at)| of.is_none() || at == y), "{of} {n}: on its way it isn't still on one");
                if !chance.is_multiple_of(3) || waits.is_none() {
                    continue;
                }
                let (before, since, under) = (on_the_way(&t, place.1), Instant::now(), t.bar.beneath(glass.x + 200.0, y));
                let there = |t: &Seen, id: Option<u32>| id.and_then(|id| t.bar.home_spot(Spot::Note(id)));
                let was = there(&t, t.bar.pieces(place.1).near);
                assert!(t.bar.note_rested(&t.painter)?, "{of} {n}");
                tell(&mut t, place.1, has(&notes))?;
                t.bar.point_again()?;
                let (on, full) = (t.bar.beneath(glass.x + 200.0, y), t.bar.pieces(place.1).full);
                let card = |hit: Option<Hit>| if let Some(Hit::Home(spot)) = hit { home::card_of(spot) } else { None };
                assert!(card(under).is_none() || card(under) == card(on), "{of} {n}: it went from under the pointer");
                let now = there(&t, t.bar.pieces(place.1).near);
                assert!(was.zip(now).is_none_or(|(was, now)| now.y <= was.y && now.y + now.h >= was.y + was.h), "{of} {n}: {was:?} {now:?}");
                assert!(full.is_none() || full == t.bar.pieces(place.1).near, "{of} {n}: the one that is open isn't under the pointer");
                assert!(cards(&t) == unfolded && whole(&t, place.1), "{of} {n}");
                opened += usize::from(full.is_some());
                let after = on_the_way(&t, place.1);
                let most = 3.0 + 4000.0 * since.elapsed().as_secs_f32();
                for (id, up, high) in before {
                    let now = after.iter().find(|a| a.0 == id).unwrap();
                    assert!((now.1 - up).abs() < most && (now.2 - high).abs() < most, "{of} {n}: {id} jumped from {up} {high} to {} {}", now.1, now.2);
                }
            }
            assert!(opened > 5, "{of} {opened}");
            t.bar.point(None)?;
            _ = t.bar.note_rested(&t.painter)?;
            tell(&mut t, place.1, has(&notes))?;
            assert!(open_ones(&t, place.1) == 0 && t.bar.pieces(place.1).slack == 0.0, "{of}");
            t.bar.unfold_app(30);
            tell(&mut t, place.1, has(&notes))?;
            assert_eq!(t.bar.panel_at(place.1), shut, "{of}");
        }
        Ok(())
    }

    /// Two as high as each other: the panel stays as it is, and what moves in it still begins from where it is and not where it was long ago.
    #[test]
    fn one_after_another_as_high_does_not_begin_again() -> Result<()> {
        let notes = [(12, 0), (9, 1), (6, 2)];
        let mut t = open(Look::Islands, Edge::Bottom, PLACES[1], 1.0, &notes)?;
        let panel = PLACES[1].1;
        for id in [9, 12, 9, 6] {
            let at = t.bar.home_spot(Spot::Note(id)).unwrap();
            t.bar.point(Some((at.x + 200.0, at.y + at.h / 2.0)))?;
            t.bar.open_note(id);
            let (before, since) = (on_the_way(&t, panel), Instant::now());
            tell(&mut t, panel, has(&notes))?;
            let most = 3.0 + 4000.0 * since.elapsed().as_secs_f32();
            for ((id, up, high), now) in before.into_iter().zip(on_the_way(&t, panel)) {
                assert!((now.1 - up).abs() < most && (now.2 - high).abs() < most, "{id} from {up} {high} to {} {}", now.1, now.2);
            }
            std::thread::sleep(std::time::Duration::from_millis(600));
            assert!(on_the_way(&t, panel).iter().zip(&t.bar.pieces(panel).parts.iter().filter(|p| matches!(p.key, Key::Note(..))).collect::<Vec<_>>()).all(|(now, part)| (now.1 - part.piece.goes_up()).abs() < 1.0));
        }
        Ok(())
    }

    /// Pictures of it on the way, to be looked at.
    #[test]
    fn pictures_of_the_list_in_motion() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let notes = [(30, 0), (27, 1), (24, 2), (21, 1), (20, 4), (18, 0), (15, 0)];
        for edge in [Edge::Bottom, Edge::Top] {
            let mut t = open(Look::Islands, edge, PLACES[1], 1.0, &notes)?;
            let panel = PLACES[1].1;
            t.seen(&format!("motion-{edge:?}-0-folded"))?;
            let strip = |t: &mut Seen, name: &str| -> Result<()> {
                tell(t, panel, has(&notes))?;
                let times = [20, 80, 140, 220, 340, 700];
                let seen = lumbak_compose::shots(&t.painter, &[&t.bar.screen], &times)?;
                seen.iter().zip(times).try_for_each(|(shot, ms)| shot.keep(&format!("motion-{edge:?}-{name}-{ms:03}")).map_err(windows::core::Error::from))
            };
            for (n, id) in [30, 24, 20, 27].into_iter().enumerate() {
                let at = t.bar.home_spot(Spot::Note(id)).unwrap();
                t.bar.point(Some((at.x + 200.0, at.y + at.h / 2.0)))?;
                t.bar.open_note(id);
                strip(&mut t, &format!("{}-opens-{id}", n + 1))?;
            }
            t.bar.point(None)?;
            t.bar.notes_fold();
            strip(&mut t, "5-left")?;
            t.bar.unfold_app(30);
            strip(&mut t, "6-unfolds")?;
            t.bar.unfold_app(30);
            strip(&mut t, "7-folds")?;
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
                let said = format!("+{}", if key.is_some() { left } else { 39 });
                assert!(t.bar.pieces(place.1).parts.iter().any(|p| matches!(&p.key, Key::More(_, says, _) if *says == said)), "{of} {said}");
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

    /// The key that quiets them is after the word, the same with any and with none; and it is there with none, over the card
    /// that says so, whether they are quiet or not.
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
            let says = |t: &Seen| t.bar.pieces(place.1).parts.iter().any(|p| matches!(p.key, Key::Nothing(_)));
            assert!(says(&t), "{of}");
            looked_at(&t, &format!("stacks-quiet-none-{look:?}-{edge:?}-{:?}", place.0))?;
            tell(&mut t, place.1, quiet(&[], false))?;
            assert_eq!(t.bar.home_spot(KEY), key, "{of}");
            t.bar.open(None)?;
            tell(&mut t, place.1, quiet(&[], false))?;
            t.bar.open(Some(place.1))?;
            assert!(there(&t, KEY) && says(&t) && whole(&t, place.1), "{of}");
            looked_at(&t, &format!("stacks-none-{look:?}-{edge:?}-{:?}", place.0))?;
        }
        // With none, and a pill of their own that isn't there, it is in the main one's.
        let mut t = open(Look::Islands, Edge::Bottom, (News::Own, Panel::Home), 1.0, &[])?;
        assert!(there(&t, KEY));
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
