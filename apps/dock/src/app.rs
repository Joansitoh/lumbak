//! The app: owns the docks (one per monitor) and the feature modules, routes core events and
//! window input to them, and runs the loop. Idle = blocked in the kernel with no timer; frames
//! are paced at the monitor's refresh only while something animates.
//!
//! Where packages plug in (each keeps to its own module; the hooks here are already wired):
//! - P2 apps.rs ...... `Event::Windows` / `Foreground`, `Action::Click`
//! - P3 magnify.rs, glass.rs ... `Dock::step`, `Event::Wallpaper`, `glass::colors`
//! - P4 tray.rs ...... `Event::Tray`
//! - P5 widgets/ ..... every event goes through `widgets.on_event`; `Settings::widgets`
//! - P6 menu.rs, preview.rs ... `Action::Menu`, `Action::Hover`
use crate::apps::Apps;
use crate::bar::dock::{self, Action, Dock, MenuAt};
use crate::platform::{self, Button, Msg, Sleeper};
use crate::widgets::{self, WIn};
use crate::popups::{menu, preview, start};
use crate::tray;
use lumbak_core::bus::Event;
use lumbak_core::settings::{self, Position, Settings};
use lumbak_core::shell::{apps, taskbar};
use lumbak_core::sources::wallpaper;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::ABN_FULLSCREENAPP;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Args {
    /// Own the shell: hide the taskbar, reserve the appbar strips, take the tray. Off with --dev-overlay.
    pub shell: bool,
    /// --lift <px>: logical px away from the screen edge.
    pub lift: f32,
    /// --sweep-after <s> --sweep-secs <s>: synthetic hover back and forth, for measuring.
    pub sweep_after: Option<f32>,
    pub sweep_secs: f32,
    /// --quit-after <s>: exit by itself (tests).
    pub quit_after: Option<f32>,
}

pub struct App {
    args: Args,
    start: Instant,
    settings: Arc<Settings>,
    docks: Vec<Dock>,
    apps: Apps,
    tray: tray::Tray,
    widgets: widgets::Registry,
    // P6
    menu: menu::Menu,
    preview: preview::Preview,
    /// P8: our own Start menu (startMenu "classic").
    start_menu: start::Start,
    last: Instant,
    animating: bool,
    /// Monitors changed: rebuild the docks after this round of messages.
    rebuild: bool,
}

impl App {
    pub fn new(args: Args) -> Self {
        let s = settings::get();
        settings::watch();
        apps::watch_start();
        wallpaper::watch();
        let mut widgets = widgets::Registry::default();
        widgets.sync(&s);
        let mut app = App {
            tray: tray::Tray::new(args.shell),
            args,
            start: Instant::now(),
            apps: Apps::new(icon_px(&s, 1.0)),
            settings: s,
            docks: Vec::new(),
            widgets,
            menu: Default::default(),
            preview: Default::default(),
            start_menu: Default::default(),
            last: Instant::now(),
            animating: false,
            rebuild: false,
        };
        app.tray.set_style(&app.settings); // P4
        app.rebuild_docks();
        crate::keyhook::set(app.settings.start_menu != "windows");
        app
    }

    /// One dock per monitor (the primary's only with `monitors: "primary"`), from scratch (startup, monitors plugged / unplugged / rescaled).
    fn rebuild_docks(&mut self) {
        self.docks.clear(); // drops their appbars and fullscreen watches
        self.tray.close(); // its panel hangs off a dock
        self.widgets.close(); // so does a widget's popover
        self.close_popups(); // P6
        let mut mons = dock::monitors();
        // "primary": the main monitor's dock only (kept all if Windows reports no primary).
        if self.settings.monitors == "primary" && mons.iter().any(|m| m.key == "main") {
            mons.retain(|m| m.key == "main");
        }
        let scale = mons.iter().map(|m| m.scale).fold(1.0, f32::max);
        self.apps.set_docks(&mons); // P2
        self.apps.set_icon_px(icon_px(&self.settings, scale));
        for m in mons {
            let mut d = Dock::new(m, &self.settings, &self.apps, self.args.shell, self.args.lift);
            // No fallback poll: as appbars the docks get ABN_FULLSCREENAPP (see on_msg).
            // ponytail: with --dev-overlay (no appbar) a browser's F11 isn't seen until the next window event.
            apps::watch_fullscreen(d.hwnd().0 as isize, None);
            self.widgets.apply(&d.ui); // P5: the shared content model, then where each card goes
            d.set_widgets(self.widgets.layout());
            self.tray.apply(&d.ui); // P4
            d.set_tray_width(self.tray.width());
            self.docks.push(d);
        }
        apps::wake(); // a fullscreen app may already be up
    }

