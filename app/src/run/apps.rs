//! The apps of the bar, with their windows; and what is done when those change.
use crate::*;

/// The bar's apps: the pins, open or not (one without windows isn't), and the other open ones, each
/// keeping the place it had, or last. And the window in front.
#[derive(Default)]
pub struct Apps {
    /// As the bar shows them: a folder is one, with the windows of all its apps (`lumbak_core::folders`).
    pub list: Vec<wins::Button>,
    /// Every app by itself.
    pub all: Vec<wins::Button>,
    /// Something is being dragged onto a bar: it has a place among them, as [`state::COMING`].
    pub coming: bool,
    /// Those a click has just started, until the bars show it (`bar/apps/starting.rs`).
    pub begun: Vec<String>,
    /// (While the keyboard is with one of our bars, for something open on it, the one that had it before.)
    pub front: isize,
    /// And whether it is with one of our bars now.
    pub ours_in_front: bool,
    pub keys: HashMap<isize, String>,
    /// The bars, by their windows.
    pub bars: Vec<isize>,
    /// The recycle bin is the last, pinned or not (in the look of macOS).
    pub bin: bool,
    /// With `apps_by_monitor`: the open windows, the last used first, and what each bar shows. Both empty without it.
    pub stack: Vec<isize>,
    pub each: Vec<Vec<wins::Button>>,
}

impl Apps {
    pub fn look(&mut self, pins: &State, chosen: &Settings) {
        let order = folding::unfold(self.list.iter().map(|b| &b.app));
        let mut now = wins::list_windows(&mut self.keys);
        wins::join_pins(&mut now.windows, &pins.pins, wins_changed);
        self.fronted(now.active);
        self.bin = chosen.look == settings::Look::Macos;
        if self.bin && !only_said() {
            lumbak_platform::bin::watch(|| post(WM_BIN));
        }
        self.stack = if chosen.apps_by_monitor { now.windows.iter().map(|w| w.hwnd).collect() } else { Vec::new() };
        self.place(wins::buttons(now.windows, &order), &order, pins);
    }

    /// That window is in front. What opens on a bar takes the keyboard only to know when to go: the app in front keeps its
    /// mark, or every panel would have it go out and come back.
    pub fn fronted(&mut self, window: isize) {
        self.ours_in_front = self.bars.contains(&window);
        if !self.ours_in_front {
            self.front = window;
            writing::fronted(window);
        }
    }

    /// The pins are others, or their folders: the same windows, as they say now.
    pub fn refold(&mut self, pins: &State) {
        self.reorder(&folding::unfold(self.list.iter().map(|b| &b.app)), pins);
    }

    /// The same, and they had this order before.
    pub fn reorder(&mut self, order: &[String], pins: &State) {
        let open = std::mem::take(&mut self.all).into_iter().filter(|b| !b.windows.is_empty()).collect();
        self.place(open, order, pins);
    }

    pub fn place(&mut self, mut open: Vec<wins::Button>, order: &[String], pins: &State) {
        folders::lend(&mut open);
        bar::pinned(&pins.pins);
        if self.coming {
            open.push(wins::Button { app: state::COMING.into(), windows: Vec::new(), recent: 0 });
        }
        let names: Vec<String> = open.iter().map(|b| b.app.clone()).collect();
        self.all = state::arrange(&pins.pins, &names, order)
            .into_iter()
            .map(|app| match open.iter().position(|b| wins::same_key(&b.app, &app)) {
                Some(i) => open.remove(i),
                None => wins::Button { app, windows: Vec::new(), recent: 0 },
            })
            .collect();
        bar::own_icons::seat(&self.all, &pins.folders);
        let names: Vec<String> = self.all.iter().map(|b| b.app.clone()).collect();
        let of = |app: String| {
            let mut apps = self.all.iter().filter(|b| folding::kin(&b.app, &app));
            match apps.next() {
                Some(b) if !folding::is(&app) => b.clone(),
                first => wins::Button { windows: first.into_iter().chain(apps).flat_map(|b| b.windows.iter().cloned()).collect(), app, recent: 0 },
            }
        };
        self.list = folding::fold(&names, &pins.folders).into_iter().map(of).collect();
        self.share(pins);
        overflow::fill(self);
        trial::calls::fill(self);
        if self.each.is_empty() {
            self.split();
        }
    }

