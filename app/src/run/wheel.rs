//! The wheel over a bar: the volume, 2 % a notch, but where what is under the pointer has a use for it. The pill shows it at once; Windows is
//! told off the loop (its sound service may take its time).
use crate::*;

impl App {
    /// `side`: the one that goes sideways, or two fingers on a touchpad. `(x, y)`: where on the desktop.
    pub fn wheeled(&mut self, i: usize, h: HWND, (x, y): (f32, f32), notches: f32, side: bool) -> Result<()> {
        let at = (x - self.bars[i].screen.rect.left as f32, y - self.bars[i].screen.rect.top as f32);
        // It is still an app's, whatever is there now.
        if let Some(app) = self.turned.goes_on((x, y)).and_then(|of| self.apps.all.iter().find(|b| b.app == of)).filter(|_| self.bars[i].peeked().is_none()).cloned() {
            if let Some(volume) = self.turned.wheel(&app, notches) {
                self.mind.state.app_changed(&app.app, volume, Instant::now());
                self.speak()?;
            }
            return Ok(());
        }
        // The AI's panel turns its pages.
        if self.bars[i].pages_at(at.0, at.1) {
            self.ais.roll(&mut self.bars[i], &self.painter, notches)?;
            return Ok(());
        }
        // And the month under the quick settings turns, by itself.
        if let Some(turns) = self.bars[i].month_rolls(at, notches) {
            if let Some(spot) = turns {
                self.mind.turn_month(spot);
                self.speak()?;
            }
            return Ok(());
        }
        // The card of what is playing goes to another that has something to play.
        if self.mind.has_sources() && self.bars[i].on_card(at) {
            if let Some(to) = self.mind.rolls(if side { notches } else { -notches }) {
                self.mind.goes_to(to, &mut self.bars, &self.painter, &mut self.icons)?;
            }
            return Ok(());
        }
        // The notifications that don't fit.
        if !side && self.bars[i].stacks_roll(at, notches) {
            self.speak()?;
            self.bars[i].point(Some(at))?;
            return Ok(());
        }
        // A subview of the status pill's rolls, if it is longer than its place.
        if self.bars[i].notes_rolls(&self.painter, at, notches)? || self.bars[i].quick_rolls(&self.painter, at, notches)? {
            return Ok(());
        }
        // And so does the status pill's, where its small tiles are in several.
        if self.bars[i].quick_turns(at, notches) {
            self.tune()?;
            return Ok(());
        }
        // Along a row that is wider than the screen: the sideways one, and the other with Shift or
        // where it has nothing else to do.
        // (On a flat bar, from one row of apps to another, over them alone.)
        let along = if self.bars[i].flat() { self.bars[i].on_rows(at.0, at.1) } else { side || is_down(0x10 /* Shift */) || matches!(self.bars[i].hit(at.0, at.1).map(|hit| self.bars[i].meant(hit)), None | Some(Hit::App(_) | Hit::Start | Hit::Widget(_) | Hit::Clock)) };
        if along && self.bars[i].travel(if side { notches } else { -notches })? {
            // What was over an app went by with it; and another thing is under the pointer.
            self.nothing_over(i)?;
            self.unpeek(i)?;
            self.bars[i].point(Some(at))?;
            // (An app in the hand goes into the row that came.)
            if self.bars[i].carrying() {
                hand::point(&Event::Move(h, at.0, at.1), i, &mut hand_room!(self))?;
            }
            return Ok(());
        }
        if side {
            return Ok(());
        }
        self.wheeled_there(i, at, notches)
    }

