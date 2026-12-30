//! What is done on a window of the bars ([`Event`]): who has it, the ones that come over the rest before them.
use crate::*;

impl App {
    pub fn event(&mut self, e: Event, m: &MSG) -> Result<()> {
        // The window switcher, while it shows, has the pointer on its monitor; and the task view on all of them.
        if self.charms.point(&e, &mut room!(self))? || self.view.point(&e, &mut room!(self))? || self.switcher.point(&e, &mut room!(self))? {
            return Ok(());
        }
        let (Event::Move(h, ..) | Event::Out(h) | Event::Press(h, ..) | Event::Click(h, ..) | Event::Middle(h, ..) | Event::Wheel(h, ..) | Event::Sideways(h, ..) | Event::Key(h, _) | Event::Char(h, _) | Event::Away(h) | Event::Lost(h) | Event::Menu(h, ..) | Event::Asked(h) | Event::Display(h) | Event::Colours(h) | Event::Areas(h) | Event::Explorer(h)) = e;
        if pinned::hear(&e, &mut pinned_room!(self))? {
            return Ok(());
        }
        // The free player. (Where the sound goes is a subview of the quick settings'.)
        if let Some(asks) = float::hear(&e, &mut self.mind, &mut float_room!(self))? {
            if let Some(i) = asks {
                let i = hooks::of(&self.bars, i, Part::Status);
                self.clear(i)?;
                self.leaving = false;
                self.bars[i].quick_view(lumbak_core::quick::Tile::Sound);
                self.tune_one(i)?;
                self.bars[i].open(Some(Panel::Quick))?;
                self.tuning.changed();
                self.take_keyboard();
            }
            return Ok(());
        }
        if self.latest_hears(&e, h)? || self.sheets_hear(&e, h)? {
            return Ok(());
        }
        let Some(i) = self.bars.iter().position(|b| b.screen.input() == h) else { return Ok(()) };
        let Some(e) = self.over_bar(e, i)? else { return Ok(()) };
        if self.word_hears(i, &e)? || self.menu_hears(i, &e)? {
            return Ok(());
        }
        if self.lumbi.takes_keys(&e, &self.bars[i]) {
            self.opened = Some((h, in_front()));
            post(WM_KEYBOARD);
        }
        if self.lumbi.event(&e, &self.bars[i], m, &self.apps) {
            if matches!(e, Event::Click(..)) {
                self.bars[i].press(None)?;
                unsafe { _ = ReleaseCapture() };
            }
            return Ok(());
        }
        // A folder's name that was being written is kept by a press anywhere else, and by the keyboard's going.
        if self.bars[i].naming() && match e {
            Event::Press(_, x, y) => self.bars[i].hit(x, y) != Some(Hit::Head),
            Event::Away(_) | Event::Menu(..) => true,
            _ => false,
        } {
            folders::named(&mut self.bars[i], &self.painter, &mut self.start, &mut self.pins, self.keep.as_deref(), true)?;
        }
        if self.in_hand(&e, i)? {
            return Ok(());
        }
        match e {
            Event::Move(_, x, y) => self.moved(i, h, (x, y)),
            // (Moves posted by a trial have no pointer behind them: Windows says at once that it left.)
            Event::Out(_) if self.args.trial => Ok(()),
            Event::Out(_) => self.left(i, h),
            Event::Wheel(_, x, y, notches) => self.wheeled(i, h, (x, y), notches, false),
            Event::Sideways(_, x, y, notches) => self.wheeled(i, h, (x, y), notches, true),
            Event::Press(_, x, y) => self.pressed(i, h, (x, y)),
            Event::Key(_, key) => self.key(i, h, key),
            Event::Char(_, unit) => self.typed(i, unit),
            Event::Away(_) => self.away(i, h),
            Event::Click(_, x, y) => self.clicked(i, h, (x, y)),
            // (A right click on our menu does nothing.)
            Event::Menu(_, x, y) if self.bars[i].on_menu(x, y) => Ok(()),
            Event::Menu(_, x, y) => self.menu_asked(i, h, (x, y)),
            Event::Asked(_) => self.menu_key(i),
            Event::Lost(_) | Event::Middle(..) => Ok(()),
            Event::Areas(_) => {
                self.explorer.ask(taskbar::keep_work_areas);
                Ok(())
            }
            // Every window hears these: once is enough.
            Event::Display(_) | Event::Colours(_) | Event::Explorer(_) if i > 0 => Ok(()),
            Event::Display(_) => {
                self.monitors_change();
                Ok(())
            }
            Event::Colours(_) => self.colours_changed(),
            Event::Explorer(_) => {
                self.explorer_again();
                Ok(())
            }
        }
    }

    /// What is on a window's card has the pointer first; then a live picture pulled out of the previews, until it
    /// is let go. What is left of the event for the bar.
    fn over_bar(&mut self, e: Event, i: usize) -> Result<Option<Event>> {
        let left = match self.cards.point(&e, i, &mut self.bars, &self.painter)? {
            pull::Left::All => self.pull.point(&e, i, &mut self.bars, &self.engine)?,
            left => left,
        };
        match left {
            pull::Left::All => return Ok(Some(e)),
            pull::Left::This(e) => return Ok(Some(e)),
            pull::Left::Nothing => {
                if let Some((window, heard)) = self.cards.turned.take()
                    && let Some(app) = self.apps.all.iter().find(|b| b.windows.iter().any(|w| w.hwnd == window))
                {
                    self.mind.state.app_changed(&app.app, pill::Volume { level: (heard.level * 100.0).round() as u8, muted: heard.muted }, Instant::now());
                    self.speak()?;
                }
                self.rest(None)?;
            }
            pull::Left::Done => {
                self.nothing_over(i)?;
                self.bars[i].peek(&self.engine, &self.painter, None, &[])?;
            }
        }
        Ok(None)
    }

    /// What is dragged along the bar has the pointer before the rest.
    fn in_hand(&mut self, e: &Event, i: usize) -> Result<bool> {
        let order = |chosen: &Settings| (chosen.order, chosen.order_cuts, chosen.start_side, chosen.hooks.clone());
        let was = order(&self.chosen);
        if !hand::point(e, i, &mut hand_room!(self))? {
            return Ok(false);
        }
        folders::done(e, &mut self.bars, i, &mut self.opened)?;
        // The settings, if open, hold what every choice in them would leave: with this order now.
        if order(&self.chosen) != was {
            self.tell_sheet()?;
        }
        Ok(true)
    }
}