    /// Each bar has what is on its monitor, if that is the option and there is more than one. (Windows is asked for the
    /// monitors every time: their numbers don't outlive a change of them.) A folder is on every bar, with all it has.
    pub fn share(&mut self, pins: &State) {
        if self.bin {
            let own = self.list.iter().position(|b| lumbak_core::offers::is_bin(&b.app)).map(|at| self.list.remove(at));
            self.list.push(own.unwrap_or(wins::Button { app: lumbak_platform::bin::KEY.into(), windows: Vec::new(), recent: 0 }));
        }
        self.by_monitor(pins);
        self.split();
    }

    /// And in a look with a button for each window, its windows apart (`bar/looks/titles.rs`).
    pub fn split(&mut self) {
        let split: Vec<_> = self.bars.iter().enumerate().map(|(i, bar)| bar::titles::split(*bar, self.on(i))).collect();
        if split.iter().any(Option::is_some) {
            self.each = split.into_iter().enumerate().map(|(i, own)| own.unwrap_or_else(|| self.on(i).to_vec())).collect();
        }
    }

    pub fn by_monitor(&mut self, pins: &State) {
        self.each.clear();
        if self.stack.is_empty() {
            return;
        }
        let monitors = trial::windows::with_made_up(self.bars.iter().map(|b| wins::monitor(*b)).collect());
        if monitors.len() < 2 {
            return;
        }
        let places: Vec<(isize, isize)> = self.stack.iter().map(|w| (*w, trial::windows::monitor(*w))).collect();
        let on = |b: &wins::Button, monitor| {
            if folding::is(&b.app) {
                return Some(b.clone());
            }
            let all: Vec<isize> = b.windows.iter().map(|w| w.hwnd).collect();
            let kept = state::is_pinned(pins, &b.app) || b.app == state::COMING || lumbak_core::offers::is_bin(&b.app);
            let (here, recent) = lumbak_core::wins::there(&all, b.recent, kept, &places, monitor)?;
            Some(wins::Button { app: b.app.clone(), windows: b.windows.iter().filter(|w| here.contains(&w.hwnd)).cloned().collect(), recent })
        };
        self.each = monitors.into_iter().map(|m| self.list.iter().filter_map(|b| on(b, m)).collect()).collect();
    }

    /// What bar `i` shows.
    pub fn on(&self, i: usize) -> &[wins::Button] {
        self.each.get(i).unwrap_or(&self.list)
    }

    /// The app, or the folder, that is under the pointer at that place of `bar`, which is bar `i`: there, or in its open
    /// folder. What it is called and its windows come from here for both. (Not with one of the folder's in the hand.)
    pub fn under(&self, bar: &Bar, i: usize, at: Hit) -> Option<&wins::Button> {
        match at {
            Hit::App(n) => self.on(i).get(n),
            Hit::Inside(n) if !bar.folder_pulls() => bar.folder_app(n).and_then(|key| self.all.iter().find(|b| wins::same_key(&b.app, key))),
            _ => None,
        }
    }

    /// The bar that Win and a number are for: they are all the same, or it is the one the pointer's monitor has.
    pub fn pointed(&self) -> usize {
        let there = || self.bars.iter().position(|b| wins::monitor(*b) == wins::monitor_pointed());
        if self.each.is_empty() { 0 } else { there().unwrap_or(0) }
    }

    /// The app in place `from` of bar `i` goes to the place `to` there, and past the same apps on the others.
    pub fn shift(&mut self, i: usize, from: usize, to: usize) {
        let shown = self.on(i);
        let at = |n: usize| shown.get(n).and_then(|app| self.list.iter().position(|b| b.app == app.app));
        if let (Some(from), Some(to)) = (at(from), at(to.min(shown.len().saturating_sub(1)))) {
            lumbak_core::order::shift(&mut self.list, from, to);
        }
    }