    /// The wheel over something that isn't gone along with it.
    fn wheeled_there(&mut self, i: usize, at: (f32, f32), notches: f32) -> Result<()> {
        // How loud an app is, wherever its line is: the status panel, a block of the Start menu, the big player.
        if let Some(Hit::Quick(spot @ Spot::App(id), _) | Hit::Home(spot @ Spot::App(id))) = self.bars[i].hit(at.0, at.1) {
            if let Some(now) = mixer::level(id) {
                self.slide(spot, (now + notches * 0.02).clamp(0.0, 1.0));
                self.tune()?;
                if self.bars.iter().any(Bar::playing) {
                    self.speak()?;
                }
            }
            return Ok(());
        }
        // (What else is in a block has no use for it: the menu's.)
        if let Some(Hit::Found(_) | Hit::Quick(..) | Hit::Home(_)) = self.bars[i].hit(at.0, at.1).filter(|hit| matches!(hit, Hit::Found(_)) || self.bars[i].on_blocks(at.0, at.1)) {
            self.bars[i].start_wheel(&self.painter, &mut self.start, at, notches)?;
            return Ok(());
        }
        if self.bars[i].roll(&self.painter, &mut self.icons, at, notches)? {
            self.icons.fetch(icons_came);
            return Ok(());
        }
        // Over an app: how loud that one is, on the main pill. (A flat bar has none to show it.)
        if let Some(on @ (Hit::App(_) | Hit::Inside(_))) = self.bars[i].hit(at.0, at.1)
            && !self.bars[i].flat()
            && matches!(self.bars[i].opened(), None | Some(Panel::Folder))
        {
            if let Some(app) = self.apps.under(&self.bars[i], i, on).filter(|b| !b.windows.is_empty() && !folders::is(&b.app))
                && let Some(volume) = self.turned.wheel(app, notches)
            {
                self.mind.state.app_changed(&app.app, volume, Instant::now());
                self.speak()?;
            }
            return Ok(());
        }
        // With the status panel open the wheel moves the slider it is over, and nothing anywhere else.
        if self.bars[i].opened() == Some(Panel::Quick) {
            // (Among the themes: how dark it is, or the next one.)
            if self.bars[i].choosing() {
                let (spot, part) = if let Some(Hit::Quick(Spot::Black, _)) = self.bars[i].hit(at.0, at.1) {
                    (Spot::Black, (f32::from(self.chosen.quick_black) / 100.0 + notches.signum() * 0.05).clamp(0.0, 1.0))
                } else {
                    (Spot::Theme(self.bars[i].next_theme(notches < 0.0)), 0.0)
                };
                self.dress(spot, part, true)?;
                self.tune()?;
                return Ok(());
            }
            let (spot, now) = match self.bars[i].hit(at.0, at.1) {
                Some(Hit::Quick(Spot::Volume, _)) => (Spot::Volume, self.heard.map(|s| s.volume)),
                Some(Hit::Quick(Spot::Bright(n), _)) => (Spot::Bright(n), self.tuned.screens.get(n).and_then(|s| s.percent).map(|p| p as f32 / 100.0)),
                _ => return Ok(()),
            };
            if let Some(now) = now {
                self.slide(spot, (now + notches * 0.02).clamp(0.0, 1.0));
                self.tune()?;
            }
            return Ok(());
        }
        if let Some(Hit::Home(Spot::Verses)) = self.bars[i].hit(at.0, at.1) {
            self.bars[i].roll_lyrics(&self.painter, notches)?;
            return Ok(());
        }
        // Over the pill while it tells of what an app plays: that app's.
        if self.bars[i].opened().is_none()
            && matches!(self.bars[i].hit(at.0, at.1), Some(Hit::Pill | Hit::Home(_)))
            && let Some(app) = pill::plays(&self.mind.state, Instant::now()).and_then(|key| self.apps.all.iter().find(|b| wins::same_key(&b.app, &key) && !b.windows.is_empty())).filter(|b| !self.turned.is_silent(&b.app))
        {
            if let Some(volume) = self.turned.wheel(app, notches) {
                self.mind.state.app_changed(&app.app, volume, Instant::now());
                self.speak()?;
            }
            return Ok(());
        }
        if let (Some(Hit::Pill | Hit::System | Hit::Sign(_) | Hit::Tray(_) | Hit::Arrow | Hit::Quick(..) | Hit::Flyout), Some(s)) = (self.bars[i].hit(at.0, at.1).map(|hit| if hit == Hit::Notes && self.bars[i].joined() && self.bars[i].opened().is_none() { Hit::System } else { self.bars[i].meant(hit) }), self.heard) {
            let to = (s.volume + notches * 0.02).clamp(0.0, 1.0);
            self.heard = Some(status::Sound { volume: to, ..s });
            if !self.bars.iter().any(tuned_to) {
                self.mind.state.volume_changed(pill::Volume { level: (to * 100.0).round() as u8, muted: s.muted }, Instant::now());
                self.speak()?;
            }
            self.tune()?;
            volume(to);
        }
        Ok(())
    }
}
