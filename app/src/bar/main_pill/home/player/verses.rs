//! The lyrics in the big player: a list of lines that glides by itself to keep the one being sung near its top, bright among
//! dim ones, and fades at both ends. Only the lines near what is seen are there, each painted once; the compositor moves and
//! lights them, and a timer rings when the next one is due (the panel's own, `Pieces::count`).
use super::*;
use crate::feeds::lyrics::Said;
use lumbak_compose::{Roll, Veil, View, Words};
use lumbak_core::lyrics::{Lyrics, sung};
use std::time::{Duration, Instant};

/// How much is seen of a line that isn't being sung; where the one that is goes, of the height; and how long that takes.
const DIM: f32 = 0.42;
const FOCUS: f32 = 0.32;
const GLIDE: i64 = 420;
/// The size of the letters and of the small ones; from a line to the next; and how much fades at each end.
const LETTERS: f32 = 21.0;
const SMALL: f32 = 12.0;
const APART: f32 = 14.0;
const FADES: f32 = 28.0;
/// A line goes on to so many more: all that it can have (`core::lyrics` cuts it).
const WRAPS: usize = 14;
/// A line lights a little before it is sung, for the eye to be there.
const LEAD: Duration = Duration::from_millis(150);
/// A notch of the wheel, and how long after the last one the list goes back to what is sung.
const NOTCH: f32 = 60.0;
const HOLD: Duration = Duration::from_secs(4);

struct Row {
    text: String,
    /// It is not a line but where they are from.
    note: bool,
    y: f32,
    high: f32,
    line: Option<Surface>,
}

pub(super) struct Verses {
    view: View,
    veils: [Veil; 2],
    roll: Roll,
    rows: Vec<Row>,
    size: (f32, f32),
    scale: f32,
    letters: Text,
    small: Text,
    said: Option<Said>,
    played: Option<Played>,
    sung: Option<usize>,
    /// The words of that line, if the time of each is known.
    words: Option<Words>,
    /// The wheel has the list until then.
    hand: Option<Instant>,
    /// What is leaving, for the bar's `bin`.
    pub gone: Vec<Box<dyn Any>>,
}

impl Verses {
    /// `at` its place on `stand`, on that colour.
    pub fn new(painter: &Painter, stand: &Stand, at: Shape, scale: f32, shade: Color) -> Result<Self> {
        let view = View::new(painter, at.w, at.h)?;
        view.place(at.x, at.y)?;
        let fades = (FADES * scale).round().min(at.h / 2.0);
        let veil = |y: f32, much: [f32; 2]| Veil::new(painter, Shape { y, h: fades, r: 0.0, ..at }, shade, &[(0.0, much[0]), (1.0, much[1])]);
        let veils = [veil(at.y, [1.0, 0.0])?, veil(at.y + at.h - fades, [0.0, 1.0])?];
        let all = stand.visual().Children()?;
        all.InsertAtTop(view.visual())?;
        veils.iter().try_for_each(|v| all.InsertAtTop(v.visual()))?;
        let (letters, small) = (Text::new(painter, (LETTERS * scale).round(), 650, WHITE)?, Text::new(painter, (SMALL * scale).round(), 400, WHITE)?);
        let roll = view.roll()?;
        Ok(Verses { view, veils, roll, rows: Vec::new(), size: (at.w, at.h), scale, letters, small, said: None, played: None, sung: None, words: None, hand: None, gone: Vec::new() })
    }

    pub fn tint(&self, shade: Color) -> Result<()> {
        self.veils.iter().try_for_each(|v| v.tint(shade))
    }

    /// The cover comes back in their place. Keep this until it has gone.
    pub fn leave(&self) -> Result<()> {
        self.veils.iter().try_for_each(|v| v.fade(0.0, 120))?;
        leave(self.view.visual())
    }

    /// Those are the lyrics, and the song is there. Lines that are others come in the place of the last ones.
    pub fn tell(&mut self, painter: &Painter, said: Option<&Said>, played: Option<Played>) -> Result<()> {
        let another = self.said.as_ref() != said;
        if another {
            self.said = said.cloned();
            self.write()?;
        }
        if another || self.played != played {
            self.played = played;
            self.sing(painter, true)?;
        }
        Ok(())
    }

