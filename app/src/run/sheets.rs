//! The program's own windows: the settings, the welcome tour, the film for who comes from the old lumbak, and what is new. What is chosen in
//! them is done and written down at once.
use crate::*;

/// The welcome tour was closed: it doesn't come by itself again. (`keep`: where the state is written, if anywhere.)
pub fn welcomed(pins: &mut State, keep: Option<&Path>) {
    if !std::mem::replace(&mut pins.welcomed, true) {
        keep_seen(pins, keep);
    }
}

/// What to bring from the old lumbak was answered: it isn't asked again.
pub fn moved(pins: &mut State, keep: Option<&Path>) {
    if !std::mem::replace(&mut pins.moved, true) {
        keep_seen(pins, keep);
    }
}

pub fn keep_seen(pins: &State, keep: Option<&Path>) {
    write_down(keep, "what was seen or done wasn't saved", |dir| pins.save(dir));
}

/// The old lumbak there was on this PC: what its bar looked like, and what would be brought from it, a few words for each
/// thing in the language in use. (Asked as lumbak starts, and at the click that shows the film again.) Never asked in a trial.
pub fn found(chosen: &Settings) -> Option<(Old, Vec<String>)> {
    migrate::found(&lumbak_platform::migrate::old_folder()?, chosen)
}

/// Written down in `keep`, if anywhere; and if it can't be, that is said.
pub fn write_down(keep: Option<&Path>, what: &str, save: impl FnOnce(&Path) -> std::io::Result<()>) {
    if let Some(Err(e)) = keep.map(save) {
        eprintln!("lumbak: {what}: {e}");
    }
}

/// The first monitor with nothing full screen on it, the main one before the others.
fn free_screen(bars: &[Bar]) -> Option<RECT> {
    let free = |on: &RECT| fullscreen::monitor(*on) == lumbak_core::hide::Monitor::Free;
    main_screen(bars).filter(free).or_else(|| bars.iter().map(|b| b.screen.rect).find(free))
}

impl App {
    /// What is new in this version comes, once there is a monitor free for it.
    pub fn news_due(&mut self, on: Option<RECT>) -> Result<()> {
        if self.news && let Some(on) = on {
            self.news = false;
            self.show_news(on)?;
        }
        Ok(())
    }

    /// The monitor for it now.
    pub fn free_screen(&self) -> Option<RECT> {
        free_screen(&self.bars)
    }

    /// What is new comes, and not by itself again until there is a newer version.
    pub fn show_news(&mut self, on: RECT) -> Result<()> {
        if bar::latest::told(&mut self.pins) {
            keep_seen(&self.pins, self.keep.as_deref());
        }
        Latest::open(&mut self.latest, &self.engine, &self.painter, on)
    }

    pub fn open_sheet(&mut self, on: RECT, page: usize) -> Result<()> {
        Sheet::open(&mut self.sheet, &self.engine, &self.painter, &self.chosen, on, page)
    }

    /// The settings window, on that page even if it was there on another.
    pub fn look_at(&mut self, on: RECT, page: usize) -> Result<()> {
        self.open_sheet(on, page)?;
        if let Some(open) = &mut self.sheet { open.look(&self.painter, &self.chosen, page) } else { Ok(()) }
    }

    /// The settings window, if it is open, shows the options as they are now.
    pub fn tell_sheet(&mut self) -> Result<()> {
        if let Some(open) = &mut self.sheet { open.tell(&self.painter, &self.chosen) } else { Ok(()) }
    }

    pub fn save_settings(&self) {
        write_down(self.keep.as_deref(), "the settings weren't saved", |dir| self.chosen.save(dir));
    }