    /// A click on the app in place `n` of bar `i`, which is no folder.
    pub fn press(&mut self, i: usize, n: usize) {
        let Some(app) = self.on(i).get(n).filter(|b| !folding::is(&b.app)).cloned() else { return };
        // (It has no window of its own to wait for.)
        if lumbak_core::offers::is_bin(&app.app) {
            return wins::launch("shell:RecycleBinFolder");
        }
        let click = self.click(&app);
        self.go(&app.app, click);
    }

    /// The window last used of the app of that key comes to the front, if it has one open.
    pub fn bring(&mut self, app: &str) {
        if let Some(window) = self.all.iter().find(|b| wins::same_key(&b.app, app) && !b.windows.is_empty()).map(|b| b.recent) {
            self.go(app, Click::Bring(window));
        }
    }

    /// What a click on that app means: one that isn't open starts; for the rest, `lumbak_core::wins::click` says.
    pub fn click(&self, app: &wins::Button) -> Click {
        // With something of ours open, or a flyout of Windows' (this press closed it), none was in front: the app comes.
        let front = app.windows.iter().find(|w| w.hwnd == self.front && !self.ours_in_front && !w.minimized && flyouts::pressed().is_none()).map(|w| w.hwnd);
        let windows: Vec<isize> = app.windows.iter().map(|w| w.hwnd).collect();
        lumbak_core::wins::click(&windows, app.recent, front)
    }

    /// And that done, for the app of that key.
    pub fn go(&mut self, app: &str, click: Click) {
        // What is in front from now on, before Windows says it: a quick second click counts from there.
        let front = match click {
            Click::Start => {
                self.begun.push(app.to_string());
                return wins::launch(app);
            }
            Click::Bring(window) => {
                wins::activate(window);
                window
            }
            Click::Away(window) => {
                wins::minimize(window);
                0
            }
        };
        self.fronted(front);
    }

    /// Whether that one is open and all its windows are this program's: the only ones a trial touches.
    pub fn ours(&self, i: usize, n: usize) -> bool {
        self.on(i).get(n).is_some_and(|app| !app.windows.is_empty() && app.windows.iter().all(|w| wins::ours(w.hwnd)))
    }
}

impl App {
    /// The bars show what there is, each its own.
    fn show_apps(&mut self) -> Result<()> {
        for (i, bar) in self.bars.iter_mut().enumerate() {
            bar.show(&self.painter, &mut self.icons, self.apps.on(i), self.apps.front)?;
        }
        Ok(())
    }

    /// An app says something else on its button.
    pub fn calls_said(&mut self) -> Result<()> {
        calls::heard();
        self.show_apps()?;
        folders::check(&mut self.bars, &self.apps, &mut self.opened)?;
        if self.mind.own != self.mind.offers() {
            self.speak()?;
        }
        Ok(())
    }