    /// The rows for what is said, none painted yet.
    fn write(&mut self) -> Result<()> {
        let one = |text: &str| vec![text.to_string()];
        let texts = match &self.said {
            None => Vec::new(),
            Some(Said::Looking) => one(crate::say("Looking for the lyrics…", "Buscando la letra…")),
            Some(Said::Failed) => one(crate::say("The lyrics can't be looked up right now", "Ahora no se puede buscar la letra")),
            Some(Said::Here(lyrics)) => match &**lyrics {
                Lyrics::Timed(lines) => lines.iter().map(|l| l.text.clone()).collect(),
                Lyrics::Plain(lines) => lines.clone(),
                Lyrics::Instrumental => one(crate::say("This song has no words", "Esta canción no tiene letra")),
                Lyrics::Missing => one(crate::say("There are no lyrics for this song", "No hay letra para esta canción")),
            },
        };
        let from = self.said.is_some().then(|| crate::say("The song's title, artist and length are sent to lrclib.net to find its lyrics", "El título, el artista y la duración se envían a lrclib.net para buscar la letra").to_string());
        let (mut y, apart) = ((FADES * self.scale).round(), (APART * self.scale).round());
        let mut rows = Vec::new();
        for (text, note) in texts.into_iter().map(|t| (t, false)).chain(from.map(|t| (t, true))) {
            let high = self.pen(note).high(&text, self.size.0, WRAPS)?.round();
            y += if note { apart } else { 0.0 };
            rows.push(Row { text, note, y, high, line: None });
            y += high + apart;
        }
        let old = std::mem::replace(&mut self.rows, rows);
        self.sung = None;
        self.hand = None;
        self.turn(0.0, old)
    }

    /// Another strip, there, in the place of the one with those rows: one goes and the other comes.
    fn turn(&mut self, down: f32, old: Vec<Row>) -> Result<()> {
        let roll = std::mem::replace(&mut self.roll, self.view.roll()?);
        self.roll.put(down)?;
        leave(roll.visual())?;
        arrive(self.roll.visual())?;
        self.gone.push(Box::new((roll, old, self.words.take())));
        Ok(())
    }

    fn pen(&self, note: bool) -> &Text {
        if note { &self.small } else { &self.letters }
    }

    /// How far down the list is with that line where the sung one goes; and the furthest it goes.
    fn focus(&self, row: usize) -> f32 {
        self.rows.get(row).map_or(0.0, |r| (r.y + r.high / 2.0 - self.size.1 * FOCUS).max(0.0).round())
    }

    fn most(&self) -> f32 {
        let end = self.rows.last().map_or(0.0, |r| r.y + r.high + (FADES * self.scale).round() - self.size.1).max(0.0);
        if self.timed().is_some() { end.max(self.focus(self.rows.len().saturating_sub(2))) } else { end }
    }

    /// The lines, if when each is sung is known, and where the song is.
    fn timed(&self) -> Option<(&[lumbak_core::lyrics::Line], Played)> {
        match self.said.as_ref()? {
            Said::Here(lyrics) => match &**lyrics {
                Lyrics::Timed(lines) => Some((lines, self.played?)),
                _ => None,
            },
            _ => None,
        }
    }

    /// The line of this moment lights, the last one goes dim, and the list goes to it unless the wheel has it. `anew`: the
    /// song is somewhere else, or stands still, so its words go otherwise.
    pub fn sing(&mut self, painter: &Painter, anew: bool) -> Result<()> {
        let now = Instant::now();
        let at = self.timed().map(|(_, played)| played.at(now) + LEAD);
        let is = self.timed().zip(at).and_then(|((lines, _), at)| sung(lines, at));
        self.hand = self.hand.filter(|until| *until > now);
        let (was, down) = (std::mem::replace(&mut self.sung, is), self.focus(is.unwrap_or(usize::MAX)));
        if self.timed().is_some() && self.hand.is_none() && down != self.roll.to() {
            if (down - self.roll.to()).abs() > 1.5 * self.size.1 {
                // (All that is between isn't there: the lines there come in the place of these.)
                let old = self.rows.iter_mut().map(|r| Row { text: String::new(), line: r.line.take(), ..*r }).collect();
                self.turn(down, old)?;
            } else {
                self.roll.glide(down, GLIDE)?;
            }
        }
        self.furnish(painter)?;
        if was == is && !anew {
            return Ok(());
        }
        if let Some(words) = self.words.take() {
            words.leave()?;
            self.gone.push(Box::new(words));
        }
        if let Some(line) = was.filter(|_| was != is).and_then(|n| self.rows.get(n)?.line.as_ref()) {
            line.fade(DIM)?;
        }
        let Some((((lines, played), n), at)) = self.timed().zip(is).zip(at) else { return Ok(()) };
        let (Some(row), Some(line)) = (self.rows.get(n), lines.get(n)) else { return Ok(()) };
        let Some(surface) = &row.line else { return Ok(()) };
        if line.words.is_empty() {
            return surface.fade(1.0);
        }
        let from: Vec<usize> = line.words.iter().map(|w| w.1).collect();
        let wait = |n: usize| match line.words[n].0.saturating_sub(at) {
            Duration::ZERO => Some(Duration::ZERO),
            // (While it is paused none is to come.)
            left => Duration::try_from_secs_f64(left.as_secs_f64() / played.rate).ok(),
        };
        let places = self.letters.places(&row.text, self.size.0, WRAPS, &from)?;
        let words: Vec<(Shape, Duration)> = places.into_iter().filter_map(|(n, at)| Some((at, wait(n)?))).collect();
        let words = Words::new(painter, surface, &words)?;
        words.place(0.0, row.y)?;
        self.roll.hold(words.visual())?;
        self.words = Some(words);
        Ok(())
    }

