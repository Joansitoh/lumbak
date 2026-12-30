//! The clock's panel where it is the notification center of macOS (docs/MACOS.md): there is no panel to be seen, but a column in the corner
//! where each notification is a card of its own glass, and under them are some more: the day with what there is on it, a timer, the month and
//! what there is to do. At its foot is what chooses which of those there are, in their own places.
//!
//! What is on each card, the stacks and how all that comes, goes and makes room are home.rs's and stacks.rs's; here is only where it goes.
//! A glass is a piece under the card it is of ([`Key::Pane`]) and goes where that goes.
use super::home::{self, DAYS, DO, Home, Key, MANY, MONTH, PART, Part, Told};
use super::*;
use lumbak_compose::Swing;
use lumbak_core::mac::Card;

const WIDE: f32 = 344.0;
/// From a card to the next, down and across; how round they are; and from their sides to what they have.
const GAP: f32 = 10.0;
const ACROSS: f32 = 12.0;
pub(super) const ROUND: f32 = 22.0;
const PAD: f32 = 16.0;
/// A small one's height, a week's, and that of the words over it all and at its foot.
const SMALL: f32 = 164.0;
const WEEK: f32 = 30.0;
const WORD: f32 = 28.0;
/// So many of the notifications are there before any other card, and of the things to do.
const FIRST: usize = 3;
const MOST: usize = 4;
const LINES: usize = 3;
const PANE: Color = Color { A: 104, R: 30, G: 34, B: 44 };
/// Over a card that isn't there, while they are chosen; and what says so at its corner.
const VEIL: Color = Color { A: 150, R: 12, G: 14, B: 20 };
const MARK: f32 = 22.0;
/// What the glasses that are of no notification are called by: no id of Windows' is so high.
const OWN: u32 = u32::MAX - 16;

/// The glass of a card, and where it goes on its piece.
pub(super) struct Pane {
    pub glass: Glass,
    to: Shape,
}

/// Those cards, one row after another: the two small ones are together.
fn rows(cards: &[Card]) -> Vec<Vec<Card>> {
    let all = [&[Card::Day, Card::Timer][..], &[Card::Month], &[Card::Todo]];
    all.iter().map(|row| row.iter().copied().filter(|card| cards.contains(card)).collect::<Vec<_>>()).filter(|row| !row.is_empty()).collect()
}

impl Bar {
    /// Whether that panel is the notification center.
    pub(super) fn centered(&self, panel: Panel) -> bool {
        self.is_menu() && panel == Panel::Month
    }

    /// Which cards there are is being chosen, or not any more.
    pub fn choose_cards(&mut self) {
        self.choosing ^= true;
    }

    /// The glass under what is there next.
    pub(super) fn backed(&self, painter: &Painter, id: u32, at: Shape, told: &mut Told) -> Result<()> {
        told.show(Key::Pane(id), (at.x, at.y), (1.0, 1.0), String::new(), &mut |_, _| Ok(()))?;
        let Some(part) = told.parts.last_mut() else { return Ok(()) };
        let to = Shape { x: 0.0, y: 0.0, ..at };
        match &mut part.pane {
            Some(pane) => pane.to = to,
            none => *none = Some(Pane { glass: Glass::within(painter, part.piece.surface.visual(), self.screen.scale, to, PANE)?.steady(), to }),
        }
        Ok(())
    }

    /// They are as big as they were last told: on that swing, or at once.
    pub(super) fn panes(&self, parts: &[Part], swing: Option<Swing>) -> Result<()> {
        parts.iter().filter_map(|p| p.pane.as_ref()).filter(|pane| pane.glass.to() != pane.to).try_for_each(|pane| match swing {
            Some(swing) => pane.glass.go_as(pane.to, swing),
            None => pane.glass.put(pane.to),
        })
    }

