//! What each message of the thread asks for, and each timer.
use crate::*;

/// What is left of a message's turn.
pub enum Left {
    /// All of it: Windows' part, the events of the bars, and the end of the turn.
    All,
    /// Nothing of that: there is nothing in it for anybody else.
    Nothing,
    /// And there is no other: the program ends.
    TheEnd,
}

impl App {
    pub fn hears(&mut self, m: &MSG) -> Result<Left> {
        let ours = m.hwnd.is_invalid();
        // (Before the settings, for who opens them meanwhile: what changed in them is there.)
        if self.news && (self.sheet.is_some() || ours && matches!(m.message, WM_FULL | WM_TIMER)) {
            self.news_due(self.free_screen().or_else(|| main_screen(&self.bars).filter(|_| self.sheet.is_some())))?;
        }
        // (With the pointer still it comes once a second, and there is nothing in it for anybody else.)
        if self.lumbi.beat(m, &mut self.bars)? {
            return Ok(Left::Nothing);
        }
        // (What another key of the bar's opens takes the task view's place, and the keyboard is back where it was.)
        if self.view.shows() && ours && matches!(m.message, WM_START | WM_KEY | WM_NOTES_KEY | WM_SWITCH | WM_CHARMS) {
            self.view.close(&mut room!(self))?;
        }
        if self.charms.shows() && ours && matches!(m.message, WM_START | WM_KEY | WM_NOTES_KEY | WM_SWITCH | WM_VIEW) {
            self.charms.close(&mut room!(self))?;
        }
        self.lumbi.message(m, &self.apps);
        if ours && m.message == WM_TIMER && m.wParam.0 == self.quit && self.quit != 0 {
            return Ok(Left::TheEnd);
        }
        if float::turn(m, &mut self.mind, &mut float_room!(self))? || pinned::turn(m, &mut pinned_room!(self))? || !ours {
            return Ok(Left::All);
        }
        if cfg!(trials) && self.trial_hears(m.message, m.wParam.0, m.lParam.0)? {
            return Ok(Left::All);
        }
        self.message(m.message, m.wParam.0, m.lParam.0)
    }

