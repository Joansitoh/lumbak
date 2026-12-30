//! The bars, one for each monitor that is to have one: made, and made again when the monitors, the look or something that failed ask for it.
use crate::*;

/// The bar is one that Windows had: flat, and with a Start menu of its own whatever that option says.
pub fn is_flat(chosen: &Settings) -> bool {
    chosen.look.flat()
}

/// What its glass is like.
pub fn look(chosen: &Settings) -> Look {
    if chosen.islands_glass == settings::Glass::Liquid { Look::Liquid } else { Look::Glass }
}

/// A bar for each monitor that is to have one, showing what there is to show. Those in `kept` whose monitor is as it was stay as
/// they are, with whatever they show, unless they were told to leave; the rest of `kept` goes.
pub fn build(engine: &Engine, painter: &Painter, sound: &Sound, lift: f32, chosen: &Settings, icons: &mut Icons, apps: &mut Apps, pins: &State, time: &str, says: &Face, cover: Option<&Arc<Icon>>, mut kept: Vec<Bar>) -> Result<Vec<Bar>> {
    let mut bars = Vec::new();
    // (What is hooked goes on as it is with its monitor. `hooks::settle` says if it is still wanted.)
    let mut tabs = kept.split_off(hooks::whole(&kept));
    // (The main monitor is the one whose corner is the desktop's.)
    let wanted = |s: &Screen| {
        let main = s.rect.left == 0 && s.rect.top == 0;
        if NOT_MAIN.load(Relaxed) { !main } else { chosen.screens == settings::Screens::All || main }
    };
    // (macOS' look has two on each: see `lumbak_core::mac`.)
    let own = lumbak_core::mac::worn(chosen);
    let mut screens: Vec<(Screen, &Settings)> = Vec::new();
    for own in &own {
        screens.extend(Screen::all(engine, Some(input))?.into_iter().filter(wanted).map(|screen| (screen, own)));
    }
    apps.bars = screens.iter().map(|(s, _)| s.input().0 as isize).collect();
    BAR.store(0, Relaxed);
    if std::mem::take(&mut apps.coming) {
        apps.refold(pins); // (the bar that something was over may go: it will be heard of again)
    }
    let places = wins::places();
    for (i, (mut screen, own)) in screens.into_iter().enumerate() {
        screen.edge = own.edge();
        screen.id = places.iter().find(|p| (p.at.left, p.at.top) == (screen.rect.left, screen.rect.top)).map(|p| p.id.clone()).unwrap_or_default();
        if let Some(n) = kept.iter().position(|b| b.screen.rect == screen.rect && b.screen.scale == screen.scale && b.mac_strip() == own.strip && b.suits(chosen)) {
            let mut bar = kept.swap_remove(n);
            bar.screen.place();
            bar.screen.id = std::mem::take(&mut screen.id);
            apps.bars[i] = bar.screen.input().0 as isize; // (the new windows go)
            apps.share(pins);
            bar.show(painter, icons, apps.on(i), apps.front)?;
            bars.push(bar);
            continue;
        }
        let mut bar = Bar::new(engine, painter, sound, screen, lift, own)?;
        bar.set(chosen)?;
        bar.born(chosen.hide_automatically, chosen.hide_only_covered);
        bar.look(look(chosen))?;
        bar.tell(time)?;
        apps.share(pins); // (it has its room by now)
        bar.show(painter, icons, apps.on(i), apps.front)?;
        bar.say(says, icons, cover)?;
        bar.drops = drops::accept(&bar.screen);
        bars.push(bar);
    }
    BAR.store(bars.first().map_or(0, |bar| bar.screen.input().0 as isize), Relaxed);
    tabs.retain(|tab| !tab.is_over() && bars.iter().any(|bar: &Bar| bar.beside_bar(tab)));
    tabs.iter().for_each(|tab| tab.screen.place());
    bars.extend(tabs);
    Ok(bars)
}

/// (With no bar no window hears of a monitor that comes: it is looked at again until there is one.)
pub fn none(bars: &[Bar]) -> usize {
    if bars.is_empty() { ring_in(2000) } else { 0 }
}

/// The main monitor, whose corner is the desktop's; or that of the first bar.
pub fn main_screen(bars: &[Bar]) -> Option<RECT> {
    bars.iter().map(|b| b.screen.rect).find(|r| r.left == 0 && r.top == 0).or(bars.first().map(|b| b.screen.rect))
}

impl App {
    fn build(&mut self, time: &str, kept: Vec<Bar>) -> Result<Vec<Bar>> {
        build(&self.engine, &self.painter, &self.sound, self.lift, &self.chosen, &mut self.icons, &mut self.apps, &self.pins, time, &pill::face(&self.mind.state, Instant::now()), self.mind.cover.as_ref(), kept)
    }

