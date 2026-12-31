//! What the quick settings show besides what is read all the time, and what is done to the volume and to the screens from there.
use crate::*;

pub static TUNED: Mutex<Option<Tuned>> = Mutex::new(None);

/// What the quick settings show besides the sound's volume. Read when the panel opens, and again
/// if Windows says that something of it changed while it is open.
#[derive(Clone, Default)]
pub struct Tuned {
    pub outputs: Vec<outputs::Output>,
    /// Only those whose brightness can be set.
    pub screens: Vec<brightness::Screen>,
    pub radios: radios::Radios,
    /// The names of the Bluetooth devices connected.
    pub devices: Vec<String>,
    /// Do not disturb; none if Windows doesn't say.
    pub quiet: Option<bool>,
    /// Dark mode and the power mode, none if Windows doesn't say; and whether lumbak keeps the PC awake.
    pub dark: Option<bool>,
    pub mode: Option<lumbak_core::quick::Mode>,
    pub awake: bool,
    /// It has been read at all.
    pub read: bool,
}

pub fn read_tuned() {
    lumbak_core::aside::spawn(|| {
        static WATCH: Once = Once::new();
        WATCH.call_once(|| {
            _ = outputs::watch(|| post(WM_QUICK));
            _ = radios::watch(|| post(WM_QUICK));
            _ = switches::watch(|| post(WM_QUICK));
        });
        let screens = brightness::list().into_iter().filter(|s| s.percent.is_some()).collect();
        *TUNED.lock().unwrap() = Some(Tuned { outputs: outputs::list(), screens, radios: radios::now(), devices: radios::connected(), quiet: notes::quieted(), dark: switches::dark(), mode: switches::mode(), awake: switches::awake(), read: true });
        post(WM_QUICK_READ);
    });
}

/// Whether that bar has a panel open that shows any of the quick settings.
pub fn tuned_to(bar: &Bar) -> bool {
    matches!(bar.opened(), Some(Panel::Quick | Panel::Volume | Panel::Notes | Panel::Network | Panel::Power))
}

/// Every open quick settings panel shows these.
pub fn tune(bars: &mut [Bar], painter: &Painter, heard: Option<status::Sound>, tuned: &Tuned, leaving: bool) -> Result<()> {
    bars.iter_mut().filter(|b| tuned_to(b)).try_for_each(|bar| tune_one(bar, painter, heard, tuned, leaving))
}

/// That bar's quick settings, open or about to be, show these.
pub fn tune_one(bar: &mut Bar, painter: &Painter, heard: Option<status::Sound>, tuned: &Tuned, leaving: bool) -> Result<()> {
    let outputs: Vec<(&str, &str, bool)> = tuned.outputs.iter().map(|o| (&o.id[..], &o.name[..], o.is_default)).collect();
    let screens: Vec<(&str, &str, u8)> = tuned.screens.iter().filter_map(|s| Some((&s.id[..], &s.name[..], s.percent?))).collect();
    let (network, battery) = lumbak_core::held(&quick::AROUND).clone();
    let apps = mixer::playing();
    let quick = Quick {
        apps: apps.as_deref(),
        sound: heard.map(|s| (status::sound_glyph(&s), (s.volume * 100.0).round() as u8)),
        outputs: &outputs,
        screens: &screens,
        state: quick::state(tuned, heard.is_some()),
        network: &network,
        devices: &tuned.devices,
        battery,
        known: tuned.read,
        leaving,
    };
    match bar.opened() {
        Some(Panel::Volume) => bar.volume(painter, &quick),
        Some(Panel::Notes) => bar.actions(painter, &quick),
        Some(panel @ (Panel::Network | Panel::Power)) => bar.rows7(painter, panel, &quick),
        _ => bar.quick(painter, &quick),
    }
}

/// That bar opens its quick settings, on this month if they have one under them.
pub fn open_quick(bar: &mut Bar, painter: &Painter, mind: &mut Mind, heard: Option<status::Sound>, tuned: &Tuned) -> Result<()> {
    mind.month = None;
    mind.home(|home| bar.days(home))?;
    tune_one(bar, painter, heard, tuned, false)?;
    bar.open(Some(Panel::Quick))
}

/// Tell Windows the volume, off the loop (its sound service may take its time). While one is being
/// told, only the newest waits: a slider dragged or a wheel spun never ends on an old value.
pub fn volume(to: f32) {
    // (Whether a thread is telling, and the newest not yet told.)
    static NEXT: Mutex<(bool, Option<f32>)> = Mutex::new((false, None));
    if TRIAL.load(Relaxed) {
        return eprintln!("would set the volume to {to:.2}");
    }
    let mut next = NEXT.lock().unwrap();
    next.1 = Some(to);
    if !std::mem::replace(&mut next.0, true) {
        lumbak_core::aside::spawn(|| {
            loop {
                let newest = {
                    let mut next = NEXT.lock().unwrap();
                    next.0 = next.1.is_some();
                    next.1.take()
                };
                match newest {
                    Some(volume) => status::set_volume(volume),
                    None => break,
                }
            }
        });
    }
}

impl App {
    /// Every open quick settings panel shows how things are.
    pub fn tune(&mut self) -> Result<()> {
        tune(&mut self.bars, &self.painter, self.heard, &self.tuned, self.leaving)
    }