    fn message(&mut self, message: u32, w: usize, l: isize) -> Result<Left> {
        match message {
            WM_TIMER => self.timer(w)?,
            WM_ORDER => {
                ORDER.store(false, Relaxed);
                self.bars.iter().chain(self.mind.float.bar()).chain(self.mind.pinned.bar()).for_each(|b| b.screen.still_over());
            }
            WM_FULL => {
                self.bars.iter_mut().chain(self.mind.free_mut()).for_each(Bar::check);
                self.bars.iter().chain(self.mind.float.bar()).chain(self.mind.pinned.bar()).for_each(|b| b.screen.keep_over());
                // The same notice is all that tells of a window that went to another monitor.
                if self.chosen.apps_by_monitor {
                    wins_changed();
                }
            }
            WM_LOAD => {
                self.loads.came(w, &mut self.chosen, &mut self.bars, &self.painter)?;
                // (A step of the trial changes the settings.)
                if w > 0 {
                    self.tell_sheet()?;
                }
            }
            // (True: somebody has signed in to another account.)
            WM_AI => if self.ais.came(w, &mut self.chosen, &mut self.bars, self.sheet.as_mut(), &self.painter)? { self.keep_mails()? },
            WM_MAIL => self.mail_came(w)?,
            WM_VAULT => self.vaults_came()?,
            lumbi::MODELS => if lumbi::thinks::came() { self.tell_sheet()? },
            WM_DEVICES => if self.devices.came(w, &mut self.chosen, &mut self.bars, &self.painter)? { self.tell_sheet()? },
            WM_TALK => self.talks_show()?,
            WM_PLAY_TALK if w > 0 => self.talks.play(w, &self.chosen, &mut room!(self), &mut self.pins)?,
            WM_PLAY_TALK => self.talks_show()?,
            WM_PASTED => {
                if let Some(open) = &mut self.sheet {
                    open.pasted(&self.painter, &self.chosen)?;
                }
            }
            WM_LEVELS => {
                // (One posted before they were told to lie down is late.)
                let steps = levels::take();
                if self.listening {
                    self.sound.play(&steps, levels::STEP)?;
                }
                return Ok(Left::Nothing); // (fifteen times a second)
            }
            WM_SOUNDS => {
                self.cards.came(&mut self.bars, &self.painter)?;
                if let Some((app, volume)) = self.turned.came() {
                    self.mind.state.app_changed(app, volume, Instant::now());
                    self.speak()?;
                }
                if mixer::came(self.bars.iter().chain(self.mind.float.bar())) {
                    self.tune()?;
                    if player::SHOWS.load(Relaxed) {
                        self.speak()?;
                    }
                }
            }
            WM_QUICK => if self.bars.iter().any(tuned_to) { self.tuning.changed() },
            WM_QUICK_READ => self.tuned_came(l)?,
            WM_PICKED => {
                if let Some(says) = quick::picked() {
                    self.mind.state.note(says, Instant::now());
                    self.speak()?;
                }
            }
            WM_KEYBOARD => if let Some((h, _)) = self.opened { keyboard(h) },
            WM_START if w == 0 => self.start_key()?,
            WM_VOLUME_KEY => self.volume_key(w as isize)?,
            WM_NOTES_KEY => self.notes_key(w)?,
            WM_START_READ => self.start_read()?,
            WM_START_SIDE => {
                if let Some(bar) = self.bars.iter_mut().find(|b| b.starting()) {
                    bar.start_side(&self.painter, &mut self.start)?;
                }
            }
            WM_START_ICON => {
                match self.bars.iter_mut().find(|b| b.starting()) {
                    Some(bar) => bar.start_icons(&self.painter, &mut self.start)?,
                    None => self.start.rest(),
                }
            }
            WM_REPLY => {
                for word in reply::words() {
                    if let Some(bar) = self.bars.iter_mut().find(|b| b.answering()) {
                        bar.answer_told(&self.painter, &word)?;
                    } else if let (reply::Word::Pasted(text), Some(bar)) = (&word, self.bars.iter_mut().find(|b| b.naming())) {
                        bar.name_typed(text.encode_utf16())?;
                    }
                }
            }
            WM_PAD => {
                for said in pad::said() {
                    if let Some(bar) = self.bars.iter_mut().find(|b| b.calculating()) {
                        bar.calc_said(&self.painter, &said)?;
                    } else if let Some(bar) = self.bars.iter_mut().find(|b| b.noting()) {
                        bar.notes_said(&self.painter, &said)?;
                    }
                }
                if desk::went() {
                    self.bars.iter_mut().try_for_each(|bar| bar.notes_again(&self.painter))?;
                }
            }
            WM_DROP => self.dropped.come(&mut hand_room!(self))?,
            WM_KEY => self.number_pressed(w)?,
            WM_HOTKEY if w == cards::SPACE as usize => self.cards.space(&mut self.bars, &self.painter)?,
            WM_HOTKEY => {
                if let Some(tile) = shortcuts::tile(w) {
                    self.shortcuts.press(tile, &mut self.tuning);
                } else {
                    self.pull.escape();
                    hand::escape(&self.bars);
                }
            }
            WM_UPDATE => {
                match w {
                    update::RESTART if self.args.trial => eprintln!("would restart"),
                    update::RESTART => if update::again(&self.args.data) { leave() },
                    what => if self.updater.heard(what, &self.chosen, &mut self.pins) { leave() },
                }
                self.tell_sheet()?;
                self.tune()?;
            }
            WM_VIEW => {
                if let Some(asked) = w.checked_sub(1).and_then(lumbak_core::switch::Ask::of) {
                    self.view.ask(asked, &mut room!(self))?;
                    return Ok(Left::Nothing);
                }
                if !self.view.shows() {
                    self.all_away()?;
                }
                let now = || wins::list_windows(&mut self.apps.keys).windows;
                self.view.turn(now, &mut room!(self))?;
            }
            WM_CHARMS => {
                if !self.charms.shows() {
                    self.all_away()?;
                }
                self.charms.turn(own_start(&self.chosen), &mut room!(self))?;
            }
            WM_SWITCH => {
                if let Some(ask) = lumbak_core::switch::Ask::of(w) {
                    let now = || wins::list_windows(&mut self.apps.keys).windows;
                    self.switcher.ask(ask, &self.chosen, now, &mut room!(self))?;
                }
            }
            WM_STATUS => self.system.changed(),
            WM_NOTES => self.noted.changed(),
            WM_MEDIA => self.playing.changed(),
            WM_NOTES_READ => self.notes_came(true)?,
            WM_MAIL_NEWS => if self.mind.held.is_some() { self.notes_came(false)? },
            WM_LYRICS => self.speak()?,
            WM_MEDIA_READ => {
                self.playing.came();
                if self.mind.hears() {
                    self.bars.iter_mut().for_each(Bar::stale); // the picture may be another, or have come late
                    self.speak()?;
                }
            }
            WM_STATUS_READ => {
                self.status_came()?;
                self.sign()?;
            }
            WM_TRAY => {
                self.talks.tray(&self.bars)?;
                if calls::tray() {
                    post(WM_CALLS);
                }
                self.sign()?;
            }
            WM_RESUME => {
                self.again.came(&mut self.mind.state, &mut self.apps);
                self.speak()?;
            }
            // (Over an administrator's window it is the helper that hears it.)
            lumbak_platform::admin::WM_KEY => if let Some(action) = lumbak_core::admin::heard(w) { key_pressed(action) },
            WM_ADMIN => {
                self.administrators.heard(&self.chosen, &mut self.pins, &mut self.mind.state);
                self.speak()?;
                self.tell_sheet()?;
            }
            WM_COPIED => {
                self.bars.iter_mut().for_each(|bar| bar.copied(l as u32));
                self.mind.state.copied(l as u32, Instant::now());
                self.speak()?;
            }
            WM_CALLS => self.calls_said()?,
            WM_WINS => self.windows_changed()?,
            WM_OWN_ICONS => self.own_icons_changed()?,
            WM_BAR_PINS => self.bar_pins_came()?,
            WM_CARRY => self.carry_came()?,
            WM_BIN => self.icons.again(|key| lumbak_core::offers::is_bin(&key.0), icons_came),
            WM_SHEET_ICONS => {
                if let Some(open) = &mut self.sheet {
                    open.icons_came(&self.painter, &self.chosen)?;
                }
            }
            WM_ICONS => if self.icons.arrived() { self.icons_arrived()? },
            _ => {}
        }
        Ok(Left::All)
    }