    /// A word on a glass of its own, whose right end or middle is there.
    fn word(&self, painter: &Painter, (key, spot): (Key, Spot), what: &str, (x, y, part): (f32, f32, f32), told: &mut Told) -> Result<()> {
        let ((w, h), high) = (self.face.measure(what)?, self.px(WORD));
        let wide = w.ceil() + self.px(28.0);
        let at = Shape { x: (x - wide * part).round(), y, w: wide, h: high, r: self.round(WORD / 2.0) };
        self.backed(painter, if spot == Spot::Clear { OWN } else { OWN + 1 }, at, told)?;
        told.show(key, (at.x, at.y), (wide, high), format!("{what} {wide}"), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, ..at }, spot));
            self.face.draw(dc, what, ((wide - w) / 2.0).round(), ((high - h) / 2.0).round(), f32::MAX)
        })
    }

    /// The day, and what there is on it.
    fn day_card(&self, painter: &Painter, home: &Home, (wide, high): (f32, f32), told: &mut Told) -> Result<()> {
        let (px, pad) = (|v: f32| self.px(v), self.px(PAD));
        let day = crate::plan::named(home.today, windows::core::w!("dddd")).to_uppercase();
        let left: Vec<String> = crate::plan::with(|plan| plan.of(home.today)).into_iter().filter(|thing| !thing.done).map(|thing| [thing.minute.map(crate::plan::time), Some(thing.text)].into_iter().flatten().collect::<Vec<_>>().join("  ")).collect();
        let accent = self.accent(true);
        told.show(Key::Of(Card::Day), (0.0, 0.0), (wide, high), format!("{day}{}{left:?}{accent:?}", home.today.day), &mut |dc, spots| {
            spots.push((Shape { x: -pad, y: -pad, w: wide + 2.0 * pad, h: high + 2.0 * pad, r: self.round(ROUND) }, Spot::Plan(crate::plan::Does::Day(home.today))));
            Text::new(painter, px(11.0), 700, accent)?.draw(dc, &day, 0.0, 0.0, wide)?;
            Text::new(painter, px(36.0), 400, WHITE)?.draw(dc, &home.today.day.to_string(), 0.0, px(12.0), wide)?;
            let (dim, line) = (&self.dim, self.dim.measure("0")?.1 + px(3.0));
            let y = high - line * LINES as f32;
            if left.is_empty() {
                return dim.write(dc, crate::say("Nothing for today", "Nada para hoy"), (0.0, high - line), wide, 1);
            }
            // (One line fewer where the last says how many more there are.)
            let few = if left.len() > LINES { LINES - 1 } else { left.len() };
            for (n, what) in left.iter().take(few).enumerate() {
                let y = y + line * n as f32;
                fill(dc, Shape { x: 0.0, y: y + px(2.0), w: px(3.0), h: line - px(5.0), r: px(1.5) }, accent)?;
                dim.tinted(WHITE).draw(dc, what, px(9.0), y, wide - px(9.0))?;
            }
            if left.len() > few { dim.draw(dc, &crate::say("{} more", "{} más").replace("{}", &(left.len() - few).to_string()), px(9.0), y + line * few as f32, wide - px(9.0)) } else { Ok(()) }
        })
    }

    /// Over a card while they are chosen: whether it is there, and a click anywhere on it changes that.
    fn veil(&self, card: Card, at: Shape, told: &mut Told) -> Result<()> {
        let on = self.chosen.center_cards.contains(&card);
        told.show(Key::Veil(card, on), (at.x, at.y), (at.w, at.h), String::new(), &mut |dc, spots| {
            let whole = Shape { x: 0.0, y: 0.0, ..at };
            spots.push((whole, Spot::Card(card)));
            if !on {
                fill(dc, whole, VEIL)?;
            }
            let (side, line, y) = (self.px(MARK), self.px(2.0), self.px(6.0));
            let x = at.w - y - side;
            fill(dc, Shape { x, y, w: side, h: side, r: side / 2.0 }, Color { A: 235, ..WHITE })?;
            let (long, ink) = (self.px(10.0), Color { A: 255, R: 30, G: 33, B: 42 });
            let mark = |w: f32, h: f32| Shape { x: x + ((side - w) / 2.0).round(), y: y + ((side - h) / 2.0).round(), w, h, r: 0.0 };
            fill(dc, mark(long, line), ink)?;
            if on { Ok(()) } else { fill(dc, mark(line, long), ink) }
        })
    }

    /// `Bar::aside`, of the clock's panel here.
    pub(super) fn center(&mut self, painter: &Painter, home: &Home, icons: &mut Icons) -> Result<()> {
        let (panel, scale) = (Panel::Month, self.screen.scale);
        let px = move |v: f32| (v * scale).round();
        self.choosing &= self.open == Some(panel);
        self.joint.aside = false;
        let (wide, gap, pad, choosing) = (px(WIDE), px(GAP), px(PAD), self.choosing);
        self.dates.stand.widen(wide, None)?;
        let todo = &home.todo[..home.todo.len().min(MOST)];
        let mut piles = if choosing { Vec::new() } else { self.piles(panel, home, MANY) };
        let highs: Vec<f32> = piles.iter().map(|p| self.pile_high(p) + gap).collect();
        let one = self.one_whole(&piles, home, wide)?;
        let clear = if piles.iter().any(|p| !p.is_off()) { px(WORD) + gap } else { 0.0 };
        let high_of = |row: &[Card]| match row[0] {
            Card::Day | Card::Timer => px(SMALL),
            Card::Month => 2.0 * pad + px(MONTH + DAYS) + 6.0 * px(WEEK) - px(6.0),
            Card::Todo => 2.0 * pad + px(PART) + if todo.is_empty() { 0.0 } else { px(8.0) + px(DO) * todo.len() as f32 },
        };
        // On a low screen the last cards give way to the first notifications.
        let mut rows = if choosing { rows(&Card::ALL.map(|card| card.0)) } else { rows(&self.chosen.center_cards) };
        let all = |rows: &[Vec<Card>]| rows.iter().map(|row| high_of(row) + gap).sum::<f32>() + px(WORD);
        let (room, first) = (self.tallest(), clear + one + highs.iter().take(FIRST).sum::<f32>());
        while !rows.is_empty() && first + all(&rows) > room {
            rows.pop();
        }
        let mut left = room - clear - one - all(&rows);
        let some = highs.iter().take_while(|high| { left -= **high; left >= 0.0 }).count();
        piles.truncate(some);
        let grown = self.pieces(panel).grown;
        self.give_room(panel, home, &mut piles, (wide, clear + highs[..some].iter().sum::<f32>() + all(&rows)), gap)?;

        let old = home::kept(std::mem::take(&mut self.dates.parts), self.open != Some(panel));
        let mut told = Told { stand: &self.dates.stand, old, parts: Vec::new() };
        let mut y = 0.0;
        if clear > 0.0 {
            self.word(painter, (Key::Clear, Spot::Clear), crate::say("Clear all", "Borrar todas"), (wide, 0.0, 1.0), &mut told)?;
            y += clear;
        }
        if !piles.is_empty() {
            y = self.show_piles((painter, panel), home, &piles, icons, ((0.0, y, wide), gap), &mut told)?;
        }
        for row in &rows {
            let (w, h) = (if row.len() > 1 { ((wide - px(ACROSS)) / 2.0).floor() } else { wide }, high_of(row));
            for (n, card) in row.iter().enumerate() {
                let at = Shape { x: (wide - w) * n as f32, y, w, h, r: self.round(ROUND) };
                self.backed(painter, OWN + 2 + *card as u32, at, &mut told)?;
                let (from, size) = (told.parts.len(), (w - 2.0 * pad, h - 2.0 * pad));
                match card {
                    Card::Day => self.day_card(painter, home, size, &mut told)?,
                    Card::Timer => self.dial(painter, home, size, &mut told)?,
                    Card::Month => self.month(home, (0.0, 0.0, size.0), px(WEEK), None, &mut told)?,
                    Card::Todo => _ = self.todo(&Home { todo, ..home.clone() }, size.0, &mut told)?,
                }
                for part in &mut told.parts[from..] {
                    (part.x, part.y) = (part.x + at.x + pad, part.y + at.y + pad);
                }
                if choosing {
                    self.veil(*card, at, &mut told)?;
                }
            }
            y += h + gap;
        }
        let word = if choosing { crate::say("Done", "Listo") } else { crate::say("Edit widgets", "Editar widgets") };
        self.word(painter, (Key::Choose(choosing), Spot::Cards), word, (wide / 2.0, y, 0.5), &mut told)?;
        let Told { old, parts, .. } = told;
        self.aside_is(painter, (panel, home), (old, parts), (piles, grown), (wide, y + px(WORD)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::mac::tests::made;
    use super::super::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::mac::Strip;
    use lumbak_core::month::Date;
    use lumbak_core::settings::{Look, Settings};
    use lumbak_core::toast::Extra;
    use std::time::SystemTime;

    #[test]
    fn the_small_ones_share_a_row() {
        assert_eq!(rows(&Card::ALL.map(|card| card.0)), [vec![Card::Day, Card::Timer], vec![Card::Month], vec![Card::Todo]]);
        assert_eq!(rows(&[Card::Todo, Card::Timer]), [[Card::Timer], [Card::Todo]]);
        assert!(rows(&[]).is_empty());
    }

    #[test]
    fn each_thing_is_a_card_and_they_come_and_go_by_themselves() -> Result<()> {
        let extra = Extra::default();
        let now = SystemTime::now();
        let (first, other) = ((Seen::app(11), "Letters"), (Seen::app(13), "Photos"));
        let long = "Shall we meet at five, by the door? I will be late if it rains, so do not wait for me outside: go in and order something.";
        let all = [(&first, "Somebody", long), (&other, "Three new pictures", "From the made-up album"), (&first, "Nobody", "The tickets are here"), (&first, "Somebody", "Good morning")];
        let notes: Vec<home::Noted> = all.iter().zip(1..).map(|(((app, who), title, text), id)| (id, &app[..], *title, *text, &extra, *who, now)).collect();
        let todo = [("Water the plants", false), ("Post the letter", true)].iter().enumerate().map(|(n, (text, done))| lumbak_core::todo::Thing { id: n as u32 + 1, text: (*text).into(), done: *done }).collect::<Vec<_>>();
        let day = Home { among: None, greeting: "", date: "Wednesday, 30 December", time: "12:34", today: Date { year: 2026, month: 12, day: 30 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 1.0, todo: &todo, notes: &notes, quiet: Some(false), off: None, volume: None };
        let mut t = made(&Settings::default(), Strip::Menu, 1.0, false)?;
        let tell = |t: &mut Seen, day: &Home| t.bar.aside(&t.painter, Panel::Month, day, &mut t.icons);
        tell(&mut t, &day)?;
        t.bar.open(Some(Panel::Month))?;
        looked_at(&t, "center")?;
        let glasses = |t: &Seen| t.bar.dates.parts.iter().filter(|p| p.pane.is_some()).count();
        // Two stacks, three cards (what there is to do has no room on so low a screen), and the two words.
        assert_eq!(glasses(&t), 7);
        let edit = t.bar.home_spot(Spot::Cards).expect("it is at the foot");
        let screen = t.bar.screen.size();
        assert!(edit.y + edit.h < screen.1 && edit.x > screen.0 - 360.0);
        // One of them opens, as far as there is room, and each has its glass.
        t.bar.unfold_app(1);
        tell(&mut t, &day)?;
        looked_at(&t, "center-stack")?;
        assert_eq!(glasses(&t), 8);
        // Which there are is chosen where they are.
        t.bar.choose_cards();
        tell(&mut t, &day)?;
        looked_at(&t, "center-edit")?;
        assert!(Card::ALL.iter().all(|(card, _)| t.bar.home_spot(Spot::Card(*card)).is_some()) && t.bar.home_spot(Spot::Note(1)).is_none());
        t.bar.set(&Settings { look: Look::Macos, center_cards: vec![Card::Day, Card::Month], ..Settings::default() })?;
        tell(&mut t, &day)?;
        looked_at(&t, "center-chosen")?;
        t.bar.choose_cards();
        tell(&mut t, &Home { notes: &[], ..day.clone() })?;
        looked_at(&t, "center-few")?;
        assert_eq!(glasses(&t), 3);
        Ok(())
    }
}