    /// The open windows are others, or the one in front.
    pub fn windows_changed(&mut self) -> Result<()> {
        // (One may be coming back or going away, with its picture out: another once Windows' animation is over.)
        if self.bars.iter().any(|bar| bar.peeked().is_some_and(|p| !p.1.is_empty())) {
            stop_timer(self.peeks.posing);
            self.peeks.posing = ring_in(350);
        }
        let front = self.apps.front;
        calls::heard(); // (what they say is read again here too: a word of it that was lost blocks nothing)
        self.apps.look(&self.pins, &self.chosen);
        if self.apps.front != front {
            calls::look(); // (messages are read in a window that came to the front)
        }
        resume::saw(&self.apps.all);
        if self.again.look(&mut self.mind.state, &mut self.apps) | self.administrators.saw(&self.chosen, &self.pins, &mut self.mind.state) {
            self.speak()?;
        }
        self.pull.look(&mut self.bars, &self.apps.all)?;
        self.switcher.heard(&self.apps.all, &mut room!(self))?;
        self.view.heard(&self.apps.all, &mut room!(self))?;
        self.switcher.prepare(&self.chosen, &self.apps.all, &self.bars, &mut self.icons);
        for (i, bar) in self.bars.iter_mut().enumerate() {
            bar.check();
            bar.screen.keep_over();
            bar.show(&self.painter, &mut self.icons, self.apps.on(i), self.apps.front)?;
            // What is over an icon whose app is no more, or whose windows are others, goes.
            if let Some((at @ (Hit::App(_) | Hit::Inside(_)), windows)) = bar.peeked() {
                let now = self.apps.under(bar, i, at).map(|b| &b.windows[..]);
                let still = now.is_some_and(|now| windows.is_empty() || now.iter().map(|w| w.hwnd).eq(windows.iter().copied()));
                if !still {
                    // But if some only closed, the cards of the rest close in.
                    let left: Vec<isize> = windows.iter().copied().filter(|w| now.is_some_and(|now| now.iter().any(|n| n.hwnd == *w))).collect();
                    if !left.is_empty() && now.is_some_and(|now| now.len() == left.len()) {
                        bar.close_in(&left)?;
                    } else {
                        // (One more opened: they are out for all there are.)
                        let app = self.apps.under(bar, i, at).filter(|app| !windows.is_empty() && !app.windows.is_empty() && !folders::is(&app.app)).cloned();
                        let all: Vec<(isize, &str)> = app.iter().flat_map(|app| &app.windows).map(|w| (w.hwnd, &w.title[..])).collect();
                        let name = app.as_ref().map(folders::called);
                        bar.peek(&self.engine, &self.painter, name.as_ref().map(|name| (at, &name[..])), &all)?;
                    }
                    self.peeks.gone = true;
                }
            }
        }
        folders::check(&mut self.bars, &self.apps, &mut self.opened)?;
        if std::mem::take(&mut self.peeks.gone) {
            self.rest(None)?;
        }
        self.icons.fetch(icons_came);
        // Nothing tells of a program that died with its icon in the tray: this drops it.
        self.sign()?;
        // The menu of an icon in the drawer may have gone: then so does the drawer.
        if self.clicks.lingers(self.opened) {
            self.clicks.lapse(&mut self.bars, &mut self.opened)?;
        }
        Ok(())
    }

    /// The user's own icons are others.
    pub fn own_icons_changed(&mut self) -> Result<()> {
        bar::own_icons::apply(&mut self.pins, &mut self.chosen, self.keep.as_deref(), &mut self.icons, &mut self.start);
        self.give()?; // (the mark of Start's tile is the settings')
        wins_changed();
        self.tell_sheet()?;
        Ok(())
    }

    /// What is pinned to Windows' taskbar has been read.
    pub fn bar_pins_came(&mut self) -> Result<()> {
        if bar_pins::come(&mut self.pins, self.keep.as_deref()) {
            self.start_has()?;
            wins_changed(); // (which puts them on the bars)
        }
        self.tell_sheet()?;
        Ok(())
    }

    /// Icons that were asked for are here.
    pub fn icons_arrived(&mut self) -> Result<()> {
        for (i, bar) in self.bars.iter_mut().enumerate() {
            bar.freshen(&self.painter, &mut self.icons, self.apps.on(i), self.apps.front)?;
            bar.stale(); // a notification's sender may be the one that came
        }
        self.switcher.refresh(&mut room!(self))?;
        self.view.refresh(&mut room!(self))?;
        post(WM_TALK); // (or the call's)
        self.speak()?;
        Ok(())
    }

    /// Win and a number: the app in that place.
    pub fn number_pressed(&mut self, n: usize) -> Result<()> {
        let i = self.apps.pointed();
        if self.apps.on(i).get(n).is_some_and(|b| folders::is(&b.app)) {
            folders::toggle_there(&mut room!(self), i, n, &self.apps, &mut self.opened)?;
            post(WM_KEYBOARD);
        }
        self.apps.press(i, n);
        Ok(())
    }

    /// The order the bars have is kept by who has a copy of the pins: brought from elsewhere, nothing is left of the one there was.
    pub fn pins_brought(&mut self, now: &Settings) -> Result<()> {
        self.apps.reorder(&[], &self.pins);
        bar::own_icons::anew(&self.pins, now, &mut self.icons, &mut self.start);
        self.start_has().map(|_| ())
    }

    pub fn save_pins(&self) {
        write_down(self.keep.as_deref(), "the pins weren't saved", |dir| self.pins.save(dir));
    }
}
