//! How far along what is playing is, on its card in the pill's panel: a line that fills by itself as it plays, on which a
//! click or a drag goes elsewhere in it, and the time played. The compositor moves the line. The figures are moved, never
//! painted, by a timer that rings when they change, and only while the panel is open and something plays.
use crate::bar::*;
use lumbak_compose::Rail;
use lumbak_core::played::{Played, figures};
use std::time::{Duration, Instant};
use windows::Win32::UI::WindowsAndMessaging::KillTimer;

/// The line: how thick, its knob's radius, how high what answers to the pointer is, and from its middle to the times.
const THICK: f32 = 4.0;
const KNOB: f32 = 5.0;
pub(in crate::bar) const REACH: f32 = 20.0;
pub(in crate::bar) const TIMES: f32 = 8.0;

pub(in crate::bar) struct Along {
    rail: Rail,
    figures: Digits,
    played: Played,
    /// Where the pointer has the knob, 0 to 1, while it is held.
    hand: Option<f32>,
    /// What is left, for one that says it too: its figures, where they end, and their top.
    left: Option<(Digits, f32, f32)>,
}

impl Along {
    /// On `under`, whose top is that of what answers to the pointer: a line as long as that and under it the time, as `text`
    /// writes. The filled part is of `tint`.
    pub fn new(painter: &Painter, under: &Surface, scale: f32, square: bool, text: &Text, tint: Tint, played: Played) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let rail = Rail::new(painter, under.size().0 as f32, px(THICK), px(KNOB), square, [tint, Color { A: 46, ..WHITE }.into(), WHITE.into()])?;
        rail.place(0.0, px(REACH) / 2.0)?;
        // (The longest there is: "99:59:59".)
        let figures = Digits::new(painter, text, "0123456789:", 8)?;
        figures.place(0.0, px(REACH) / 2.0 + px(TIMES))?;
        let all = under.visual().Children()?;
        all.InsertAtTop(rail.visual())?;
        all.InsertAtTop(figures.visual())?;
        Ok(Along { rail, figures, played, hand: None, left: None })
    }

    /// And at the other end what is left of it.
    pub fn with_left(mut self, painter: &Painter, under: &Surface, scale: f32, text: &Text) -> Result<Self> {
        let left = Digits::new(painter, text, "0123456789:-", 9)?;
        under.visual().Children()?.InsertAtTop(left.visual())?;
        self.left = Some((left, under.size().0 as f32, (REACH * scale / 2.0).round() + (TIMES * scale).round()));
        Ok(self)
    }

    /// The figures say that it is there.
    fn tells(&self, at: Duration) -> Result<()> {
        self.figures.show(&figures(at))?;
        let Some((left, end, top)) = &self.left else { return Ok(()) };
        // (Of whole seconds, so that both change at once.)
        let text = format!("-{}", figures(Duration::from_secs(self.played.length.as_secs().saturating_sub(at.as_secs()))));
        left.place(end - left.wide(&text), *top)?;
        left.show(&text)
    }

    /// It comes into sight: the time is what it is by now.
    pub fn wakes(&self) -> Result<()> {
        self.tells(self.played.at(Instant::now()))
    }

    /// The track is there now. The knob goes, softly or at once; in the hand it stays with it.
    pub fn follow(&mut self, played: Played, soft: bool) -> Result<()> {
        self.played = played;
        if self.hand.is_some() { Ok(()) } else { self.go(soft) }
    }

    pub fn is(&self, played: &Played) -> bool {
        self.played == *played
    }

    fn go(&self, soft: bool) -> Result<()> {
        let now = Instant::now();
        self.rail.go(self.played.part(now), self.played.left(now), soft)?;
        self.tells(self.played.at(now))
    }

    /// Nobody sees it any more: it stays where it is.
    fn still(&mut self) -> Result<()> {
        self.hand = None;
        self.rail.grow(false)?;
        self.rail.go(self.played.part(Instant::now()), None, false)
    }
}

impl home::Pieces {
    fn along(&mut self) -> Option<&mut Along> {
        self.parts.iter_mut().find_map(|p| p.along.as_mut())
    }

    /// The panel is going: nothing in it runs.
    pub(in crate::bar) fn still(&mut self) -> Result<()> {
        self.ring(None);
        self.along().map_or(Ok(()), Along::still)
    }