    /// Whose timer it is that rang. (Others of the thread have theirs: `wins` waits for a burst of changes to calm down with one.)
    fn timer(&mut self, id: usize) -> Result<()> {
        let is = |timer: usize| timer == id && id != 0;
        if is(self.settling) {
            self.monitors_settled()?;
        } else if is(self.hiding.0) {
            // A bar has waited to go or to come: is it still so?
            stop_timer(id);
            self.hiding = (0, None);
            self.bars.iter_mut().chain(self.mind.free_mut()).for_each(Bar::check);
        } else if is(self.clicks.waits) {
            self.clicks.lapse(&mut self.bars, &mut self.opened)?;
        } else if is(bar::TIDY.load(Relaxed)) {
            // What left the bars has faded by now.
            stop_timer(bar::TIDY.swap(0, Relaxed));
            self.bars.iter_mut().chain(self.mind.free_mut()).for_each(Bar::tidy);
            self.sheet.iter_mut().for_each(Sheet::tidy);
            self.welcome.iter_mut().for_each(Welcome::tidy);
            self.latest.iter_mut().for_each(Latest::tidy);
            if !self.bars.iter().any(Bar::starting) {
                self.start.rest();
            }
            self.resting = unsafe { SetTimer(None, self.resting, RESTS, None) };
        } else if is(self.resting) {
            self.rests();
        } else if is(self.minute) {
            self.minute()?;
        } else if desk::ticks(id) {
            self.bars.iter_mut().try_for_each(|bar| bar.notes_again(&self.painter))?;
        } else if self.cards.rests(id) {
            self.bars.iter_mut().try_for_each(Bar::rest_controls)?;
        } else if self.turned.rests(id) {
        } else if let Some(bar) = self.bars.iter_mut().chain(self.mind.free_mut()).find(|bar| bar.ticks(id)) {
            bar.tick(&self.painter)?; // the calendar that is open there, each second
        } else if let Some(open) = self.sheet.as_mut().filter(|s| s.ticks(id)) {
            open.tick(&self.painter)?; // the page of what is used, while it shows
        } else if let Some(open) = self.scene.as_mut().filter(|s| s.ticks(id)) {
            open.tick(&self.painter)?; // the next beat of the film
        } else if let Some(open) = self.latest.as_mut().filter(|s| s.ticks(id)) {
            open.tick(&self.painter)?; // the next of what is new
        } else if is(self.peeks.waiting) {
            self.stayed()?;
        } else if is(self.peeks.gazing) {
            // It has rested on a live picture: that window, whole.
            stop_timer(id);
            self.peeks.gazing = 0;
            gaze(&mut self.bars, &self.engine, &self.painter, self.peeks.gazed)?;
        } else if is(self.mind.passing) {
            // What the pill said has passed: it says what comes next.
            self.again.look(&mut self.mind.state, &mut self.apps);
            self.speak()?;
        } else if self.vaults.rings(id) {
            self.vaults_came()?;
        } else if self.vault_seen.ticks(id) {
            // (Seen to at the end of this turn.)
        } else if is(self.talks.timer) {
            self.talks_show()?;
        } else if is(self.dropped.timer) {
            self.dropped.bring(&mut hand_room!(self))?;
        } else if is(self.view.timer) {
            self.view.tick(&mut room!(self))?;
        } else if is(self.charms.timer) {
            self.charms.end(&mut room!(self))?;
        } else if is(self.switcher.timer) {
            self.switcher.tick(&mut room!(self))?;
            // Docked, it is in the place of what was out of its bar: no name or picture comes over it, and a panel
            // that had the keyboard gives it back.
            // ponytail: an Alt whose release nobody heard then puts it away, in place of going to the one chosen.
            if let Some(i) = self.bars.iter().position(Bar::docked) {
                let h = self.bars[i].screen.input();
                self.nothing_over(i)?;
                if self.opened.is_some_and(|(of, _)| of == h) {
                    self.start_away(i, true)?;
                }
            }
        } else if is(self.peeks.posing) {
            stop_timer(id);
            self.peeks.posing = 0;
            self.bars.iter().for_each(Bar::peek_again);
        }
        Ok(())
    }

