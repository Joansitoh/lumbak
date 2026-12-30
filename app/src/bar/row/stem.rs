//! The Start menu in the middle, out of a main pill that is one of a row (`lumbak_compose::Stem`): the pill stays in its place, with
//! what it says, and the menu is a glass of its own that comes out of it, joined to it while it is there, and goes back into it. Where
//! the pill is too far from the middle to be joined, the menu comes from under it and leaves it there.
use crate::bar::*;
use lumbak_compose::{Stem, Swing};

/// The damping and the period of what grows and of what goes back, along the bar and off it: off it goes ahead of along it as it comes
/// out, and after it as it goes back, as a drop does.
const COMES: [(f32, f32); 2] = [(0.84, 0.068), (0.84, 0.05)];
const BACK: [(f32, f32); 2] = [(1.0, 0.046), (1.0, 0.056)];
/// How long the menu takes to go back, where nothing says it.
const GONE: Duration = Duration::from_millis(480);

/// What the pill's menu in the middle is made of, besides its glass (`Bar::boards`).
#[derive(Default)]
pub(in crate::bar) struct Risen {
    stem: Option<Stem>,
    /// It was told to go out, and not back since.
    out: bool,
    /// When nothing of it is left to be seen, on its way back.
    ends: Option<Instant>,
}

impl Bar {
    /// Whether that panel, open now or as it would open, is a glass of its own and not the pill it is of.
    pub(in crate::bar) fn own_glass(&self, panel: Panel) -> bool {
        self.apart() || panel == Panel::Home && self.centred()
    }

    /// The menu in the middle has its glass, out or on its way back.
    pub(in crate::bar) fn has_risen(&self) -> bool {
        !self.apart() && self.boards[0].is_some()
    }

    /// The pill's panel is about to open, or is another while it is open: it is a glass of its own if it goes to the middle, or the
    /// pill itself.
    pub(in crate::bar) fn settle_home(&mut self) -> Result<()> {
        if self.apart() || self.floats() || self.centred() == self.has_risen() {
            return Ok(());
        }
        let open = self.open == Some(Panel::Home);
        if self.centred() {
            // (Of a panel that is open, all there is goes on from there.)
            let was = open.then(|| self.pill.now());
            if was.is_some() {
                self.pill.be(self.in_row()[Part::Pill as usize])?;
                arrive(self.faces[0].visual())?;
            }
            return self.comes_out(was);
        }
        let was = self.boards[0].as_ref().map(Glass::now).filter(|_| open);
        self.goes_in()?;
        if let Some(was) = was {
            leave(self.faces[0].visual())?;
            self.pill.raise()?;
            self.pill.be(was)?;
        }
        Ok(())
    }

    /// The menu's glass is there, under the pill: nothing yet, or what the panel was that it goes on from.
    fn comes_out(&mut self, was: Option<Shape>) -> Result<()> {
        let pill = self.pill.to();
        let joined = Stem::joins(&self.screen, pill, self.middle_at());
        let from = was.unwrap_or(if joined { Stem::begins(&self.screen, pill) } else { pill });
        let glass = self.pill.another_new(&self.screen, from, TINT)?;
        glass.under(&self.pill)?;
        glass.look(&self.screen, self.look)?;
        // (A PC that can't show the two as one has them each as it is.)
        self.risen.stem = joined.then(|| Stem::new(&self.screen, [&self.pill, &glass], TINT, self.look).inspect_err(|e| eprintln!("lumbak: the menu isn't joined to its pill: {e}")).ok()).flatten();
        if self.risen.stem.is_none() && was.is_none() {
            glass.appear()?;
        }
        self.home.stand.on(&glass)?;
        self.boards[0] = Some(glass);
        Ok(())
    }

    /// The pill is all there is again, and holds what the panel says.
    fn goes_in(&mut self) -> Result<()> {
        let Risen { stem, .. } = std::mem::take(&mut self.risen);
        self.home.stand.on(&self.pill)?;
        if let Some(player) = &self.player {
            player.aside.stand.on(&self.pill)?;
        }
        if let Some(stem) = stem {
            stem.ends(&self.pill)?;
        }
        self.boards[0] = None;
        Ok(())
    }

    /// Where the menu is while it is open.
    fn middle_at(&self) -> Shape {
        self.panel_at(Panel::Home)
    }

    /// The menu goes where it is to be, and what joins it to its pill goes with the two.
    pub(in crate::bar) fn lay_risen(&mut self) -> Result<()> {
        if !self.has_risen() {
            return Ok(());
        }
        let (open, pill) = (self.open == Some(Panel::Home), self.pill.to());
        let to = match (open, &self.risen.stem) {
            (true, _) => self.middle_at(),
            (false, Some(_)) => Stem::begins(&self.screen, pill),
            (false, None) => pill,
        };
        let turns = std::mem::replace(&mut self.risen.out, open) != open;
        let Some(glass) = &self.boards[0] else { return Ok(()) };
        if turns {
            glass.go_each(to, if open { COMES } else { BACK }.map(Swing::like))?;
            if self.risen.stem.is_none() {
                glass.fade(if open { 1.0 } else { 0.0 })?;
                if open {
                    glass.look(&self.screen, self.look)?;
                }
            }
        } else if glass.to() != to {
            glass.go(to)?;
        }
        if open {
            self.risen.ends = None;
        } else if self.risen.ends.is_none() {
            self.risen.ends = Some(Instant::now() + GONE);
            tidy_soon();
        }
        self.stem_follows()
    }

    /// What joins the menu to its pill goes where the two do.
    pub(in crate::bar) fn stem_follows(&mut self) -> Result<()> {
        let (Some(stem), Some(glass)) = (&mut self.risen.stem, &self.boards[0]) else { return Ok(()) };
        stem.follow(&self.screen, [&self.pill, glass])
    }

    pub(in crate::bar) fn look_risen(&self) -> Result<()> {
        let glass = self.boards[0].as_ref().filter(|_| self.has_risen());
        glass.map_or(Ok(()), |glass| glass.look(&self.screen, self.look))?;
        self.risen.stem.as_ref().map_or(Ok(()), |stem| stem.look(&self.screen, self.look))
    }

    /// The menu that is back in its pill is gone, or is asked for again.
    pub(in crate::bar) fn tidy_risen(&mut self) {
        let Some(ends) = self.risen.ends else { return };
        if Instant::now() >= ends && self.risen.stem.as_ref().is_none_or(Stem::over) {
            _ = self.goes_in();
        } else {
            tidy_soon();
        }
    }
}
