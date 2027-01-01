//! The Start menu: opened, what is asked of it done, and what is pinned in it kept.
use crate::*;

/// The keys the bar wants for itself, with these options.
pub fn wants(chosen: &Settings) -> Wants {
    Wants { start: own_start(chosen) && (chosen.start_key || is_flat(chosen)), numbers: true, notes: true, quick: true, view: lumbak_core::mac::keyed(chosen).win_tab == settings::WinTab::Lumbak, charms: chosen.charms, tabs: false }
}

/// Whether Start is ours, whatever opens it.
pub fn own_start(chosen: &Settings) -> bool {
    chosen.start_menu != settings::StartMenu::Windows || is_flat(chosen)
}

/// The bars have these options from now on, and the Start menu that is open on one with them.
pub fn give(bars: &mut [Bar], painter: &Painter, start: &mut Start, chosen: &Settings) -> Result<()> {
    start.look_in(&chosen.search);
    bars.iter_mut().try_for_each(|bar| bar.set(chosen).and_then(|_| bar.start_follow(painter, start)))
}

pub fn take_keys(wants: Wants) {
    if let Err(e) = keys::start(wants, key_pressed) {
        eprintln!("lumbak: the keys stay with Windows: {e}");
    }
    lumbak_platform::admin::keys(wants);
}

/// The pill grows into its panel, and the Start menu comes in it if they are one thing.
pub fn home(bar: &mut Bar, engine: &Engine, painter: &Painter, start: &mut Start, pins: &State, mind: &mut Mind, icons: &mut Icons) -> Result<()> {
    mind.month = None;
    start.on_bar(pins);
    bar.start_room(start, &pins.start_buttons());
    mind.home(|home| bar.head(painter, home, icons))?;
    bar.open(Some(Panel::Home))?;
    if bar.start_in_pill() { bar.start(engine, painter, start, &pins.start_buttons()) } else { Ok(()) }
}

/// The Start menu opens on that bar, of the kind the user chose, once `start_asked` says so.
pub fn start_menu(bar: &mut Bar, engine: &Engine, painter: &Painter, start: &mut Start, pins: &State, mind: &mut Mind, icons: &mut Icons) -> Result<()> {
    start.on_bar(pins);
    if bar.start_in_pill() { home(bar, engine, painter, start, pins, mind, icons) } else { bar.start(engine, painter, start, &pins.start_buttons()) }
}

impl App {
    /// The bars have the options as they are now, and the Start menu that is open on one with them.
    pub fn give(&mut self) -> Result<()> {
        give(&mut self.bars, &self.painter, &mut self.start, &self.chosen)
    }

    /// The Start menu has other pins: the one that is open, if one is, shows them. Whether that is in the main pill.
    pub fn start_has(&mut self) -> Result<bool> {
        let Some(bar) = self.bars.iter_mut().find(|b| b.starting()) else { return Ok(false) };
        self.start.on_bar(&self.pins);
        bar.start_pinned(&self.painter, &mut self.start, &self.pins.start_buttons())?;
        Ok(bar.start_in_pill())
    }

    /// Something of the Start menu is pinned, unpinned or taken off a list, and that is kept (in a trial, only in a folder of its
    /// own); and the menu shows it. As [`start_has`], whether that is in the main pill.
    pub fn start_keep(&mut self, what: Do, key: &str) -> Result<bool> {
        if let Do::Open | Do::Rename = what {
            self.start.turn(key, what == Do::Rename); // (a folder of its pins)
            return self.start_has();
        }
        if what == Do::Unlist {
            self.start.unlist(key, self.keep.is_some());
        } else {
            bar::start_keeps(what, key, &mut self.pins);
            self.save_pins();
            wins_changed(); // the bar shows its own
        }
        if self.args.trial {
            eprintln!("would do: {what:?} {}{}", if bar::start_file(key).is_some() { "a file" } else { key }, if self.keep.is_some() { ", kept in the trial's folder" } else { "" });
        }
        self.start_has()
    }

    /// The button came up on bar `i`. If a pin of its Start menu was dragged, they are kept in that order, and in those folders, as
    /// [`start_keep`] does. Whether one was: then this was no click.
    pub fn start_ordered(&mut self, i: usize) -> Result<bool> {
        let Some(own) = self.bars[i].drop_pin(&self.painter, &mut self.start)? else { return Ok(false) };
        lumbak_core::state::on_start(&mut self.pins, |now| (now.pins, now.folders) = (own.pins, own.folders));
        self.pins.tile_sizes = own.tile_sizes;
        self.start.on_bar(&self.pins);
        keep_seen(&self.pins, self.keep.as_deref());
        Ok(true)
    }

    /// The Start menu opens on that bar, of the kind the user chose, once `start_asked` says so.
    pub fn start_menu(&mut self, i: usize) -> Result<()> {
        start_menu(&mut self.bars[i], &self.engine, &self.painter, &mut self.start, &self.pins, &mut self.mind, &mut self.icons)
    }

