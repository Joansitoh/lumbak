//! A click on something of the quick settings: what `Hit::Quick` has.
use crate::*;

impl App {
    /// False: the panel goes first, as with a click anywhere else on the bar (`quick_leaves`).
    pub fn clicked_quick(&mut self, i: usize, spot: Spot, at: (f32, f32)) -> Result<bool> {
        match spot {
            // What opens something: the panel goes first, and leaves the keyboard for it. (Taking a colour
            // needs none: it goes back to who had it.)
            Spot::Tile(tile) => {
                let Some(does) = quick::press(tile, &mut self.bars[i], &mut self.tuned, self.heard.is_some()) else {
                    if tile == lumbak_core::quick::Tile::Quiet {
                        self.mind.quieted(self.tuned.quiet);
                    }
                    self.tune()?;
                    return Ok(true);
                };
                self.start_away(i, does == lumbak_core::quick::Does::Pick)?;
                quick::open(tile, does);
                return Ok(true);
            }
            Spot::Calc(key) => {
                self.bars[i].calc_press(&self.painter, key)?;
                return Ok(true);
            }
            Spot::Desk(does) => {
                self.bars[i].notes_does(&self.painter, does, at)?;
                return Ok(true);
            }
            Spot::Go(page) => {
                self.start_away(i, false)?;
                really(page, move || wins::launch(page));
                return Ok(true);
            }

            // The mail: only its mailbox on the web takes the panel's place.
            Spot::Mail(act) => {
                match self.bars[i].mail_does(act, &mut self.mails, &mut self.chosen) {
                    mail_view::Asked::Nothing => {}
                    mail_view::Asked::Page(page) => really(act, move || wins::launch(page)),
                    mail_view::Asked::Web(page) => {
                        self.start_away(i, false)?;
                        really(act, move || wins::launch(page));
                        return Ok(true);
                    }
                    mail_view::Asked::Others => self.keep_mails()?,
                }
                self.bars[i].mail(&self.mails);
                self.tune()?;
                return Ok(true);
            }
            Spot::Vault(vault_view::Act::Free(_)) => {
                pinned::off(i, &mut pinned_room!(self))?;
                return Ok(true);
            }
            // The passwords: only the website of one takes the panel's place.
            Spot::Vault(act) => {
                self.vault_does(i, act)?;
                self.tune()?;
                return Ok(true);
            }
            _ if !quick::closes(spot) => {
                self.quick_stays(i, spot, at.1)?;
                self.tune()?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// All of these leave the panel open.
    fn quick_stays(&mut self, i: usize, spot: Spot, y: f32) -> Result<()> {
        match spot {
            Spot::Mute => {
                if let Some(sound) = &mut self.heard {
                    sound.muted = !sound.muted;
                }
                really(spot, status::toggle_mute);
            }
            Spot::Outputs => self.bars[i].unfold()?,
            Spot::Previous | Spot::Play | Spot::Next => self.song_does(spot, i, y),
            Spot::Over(one) => self.bars[i].stand_over(one),
            Spot::View(tile) => self.bars[i].quick_view(tile),
            Spot::Back => if !self.bars[i].notes_back(&self.painter)? { self.bars[i].quick_back() },
            Spot::Hush(id) => mixer::hush(id),
            Spot::Edit(on) => self.bars[i].quick_edit(on),
            Spot::Shelf(n) => self.bars[i].quick_shelf(n),
            Spot::Unkey => quick::give(i, None, &mut self.chosen, &mut self.bars, self.sheet.as_mut(), &self.painter, self.keep.as_deref())?,
            Spot::Away(tile) => quick::edit(&Change::Away(tile), &mut self.chosen, &mut self.bars, self.sheet.as_mut(), &self.painter, self.keep.as_deref())?,
            Spot::Page(n) => self.bars[i].quick_page(n),
            Spot::Turn(on) => self.dress(Spot::Theme(self.bars[i].next_theme(on)), 0.0, true)?,
            Spot::Theme(_) | Spot::Hue(_) => self.dress(spot, 0.0, true)?,
            Spot::Mode(mode) => quick::work(mode, &mut self.tuned),
            // (Shown at once; the list is read again when Windows has done it.)
            Spot::Output(n) => {
                if let Some(id) = self.tuned.outputs.get(n).map(|o| o.id.clone()) {
                    self.tuned.outputs.iter_mut().enumerate().for_each(|(k, o)| o.is_default = k == n);
                    really(spot, move || {
                        outputs::set_default(&id);
                        post(WM_QUICK);
                    });
                }
            }
            Spot::Fold => {
                // (The month under the quick settings, or the rows of Windows 10's quick actions.)
                if self.bars[i].joined() {
                    self.fold_month(i);
                } else {
                    self.pins.tiles_unfolded = !bar::flyout::UNFOLDED.fetch_xor(true, Relaxed);
                    self.keep_folds();
                }
            }
            Spot::Leaving => self.leaving = !self.leaving,
            Spot::Update => update::press(),
            _ => {} // (a slider is done with when the button comes up)
        }
        Ok(())
    }

    /// With the panel already away: lumbak's settings, locking, and leaving (asked for twice: its button, then which).
    pub fn quick_leaves(&mut self, i: usize, spot: Spot) -> Result<()> {
        match spot {
            // (The panel's own settings: its card, unfolded.)
            Spot::Settings => {
                self.open_sheet(self.bars[i].screen.rect, Sheet::CLOCK)?;
                if let Some(open) = &mut self.sheet {
                    open.quick(&self.painter, &self.chosen)?;
                }
            }
            Spot::Updates => {
                self.open_sheet(self.bars[i].screen.rect, Sheet::SYSTEM)?;
                if let Some(open) = &mut self.sheet {
                    open.look(&self.painter, &self.chosen, Sheet::SYSTEM)?;
                }
            }
            Spot::Connect => {
                self.open_sheet(self.bars[i].screen.rect, Sheet::ACCOUNTS)?;
                if let Some(open) = &mut self.sheet {
                    open.look(&self.painter, &self.chosen, Sheet::ACCOUNTS)?;
                }
            }
            Spot::Lock => really(Spot::Lock, || _ = power::run(power::Action::Lock)),
            Spot::Leave(n) => {
                if let Some(action) = [power::Action::Sleep, power::Action::Restart, power::Action::ShutDown].get(n).copied() {
                    really(action, move || _ = power::run(action));
                }
            }
            _ => {}
        }
        Ok(())
    }
}