    pub fn on_event(&mut self, e: Event) {
        self.widgets.on_event(&e); // P5: each widget writes its own row
        self.sync_widgets();
        if let Event::Foreground(_) = e {
            self.tray.foreground(); // P4: an app's tray menu may have closed
        }
        match e {
            // P2: the active-app mark.
            Event::Foreground(h) => {
                if self.apps.set_active(h) {
                    self.refresh_tiles();
                }
            }
            Event::Windows => {
                if self.apps.refresh() {
                    self.refresh_tiles();
                }
            }
            Event::Fullscreen { dock, full } => {
                if let Some(d) = self.docks.iter_mut().find(|d| d.hwnd().0 as isize == dock) {
                    d.set_hidden(full);
                }
                let seen = self.docks.iter().any(|d| !d.hidden);
                self.widgets.set_seen(seen); // P5
                if full {
                    self.close_popups(); // P6
                }
            }
            Event::Settings(s) => {
                // P6: previews are built from the old settings. The menu stays: its quick toggles
                // (menu.rs `Cmd::Set`) are what changed them, and it already shows the new state.
                self.preview.hide();
                self.rebuild |= self.settings.monitors != s.monitors; // docks come and go: from scratch
                self.settings = s;
                if self.settings.start_menu == "windows" {
                    self.start_menu.close(); // P8
                }
                crate::keyhook::set(self.settings.start_menu != "windows");
                self.apps.set_settings(&self.settings); // P2
                let scale = self.docks.iter().map(|d| d.mon.scale).fold(1.0, f32::max);
                self.apps.set_icon_px(icon_px(&self.settings, scale));
                self.widgets.sync(&self.settings);
                self.tray.set_style(&self.settings); // P4
                for d in &mut self.docks {
                    d.configure(&self.settings);
                    d.set_tiles(&self.apps);
                }
                self.sync_widgets();
            }
            Event::Tray => {
                self.tray.on_changed();
                self.sync_tray();
            }
            Event::Wallpaper => {
                if crate::bar::glass::wallpaper_changed() {
                    for d in &mut self.docks {
                        d.refresh_glass(true);
                    }
                }
            }
            // P5: the rest go to widgets (above).
            _ => {}
        }
    }

