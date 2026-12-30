//! A click on a bar: the button came up. What was in the hand is let go; what is open there hears of it first; and any other click puts that
//! away, and does what is under it.
use crate::*;

mod home;
mod quick;

impl App {
    pub fn clicked(&mut self, i: usize, h: HWND, at: (f32, f32)) -> Result<()> {
        if self.dropped_something(i)? {
            return Ok(());
        }
        let (x, y) = at;
        // (Which of the signs it was is only for their names.)
        let hit = self.bars[i].hit(x, y).map(|hit| if matches!(hit, Hit::Sign(_)) && self.bars[i].flyout_of(hit).is_none() { Hit::System } else { self.bars[i].meant(hit) });
        let hit = self.opener.click(h, (x, y), self.bars[i].screen.scale, hit, self.bars[i].opened());
        let flyout = hit.and_then(|hit| self.bars[i].flyout_of(hit));
        // (On the desktop, which this looks like, the panel would hear of it by losing the keyboard.)
        if hit.is_none() && self.bars[i].in_air(x, y) {
            if let Some(open) = self.opened.and_then(|(of, _)| self.bars.iter().position(|b| b.screen.input() == of)) {
                self.start_away(open, true)?;
            }
            return Ok(());
        }
        // A click on a live picture brings that window; any click puts them away.
        if let (Some(Hit::Peek(n)), Some((_, windows))) = (hit, self.bars[i].peeked()) {
            let window = windows[n];
            // (The folder it is of an app of goes with them, and the keyboard to the window.)
            if self.bars[i].opened() == Some(Panel::Folder) {
                self.start_away(i, false)?;
            }
            if !self.args.trial || wins::ours(window) {
                wins::activate(window);
            } else {
                eprintln!("would go to a window");
            }
        }
        // (But one on the very icon whose windows are out: the pointer is still there, and so are they.)
        let stays = self.bars[i].peeked().filter(|(on, windows)| hit == Some(*on) && !windows.is_empty()).map(|(on, _)| (on, true));
        self.ask(stays.and_then(|_| shown(&self.bars)), h, stays);
        self.rest(None)?;
        if stays.is_none() && self.bars[i].peeked().is_some() {
            self.bars[i].peek(&self.engine, &self.painter, None, &[])?;
        }
        // With Ctrl on an app: it is muted, or heard again, and the pill says so. (A flat bar has none to say it.)
        if let Some(on @ (Hit::App(_) | Hit::Inside(_))) = hit
            && is_down(0x11 /* Ctrl */)
            && !self.bars[i].flat()
            && matches!(self.bars[i].opened(), None | Some(Panel::Folder))
            && let Some(app) = self.apps.under(&self.bars[i], i, on).filter(|b| !b.windows.is_empty() && !folders::is(&b.app))
        {
            if let Some(volume) = self.turned.mute(app) {
                self.mind.state.app_changed(&app.app, volume, Instant::now());
                self.speak()?;
            }
            return Ok(());
        }
        if self.clicked_open(i, h, at, hit)? { Ok(()) } else { self.clicked_bar(i, h, at, hit, flyout) }
    }