    /// The Start menu was asked for on bar `i`: whatever is out on any goes, for it to open (true); or, open there
    /// already, it goes itself. (`WM_KEYBOARD` gives it the keyboard.)
    pub fn start_asked(&mut self, i: usize) -> Result<bool> {
        if self.bars[i].starting() {
            return self.start_away(i, true).map(|_| false);
        }
        self.clear(i)?;
        Ok(true)
    }

    /// What the Start menu on bar `i` asked for, done; or only said, in a trial. It goes with any of it.
    pub fn start_does(&mut self, i: usize, ask: Ask) -> Result<()> {
        match &ask {
            Ask::Close | Ask::Keep(..) => {} // (that one, `start_keep`)
            Ask::Start(key) if self.start.leads(key, self.bars[i].screen.rect) => {} // (see where `led` is asked)
            Ask::File(_) if self.args.trial => eprintln!("would open a file"), // (which one is nobody's business)
            Ask::With(what, _) if self.args.trial => eprintln!("would do with a file: {what:?}"),
            _ if self.args.trial => eprintln!("would do: {ask:?}"),
            Ask::Start(key) => self.start.start(key, self.bars[i].start_text()),
            // The only place where anything is asked for as administrator: from the user's own key or click, and Windows asks
            // them. (Not written down as started: they may say no, and nobody tells us.)
            Ask::Elevate(key) => programs::elevate(key, self.bars[i].screen.input().0 as isize),
            Ask::Place(key) => programs::show_place(key),
            Ask::Details(key) => programs::details_of(key),
            Ask::Empty => programs::empty_bin(self.bars[i].screen.input().0 as isize),
            Ask::Account => wins::launch("ms-settings:yourinfo"),
            Ask::Open(what) => wins::launch(what),
            Ask::File(path) => recent::open(path),
            Ask::With(what, path) => match what {
                Do::Elevate => programs::elevate(path, self.bars[i].screen.input().0 as isize),
                Do::With => programs::open_with(path),
                Do::Place => programs::show_file(path),
                Do::Details => programs::details(path),
                // (Nothing opens: whoever copies one may want another, so the menu stays as it is.)
                Do::Copy | Do::CopyPath => {
                    let (whole, path) = (*what == Do::Copy, path.clone());
                    lumbak_core::aside::spawn(move || if whole { clipboard::copy_file(&path) } else { clipboard::copy(&format!("\"{path}\"")) });
                }
                _ => {}
            },
            Ask::Power(action) => {
                let action = *action;
                lumbak_core::aside::spawn(move || power::run(action));
            }
        }
        if let Ask::With(Do::Copy | Do::CopyPath, _) = ask {
            return Ok(());
        }
        // What starts comes to the front by itself, which Windows allows it while we are there: the window
        // that was in front is not brought back before it.
        self.start_away(i, !matches!(ask, Ask::Start(_) | Ask::Elevate(_) | Ask::Place(_) | Ask::Details(_) | Ask::Empty | Ask::Account | Ask::Open(_) | Ask::File(_) | Ask::With(..)))
    }

    /// The Windows key, alone.
    pub fn start_key(&mut self) -> Result<()> {
        // On the monitor the pointer is on, or away from wherever it is open.
        let mut at = POINT::default();
        unsafe { _ = GetCursorPos(&mut at) };
        let on = |r: RECT| at.x >= r.left && at.x < r.right && at.y >= r.top && at.y < r.bottom;
        let i = self.bars.iter().position(Bar::starting).unwrap_or_else(|| bar::with_apps(&self.bars, |b| on(b.screen.rect)));
        self.dismiss()?;
        if !self.bars.is_empty() {
            let i = if self.bars[i].start_in_pill() { hooks::of(&self.bars, i, Part::Pill) } else { i };
            // It opens where the name and the pictures of an app are.
            self.ask(None, self.bars[i].screen.input(), None);
            self.rest(None)?;
            self.unpeek(i)?;
            if self.start_asked(i)? {
                // (Before it is painted: what is typed meanwhile waits for it, and not in the window that was in front.)
                keyboard(self.bars[i].screen.input());
                keys::type_first();
                self.start_menu(i)?;
            }
            post(WM_KEYBOARD);
        }
        Ok(())
    }

    /// What it finds has been read.
    pub fn start_read(&mut self) -> Result<()> {
        let other = self.start.came();
        if let Some(theirs) = self.start.windows_came().filter(|_| self.chosen.start_windows)
            && self.pins.windows_has(theirs)
        {
            self.save_pins();
            if self.start_has()? {
                self.speak()?;
            }
        }
        if let Some(i) = self.bars.iter().position(Bar::starting)
            && let Some(ask) = self.bars[i].start_read(&self.painter, &mut self.start, other)?
        {
            self.start_does(i, ask)?;
        }
        Ok(())
    }

    /// What is chosen in it is as a click there: done, or only kept.
    pub fn start_took(&mut self, i: usize, ask: Ask) -> Result<()> {
        let Ask::Keep(what, key) = ask else { return self.start_does(i, ask) };
        if self.start_keep(what, &key)? {
            self.speak()?; // (its panel may be of another height)
        }
        Ok(())
    }
}