    pub fn on_msg(&mut self, h: HWND, m: Msg) {
        match m {
            Msg::Displays => {
                self.rebuild = true;
                self.widgets.on_event(&Event::Displays); // the display widget re-reads its monitors
            }
            Msg::TaskbarCreated => {
                if self.args.shell {
                    taskbar::explorer_restarted();
                    for d in &mut self.docks {
                        d.reserve_again();
                    }
                }
            }
            // A fullscreen app opened / closed on this appbar's monitor (also browser F11, which
            // window events miss): re-check now.
            Msg::Appbar(code) if code == ABN_FULLSCREENAPP => apps::wake(),
            Msg::Appbar(_) => {}
            // P5: resume from sleep / clock changed: the clock re-reads the time now.
            Msg::TimeChanged => {
                self.widgets.wake_due(Instant::now(), true);
                self.sync_widgets();
            }
            _ if self.widgets.owns(h) => {
                self.widgets.pop_msg(m); // P5: a widget's popover
                self.sync_widgets();
            }
            _ if self.tray.owns(h) => {
                self.tray.panel_msg(m); // P4: the hidden-icons panel
                self.sync_tray();
            }
            // P6: the context menu and the previews popup.
            _ if self.menu.owns(h) => {
                match self.menu.msg(m) {
                    Some((menu::Cmd::Classic, dock)) => self.open_start(&dock), // P8
                    Some((cmd, dock)) => {
                        if cmd.run(&mut self.apps, &dock) {
                            self.refresh_tiles();
                        }
                    }
                    None => {}
                }
            }
            _ if self.start_menu.owns(h) => self.start_menu.msg(m, &mut self.apps), // P8
            _ if self.preview.owns(h) => self.preview.msg(m, &self.settings),
            _ => {
                // P6: a press anywhere else on lumbak closes them (the dock never takes the
                // focus, so the menu wouldn't notice).
                if matches!(m, Msg::Down(..)) {
                    self.close_popups();
                }
                let Some(d) = self.docks.iter_mut().find(|d| d.hwnd() == h) else { return };
                let at = menu::At { dock: d.mon.key.clone(), mon: d.mon.rect, scale: d.mon.scale, hz: d.mon.hz, up: self.settings.position != Position::Top };
                match d.on_msg(m) {
                    // P2 (a click may move the active mark; a drag reorders live, saves on drop)
                    Some(Action::Click(i)) => {
                        if self.apps.click(&d.mon.key, i) {
                            self.refresh_tiles();
                        }
                    }
                    Some(Action::Start) if self.settings.start_menu != "windows" => self.start_menu.toggle(&mut self.apps, d.tray_ctx().bar, d.start_x(), &at, &self.settings), // P8
                    Some(Action::Start) => self.apps.start_click(),
                    Some(Action::ShowDesktop) => apps::toggle_desktop(),
                    Some(Action::Reorder(from, to)) => {
                        self.apps.reorder(&d.mon.key, from, to);
                        d.set_tiles(&self.apps);
                    }
                    Some(Action::Drop) => self.apps.save(),
                    // P6
                    Some(Action::Menu(on)) => {
                        let es = menu::spanish(&self.settings.lang);
                        let items = match on {
                            MenuAt::App(i) => self.apps.view(&d.mon.key).get(i).filter(|t| !t.leaving).map_or_else(Vec::new, |t| {
                                let wins: Vec<_> = t.wins.iter().map(|w| (w.hwnd, w.title.clone())).collect();
                                menu::app_items(es, &t.app, &t.name, t.img.clone(), self.apps.is_pinned(&t.app), &wins)
                            }),
                            MenuAt::Start => menu::start_items(es, &self.settings),
                            MenuAt::Bar => menu::dock_items(es, &self.settings),
                        };
                        self.preview.hide();
                        self.menu.show(items, at, &self.settings);
                    }
                    Some(Action::Hover(i)) => {
                        if !self.menu.is_open() && !self.start_menu.is_open() {
                            self.preview.hover(&self.apps, &self.settings, d, i);
                        }
                    }
                    Some(Action::Tray(t)) => self.tray.input(d, t), // P4
                    // P5 (a right click here is where P6's widget menu goes)
                    Some(Action::Widget(slot, ev)) => {
                        let a = slot.and_then(|s| d.widget_anchor(s));
                        self.widgets.input(d.hwnd(), slot, a, ev);
                        // P6: the widget's menu.
                        if let (WIn::Up(Button::Right, ..), Some(id)) = (ev, slot.and_then(|s| self.widgets.id(s))) {
                            let items = menu::widget_items(menu::spanish(&self.settings.lang), &self.settings, id);
                            self.preview.hide();
                            self.menu.show(items, at, &self.settings);
                        }
                    }
                    None => {}
                }
                self.sync_tray();
                self.sync_widgets();
            }
        }
    }

    /// P4: the tray row's width changed: every dock makes room for it.
    fn sync_tray(&mut self) {
        if let Some(w) = self.tray.take_width() {
            for d in &mut self.docks {
                d.set_tray_width(w);
            }
        }
    }

    /// P5: a widget's width (or the widget list) changed: every dock lays its cards out again.
    fn sync_widgets(&mut self) {
        if let Some(l) = self.widgets.take_layout() {
            for d in &mut self.docks {
                d.set_widgets(l);
            }
        }
    }

    /// The apps changed (windows, active mark, icons): every dock updates its tiles.
    fn refresh_tiles(&mut self) {
        for d in &mut self.docks {
            d.set_tiles(&self.apps);
        }
        self.preview.sync(&self.apps); // P6
        self.start_menu.icons(&mut self.apps); // P8: its rows' icons arrive this way too
    }

    /// P8: our Start menu over dock `key`'s Start tile (from the tile's context menu).
    fn open_start(&mut self, key: &str) {
        let Some(d) = self.docks.iter().find(|d| d.mon.key == key) else { return };
        let at = menu::At { dock: key.into(), mon: d.mon.rect, scale: d.mon.scale, hz: d.mon.hz, up: self.settings.position != Position::Top };
        self.start_menu.show(&mut self.apps, d.tray_ctx().bar, d.start_x(), &at, &self.settings);
    }

    /// The Win key alone (keyhook.rs): toggle our Start menu on the dock of the pointer's monitor.
    fn start_key(&mut self) {
        if self.start_menu.is_open() {
            return self.start_menu.close();
        }
        let mut p = windows::Win32::Foundation::POINT::default();
        unsafe { _ = GetCursorPos(&mut p) };
        let inside = |d: &&Dock| (d.mon.rect.left..d.mon.rect.right).contains(&p.x) && (d.mon.rect.top..d.mon.rect.bottom).contains(&p.y);
        if let Some(key) = self.docks.iter().find(inside).or(self.docks.first()).map(|d| d.mon.key.clone()) {
            self.open_start(&key);
        }
    }

