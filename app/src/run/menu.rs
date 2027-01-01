//! The menus of a right click on the bars, and those of the words of a menu bar: opened, and what was chosen in them done.
use crate::*;

/// The menu of that word of the menu bar `i` opens, in the place of whatever panel is out: the app it is about.
pub fn word_opens(bars: &mut [Bar], i: usize, (engine, painter): (&Engine, &Painter), word: Word, apps: &Apps, opened: &mut Option<(HWND, HWND)>) -> Result<Option<wins::Button>> {
    let before = opened.take().map(|(of, before)| (bars.iter_mut().find(|b| b.screen.input() == of && b.opened().is_some()), before));
    let before = match before {
        Some((bar, before)) => {
            bar.map_or(Ok(()), |bar| bar.open(None))?;
            before
        }
        None => unsafe { GetForegroundWindow() },
    };
    *opened = Some((bars[i].screen.input(), before));
    let app = apps.all.iter().find(|app| app.windows.iter().any(|w| w.hwnd == apps.front)).cloned();
    bars[i].word_menu(engine, painter, word, app.as_ref())?;
    Ok(app)
}

/// What one of those menus was asked for.
pub fn word_does(what: words::Do, app: Option<&wins::Button>, apps: &Apps) {
    let front = apps.front;
    let all = || apps.all.iter().flat_map(|app| &app.windows);
    if only_said() {
        return eprintln!("would do: {what:?}");
    }
    match what {
        words::Do::Open(what) => wins::launch(what),
        words::Do::Power(action) => _ = lumbak_core::aside::spawn(move || power::run(action)),
        words::Do::Ask(_) | words::Do::Never => {}
        words::Do::Others => all().filter(|w| !w.minimized && app.is_none_or(|app| app.windows.iter().all(|own| own.hwnd != w.hwnd))).for_each(|w| wins::minimize(w.hwnd)),
        words::Do::All => {
            all().filter(|w| w.minimized).for_each(|w| wins::bring_back(w.hwnd));
            if app.is_some() {
                wins::activate(front);
            }
        }
        _ if app.is_none() => {} // (it went meanwhile)
        words::Do::Close => wins::close_window(front),
        words::Do::Minimize => wins::minimize(front),
        words::Do::Grow => wins::grow(front),
        words::Do::Keys(keys) => lumbak_platform::keys::press_in(front, keys),
    }
}

impl App {
    /// The menus of a menu bar: one opens as the button goes down on its word, and then any other as the pointer, or an arrow, gets to its.
    /// True: the event was for that.
    pub fn word_hears(&mut self, i: usize, e: &Event) -> Result<bool> {
        let word = match *e {
            Event::Press(_, x, y) | Event::Click(_, x, y) | Event::Move(_, x, y) => self.bars[i].word_at(x, y),
            Event::Key(_, key @ (0x25 | 0x27)) => self.bars[i].word_beside(key == 0x27),
            _ => None,
        };
        let Some(word) = word else { return Ok(false) };
        match (e, self.bars[i].word_open()) {
            (Event::Click(..), _) => {}
            (Event::Press(..), Some(open)) if open == word => self.dismiss()?,
            (Event::Move(..), open) if open.is_none_or(|open| open == word) => return Ok(false),
            _ => {
                self.nothing_over(i)?;
                self.about = word_opens(&mut self.bars, i, (&self.engine, &self.painter), word, &self.apps, &mut self.opened)?;
                self.take_keyboard();
            }
        }
        Ok(true)
    }

    /// A menu that shows hears of a click on it and of the keys first. True: the event was for it.
    pub fn menu_hears(&mut self, i: usize, e: &Event) -> Result<bool> {
        let act = match *e {
            Event::Click(_, x, y) if self.bars[i].on_menu(x, y) => {
                self.bars[i].press(None)?;
                self.bars[i].act_at(x, y)
            }
            // (Its name's right click is Windows' own way in there; anywhere else on it, it does nothing.)
            Event::Menu(_, x, y) if self.bars[i].act_at(x, y) == Some(Act::More) => Some(Act::More),
            Event::Key(_, 0x1B /* Esc */) if self.bars[i].menu_shown() => {
                self.dismiss()?;
                None
            }
            Event::Key(_, key) if self.bars[i].menu_shown() => self.bars[i].menu_key(key)?,
            _ => return Ok(false),
        };
        match act {
            None => {}
            Some(Act::Word(words::Do::Ask(action))) => self.bars[i].word_asks(&self.engine, &self.painter, action)?,
            Some(Act::More) => {
                if let (Some(app), Some(on)) = (&self.about, self.bars[i].menu_over()) {
                    let name = folders::called(app);
                    let about = About { on, name: &name, of: self.of_app(app) };
                    self.bars[i].menu_more(&self.engine, &self.painter, &about)?;
                }
            }
            Some(act) => self.act(i, act)?,
        }
        Ok(true)
    }