    /// The timer rings when the figures change, or the big player has something due; or not at all, if nothing will by itself.
    pub(in crate::bar) fn count(&mut self) {
        let now = Instant::now();
        let next = self.along().filter(|a| a.hand.is_none()).and_then(|a| a.played.next(now));
        self.ring(next.into_iter().chain(self.due.map(|due| due.saturating_duration_since(now))).min());
    }

    fn ring(&mut self, next: Option<Duration>) {
        unsafe {
            if self.timer != 0 {
                _ = KillTimer(None, self.timer);
            }
            // (A little late, never early: the figures would be the same ones.)
            self.timer = next.map_or(0, |wait| SetTimer(None, 0, wait.as_millis() as u32 + 15, None));
        }
    }
}

impl Drop for home::Pieces {
    fn drop(&mut self) {
        self.ring(None);
    }
}

impl Bar {
    /// The pieces what is playing is told on: the pill's panel's, or those of its block in the Start menu.
    pub(in crate::bar) fn songs(&mut self) -> &mut home::Pieces {
        match self.start.as_mut().and_then(|open| open.songs()) {
            Some(pieces) => pieces,
            None => &mut self.home,
        }
    }

    /// The next second of what is playing has come.
    pub(in crate::bar) fn second(&mut self, painter: &Painter) -> Result<()> {
        self.sing_on(painter)?;
        if let Some(along) = self.songs().along().filter(|a| a.hand.is_none()) {
            along.tells(along.played.at(Instant::now()))?;
        }
        self.songs().count();
        Ok(())
    }

    /// Where the line is in the screen's window, as high as its knob: its round ends are the two ends of the way.
    pub(in crate::bar) fn song_line(&self) -> Option<Shape> {
        match self.block_spot(Spot::Seek) {
            Some(at) => Some(Shape { h: 2.0 * self.px(KNOB), ..at }),
            None => self.line_of(Spot::Seek),
        }
    }

    /// And of the volume in the big player, which is as this one.
    pub(in crate::bar) fn line_of(&self, line: Spot) -> Option<Shape> {
        let (at, _) = self.spots.iter().find(|(_, spot)| *spot == line)?;
        let on = self.panel_at(Panel::Home);
        Some(Shape { x: on.x + at.x, y: on.y + at.y, h: 2.0 * self.px(KNOB), ..*at })
    }

    /// The pointer takes the line there, or goes there with it in the hand: a made-up run's.
    pub fn song_hold(&mut self, part: f32) -> Result<()> {
        let Some(line) = self.song_line() else { return Ok(()) };
        let (x, y) = (line.x + line.h / 2.0 + part * (line.w - line.h), line.y + line.h);
        if self.holds(Spot::Seek) { self.drag(x, y) } else { self.grab(x, y) }.map(|_| ())
    }

    /// The knob is in the hand, `part` of the way along: at once, or on its way there.
    pub(in crate::bar) fn song_drag(&mut self, part: f32, at_once: bool) -> Result<()> {
        let Some(along) = self.songs().along() else { return Ok(()) };
        along.hand = Some(part);
        along.rail.grow(true)?;
        along.rail.go(part, None, !at_once)?;
        along.tells(along.played.place(part))?;
        self.songs().count();
        Ok(())
    }

    /// The button came up with the knob in the hand: the track as it would be from there, for whoever asks its player.
    pub fn sought(&mut self) -> Option<Played> {
        if !self.holds(Spot::Seek) {
            return None;
        }
        let along = self.songs().along()?;
        Some(along.played.sought(along.hand?, Instant::now()))
    }

    /// The knob is let go: it goes back to where the track is.
    pub(in crate::bar) fn song_let_go(&mut self) -> Result<()> {
        let Some(along) = self.songs().along().filter(|a| a.hand.is_some()) else { return Ok(()) };
        along.hand = None;
        along.rail.grow(false)?;
        along.go(true)?;
        self.songs().count();
        Ok(())
    }

    /// The pointer is on the line, or not.
    pub(in crate::bar) fn point_song(&mut self, on: bool) -> Result<()> {
        self.songs().along().filter(|a| a.hand.is_none()).map_or(Ok(()), |a| a.rail.grow(on))
    }
}