    /// P6: the context menu, the previews and the peek.
    fn close_popups(&mut self) {
        self.menu.close();
        self.preview.hide();
        self.start_menu.close(); // P8
    }

    /// Animate, draw what changed; how long the loop may sleep (None: until a message).
    fn frame(&mut self) -> Option<Duration> {
        let now = Instant::now();
        let t = (now - self.start).as_secs_f32();
        let a = &self.args;
        if a.quit_after.is_some_and(|q| t >= q) {
            unsafe { PostQuitMessage(0) };
        }
        let sweep = a.sweep_after.filter(|&s| t >= s && t < s + a.sweep_secs).map(|s| ((t - s) * 2.0).sin());
        // First frame after idle: one refresh period, not the whole idle time.
        let fastest = self.docks.iter().map(|d| d.mon.hz).max().unwrap_or(60);
        let dt = if self.animating { (now - self.last).as_secs_f32().min(0.1) } else { 1.0 / fastest as f32 };
        self.last = now;

        // P5: due widgets first, so a card that changed width is laid out before this frame's step.
        self.widgets.wake_due(now, false);
        if let Some(l) = self.widgets.take_layout() {
            for d in &mut self.docks {
                d.set_widgets(l);
            }
        }
        let mut hz = 0;
        for d in &mut self.docks {
            // The synthetic hover is on the primary dock only, like a real pointer.
            if d.step(dt, sweep.filter(|_| d.mon.key == "main")) {
                hz = hz.max(d.mon.hz);
            }
        }
        slint::platform::update_timers_and_animations();
        self.tray.frame(); // P4: timer / mouse-hook flags, popups
        self.widgets.frame(); // P5: popover timers, its window
        hz = hz.max(self.widgets.animating().unwrap_or(0));
        // P6
        self.menu.frame();
        self.preview.frame(&self.apps, &self.settings, &self.docks);
        self.start_menu.frame(&mut self.apps); // P8
        hz = hz.max(self.menu.animating().unwrap_or(0)).max(self.preview.animating().unwrap_or(0)).max(self.start_menu.animating().unwrap_or(0));
        if self.tray.animating() {
            hz = hz.max(fastest);
        }
        if let Some(w) = self.tray.take_width() {
            for d in &mut self.docks {
                d.set_tray_width(w);
            }
        }
        for d in &mut self.docks {
            d.render();
            if d.animating() {
                hz = hz.max(d.mon.hz);
            }
        }
        self.animating = hz > 0;

        let mut wait = if hz > 0 { Some(Duration::from_secs_f64(1.0 / hz as f64)) } else { slint::platform::duration_until_next_timer_update() };
        let mut until = |d: Option<Duration>| {
            if let Some(d) = d {
                wait = Some(wait.map_or(d, |w| w.min(d)));
            }
        };
        until(self.widgets.next_wake().map(|w| w.saturating_duration_since(now)));
        // Pending test deadlines.
        for d in [a.sweep_after, a.sweep_after.map(|s| s + a.sweep_secs), a.quit_after].into_iter().flatten() {
            if d > t {
                until(Some(Duration::from_secs_f32(d - t)));
            }
        }
        wait
    }
}

/// Open the Settings process on `section` ("look", "dock", "start", "widgets"), at a widget
/// (the context menus' `Cmd::Settings`; their quick changes write settings.json themselves).
pub fn open_settings(section: &str, widget: Option<&str>) {
    crate::settings_proc::open_settings_at(Some(section), widget);
}

/// Largest icon a dock can show, physical px: what to extract.
fn icon_px(s: &Settings, scale: f32) -> i32 {
    let mag = if s.magnify { s.magnify_scale.max(1.0) } else { 1.0 };
    (s.icon_size * mag * scale).ceil() as i32
}

/// Until WM_QUIT.
pub fn run(mut app: App) {
    let sleeper = Sleeper::new();
    loop {
        let mut msg = MSG::default();
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == WM_QUIT {
                return;
            }
            unsafe {
                _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        for (h, m) in platform::take_msgs() {
            app.on_msg(h, m);
        }
        platform::drain(|e| app.on_event(e));
        if crate::keyhook::take() && app.settings.start_menu != "windows" {
            app.start_key();
        }
        if app.apps.take_icons() {
            app.refresh_tiles(); // P2: icons the worker finished
        }
        if std::mem::take(&mut app.rebuild) {
            app.rebuild_docks();
        }
        let wait = app.frame();
        sleeper.sleep(wait);
    }
}
