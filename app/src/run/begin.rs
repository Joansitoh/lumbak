//! The start. The order is measured (`--timing` says where the time goes, part by part): what takes long is asked for before it is needed.
use crate::*;

/// The loop's thread hears from here on of what changes among the windows.
fn watch_windows() {
    MAIN.store(unsafe { GetCurrentThreadId() }, Relaxed);
    wins::watch(wins_changed);
    fullscreen::watch(|| post(WM_FULL));
    fullscreen::watch_order(|| {
        if !ORDER.swap(true, Relaxed) {
            post(WM_ORDER);
        }
    });
}

/// What the pill chooses from, with nothing read yet but what is written down in `keep`.
fn begin_mind(args: &Args, pins: &State, keep: Option<PathBuf>) -> Mind {
    let mut mind = Mind::new();
    mind.float = float::Float::new(pins.float.clone());
    mind.pinned = pinned::Pinned::new(pins.vault.clone());
    mind.todo_in = keep.clone();
    mind.todo = mind.todo_in.as_deref().map(Todo::load).unwrap_or_default();
    desk::begin(mind.todo_in.clone());
    plan::begin(mind.todo_in.clone());
    plan::with(|plan| plan.todo = mind.todo.things.clone());
    trial::plays::to_do(&args, &mut mind);
    mind.state.hour = unsafe { GetLocalTime() }.wHour as u8;
    mind
}