    /// Nothing has left the bars for a while: what it needed is given back to Windows. With something still open, it is when that leaves.
    fn rests(&mut self) {
        stop_timer(self.resting);
        self.resting = 0;
        if self.opened.is_none() && !self.view.shows() && !self.charms.shows() && self.sheet.is_none() && self.welcome.is_none() && self.scene.is_none() && self.latest.is_none() {
            let (begun, was) = (Instant::now(), self.args.timing.then(lumbak_platform::memory::heaps_have));
            self.painter.rest();
            let painted = begun.elapsed();
            lumbak_platform::memory::give_back();
            if self.chosen.light_motion {
                lumbak_platform::memory::rest();
            }
            if let Some(was) = was {
                eprintln!("rest: heaps {was:.1?} MB used and given, then {:.1?}, in {:.1} and {:.1} ms", lumbak_platform::memory::heaps_have(), painted.as_secs_f64() * 1e3, (begun.elapsed() - painted).as_secs_f64() * 1e3);
            }
        }
    }

    /// The vaults have something new.
    fn vaults_came(&mut self) -> Result<()> {
        self.vaults.came();
        self.bars.iter_mut().chain(self.mind.pinned.bar_mut()).for_each(|bar| bar.vaults(&*self.vaults));
        self.tune()?;
        pinned::tell(&mut pinned_room!(self))?;
        Ok(())
    }

    /// The call going on, as Windows says it is.
    pub fn talks_show(&mut self) -> Result<()> {
        self.talks.show(&self.chosen, &mut room!(self), &mut self.pins, self.keep.as_deref())
    }

    /// The signs of the bars: the tray's icons, and the network, the sound and the battery.
    pub fn sign(&mut self) -> Result<()> {
        self.tray_keys = signs::sign(&mut self.bars, &self.painter, &SYSTEM.lock().unwrap().0, &mut self.pins)?;
        Ok(())
    }
}