    /// A configuration was written in a file, or one has come.
    pub fn carry_came(&mut self) -> Result<()> {
        // (With no window there is nobody to go by: it was asked from there.)
        let Some(h) = self.sheet.as_ref().map(Sheet::hwnd) else { return Ok(()) };
        if let Some(now) = carry::bring(&self.chosen, &mut self.pins, self.keep.as_deref()) {
            // As with what comes from the old lumbak: first who has a copy of something of the state, and then the settings
            // go the way of those chosen by hand, as the window's next word.
            self.pins_brought(&now)?;
            self.carried = Some(now);
            EVENTS.with_borrow_mut(|q| q.push(Event::Asked(h)));
        }
        self.tell_sheet()
    }

    /// What is new heard that: it is only to be seen, and a page of the settings may come in its place. False: it isn't its own.
    pub fn latest_hears(&mut self, e: &Event, h: HWND) -> Result<bool> {
        let Some(open) = self.latest.as_mut().filter(|o| o.is(h)) else { return Ok(false) };
        let said = open.hear(e, &self.painter)?;
        match said {
            Said::Page(page) if self.args.trial => eprintln!("would open {page}"),
            Said::Page(page) => wins::launch(page),
            Said::Close | Said::Look(_) => if let Some(mut gone) = self.latest.take() {
                gone.leave();
                if let Some(bar) = self.bars.first_mut() {
                    bar.bin(gone);
                }
            },
            _ => {}
        }
        if let (Said::Look(page), Some(on)) = (said, main_screen(&self.bars)) {
            self.look_at(on, page)?;
        }
        Ok(true)
    }

    /// The settings window, the tour and the film: what is chosen in them is done. False: it is none of theirs.
    pub fn sheets_hear(&mut self, e: &Event, h: HWND) -> Result<bool> {
        let touring = self.welcome.as_ref().is_some_and(|w| w.is(h));
        // What the film's window had to say, when it is that one; and whether the tour comes after it.
        // (Or a configuration that came from a file, in the settings' place.)
        let mut film = self.carried.take_if(|_| self.sheet.as_ref().is_some_and(|s| s.is(h))).map(|now| Said::Chosen(now, true));
        let mut tours = false;
        if self.scene.as_ref().is_some_and(|s| s.is(h)) {
            (film, tours) = self.film_hears(e)?;
        }
        let said = if let Some(film) = film {
            film
        } else if let Some(open) = self.welcome.as_mut().filter(|_| touring) {
            open.hear(e, &self.painter, &self.chosen)?
        } else if let Some(open) = self.sheet.as_mut().filter(|s| s.is(h)) {
            open.hear(e, &self.painter, &self.chosen)?
        } else {
            return Ok(false);
        };
        self.sheet_said(said, touring)?;
        if let (true, Some(on)) = (tours, main_screen(&self.bars)) {
            Welcome::open(&mut self.welcome, &self.engine, &self.painter, &self.chosen, on)?;
        }
        Ok(true)
    }

    /// The film's window: what of it is to be done as if it was chosen in the settings, and whether the tour comes after it.
    fn film_hears(&mut self, e: &Event) -> Result<(Option<Said>, bool)> {
        let (mut film, mut tours) = (Some(Said::Nothing), false);
        let Some(open) = &mut self.scene else { return Ok((film, tours)) };
        let said = open.hear(e, &self.painter)?;
        if matches!(said, Said::Close | Said::Scene(_)) && let Some(mut gone) = self.scene.take() {
            gone.leave();
            if let Some(bar) = self.bars.first_mut() {
                bar.bin(gone);
            }
        }
        // (Closed without an answer nothing is written nor deleted: it is asked the next time lumbak starts.)
        // The tour comes after it, whatever was chosen; but not if it couldn't be brought: then both come the next time.
        if let Said::Scene(ask) = said {
            tours = self.tour || self.args.fake("--fake-moved");
            let old = if self.args.fake("--fake-moved") { migrate::pretend(&self.args.data, &made_up_pins()) } else { lumbak_platform::migrate::old_folder() };
            if ask != bar::moved::Ask::Bring {
                moved(&mut self.pins, self.keep.as_deref());
                old.into_iter().for_each(|old| migrate::done_with(old, self.args.placed));
            } else if let Some((old, now)) = old.and_then(|old| migrate::answer(&old, &self.args.data, &self.chosen, &mut self.pins).map(|now| (old, now))) {
                migrate::done_with(old, self.args.placed);
                // What has a copy of something of the state: the icons, the apps' order (with nothing of the one they had, as at
                // the start), and the Start menu while it is open. The bars show it, their folders and the tray's icons once the
                // windows are looked at again, which the settings ask for: they go the way of those chosen by hand.
                self.pins_brought(&now)?;
                film = Some(Said::Chosen(now, true));
            } else {
                tours = false;
            }
        }
        Ok((film, tours))
    }