impl App {
    pub fn begin(args: Args) -> Result<App> {
        unsafe { _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        // First of all, for whatever may fail from here on: the guard starts another. (Aside: starting a process takes a while.)
        let guard = args.take.then(|| {
            let dir = args.data.clone();
            std::thread::spawn(move || taskbar::spawn_guard(&dir))
        });

        // With `--timing`, where the start's time goes: each part as it is done.
        let mark = |what: &str| {
            if args.timing {
                eprintln!("start: {what} at {:.1} ms", since_start());
            }
        };
        if args.timing {
            eprintln!("start: handed over by Windows at {:.1} ms", ENTERED.get().copied().unwrap_or_default());
        }
        mark("begun");
        wins::warm();
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let sound = Sound::new(&painter)?;
        mark("the engine and the painter");
        NOT_MAIN.store(args.trial && args.has("--not-main"), Relaxed);
        // Beside the real taskbar it floats above it (`--lift <px>` puts a trial somewhere else); as the taskbar it sits at the edge.
        let lift = if args.take { bar::MARGIN } else { args.after("--lift").and_then(|s| s.parse().ok()).unwrap_or(96.0) };
        let mut icons = Icons::new();
        let mut start = Start::new(args.data.clone(), [|| post(WM_START_READ), || post(WM_START_ICON)], args.timing);
        let mut apps = Apps::default();
        let mut pins = State::load(&args.data);
        trial::plays::pins(&args, &mut pins);
        // What Start's pins are called, known by the time it first opens: the shell takes a while to say.
        let named = pins.start_pins();
        std::thread::spawn(move || named.iter().for_each(|app| _ = wins::name(app, None)));
        bar::flyout::UNFOLDED.store(pins.tiles_unfolded, Relaxed);
        bar::HOOKS_LEARNT.set(pins.hooks_learnt);
        bar::joined::FOLDED.store(pins.calendar_folded, Relaxed);
        // The welcome tour comes by itself only where lumbak is the taskbar: never in a trial, nor beside Windows' own.
        let tour = args.fake("--fake-welcome") || args.real && pins.wants_tour(Settings::are_there(&args.data));
        // What the settings file says. (After a fall they may not be the user's: what made it fall is undone.)
        let keep = args.keep();
        let (mut chosen, undone) = keep.as_deref().map_or_else(|| (Settings::load(&args.data), None), |data| proof::begin(data, taskbar::falls()));
        painter.write_with(chosen.font == settings::Font::Inter);
        let proof = proof::Proof::new(keep.as_deref());
        if args.plays().demo && !chosen.has(Widget::Lumbi) {
            chosen.widgets.push(Widget::Lumbi);
        }
        lang::choose(chosen.language);
        lang::count(chosen.hours);
        if let Some(undone) = undone {
            proof::tell(undone, args.trial);
        }
        // Before the tour, what to bring from the old lumbak, if there was one: at every start until it is answered. Only the installed one
        // asks, for the old settings are deleted with the answer.
        let old = if args.fake("--fake-moved") { Some((Old::default(), bar::moved::made_up())) } else if args.placed && !pins.moved { found(&chosen) } else { None };
        // What is new, to who had another version before: to who is new here, or comes from the old lumbak, all of it is.
        let news = args.fake("--fake-news") || args.placed && !tour && old.is_none() && bar::latest::due(&pins);
        if tour || old.is_some() {
            bar::latest::told(&mut pins); // (written with their own answer)
        }
        if !chosen.start_windows {
            pins.windows.clear();
        }
        accent::tell(&painter, &chosen, true)?;
        if args.placed {
            with_windows(chosen.start_with_windows);
        }
        trial::plays::settings(&args, &mut chosen);
        // (A trial with no folder of its own draws and writes nothing.)
        bar::own_icons::begin(&mut pins, &chosen, (args.trial && args.has("--data")).then_some(&*args.data), keep.as_deref(), args.fake("--fake-icons"));
        start.look_in(&chosen.search);
        let updater = update::Updater::new(args.placed, &args.data, &pins);
        let switcher = switch::Switcher::new(args.trial, args.timing);
        let view = switch::view::TaskView::new(args.trial, args.timing);
        let charms = switch::charms::Charms::new(args.trial);
        let pull = pull::Pull::new(args.trial, args.timing);
        mark("settings, state, icons of the user's, updater, switcher");

        watch_windows();
        mark("the windows' and fullscreen's watch");
        // ponytail: the first list takes ~40 ms, nearly all of it the Apps folder's first answer (`wins::warm` has it half
        // done by now). The whole list on a worker thread if the start ever needs those too.
        apps.look(&pins, &chosen);
        mark("the apps there are");
        let (time, next) = bar_clock(&chosen);
        let mut mind = begin_mind(&args, &pins, keep.clone());
        let mut bars = build(&engine, &painter, &sound, lift, &chosen, &mut icons, &mut apps, &pins, &time, &pill::face(&mind.state, Instant::now()), None, Vec::new())?;
        mark("the bars built");
        if let (true, Some(bar)) = (args.fake("--fake-tray") || args.plays().side, bars.first()) {
            signs::fake(bar.screen.input());
        }
        // The tray's icons as shown.
        let tray_keys = signs::sign(&mut bars, &painter, &SYSTEM.lock().unwrap().0, &mut pins)?;
        switcher.prepare(&chosen, &apps.all, &bars, &mut icons);
        icons.fetch(icons_came);
        mark("the tray's signs, the switcher ready, icons asked for");
        // What is made up in place of what is read, if anything is.
        let plays = args.plays();
        TRIAL.store(args.trial, Relaxed);
        let mut again = resume::Again::new(keep.as_deref(), plays.resume);
        again.want(&chosen, &mut mind.state);
        resume::saw(&apps.all);
        again.begin();
        _ = lyrics::KEPT.set(args.data.join("lyrics"));
        let system = Source::new(plays.status().unwrap_or(read_status));
        let noted = Source::new(plays.notes(&args).unwrap_or(read_notes));
        let playing = Source::new(plays.media(&args).unwrap_or(read_media));
        let cards = cards::Cards::new(args.trial, plays.fake, plays.previews, args.timing);
        let shortcuts = shortcuts::Shortcuts::new(args.real);
        let turned = turned::Turned::new(args.trial);
        mark("the readers and the cards");
        // What the quick settings show is read once it is asked for.
        let tuning = Source::idle(plays.status().unwrap_or(read_tuned));
        // (The user's accounts and devices are looked at only by a copy that isn't being tried in any way.)
        let own_plans = !args.trial && !args.all().iter().any(|a| a.starts_with("--fake"));
        if own_plans {
            lumbak_platform::ai::keeps_in(&args.data);
        }
        let ais = ai::Ais::watch(&mut chosen, own_plans, args.fake("--fake-ai"), |step| post_with(WM_AI, step, 0));
        let mut mails = mail::Mail::watch(&mut chosen, own_plans, args.fake("--fake-mail"), |step| post_with(WM_MAIL, step, 0));
        if own_plans {
            mails.remembers(&pins.mail_marks);
        }
        let vaults: Box<dyn vault_view::Holds> = if args.fake("--fake-vault") { Box::new(trial::vault::Fake::begin(args.faked("--fake-vault").map_or("", |how| how))) } else { Box::new(vaults::Vaults::watch(Real::of(args.all()), &args.data, chosen.vault_lock, || post(WM_VAULT))) };
        let vault_seen = vault_view::Seen::new(&pins.vault_make);
        let devices = devices::Devices::watch(&mut chosen, own_plans, args.fake("--fake-devices"), |step| post_with(WM_DEVICES, step, 0));
        let talks = talk::Talks::watch(&mut chosen, &pins, own_plans, args.fake("--fake-talk"), |step| post_with(WM_PLAY_TALK, step, 0));
        let load_came = |step| post_with(WM_LOAD, step, 0);
        let loads = if plays.too_wide || plays.blocks { load::Loads::made_up(load_came) } else { load::Loads::watch(&mut chosen, args.fake("--fake-load"), load_came)? };
        if let Err(e) = awake::watch(|| {
            vaults::windows();
            post(WM_AWAKE)
        }) {
            eprintln!("lumbak: the waves won't stop with the screen off or locked: {e}");
        }
        if args.timing {
            eprintln!("start {:.1} ms", since_start());
        }

        let administrators = admin::Admin::new(keep.clone(), args.placed, args.trial, plays.admin);
        let explorer = Asker::new();
        let tray = taskbar::explorer_tray().map(|h| h.0 as isize);
        let wanting = wants(&chosen);
        lumbak_compose::move_lightly(chosen.light_motion);
        let page = plays.page(&args);
        let tab = page.unwrap_or_else(|| args.after("--settings").and_then(|n| n.parse().ok()).filter(|n| *n < Sheet::PAGES).unwrap_or(0));
        let quit_after = args.quit_after;
        let mut app = App {
            dropped: Default::default(),
            clicks: signs::Clicks::new(),
            lumbi: lumbi::Lumbi::new(own_plans, plays.demo),
            latest: None,
            scene: None,
            opener: Default::default(),
            welcome: None,
            sheet: None,
            explorer,
            administrators,
            loads,
            talks,
            devices,
            vault_seen,
            vaults,
            mail_seen: Default::default(),
            mails,
            ais,
            turned,
            shortcuts,
            cards,
            again,
            bars,
            mind,
            pull,
            charms,
            view,
            switcher,
            updater,
            apps,
            start,
            icons,
            sound,
            painter,
            engine,
            tab,
            carried: None,
            news,
            tour,
            opened: None,
            replying: false,
            about: None,
            peeks: Default::default(),
            shut: false,
            unboxed: false,
            chosen,
            pins,
            proof,
            tray_keys,
            system,
            noted,
            playing,
            heard: None,
            tuned: Tuned::default(),
            tuning,
            leaving: false,
            listening: false,
            hushed: None,
            rested: None,
            tray,
            wanting,
            far_was: Vec::new(),
            quit: 0,
            minute: 0,
            settling: 0,
            hiding: (0, None),
            resting: 0,
            afresh: false,
            stale: Vec::new(),
            failed: Vec::new(),
            fails: 0,
            lift,
            keep,
            args,
        };
        app.takes_place(guard);
        app.quit = quit_after.map_or(0, |s| ring_in((s * 1000.0) as u32));
        app.minute = ring_in(next);
        app.settling = none(&app.bars);
        app.first_windows(old, page.is_some())?;
        if cfg!(trials) {
            app.plays()?;
        }
        settle(&mut app.bars, std::iter::empty(), &mut app.hiding)?;
        // (To see it: the bars are made again after a while, and that many times it fails.)
        app.fails = app.args.faked("--fake-fail").and_then(|n| n.parse().ok()).unwrap_or(0);
        if app.fails > 0 {
            app.settling = ring_in(2000);
        }
        // (What the start itself no longer needs goes too.)
        app.resting = ring_in(RESTS);
        Ok(app)
    }

    /// The keys are taken, and the place of Windows' taskbar, if this is to be it.
    fn takes_place(&mut self, guard: Option<std::thread::JoinHandle<std::io::Result<()>>>) {
        if self.args.real {
            // Win opens our Start menu, and Win and a number is that button. Without the hook they stay Windows'.
            take_keys(self.wanting);
            keys::switcher(switch::wants(self.args.real, &self.chosen).0, switch_asked);
        }
        if !self.args.take {
            return;
        }
        _ = std::fs::create_dir_all(&self.args.data);
        // What the taskbar says has nowhere to go: to a file, the last run's. (A trial is being listened to.)
        // The run before's stays too: if it fell, there is why.
        if !self.args.trial {
            _ = std::fs::rename(self.args.data.join("last.log"), self.args.data.join("before.log"));
        }
        if let (false, Ok(log)) = (self.args.trial, std::fs::File::create(self.args.data.join("last.log"))) {
            use std::os::windows::io::IntoRawHandle;
            use windows::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};
            _ = unsafe { SetStdHandle(STD_ERROR_HANDLE, windows::Win32::Foundation::HANDLE(log.into_raw_handle())) };
        }
        TASKBAR_CREATED.store(unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }, Relaxed);
        // A panic ends the process: Windows' taskbar goes back first.
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            before(info);
            give_back();
            std::process::exit(101);
        }));
        let (dir, strips) = (self.args.data.clone(), strips(&self.bars));
        self.explorer.ask(move || {
            if guard.is_some_and(|guard| matches!(guard.join(), Ok(Ok(())))) {
                guarded(&dir);
            }
            take_over(&dir, strips.clone());
            // (Explorer may be busy with its own start.)
            if !HIDDEN.load(Relaxed) || !tray::on() {
                std::thread::sleep(Duration::from_secs(3));
                take_over(&dir, strips);
            }
        });
        if !self.args.trial {
            watchdog();
        }
    }

    /// The program's own windows that come with it: the film or the tour, what is new, and the settings if they were asked for from outside (a
    /// shortcut, or a trial: `made_up`).
    fn first_windows(&mut self, old: Option<(Old, Vec<String>)>, made_up: bool) -> Result<()> {
        // (The film for who comes from the old lumbak is before the tour, and never both at once.)
        if let (Some((old, lines)), Some(on)) = (old, main_screen(&self.bars)) {
            Scene::open(&mut self.scene, &self.engine, &self.painter, old, Some(lines), on)?;
            if self.args.fake("--fake-moved") {
                bar::moved::pretend();
            }
        } else if let (true, Some(on)) = (self.tour, main_screen(&self.bars)) {
            // (Who is new here finds the bar with what they had pinned on Windows'.)
            if self.pins.pins.is_empty() {
                bar_pins::ask(self.args.trial);
            }
            let started = Instant::now();
            Welcome::open(&mut self.welcome, &self.engine, &self.painter, &self.chosen, on)?;
            if self.args.timing {
                eprintln!("welcome {:.1} ms", started.elapsed().as_secs_f64() * 1e3);
            }
            if self.args.fake("--fake-welcome") {
                bar::welcome_pretend();
            }
        }
        // What is new in this version: now, on the first monitor with nothing full screen, or as soon as there is one.
        if self.news {
            self.news_due(self.free_screen())?;
        }
        self.lumbi.keeps_in(self.mind.todo_in.as_deref());
        let plays = self.args.plays();
        if plays.alive {
            self.lumbi.pretend();
        }
        self.lumbi.works = plays.job;
        if plays.converses {
            self.lumbi.talked();
        }
        self.lumbi.show(&mut self.bars, &self.painter, &self.chosen)?;
        if plays.demo && !plays.alive && let Some(bar) = self.bars.first_mut() {
            self.lumbi.open(bar, &self.painter)?;
            bar.open(Some(lumbi::PANEL))?;
            self.opened = Some((bar.screen.input(), in_front()));
        }
        if let (true, Some(bar)) = (self.args.has("--settings") || made_up, self.bars.first()) {
            let started = Instant::now();
            self.open_sheet(bar.screen.rect, self.tab)?;
            if self.args.timing {
                eprintln!("settings {:.1} ms", started.elapsed().as_secs_f64() * 1e3);
            }
        }
        Ok(())
    }
}
