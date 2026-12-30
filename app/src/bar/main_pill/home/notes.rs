//! The notifications on the panel: their head, a card for each, and that there are none.
use super::*;

/// Windows' id of a notification, its app, its title and its text, what else it carries, who sends it, by name, and when it came.
pub type Noted<'a> = (u32, &'a str, &'a str, &'a str, &'a Extra, &'a str, SystemTime);

/// How the card of one is: what its cross does; all of it shows, or its first line; whether the cross stays at the card's foot, which is what
/// is still in a panel that grows up; and whether the pointer is on it. In a `block` of the Start menu all it can be asked shows, with a line
/// of its text. And whether there is a key on it, its stack's or its own, under when it came.
pub(in crate::bar) struct Card {
    pub cross: Spot,
    pub open: bool,
    pub up: bool,
    pub near: bool,
    pub block: bool,
    pub keyed: bool,
}

/// What is over the notifications: in a panel that is about them, the day and how many there are; in the main pill's, that they are;
/// and in a block, that and what clears them.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Top<'a> {
    Day(&'a str, usize),
    Word,
    Block,
}

/// How a notification is laid out with all of it seen, px: from its top to its title, how high its text is, from the top to its parts,
/// and all of it.
struct Laid {
    pub(super) top: f32,
    pub(super) said: f32,
    pub(super) parts: f32,
    pub(super) high: f32,
}

/// Whether they are quiet, in words.
fn hushed(quiet: bool) -> &'static str {
    if quiet { crate::say("Do not disturb is on", "No molestar activado") } else { crate::say("Do not disturb is off", "No molestar desactivado") }
}

/// The notification whose card that is on.
pub(in crate::bar) fn card_of(spot: Spot) -> Option<u32> {
    match spot {
        Spot::Note(id) | Spot::Dismiss(id) | Spot::Act(id, _) | Spot::Answer(id) | Spot::Send(id) | Spot::Copy(id) | Spot::Forget(id) | Spot::Whole(id) => Some(id),
        _ => None,
    }
}

impl Bar {
    /// That there are none, on a card as one of them would have; and whether they are `quiet`, where nothing over it says so.
    pub(super) fn no_news(&self, (edge, y, inner): (f32, f32, f32), quiet: Option<bool>, told: &mut Told) -> Result<()> {
        let (px, what) = (|v: f32| self.px(v), crate::say("No new notifications", "No hay notificaciones nuevas"));
        let ((_, th), (_, line), room) = (self.face.measure(what)?, self.dim.measure("0")?, inner - px(WORDS + INSET));
        let top = ((px(NOTE) - th - if quiet.is_some() { line } else { 0.0 }) / 2.0).round();
        told.show(Key::Nothing(what), (edge, y), (inner, px(NOTE)), format!("{top}"), &mut |dc, _| {
            fill(dc, Shape { x: 0.0, y: 0.0, w: inner, h: px(NOTE), r: px(ROUND) * self.soft() }, RAISED)?;
            sign(dc, &self.glyph, self.screen.scale, px(INSET + 3.0), px(INSET + 4.0), "\u{EA8F}")?;
            self.face.draw(dc, what, px(WORDS), top, room)
        })?;
        // (Another line takes the place of this one, and the card stays.)
        let Some(quiet) = quiet else { return Ok(()) };
        let says = hushed(quiet);
        told.show(Key::Many(says.into()), (edge + px(WORDS), y + top + th), (room, line.ceil()), String::new(), &mut |dc, _| self.dim.draw(dc, says, 0.0, 0.0, room))
    }