    fn sheet_said(&mut self, said: Said, touring: bool) -> Result<()> {
        match said {
            // (The film's answer was seen to already.)
            Said::Nothing | Said::Scene(_) | Said::Look(_) => {}
            // (On the bar of the window's monitor, and with the keyboard, as a click on its pill.)
            Said::Themes => if let Some(n) = (!self.bars.is_empty()).then(|| self.bars.iter().position(|bar| Some(bar.screen.rect) == main_screen(&self.bars)).unwrap_or(0)) {
                self.dismiss()?;
                let n = hooks::of(&self.bars, n, Part::Status);
                self.open_quick(n)?;
                self.bars[n].quick_view(lumbak_core::quick::Tile::Theme);
                self.tune()?;
                self.opened = Some((self.bars[n].screen.input(), in_front()));
                post(WM_KEYBOARD);
            },
            Said::Tray(id, to, last) => {
                signs::goes(&mut self.pins, &id, &to, self.keep.as_deref().filter(|_| last));
                // (What the user writes with has a switch of its own: it comes and goes by itself with the keyboards there are.)
                let shown = !matches!(to, signs::Goes::Off);
                if id == lumbak_core::drawer::LANGUAGE && shown != self.chosen.language_sign {
                    self.options_chosen(Settings { language_sign: shown, ..self.chosen.clone() }, true)?;
                }
                self.sign()?;
                self.tell_sheet()?;
            }
            Said::Latest => if let Some(on) = main_screen(&self.bars) {
                self.show_news(on)?;
            },
            Said::Close | Said::Settings if touring => {
                welcomed(&mut self.pins, self.keep.as_deref());
                if let Some(mut gone) = self.welcome.take() {
                    if let Some(bar) = self.bars.first_mut() {
                        gone.finish(&self.painter, bar)?;
                    }
                    gone.leave();
                    if let Some(bar) = self.bars.first_mut() {
                        bar.bin(gone);
                    }
                }
                if let (Said::Settings, Some(on)) = (said, main_screen(&self.bars)) {
                    self.open_sheet(on, self.tab)?;
                }
            }
            Said::Carry(carry::Ask::Pins) => bar_pins::ask(self.args.trial),
            Said::Carry(carry::Ask::Report) => if let Some(open) = &mut self.sheet {
                carry::report(open.hwnd(), &self.chosen, &self.args.data, self.args.trial.then(|| self.args.data.join("report.txt")));
                open.tell(&self.painter, &self.chosen)?;
            },
            Said::Carry(ask) => if let Some(open) = &mut self.sheet {
                carry::press(ask, open.hwnd(), &self.chosen, &self.pins, self.args.trial.then(|| self.args.data.join("carried.toml")));
                open.tell(&self.painter, &self.chosen)?;
            },
            Said::Settings => {}
            Said::Page(page) if self.args.trial => eprintln!("would open {page}"),
            Said::Page(page) => wins::launch(page),
            Said::Close => {
                if let Some(gone) = self.sheet.take() {
                    self.tab = gone.page();
                    gone.leave();
                    if let Some(bar) = self.bars.first_mut() {
                        bar.bin(gone);
                    }
                }
            }
            Said::Chosen(now, last) => self.options_chosen(now, last)?,
        }
        Ok(())
    }
}