    pub fn tune_one(&mut self, i: usize) -> Result<()> {
        tune_one(&mut self.bars[i], &self.painter, self.heard, &self.tuned, self.leaving)
    }

    /// See the function of that name.
    pub fn open_quick(&mut self, i: usize) -> Result<()> {
        open_quick(&mut self.bars[i], &self.painter, &mut self.mind, self.heard, &self.tuned)
    }

    /// What the quick settings show has been read. (With a number, in a trial, it is a step of what is made up.)
    pub fn tuned_came(&mut self, step: isize) -> Result<()> {
        self.tuning.came();
        if self.args.plays().made_up && step > 0 && !self.bars.is_empty() {
            self.play_quick(step as usize)?;
            self.tell_sheet()?;
        } else {
            self.tuned = TUNED.lock().unwrap().clone().unwrap_or_default();
        }
        if !self.tuning.reading {
            self.shortcuts.read();
        }
        self.tune()
    }

    /// A step of the made-up quick settings, on the first bar.
    pub fn play_quick(&mut self, step: usize) -> Result<()> {
        let Some(bar) = self.bars.first_mut() else { return Ok(()) };
        quick::play(step, quick::Stage { bar, tuned: &mut self.tuned, leaving: &mut self.leaving, chosen: &mut self.chosen })
    }

    /// A slider of the quick settings moved to `part` of its length.
    pub fn slide(&mut self, spot: Spot, part: f32) {
        match spot {
            Spot::Volume => {
                if let Some(sound) = &mut self.heard {
                    sound.volume = part;
                    volume(part);
                }
            }
            Spot::App(id) => mixer::loud(id, part),
            Spot::Bright(n) => {
                if let Some(screen) = self.tuned.screens.get_mut(n) {
                    let percent = (part * 100.0).round() as u8;
                    screen.percent = Some(percent);
                    if !TRIAL.load(Relaxed) {
                        brightness::set(&screen.id, percent); // (returns at once, and keeps only the newest)
                    }
                }
            }
            _ => {}
        }
    }

    /// The panel of the quick settings is of another look, or as dark as that; written down once it is `kept`.
    pub fn dress(&mut self, spot: Spot, part: f32, kept: bool) -> Result<()> {
        quick::dress(spot, part, &mut self.chosen, &mut self.bars, self.sheet.as_mut(), &self.painter, self.keep.as_deref().filter(|_| kept))
    }

    /// One of the volume's keys: that many steps up, or 0 to mute.
    pub fn volume_key(&mut self, steps: isize) -> Result<()> {
        // What Windows does with it: a step is 2 %, and it is heard again. (Mute alone is heard of when it is done.)
        let steps = steps as f32;
        let was_muted = self.heard.is_some_and(|s| s.muted);
        if let (Some(s), true) = (self.heard, steps != 0.0) {
            let to = (s.volume + steps * 0.02).clamp(0.0, 1.0);
            self.heard = Some(status::Sound { volume: to, muted: false });
            self.mind.state.volume_changed(pill::Volume { level: (to * 100.0).round() as u8, muted: false }, Instant::now());
            self.speak()?;
            self.tune()?;
            volume(to);
        }
        if steps == 0.0 || self.heard.is_some() && was_muted {
            really("mute, or not", status::toggle_mute);
        }
        Ok(())
    }

    /// The month under the quick settings folds, or unfolds, and is to be found so the next time.
    pub fn fold_month(&mut self, i: usize) {
        self.pins.calendar_folded = self.bars[i].fold_month();
        bar::joined::FOLDED.store(self.pins.calendar_folded, Relaxed);
        self.keep_folds();
    }

    pub fn keep_folds(&self) {
        write_down(self.keep.as_deref(), "what is folded wasn't saved", |dir| self.pins.save(dir));
    }

    /// The network, the sound and the battery have been read.
    pub fn status_came(&mut self) -> Result<()> {
        self.system.came();
        // The volume moved (not the first time it is read): the pill says so for a moment,
        // unless the quick settings are open, which show it themselves.
        let now = SYSTEM.lock().unwrap().1;
        let seen = self.bars.iter().any(tuned_to);
        if let (Some(_), Some(s), true) = (self.heard, now, now != self.heard && !seen) {
            self.mind.state.volume_changed(pill::Volume { level: (s.volume * 100.0).round() as u8, muted: s.muted }, Instant::now());
        }
        // While the volume's slider is held the pointer says how loud: what was read is a moment old.
        let held = self.bars.iter().any(|b| b.holds(Spot::Volume));
        let through = lumbak_core::held(&quick::AROUND).0.clone();
        self.mails.moved(through.internet.then_some(through.name));
        self.heard = match (self.heard, now) {
            (Some(shown), Some(s)) if held => Some(status::Sound { volume: shown.volume, ..s }),
            _ => now,
        };
        self.speak()?;
        self.tune()?;
        // (The words over the signs, if they are up: the wheel moves the volume under them.)
        for bar in &mut self.bars {
            if let Some(words) = bar.peeked().and_then(|p| system_says(p.0)) {
                bar.reword(&words)?;
            }
        }
        Ok(())
    }
}
