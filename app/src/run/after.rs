//! The end of each turn of the loop: what is looked at again, whatever the turn was for, because who changed it has nobody to tell.
use crate::*;

/// Each bar goes out of the way or comes back, as things are now, and so does the free player; and `waiting` is the timer (0: none)
/// for the first that has to wait for it, and when it rings. The end of each turn of the loop.
pub fn settle<'a>(bars: &mut [Bar], free: impl Iterator<Item = &'a mut Bar>, waiting: &mut (usize, Option<Instant>)) -> Result<()> {
    let (now, mut due) = (Instant::now(), None::<Instant>);
    let mut one = |bar: &mut Bar| bar.settle(now).map(|its| due = [due, its].into_iter().flatten().min());
    bars.iter_mut().try_for_each(&mut one)?;
    free.into_iter().try_for_each(one)?;
    let seen = bars.iter().any(|b| !b.out()) && awake::now();
    load::seen(seen);
    devices::seen(seen);
    talk::seen(seen);
    // Windows shows its own sign of the volume on the main monitor: the pill is in its place while it is there to be seen.
    keys::volume(bars.iter().any(|b| (b.screen.rect.left, b.screen.rect.top) == (0, 0) && !b.flat() && !b.out() && b.has_here(Part::Pill)) && awake::now());
    if due != waiting.1 {
        unsafe {
            if waiting.0 != 0 {
                _ = KillTimer(None, waiting.0);
            }
            *waiting = (due.map_or(0, |at| SetTimer(None, 0, (at - now).as_millis() as u32 + 1, None)), due);
        }
    }
    Ok(())
}

impl App {
    pub fn turn_ends(&mut self) -> Result<()> {
        // The app the previews are of. (With none out, no window is looked at whole: they may have gone with a folder.)
        if self.peeks.gazed.is_some() && !self.bars.iter().any(|b| b.peeked().is_some_and(|p| !p.1.is_empty())) {
            self.rest(None)?;
        }
        let of = self.bars.iter().enumerate().find_map(|(i, b)| b.peeked().filter(|p| !p.1.is_empty()).map(|p| self.apps.under(b, i, p.0)));
        self.cards.look(&mut self.bars, &self.painter, of.flatten())?;
        mixer::look(self.bars.iter().chain(self.mind.float.bar()), &self.tuned.outputs);
        if mail_view::look(&self.bars, &mut self.mails, &mut self.mail_seen) {
            self.bars.iter_mut().for_each(|bar| bar.mail(&self.mails));
            self.tune()?;
        }
        self.mails_heard();
        pinned::settle(&mut pinned_room!(self))?;
        // (Those free on the screen are as those of a panel: what hides, locks and keeps out of the captures is the same.)
        let vault = self.vault_seen.look(&mut self.bars.iter_mut().chain(self.mind.pinned.bar_mut()).collect::<Vec<_>>(), &mut *self.vaults);
        if vault.tell {
            self.bars.iter_mut().chain(self.mind.pinned.bar_mut()).for_each(|bar| bar.vaults(&*self.vaults));
            self.tune()?;
            pinned::tell(&mut pinned_room!(self))?;
        }
        if let Some(recipe) = vault.recipe {
            self.pins.vault_make = recipe;
            keep_seen(&self.pins, self.keep.as_deref());
        }
        if let Some(code) = vault.code {
            self.mind.state.code = code;
            self.speak()?;
        }
        blocks::look(&mut self.bars, blocks::Room { painter: &self.painter, start: &mut self.start, icons: &mut self.icons, mind: &mut self.mind, loads: &mut self.loads, ais: &mut self.ais, devices: &mut self.devices, chosen: &mut self.chosen, keep: self.keep.as_deref() })?;
        sources::look(&mut self.bars, &mut self.mind);
        self.shortcuts.act(shortcuts::Room { bars: &mut self.bars, painter: &self.painter, mind: &mut self.mind, opened: &mut self.opened, heard: self.heard, tuned: &mut self.tuned, tuning: &mut self.tuning, leaving: &mut self.leaving, chosen: &self.chosen })?;
        if self.shortcuts.look(&mut self.bars, &self.chosen) {
            self.tune()?;
        }
        // (What a wide tile of the quick settings says under its name has changed.)
        for bar in self.bars.iter_mut() {
            if bar.brief_due() {
                tune_one(bar, &self.painter, self.heard, &self.tuned, self.leaving)?;
            }
        }
        // (And the rings of the notification center.)
        for bar in self.bars.iter_mut().filter_map(|bar| bar.gauges_due().then_some(bar)) {
            self.mind.home(|home| bar.aside(&self.painter, Panel::Month, home, &mut self.icons))?;
        }
        for app in self.apps.begun.drain(..) {
            self.bars.iter_mut().try_for_each(|bar| bar.begin(&self.painter, &app))?;
        }
        let now = self.card_read()?;
        self.lumbi_does()?;
        settle(&mut self.bars, self.mind.free_mut(), &mut self.hiding)?;
        self.mind.over(&self.bars);
        // (One that was read over a full-screen app goes with the bar, or gives its place to the next.)
        if let Some(id) = self.bars.iter_mut().find_map(Bar::read) {
            self.mind.state.away(id, now);
            self.mind.state.point(self.bars.iter().any(Bar::on_notice), now);
            self.speak()?;
        }
        self.mind.float.keep(&mut self.pins, self.keep.as_deref());
        self.mind.pinned.keep(&mut self.pins, self.keep.as_deref());
        // What was found in the Start menu may be of lumbak's own settings.
        if let Some((to, monitor)) = self.start.led() {
            self.open_sheet(monitor, self.tab)?;
            self.sheet.iter_mut().try_for_each(|open| open.lead(&self.painter, &self.chosen, &to))?;
        }
        self.sheet.iter_mut().for_each(Sheet::watch);
        self.welcome.iter_mut().try_for_each(|open| open.watch(&self.painter, &self.chosen))?;
        self.scene.iter_mut().try_for_each(Scene::watch)?;
        self.latest.iter_mut().try_for_each(Latest::watch)?;
        self.listens()
    }