    /// An app of the bar, as its menu is about it.
    fn of_app<'a>(&self, app: &'a wins::Button) -> Of<'a> {
        Of::App(app, state::is_pinned(&self.pins, &app.app), self.start.can(&app.app))
    }

    fn act(&mut self, i: usize, act: Act) -> Result<()> {
        self.dismiss()?;
        match (act, self.about.take()) {
            (Act::Window(w), _) if self.args.trial && !wins::ours(w) => eprintln!("would go to a window"),
            (Act::Window(w), _) => wins::activate(w),
            (Act::New | Act::Minimize | Act::Close | Act::End | Act::Tasks | Act::Quit, _) if self.args.trial => eprintln!("would do: {act:?}"),
            (Act::Quit, _) => leave(),
            // Of a notification.
            (Act::Clear(spot), _) => silence::clear(spot, &self.mind.held, (self.args.plays().fake, self.args.trial)),
            (Act::Hush(id), _) => {
                self.mind.hush(id, self.bars[i].noticed(), (self.args.plays().fake, self.args.trial));
                if mail::is(id) {
                    self.chosen.mail_notices = false;
                    self.keep_mails()?;
                }
            }
            (Act::Notices, _) if self.args.trial => eprintln!("would do: {act:?}"),
            (Act::Notices, _) => wins::launch("ms-settings:notifications"),
            (Act::Write(_) | Act::Languages, _) if self.args.trial => eprintln!("would do: {act:?}"),
            (Act::Write(n), _) => writing::choose(n),
            (Act::Unsaid, _) => {
                let to = Settings { language_sign: false, ..self.chosen.clone() };
                self.options_chosen(to, true)?;
                self.tell_sheet()?;
            }
            (Act::Languages, _) => wins::launch("ms-settings:regionlanguage"),
            // A window of its own: open already, it comes to the front.
            (Act::Settings, _) => self.open_sheet(self.bars[i].screen.rect, self.tab)?,
            (Act::TraySettings, _) => self.open_sheet(self.bars[i].screen.rect, Sheet::TRAY)?,
            (Act::Update, _) => update::press(),
            (Act::Word(what), app) => word_does(what, app.as_ref(), &self.apps),
            (Act::Lock, _) => {
                self.chosen.lock_bar ^= true;
                self.settings_turned()?;
            }
            (Act::Rename, Some(b)) => {
                folders::rename(&mut room!(self), i, &b.app, &self.apps, &mut self.opened)?;
                self.take_keyboard();
            }
            (Act::New, Some(b)) => wins::launch(&b.app),
            (Act::Minimize, Some(b)) => b.windows.iter().for_each(|w| wins::minimize(w.hwnd)),
            (Act::Close, Some(b)) => b.windows.iter().for_each(|w| wins::close_window(w.hwnd)),
            (Act::End, Some(b)) => wins::end_task(&b.windows.iter().map(|w| w.hwnd).collect::<Vec<_>>()),
            (Act::Tasks, _) => wins::launch("taskmgr.exe"),
            (Act::Vault(act), _) => {
                self.vault_does(i, act)?;
                self.tune()?;
            }
            (Act::Tray(tile, on), _) => {
                signs::pin(&mut self.pins, tile, on, self.keep.as_deref());
                self.sign()?;
            }
            (Act::Keys(tile), _) => {
                self.bars[i].keys_open(tile);
                self.tune()?;
            }
            (Act::Mail(act), _) => {
                if let mail_view::Asked::Web(page) = self.bars[i].mail_does(act, &mut self.mails, &mut self.chosen) {
                    self.start_away(i, false)?;
                    really(act, move || wins::launch(page));
                }
                self.bars[i].mail(&self.mails);
                self.tune()?;
            }
            (Act::Icon, Some(b)) => {
                self.open_sheet(self.bars[i].screen.rect, Sheet::ICONS)?;
                if let Some(open) = &mut self.sheet {
                    open.pick(&self.painter, &self.chosen, &b.app)?;
                }
            }
            (Act::Configure(widget), _) => {
                self.open_sheet(self.bars[i].screen.rect, Sheet::WIDGETS)?;
                if let Some(open) = &mut self.sheet {
                    open.widget(&self.painter, &self.chosen, widget)?;
                }
            }
            (Act::Unhook(part), _) => {
                self.chosen.hook(part, None, None);
                self.settings_turned()?;
            }
            (Act::Far(on), _) => self.far(on)?,
            (Act::Hide(widget), _) => {
                self.chosen.turn(widget);
                self.save_settings();
                self.bars.iter_mut().try_for_each(|bar| bar.set(&self.chosen))?;
                self.loads.want(&self.chosen);
                self.ais.want(&self.chosen);
                self.devices.want(&self.chosen);
                self.talks.want(&self.chosen, &self.pins);
                self.tell_sheet()?;
            }
            (choice @ (Act::Pin | Act::Unpin | Act::Undo), Some(b)) => {
                match choice {
                    // It stays where it is: after the pins there are before it.
                    Act::Pin => {
                        let before = self.apps.list.iter().take_while(|a| !wins::same_key(&a.app, &b.app)).flat_map(|a| folding::inside(&a.app)).filter(|a| state::is_pinned(&self.pins, a)).count();
                        state::pin(&mut self.pins, &b.app, Some(before))
                    }
                    Act::Undo => folding::undo(&mut self.pins, &b.app),
                    _ => state::unpin(&mut self.pins, &b.app),
                }
                self.save_pins();
                wins_changed(); // the bar shows them
            }
            // Of the Start menu: it goes with what is asked of the PC, and shows the rest.
            (Act::Thing(what), Some(b)) => {
                let ask = bar::start_asks(what, &b.app).unwrap_or_else(|| Ask::Keep(what, b.app));
                self.start_took(i, ask)?;
            }
            _ => {}
        }
        if let Act::Clear(_) | Act::Hush(_) = act {
            if let (true, Act::Clear(Spot::Dismiss(id))) = (self.bars[i].noticed(), act) {
                self.mind.state.away(id, Instant::now());
            }
            self.speak()?;
        }
        Ok(())
    }

    /// The list of what the user can write with, over its sign. (With a menu out, the press put that away, and it is no click.)
    pub fn writing_asked(&mut self, i: usize, h: HWND, (x, y): (f32, f32), on: Hit) -> Result<()> {
        if std::mem::take(&mut self.shut) {
            return Ok(());
        }
        self.clear(i)?;
        self.nothing_over(i)?;
        if self.bars[i].peeked().is_some() {
            self.bars[i].peek(&self.engine, &self.painter, None, &[])?;
        }
        self.opened = Some((h, in_front()));
        self.bars[i].menu(&self.engine, &self.painter, (x, y), Some(&About { on, name: "", of: Of::Offers(&writing::offers()) }))?;
        self.take_keyboard();
        Ok(())
    }

    /// Our menu, for what is there or for the bar.
    pub fn menu_asked(&mut self, i: usize, h: HWND, (x, y): (f32, f32)) -> Result<()> {
        let started = Instant::now();
        let beneath = self.bars[i].beneath(x, y);
        if let Some(on) = beneath.filter(|on| self.bars[i].writes(*on)) {
            return self.writing_asked(i, h, (x, y), on);
        }
        // (One of the quick settings' tiles, in their panel or among the tray's icons.)
        let tile = match beneath {
            Some(Hit::Tray(n)) if !self.bars[i].sorting() => signs::tile(&self.tray_keys, n),
            _ => self.bars[i].tile_beneath(x, y),
        };
        let app = match beneath {
            _ if tile.is_some() => None,
            Some(on @ (Hit::App(_) | Hit::Inside(_))) => self.apps.under(&self.bars[i], i, on).map(|b| (on, b.clone())),
            // The program's own menu.
            Some(Hit::Tray(n)) if !self.bars[i].sorting() => {
                self.dismiss()?;
                self.peeks.near.leave(signs::tell);
                self.clicks.click(&self.bars[i], &self.tray_keys, n, true, self.args.trial);
                return Ok(());
            }
            // What the Start menu shows has its own, over it.
            Some(Hit::Found(pick)) => {
                match self.bars[i].start_asks(&self.engine, &self.painter, &self.start, &self.pins, pick, Some((x, y)))? {
                    Some(app) => self.about = Some(wins::Button { app, windows: Vec::new(), recent: 0 }),
                    None if self.bars[i].start_card() => {}
                    None => self.dismiss()?,
                }
                return Ok(());
            }
            // (While what is hidden is chosen: the left one does it, and this one nothing.)
            Some(Hit::Tray(_) | Hit::Choice(_)) => return Ok(()),
            // The drawer has none, nor an open folder between its apps.
            Some(Hit::Drawer | Hit::Choose(_) | Hit::Folder | Hit::Head | Hit::Flyout) => {
                self.dismiss()?;
                return Ok(());
            }
            _ => None,
        };
        // The live pictures make room for it.
        self.nothing_over(i)?;
        if self.bars[i].peeked().is_some() {
            self.bars[i].peek(&self.engine, &self.painter, None, &[])?;
        }
        // It takes the keyboard, like a panel, to know when to go. A panel of this bar
        // stays under it; what is open on another goes.
        let before = match self.opened {
            Some((of, before)) => {
                if let Some(bar) = self.bars.iter_mut().find(|b| b.screen.input() == of && of != h) {
                    bar.open(None)?;
                }
                before
            }
            None => in_front(),
        };
        self.opened = Some((h, before));
        let name = app.as_ref().map(|(_, b)| folders::called(b)).unwrap_or_default();
        let over = app.as_ref().map(|(on, app)| About { on: *on, name: &name, of: self.of_app(app) });
        let over = over.or_else(|| match beneath {
            Some(Hit::Widget(widget)) if widget != Widget::Notes => Some(About::widget(widget)),
            Some(Hit::Tasks) => Some(About::widget(Widget::Load)),
            Some(Hit::Again) => Some(About::widget(Widget::Ai)),
            Some(Hit::Bluetooth) => Some(About::widget(Widget::Devices)),
            Some(Hit::Talk(_)) => Some(About::widget(Widget::Talk)),
            _ => self.bars[i].note_at_hand(beneath).and_then(|note| self.mind.menu_of(note)),
        });
        // (An entry of the passwords has its own, and a message.)
        if over.is_some() || !self.bars[i].vault_menu(&self.engine, &self.painter, beneath, Some((x, y)))? && !self.bars[i].mail_menu(&self.engine, &self.painter, beneath, (x, y))? && !self.bars[i].tile_menu(&self.engine, &self.painter, beneath, tile, tile.is_some_and(|tile| signs::has(&self.pins, tile)), (x, y))? {
            self.bars[i].menu(&self.engine, &self.painter, (x, y), over.as_ref())?;
        }
        self.about = app.map(|(_, b)| b);
        // In a turn of its own, after the compositor has heard of the menu: taking the
        // keyboard may wait for the program that has it, and the menu would with it.
        self.take_keyboard();
        if self.args.timing {
            eprintln!("menu {:.1} ms: {:?}", started.elapsed().as_secs_f64() * 1e3, self.bars[i].acts());
        }
        Ok(())
    }

    /// The same from the keys. (Only what is chosen in the Start menu has one, and in the passwords.)
    pub fn menu_key(&mut self, i: usize) -> Result<()> {
        if !self.bars[i].menu_shown() {
            self.bars[i].vault_menu(&self.engine, &self.painter, None, None)?;
        }
        if self.bars[i].starting() && !self.bars[i].menu_shown()
            && let Some(app) = self.bars[i].start_asks(&self.engine, &self.painter, &self.start, &self.pins, None, None)?
        {
            self.about = Some(wins::Button { app, windows: Vec::new(), recent: 0 });
        }
        Ok(())
    }
}