    /// What is over the notifications, in the same way: that they are, or the day and how many; and at its right the keys, each always at the
    /// same place: what puts them all away, if there are any to `clear`, their settings, and what quiets them, if it is known whether they are.
    pub(super) fn news(&self, (edge, y, inner): (f32, f32, f32), top: Top, (quiet, clear): (Option<bool>, bool), told: &mut Told) -> Result<()> {
        let (px, dim, scale, soft) = (|v| self.px(v), &self.dim, self.screen.scale, self.soft());
        let (key, step) = ((px(34.0), px(32.0)), px(38.0));
        // (The way to the mail, for who has it in the quick settings.)
        let mail = top != Top::Block && !self.flat() && [&self.chosen.quick_wide, &self.chosen.quick_small].into_iter().any(|all| all.contains(&Tile::Mail));
        let post = f32::from(u8::from(mail));
        let room = inner - (3.0 + post) * step - px(4.0);
        let middle = if let Top::Day(day, many) = top {
            // (It begins a line of its own: "sunday" in the middle of one isn't how it is written there.)
            let mut letters = day.chars();
            let day = &letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect());
            let (title, (_, h), (_, dh)) = (&self.title, self.title.measure(day)?, dim.measure("0")?);
            told.show(Key::Title, (edge, y), (room, h.ceil()), day.to_string(), &mut |dc, _| title.draw(dc, day, 0.0, 0.0, room))?;
            let says = match many {
                0 => hushed(quiet == Some(true)).to_string(),
                1 => crate::say("1 notification", "1 notificación").to_string(),
                _ => crate::say(format!("{many} notifications"), format!("{many} notificaciones")),
            };
            told.show(Key::Many(says.clone()), (edge, y + h.ceil()), (room, dh.ceil()), String::new(), &mut |dc, _| dim.draw(dc, &says, 0.0, 0.0, room))?;
            (h + dh) / 2.0
        } else {
            let word = crate::say("Notifications", "Notificaciones");
            let (w, h) = dim.measure(word)?;
            told.show(Key::Title, (edge, y), (w.ceil() + 1.0, px(26.0)), String::new(), &mut |dc, _| dim.draw(dc, word, 0.0, px(2.0), f32::MAX))?;
            px(2.0) + h / 2.0
        };
        // (From the right, with their lights as far from the edge as the cards are.)
        let at = |n: f32| (edge + inner - key.0 - step * n, y + (middle - key.1 / 2.0).round());
        let quiet_too = f32::from(u8::from(quiet.is_some()));
        if let Some(quiet) = quiet {
            let accent = self.accent(false);
            told.show(Key::Quiet(quiet), at(0.0), key, format!("{accent:?}"), &mut |dc, spots| {
                let pen = if quiet { self.glyph.tinted(accent::ink(accent, accent::SIGNS)) } else { self.glyph.clone() };
                if quiet {
                    fill(dc, Shape { x: 0.0, y: 0.0, w: key.0, h: key.1, r: px(16.0) * soft }, accent)?;
                }
                spots.push((sign(dc, &pen, scale, 0.0, 0.0, "\u{E708}")?, Spot::Tile(Tile::Quiet)));
                Ok(())
            })?;
        }
        if top != Top::Block {
            told.show(Key::Gear, at(quiet_too), key, String::new(), &mut |dc, spots| {
                spots.push((sign(dc, &self.glyph, scale, 0.0, 0.0, "\u{E713}")?, Spot::Settings));
                Ok(())
            })?;
        }
        if mail {
            told.show(Key::Post, at(quiet_too + 1.0), key, String::new(), &mut |dc, spots| {
                spots.push((sign(dc, &self.glyph, scale, 0.0, 0.0, "\u{E715}")?, Spot::Tile(Tile::Mail)));
                Ok(())
            })?;
        }
        if clear {
            told.show(Key::Clear, at(if top == Top::Block { 0.0 } else { quiet_too + post + 1.0 }), key, String::new(), &mut |dc, spots| {
                spots.push((sign(dc, &self.glyph, scale, 0.0, 0.0, "\u{E74D}")?, Spot::Clear));
                Ok(())
            })?;
        }
        Ok(())
    }

    /// How that notification is with all of it seen on a card `inner` wide, its text on `lines` at most.
    fn note_laid(&self, (_, _, _, text, extra, ..): &Noted, inner: f32, lines: usize) -> Result<Laid> {
        let px = |v: f32| self.px(v);
        let (th, line) = (self.face.measure("0")?.1, if text.is_empty() { 0.0 } else { self.dim.measure("0")?.1 });
        let top = ((px(NOTE) - th - line) / 2.0).round();
        let said = if text.is_empty() { 0.0 } else { self.dim.high(text, inner - px(WORDS + ASIDE), lines)?.max(line) };
        let (end, rows) = (top + th + said, reply::rows(extra) as f32);
        let parts = end + px(UNDER);
        // (Exactly as the rest if its line is all there is: what is rounded is no more to see.)
        let high = if rows > 0.0 { parts + px(PARTS) * rows - px(PARTS - PART) + px(INSET) } else if said > line { end + top } else { px(NOTE) };
        Ok(Laid { top, said, parts, high })
    }

    /// How high the card of one is with all of it seen.
    pub(in crate::bar) fn whole_high(&self, note: &Noted, inner: f32) -> Result<f32> {
        Ok(self.note_laid(note, inner, LINES)?.high)
    }

    /// A notification, in the same way; and how high its card is.
    pub(in crate::bar) fn note(&self, painter: &Painter, note: &Noted, card: Card, icons: &mut Icons, (edge, y, inner): (f32, f32, f32), told: &mut Told) -> Result<f32> {
        let (id, app, name, text, extra, _, when) = *note;
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let soft = self.soft();
        let (face, dim, glyph, wide, plain) = (&self.face, &self.dim, &self.glyph, edge + inner, self.dim.tinted(WHITE));
        let rows = reply::Rows { high: px(PART), step: px(PARTS), gap: px(8.0), round: px(PART / 2.0) * soft, loose: true };
        let (laid, (_, th), (_, line)) = (self.note_laid(note, inner, if card.block { 1 } else { LINES })?, face.measure("0")?, dim.measure("0")?);
        let (x, room, low) = (edge + px(WORDS), inner - px(WORDS + ASIDE), px(NOTE));
        let high = if card.open { laid.high } else { low };
        // Once it has been asked for, all of it is painted, and how much of it shows is the compositor's.
        let key = Key::Note(id, reply::rows(extra));
        let deep = !card.block && (card.open || told.old.iter().any(|p| p.key == key && p.whole.is_some()));
        let (all, both) = (if deep || card.block { laid.high } else { low }, deep && laid.said > line);
        let parts = reply::parts(id, extra, (x, laid.parts), room, &rows, &plain)?;
        let icon = icons.get(app, px(FACE) as u32);
        let round = self.card_round();
        told.show(key, (0.0, y), (wide, all), format!("{name}\n{text}\n{all} {deep} {both}\n{}\n{}", icon.is_some(), reply::says(extra)), &mut |dc, _| {
            let row = Shape { x: edge, y: 0.0, w: inner, h: all, r: if deep { 0.0 } else { round } };
            fill(dc, row, RAISED)?;
            // (Whose it is, at a glance: its icon's colour, from its side.)
            let colour = |icon: &Icon| tint::of_icon(&icon.bgra).or(main_colour(&icon.bgra).map(|(r, g, b)| [r, g, b]));
            if let Some([r, g, b]) = icon.filter(|_| soft > 0.0).and_then(colour) {
                let of = |a| Color { A: a, R: r, G: g, B: b };
                lumbak_compose::washed(dc, row, &[(0.0, of(TINT.0)), (TINT.1, of(0)), (1.0, of(0))])?;
            }
            match icon {
                Some(icon) => image(dc, icon, edge + px(INSET), px(INSET), px(FACE))?,
                // Whoever sent it has no picture anywhere: a bell, as Windows puts its own.
                None => _ = sign(dc, glyph, scale, edge + px(INSET + 3.0), px(INSET + 4.0), "\u{EA8F}")?,
            }
            face.draw(dc, name, x, laid.top, room)?;
            if !both {
                dim.write(dc, text, (x, laid.top + th), room, 1)?;
            }
            if all > low { reply::paint(dc, extra, &parts, &plain, RAISED, None) } else { Ok(()) }
        })?;
        let Some(part) = told.parts.last_mut() else { return Ok(high) };
        let on = part.piece.surface.visual().Children()?;
        part.spots = vec![(Shape { x: edge, y: 0.0, w: inner, h: high, r: round }, Spot::Note(id))];
        if card.open {
            part.spots.extend(parts);
        }
        if deep {
            let whole = match &mut part.whole {
                Some(whole) => whole,
                none => none.insert(Whole { sash: Sash::new(part.piece.surface.visual(), Shape { x: edge, y: 0.0, w: inner, h: low, r: round })?, high, open: false, text: None }),
            };
            whole.high = high;
            if whole.text.as_ref().map(|t| &t.0[..]) != both.then_some(text) {
                whole.text = None;
                if both {
                    let of = |lines: usize, high: f32, seen: bool| -> Result<Surface> {
                        let words = Surface::new(painter, room as u32, high.ceil() as u32)?;
                        words.paint(|dc| dim.write(dc, text, (0.0, 0.0), room, lines))?;
                        words.place(x, laid.top + th)?;
                        words.visual().SetOpacity(if seen { 1.0 } else { 0.0 })?;
                        on.InsertAtTop(words.visual())?;
                        Ok(words)
                    };
                    whole.text = Some((text.into(), [of(1, line, !whole.open)?, of(LINES, laid.said, whole.open)?]));
                }
            }
            if std::mem::replace(&mut whole.open, card.open) != card.open
                && let Some((_, [short, long])) = &whole.text
            {
                short.fade(if card.open { 0.0 } else { 1.0 })?;
                long.fade(if card.open { 1.0 } else { 0.0 })?;
            }
        }
        // When it came; and its keys, which are there in place of that while the pointer is on it.
        if !card.block {
            let says = crate::bar::start::ago(when);
            if part.when.as_ref().is_none_or(|w| w.0 != says) {
                let (w, h) = dim.measure(&says)?;
                let words = Surface::new(painter, w as u32, h as u32)?;
                words.paint(|dc| dim.draw(dc, &says, 0.0, 0.0, f32::MAX))?;
                words.place(wide - px(INSET + 2.0) - w, laid.top + ((th - h) / 2.0).round())?;
                words.visual().SetOpacity(if card.near { 0.0 } else { 1.0 })?;
                on.InsertAtTop(words.visual())?;
                part.when = Some((says, words));
            }
        }
        let (w, h) = (px(34.0), px(32.0));
        let at = (wide - px(8.0) - w, y + if card.keyed { px(3.0) } else { ((low - h) / 2.0).round() } + if card.up { high - low } else { 0.0 });
        told.show(Key::Tools(id), at, (w, h), format!("{:?}", card.cross), &mut |dc, spots| {
            spots.push((sign(dc, glyph, scale, 0.0, 0.0, "\u{E711}")?, card.cross));
            Ok(())
        })?;
        let Some(tools) = told.parts.last_mut() else { return Ok(high) };
        if tools.new && !card.near {
            tools.piece.surface.visual().SetOpacity(0.0)?;
        }
        Ok(high)
    }

    /// Over what was painted with room for one, the box to write in.
    pub(super) fn boxes(&self, painter: &Painter, home: &Home, parts: &mut [Part], opening: bool) -> Result<()> {
        for part in parts.iter_mut().filter(|p| p.answer.is_none() || opening) {
            let hint = match part.key {
                Key::Note(id, _) => home.notes.iter().find(|n| n.0 == id).and_then(|n| n.4.reply.as_ref()).map(|r| &r.hint[..]),
                Key::Write => Some(crate::say("Something to do", "Algo que hacer")),
                _ => None,
            };
            if let (Some(hint), Some((at, _))) = (hint, part.spots.iter().find(|s| matches!(s.1, Spot::Answer(_)))) {
                part.answer = Some(Answer::new(painter, &part.piece.surface, *at, hint, (&self.dim.tinted(WHITE), &self.glyph), self.screen.scale, None)?);
            }
        }
        Ok(())
    }
}