    /// The monitors are what they will be: new windows and bars for them, in place of the old.
    pub fn monitors_settled(&mut self) -> Result<()> {
        stop_timer(self.settling);
        self.settling = 0;
        self.pull.end(&mut self.bars)?;
        self.switcher.close(&mut room!(self))?;
        self.view.cut(&mut room!(self))?;
        self.charms.cut(&mut room!(self))?;
        self.stale.extend(self.bars.iter().map(|b| b.screen.input().0 as isize));
        self.icons.arrived();
        // Windows may take the painting device away with a monitor.
        let lost = self.painter.lost() || self.afresh;
        if lost {
            self.painter.renew()?;
        }
        // The bars whose monitor is as it was are not made again (the settings asked for others,
        // or a game changed the mode and put it back): what they show doesn't blink, they are as
        // out of the way as they were, and nothing maximised is resized twice for their strips.
        let kept = if lost { Vec::new() } else { std::mem::take(&mut self.bars) };
        if self.fails > 0 {
            self.fails -= 1;
            drop(kept);
            return Err(windows::Win32::Foundation::E_FAIL.into());
        }
        let time = bar_clock(&self.chosen).0;
        self.bars = self.build(&time, kept)?;
        self.ais.show(&self.chosen, &mut self.bars, &self.painter)?;
        self.devices.came(0, &mut self.chosen, &mut self.bars, &self.painter)?;
        post(WM_TALK);
        self.sign()?;
        self.speak()?; // (whether there are notifications, for a new bar's button)
        self.stale.retain(|h| !self.bars.iter().any(|b| b.screen.input().0 as isize == *h));
        self.bars.iter_mut().for_each(Bar::check);
        float::moved(lost, &mut self.mind, &mut float_room!(self))?;
        pinned::moved(lost, &mut pinned_room!(self))?;
        if self.opened.is_some_and(|(of, _)| !self.bars.iter().any(|b| b.screen.input() == of)) {
            self.opened = None;
        }
        let old = std::mem::take(&mut self.stale);
        if self.args.take {
            let strips = strips(&self.bars);
            self.explorer.ask(move || {
                old.into_iter().for_each(|h| taskbar::unreserve(HWND(h as _)));
                reserve(strips);
                taskbar::end_display_change();
            });
        }
        if let (true, Some(sheet)) = (lost, &mut self.sheet) {
            sheet.renew(&self.painter, &self.chosen)?;
        }
        if let (true, Some(open)) = (lost, &mut self.welcome) {
            open.renew(&self.painter, &self.chosen)?;
        }
        if let (true, Some(open)) = (lost, &mut self.scene) {
            open.renew(&self.painter)?;
        }
        if let (true, Some(open)) = (lost, &mut self.latest) {
            open.renew(&self.painter)?;
        }
        self.afresh = false;
        Ok(())
    }

    /// A turn failed. As a game changes the mode, Windows refuses for a while what it always does: a taskbar doesn't end for
    /// that. All is made again in a moment, and if that fails too, later each time.
    pub fn fell(&mut self, e: windows::core::Error, message: u32) -> Result<()> {
        eprintln!("lumbak: {e}, in message {message:#x} [{}]", self.bars.iter().map(Bar::doing).collect::<Vec<_>>().join("; ")); // (never what came with it: it may be a key)
        self.afresh = true;
        if self.settling == 0 {
            // (An option just chosen that makes it fail twice will go on doing so. The next one starts without it.)
            let Some(wait) = patience(&mut self.failed, Instant::now()).filter(|_| self.failed.len() < 2 || !self.proof.on()) else { return Err(e) };
            self.settling = ring_in(wait);
        }
        Ok(())
    }

    /// The monitors change. That comes in bursts, and halfway through one they are not what they will be: wait for them to stop.
    pub fn monitors_change(&mut self) {
        if self.settling == 0 {
            taskbar::begin_display_change();
        } else {
            stop_timer(self.settling);
        }
        self.settling = ring_in(250);
    }

    /// The user chose other colours in Windows.
    pub fn colours_changed(&mut self) -> Result<()> {
        let was = accent::all();
        accent::tell(&self.painter, &self.chosen, true)?;
        self.bars.iter_mut().try_for_each(Bar::recolour)?;
        // What is painted with it is painted again, each when it is told what it says.
        if accent::all() != was {
            bar::own_icons::follow(&self.chosen, true, &mut self.icons);
            self.speak()?;
            self.loads.want(&self.chosen);
            self.ais.want(&self.chosen);
            self.devices.want(&self.chosen);
            self.tune()?;
        }
        self.tell_sheet()?; // (Windows' own is among its swatches)
        if let Some(open) = &mut self.welcome {
            open.tell(&self.painter, &self.chosen)?; // (and the tour's)
        }
        // (Dark mode too, whoever changes it.)
        if self.bars.iter().any(tuned_to) {
            self.tuning.changed();
        }
        Ok(())
    }

    /// Something new came to a bar's edge, or left it: it is told all there is. (Nothing of it is painted again on those that know it.)
    pub fn hooked(&mut self) -> Result<()> {
        if !hooks::settle(&mut self.bars, (&self.engine, &self.painter, &self.sound))? {
            return Ok(());
        }
        let time = clock(self.chosen.clock_seconds, self.chosen.clock_date).0;
        self.bars.iter_mut().filter(|bar| bar.is_fresh()).try_for_each(|bar| bar.tell(&time))?;
        self.loads.came(0, &mut self.chosen, &mut self.bars, &self.painter)?;
        self.ais.show(&self.chosen, &mut self.bars, &self.painter)?;
        self.devices.came(0, &mut self.chosen, &mut self.bars, &self.painter)?;
        self.talks.show(&self.chosen, &mut room!(self), &mut self.pins, self.keep.as_deref())?;
        self.lumbi.show(&mut self.bars, &self.painter, &self.chosen)?;
        self.sign()?;
        self.speak()?;
        hooks::come(&mut self.bars)?;
        Ok(())
    }

    /// What is hooked at the edge that faces the bar's is on a bar too from now on, or no longer.
    pub fn far(&mut self, on: bool) -> Result<()> {
        self.chosen.far_bar = on;
        self.settings_turned()
    }

    /// An option was turned on the bar itself: it is written down, and the bars and the settings window have it.
    pub fn settings_turned(&mut self) -> Result<()> {
        self.save_settings();
        self.bars.iter_mut().try_for_each(|bar| bar.set(&self.chosen))?;
        self.tell_sheet()
    }
}