    /// The lines near what is seen are there, and no others.
    fn furnish(&mut self, painter: &Painter) -> Result<()> {
        let (top, high) = (self.roll.to(), self.size.1);
        for n in 0..self.rows.len() {
            let (row, pen) = (&self.rows[n], self.pen(self.rows[n].note));
            let far = |by: f32| row.y + row.high < top - by * high || row.y > top + (1.0 + by) * high;
            if row.line.is_none() && !far(1.0) && !row.text.is_empty() {
                let line = Surface::new(painter, self.size.0 as u32, row.high as u32)?;
                line.paint(|dc| pen.write(dc, &row.text, (0.0, 0.0), self.size.0, WRAPS))?;
                line.place(0.0, row.y)?;
                line.visual().SetOpacity(self.rest(n))?;
                self.roll.hold(line.visual())?;
                self.rows[n].line = Some(line);
            } else if far(2.0) && let Some(line) = self.rows[n].line.take() {
                self.gone.push(Box::new(line));
            }
        }
        Ok(())
    }

    /// How much is seen of that row: all, of the line that is sung (but its words, which light one by one), and of every
    /// one where none is.
    fn rest(&self, row: usize) -> f32 {
        match self.timed() {
            Some((lines, _)) if Some(row) == self.sung && lines[row].words.is_empty() => 1.0,
            None if !self.rows[row].note => 0.9,
            _ => DIM,
        }
    }

    /// Notches of the wheel: the list goes with it, and in a while back to what is sung.
    pub fn wheel(&mut self, painter: &Painter, notches: f32) -> Result<()> {
        self.roll.go((self.roll.to() - notches * NOTCH * self.scale).clamp(0.0, self.most()).round())?;
        self.hand = self.timed().map(|_| Instant::now() + HOLD);
        self.furnish(painter)
    }

    /// The song from the line that is `y` px down from the top of what is seen: that one is sung next.
    pub fn from(&mut self, y: f32) -> Option<Played> {
        let (y, half) = (y + self.roll.to(), APART * self.scale / 2.0);
        let row = self.rows.iter().position(|r| y >= r.y - half && y < r.y + r.high + half)?;
        let (lines, played) = self.timed().filter(|(_, played)| played.seeks)?;
        let there = Played { at: lines.get(row)?.at.min(played.length), read: Instant::now(), ..played };
        self.hand = None;
        Some(there)
    }

    /// The line that is sung, how far down the list is, and how many lines are there.
    #[cfg(test)]
    pub fn state(&self) -> (Option<usize>, f32, usize) {
        (self.sung, self.roll.to(), self.rows.iter().filter(|r| r.line.is_some()).count())
    }

    /// When something is to change here by itself: the next line, or the list goes back.
    pub fn due(&self) -> Option<Instant> {
        let now = Instant::now();
        let next = self.timed().and_then(|(lines, played)| {
            let next = lines.get(self.sung.map_or(0, |n| n + 1))?;
            now.checked_add(played.until(next.at.saturating_sub(LEAD), now)?)
        });
        [next, self.hand].into_iter().flatten().min()
    }
}