    /// (A notification that is being read stays, and so does one that is being answered; then the keyboard goes back
    /// to who had it. And something of a bar may have opened over its card, or left it room.)
    fn card_read(&mut self) -> Result<Instant> {
        self.mind.settle_off(&self.bars, (self.args.plays().fake, self.args.trial));
        let now = Instant::now();
        self.mind.state.answering = self.bars.iter().any(Bar::answering);
        let notified = self.mind.state.notified(now).is_some();
        if self.mind.state.point(self.bars.iter().any(Bar::on_notice), now) || !all_told(&self.bars, notified) {
            self.speak()?;
        }
        if self.replying && !self.mind.state.answering {
            self.replying = false;
            if let Some(i) = self.opened.and_then(|(of, _)| self.bars.iter().position(|b| b.screen.input() == of && b.opened().is_none())) {
                self.start_away(i, true)?;
            }
        }
        Ok(now)
    }

    fn lumbi_does(&mut self) -> Result<()> {
        // (From its panel or its menu: the same option as in the settings, which show it.)
        if self.lumbi.settles(&mut self.chosen) {
            self.settings_turned()?;
        }
        self.lumbi.show(&mut self.bars, &self.painter, &self.chosen)?;
        if self.lumbi.takes_back() {
            self.take_keyboard();
        }
        if let Some(timer) = self.lumbi.run(&self.apps) {
            self.mind.state.timer = Some(timer);
            self.speak()?;
        }
        Ok(())
    }

    /// The waves move while they are there to be seen and something sounds. Asked here, as `settle`:
    /// whatever changes it has nobody to tell.
    fn listens(&mut self) -> Result<()> {
        let heard = self.args.plays().songs || !self.heard.is_some_and(|s| s.muted);
        let listen = !self.args.still && heard && awake::now() && self.bars.iter().any(Bar::sounding);
        if listen != std::mem::replace(&mut self.listening, listen) {
            levels::listen(listen.then(|| self.args.plays().waves()), || post(WM_LEVELS));
            if !listen {
                self.sound.rest()?;
            }
            if self.args.timing {
                eprintln!("waves {}: told {} times, {} paints so far", if listen { "on" } else { "off" }, levels::BEATS.load(Relaxed), PAINTS.load(Relaxed));
            }
        }
        Ok(())
    }
}