    /// Whether something was in the hand: then the button coming up is no click.
    fn dropped_something(&mut self, i: usize) -> Result<bool> {
        self.bars[i].press(None)?;
        unsafe { _ = ReleaseCapture() };
        // A tile of the user's was only pressed, in the edit mode of the status panel: its keys.
        if let Some(tile) = self.bars[i].tile_pressed() {
            self.bars[i].keys_open(tile);
            self.tune()?;
            return Ok(true);
        }
        // A tile of the status panel was in the hand, or down there: it is no click.
        if let Some(change) = self.bars[i].tile_dropped() {
            acts::quick::edit(&change, &mut self.chosen, &mut self.bars, self.sheet.as_mut(), &self.painter, self.keep.as_deref())?;
            self.tune()?;
            return Ok(true);
        }
        // (How dark the panel is, is written down when it is let go.)
        if self.bars[i].holds(Spot::Black) {
            let is = f32::from(self.chosen.quick_black) / 100.0;
            self.dress(Spot::Black, is, true)?;
        }
        if self.start_ordered(i)? {
            return Ok(true);
        }
        // A slider was held: the button coming up is no click.
        if self.let_go(i)? {
            return Ok(true);
        }
        // Nor what is written, if it was being selected.
        if self.bars[i].notes_drop() {
            return Ok(true);
        }
        // Nor was it if a tray icon was dragged: it stays where it was let go.
        if let Some((key, dropped)) = self.bars[i].tray_up() {
            if let Some(dropped) = dropped {
                signs::moved(&mut self.pins, &self.tray_keys, &dropped, &self.args.data);
            }
            self.sign()?;
            if self.bars[i].drawer_done(&key) {
                self.start_away(i, true)?;
            } else if self.bars[i].opened() == Some(Panel::Drawer) && !self.args.trial {
                post(WM_KEYBOARD); // to know when to go: a drag that opened it left it where it was
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// In what is open: a button does its thing, and the rest of it nothing. False: it isn't of that.
    fn clicked_open(&mut self, i: usize, h: HWND, (x, y): (f32, f32), hit: Option<Hit>) -> Result<bool> {
        match hit {
            // The Start menu's tile (Windows' own is opened further down), and what is in the menu.
            Some(Hit::Start) if own_start(&self.chosen) => {
                if self.start_asked(i)? {
                    self.start_menu(i)?;
                }
                // In a turn of its own, after the compositor has heard of it.
                self.take_keyboard();
                self.clicks.dismiss();
                return Ok(true);
            }
            // The magnifier: the Dock of its monitor has the search. (In the place of the apps, if those are what is open.)
            Some(Hit::Seek) => {
                let on = bar::with_apps(&self.bars, |bar| bar.beside_bar(&self.bars[i]));
                let apps = self.bars[on].starting() && !self.bars[on].seeking();
                if self.start_asked(on)? || apps && self.start_asked(on)? {
                    self.bars[on].seeks();
                    self.start_menu(on)?;
                }
                self.take_keyboard();
                self.clicks.dismiss();
                return Ok(true);
            }
            // The tray's arrow, and what is in its drawer, which stays for a second click.
            Some(Hit::Arrow) if self.bars[i].is_menu() => {
                if self.opened.is_some() {
                    self.start_away(i, true)?;
                }
                self.bars[i].spread_tray(&self.painter)?;
                self.clicks.dismiss();
                return Ok(true);
            }
            Some(Hit::Arrow) => {
                signs::open(&mut self.bars, i, &self.engine, &self.painter, &mut self.opened)?;
                self.take_keyboard();
                self.clicks.dismiss();
                return Ok(true);
            }
            Some(Hit::Choose(on)) => {
                self.clicks.stop();
                self.bars[i].sort_icons(&self.painter, on)?;
                if !self.args.trial {
                    post(WM_KEYBOARD); // (a program clicked in it may have it)
                }
                self.clicks.dismiss();
                return Ok(true);
            }
            // (While that is chosen, on the bar too: no program hears of it.)
            Some(Hit::Tray(n) | Hit::Choice(n)) if self.bars[i].sorting() => {
                if let Some(there) = self.bars[i].to_the_other(n) {
                    signs::moved(&mut self.pins, &self.tray_keys, &there, &self.args.data);
                    self.sign()?;
                }
                return Ok(true);
            }
            // (One of the quick settings' tiles: as with its keys. Again, and what it opened goes.)
            Some(Hit::Tray(n)) if let Some(tile) = signs::tile(&self.tray_keys, n) => {
                self.clicks.dismiss();
                self.shortcuts.press(tile, &mut self.tuning);
                return Ok(true);
            }
            Some(Hit::Tray(n)) if self.bars[i].in_drawer(n) => {
                self.clicks.click(&self.bars[i], &self.tray_keys, n, false, self.args.trial);
                return Ok(true);
            }
            // The windows that are in one button: which. Again, and it goes.
            Some(at @ Hit::App(n)) if self.bars[i].together(n) && let Some(app) = self.apps.on(i).get(n) => {
                if std::mem::take(&mut self.shut) {
                    return Ok(true);
                }
                self.bars[i].menu(&self.engine, &self.painter, (x, y), Some(&About { on: at, name: "", of: Of::Windows(app) }))?;
                self.about = Some(app.clone());
                self.opened = Some((h, self.opened.map_or_else(in_front, |o| o.1)));
                self.take_keyboard();
                self.clicks.dismiss();
                return Ok(true);
            }
            // A folder among the apps, and an app of the open one.
            Some(Hit::App(n)) if self.apps.on(i).get(n).is_some_and(|b| folders::is(&b.app)) => {
                folders::toggle(&mut room!(self), i, n, &self.apps, &mut self.opened)?;
                self.take_keyboard();
                self.clicks.dismiss();
                return Ok(true);
            }
            Some(Hit::Inside(n)) => {
                folders::pick(&mut self.bars, i, n, &mut self.apps, &mut self.opened, self.args.trial)?;
                self.clicks.dismiss();
                return Ok(true);
            }
            // Its name, to write another.
            Some(Hit::Head) => {
                self.bars[i].name_folder(&self.painter)?;
                return Ok(true);
            }
            Some(Hit::Drawer | Hit::Folder | Hit::Flyout) => return Ok(true),
            Some(Hit::Found(_)) if std::mem::take(&mut self.shut) => return Ok(true),
            Some(Hit::Found(pick)) => {
                if let Some(pick) = pick
                    && let Some(ask) = self.bars[i].start_pick(&self.painter, &mut self.start, pick)?
                {
                    // (Ctrl+Shift+click: as administrator.)
                    if let Ask::Keep(what, key) = &ask {
                        if self.start_keep(*what, key)? {
                            self.speak()?;
                        }
                        return Ok(true);
                    }
                    let raised = [0x10, 0x11].iter().all(|key| is_down(*key));
                    let ask = if raised { self.start.raised(ask) } else { ask };
                    self.start_does(i, ask)?;
                }
                return Ok(true);
            }
            Some(Hit::Home(spot)) => self.clicked_home(i, h, spot, y)?,
            Some(Hit::Quick(spot, _)) => return self.clicked_quick(i, spot, (x, y)),
            // (Not its foot, which is where the pill was: a click there puts the
            // panel away, as a click on the pill brought it.)
            Some(Hit::Pill) if self.bars[i].opened() == Some(Panel::Home) && !self.bars[i].on_row((x, y)) => return Ok(true),
            Some(Hit::System) if self.bars[i].opened() == Some(Panel::Quick) && !self.bars[i].on_row((x, y)) => return Ok(true),
            Some(Hit::Widget(widget)) if self.bars[i].opened() == Some(Panel::Widget(widget)) && !self.bars[i].on_row((x, y)) => return Ok(true),
            Some(Hit::Clock | Hit::Notes) if self.bars[i].opened() == Some(Panel::Month) && !self.bars[i].on_row((x, y)) => return Ok(true),
            // (A key of the call: an open panel stays, as it may be its own.)
            Some(Hit::Talk(key @ (Key::Microphone | Key::Sound | Key::Button(_)))) => {
                self.talks.click(key, &mut self.pins, self.keep.as_deref()).done(&mut self.apps, &self.mind.held);
                return Ok(true);
            }
            Some(Hit::Again) => {
                self.ais.again(&mut self.bars[i], &self.painter)?;
                return Ok(true);
            }
            Some(Hit::Far) => {
                self.far(true)?;
                return Ok(true);
            }
            Some(Hit::Page(next)) => {
                self.ais.turn(&mut self.bars[i], &self.painter, next)?;
                return Ok(true);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Any other click on the bar puts an open panel away. One that opens another keeps the keyboard, and remembers who had it before the
    /// first.
    fn clicked_bar(&mut self, i: usize, h: HWND, (x, y): (f32, f32), hit: Option<Hit>, flyout: Option<Panel>) -> Result<()> {
        let (was, shown) = (self.opened.take(), self.bars[i].opened());
        if let Some(bar) = was.and_then(|(of, _)| self.bars.iter_mut().find(|b| b.screen.input() == of)) {
            bar.open(None)?;
        }
        let noted = !self.bars[i].noticed() && self.mind.state.notified(Instant::now()).is_some();
        let opens = match hit {
            _ if flyout.is_some() => shown != flyout,
            // (A click on the clock with its panel open only puts it away.)
            Some(Hit::Clock) => !(shown == Some(Panel::Home) && was.is_some_and(|(of, _)| of == h)),
            Some(Hit::Pill) => !noted && shown != Some(Panel::Home),
            Some(Hit::System) => shown != Some(Panel::Quick),
            Some(Hit::Widget(widget)) => (widget != Widget::Load || self.chosen.load_history) && widget != Widget::Talk && shown != Some(Panel::Widget(widget)),
            _ => false,
        };
        let before = was.map(|(_, before)| before);
        // (Nor before Task Manager, which comes to the front by itself: see `start_does`.)
        if let (Some(before), false) = (before, opens || matches!(hit, Some(Hit::Tasks | Hit::Bluetooth | Hit::Talk(_) | Hit::Widget(Widget::Talk)))) {
            to_front(before);
        }
        // A program's menu doesn't go away at a click on the bar, which takes no focus.
        if !matches!(hit, Some(Hit::Tray(_))) {
            self.clicks.dismiss();
        }
        // Windows 10's own: the volume, the calendar, the notifications. And the month of our own clock.
        if let Some(panel) = flyout {
            if opens {
                self.opened = Some((h, before.unwrap_or_else(in_front)));
                self.mind.month = None;
                self.mind.home(|home| self.bars[i].aside(&self.painter, panel, home, &mut self.icons))?; // (a pill grows to what it holds)
                self.bars[i].open(Some(panel))?;
                if panel != Panel::Volume {
                    self.speak()?;
                }
                if tuned_to(&self.bars[i]) {
                    self.tune_one(i)?;
                    self.tuning.changed();
                }
                // (Windows doesn't always say that one went: they are read again.)
                if panel == self.bars[i].news_panel() && !self.args.plays().fake {
                    post(WM_NOTES);
                }
                self.take_keyboard();
            }
            return Ok(());
        }
        match hit {
            // A notification on the pill: a click does what it is for, and it has been seen.
            Some(Hit::Pill) if noted && shown != Some(Panel::Home) => {
                let now = Instant::now();
                if let Some(seen) = self.mind.state.notified(now).map(|n| n.id) {
                    if mail::is(seen) {
                        self.mail_opens(i, seen)?;
                        self.leaving = false;
                        self.tuning.changed();
                    } else {
                        self.press(seen, notes::Part::Body);
                    }
                    self.mind.state.away(seen, now);
                }
                self.speak()?;
            }
            // The pill grows into its panel, which takes the keyboard to know when
            // to go.
            Some(Hit::Pill | Hit::Clock) if opens => {
                self.opened = Some((h, before.unwrap_or_else(in_front)));
                self.bars[i].plain = hit == Some(Hit::Clock); // (that one, to see the day)
                self.home(i)?;
                // In a turn of its own, after the compositor has heard of it: Windows may take 60 ms to give it.
                self.take_keyboard();
            }
            Some(Hit::Word(_) | Hit::Seek) => {} // (its menu opened as the button went down; and the search is further up)
            Some(Hit::Pill | Hit::Clock) => {}
            // The status pill grows into the quick settings, the same way. What they
            // show is as last read until the new read comes.
            Some(Hit::System) if opens => {
                self.opened = Some((h, before.unwrap_or_else(in_front)));
                self.leaving = false;
                self.open_quick(i)?;
                self.tuning.changed();
                self.take_keyboard();
            }
            Some(Hit::System) => {}
            Some(Hit::Quick(spot, _)) => self.quick_leaves(i, spot)?,
            // A widget's pill grows into its panel.
            Some(Hit::Widget(widget)) if opens => {
                self.opened = Some((h, before.unwrap_or_else(in_front)));
                match widget {
                    Widget::Load => self.bars[i].history(&self.painter, &self.loads.history)?,
                    Widget::Ai => self.ais.opens(&mut self.bars[i], &self.painter)?,
                    Widget::Devices => self.devices.opens(&mut self.bars[i], &self.painter)?,
                    Widget::Lumbi => self.lumbi.open(&mut self.bars[i], &self.painter)?,
                    Widget::Talk | Widget::Notes => {} // (the one has none, and the other's is one of the flyouts, above)
                }
                self.bars[i].open(Some(Panel::Widget(widget)))?;
                self.take_keyboard();
            }
            Some(Hit::Widget(Widget::Talk)) => self.talks.click(Key::App, &mut self.pins, None).done(&mut self.apps, &self.mind.held),
            Some(Hit::Widget(widget)) if widget != Widget::Load || self.chosen.load_history => {}
            // (A trial starts nothing and brings no window but its own.)
            Some(Hit::App(n)) if self.args.trial && !self.apps.ours(i, n) => {
                let closed = self.apps.on(i).get(n).filter(|app| app.windows.is_empty()).map(|app| app.app.clone());
                self.apps.begun.extend(closed);
            }
            // Whose call it is: that app comes.
            Some(Hit::Talk(key)) => self.talks.click(key, &mut self.pins, self.keep.as_deref()).done(&mut self.apps, &self.mind.held),
            Some(Hit::Bluetooth) if self.args.trial => eprintln!("would open Windows' settings of the devices"),
            Some(Hit::Bluetooth) => wins::launch("ms-settings:bluetooth"),
            Some(Hit::Widget(_) | Hit::Tasks) if self.args.trial => eprintln!("would start Task Manager"),
            // What is using the PC: Windows' own answer.
            Some(Hit::Widget(_) | Hit::Tasks) => wins::launch("taskmgr.exe"),
            Some(Hit::Start) if self.args.trial => eprintln!("would open Windows' Start"),
            Some(Hit::Start) => flyouts::start(),
            Some(Hit::Switch) => post(WM_VIEW),
            Some(Hit::Desktop) if self.args.trial => eprintln!("would open: the desktop"),
            Some(Hit::Desktop) => flyouts::desktop(),
            Some(Hit::Lumbi(_) | Hit::Notes | Hit::Sign(_) | Hit::Peek(_) | Hit::Home(_) | Hit::Again | Hit::Page(_) | Hit::Found(_) | Hit::Arrow | Hit::Drawer | Hit::Choose(_) | Hit::Choice(_) | Hit::Inside(_) | Hit::Head | Hit::Folder | Hit::Flyout | Hit::Far) => {}
            // Windows 10's arrows, to another row of apps.
            Some(Hit::Turn(next)) => {
                self.bars[i].travel(if next { 1.0 } else { -1.0 })?;
                self.bars[i].point(Some((x, y)))?;
            }
            Some(Hit::App(n)) => self.apps.press(i, n),
            Some(Hit::Tray(n)) => self.clicks.click(&self.bars[i], &self.tray_keys, n, false, self.args.trial),
            None => {}
        }
        Ok(())
    }
}
