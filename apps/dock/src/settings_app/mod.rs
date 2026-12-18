//! Settings, natively: `lumbak.exe --settings [page [widget]]`, a process of its own next to the
//! bar's (a fault here can't take the taskbar down, and closing it gives all its memory back),
//! built from the bar's own parts: the Win32 platform (a [`Framed`] window), the UI kit and the
//! widgets. One at a time: a second launch hands its page to the open window and exits.
//!
//! Its loop is the bar's in small: the window's messages, the threads' answers, the settings
//! changing on disk (the bar's menu writes them too), then a frame; asleep while nothing moves.
mod cfg;
mod general;

use crate::platform::{self, Framed, Msg, Sleeper};
use crate::popups::quick::kit;
use crate::ui::{Nav, SettingsUi};
use lumbak_core::bus::Event;
use lumbak_core::settings;
use slint::{ComponentHandle, Model};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage, WM_QUIT};

/// Open on `page` (a page's id; a widget's, an app's or a tray icon's id after it), or hand them
/// to the Settings window already open.
pub fn run(page: Option<String>, item: Option<String>) {
    let go = format!("{}\t{}", page.as_deref().unwrap_or_default(), item.as_deref().unwrap_or_default());
    // Held (leaked) until the process exits.
    let second = unsafe { CreateMutexW(None, false, windows::core::w!(r"Local\lumbak-settings")).is_ok() && GetLastError() == ERROR_ALREADY_EXISTS };
    if second {
        // Its window may be a moment from showing (both started at once).
        for _ in 0..30 {
            if platform::send_to_framed(&go) {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        return;
    }
    unsafe {
        _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        _ = OleInitialize(None); // COM (apartment): file dialogs, the startup task
    }
    platform::init();
    settings::watch();
    let s = settings::get();

    let (ui, win) = platform::create(|| SettingsUi::new().unwrap());
    kit::apply(&ui, &s);
    let store = cfg::Store::new(&ui, &s);
    let nav = Navigation::new(&ui);
    let general = general::GeneralPage::new(&ui, &store);
    ui.show().unwrap();
    nav.open(&go);
    let frame = Framed::new(win, "lumbak", (960.0, 680.0), (640.0, 420.0));
    frame.show();

    let sleeper = Sleeper::new();
    'run: loop {
        slint::platform::update_timers_and_animations();
        let mut msg = MSG::default();
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == WM_QUIT {
                break 'run;
            }
            unsafe {
                _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        for (_, m) in platform::take_msgs() {
            match m {
                Msg::Key(k) => frame.key(k, true),
                Msg::KeyUp(k) => frame.key(k, false),
                Msg::Char(u) => frame.char_unit(u),
                // Leaving the window: what's pending is written (the bar's menu may write next).
                Msg::Deactivate => store.flush(true),
                // The animation switch, the accent...: Windows' settings changed.
                Msg::Displays => kit::apply(&ui, &store.current()),
                m => frame.forward(m),
            }
        }
        platform::drain(|e| {
            if let Event::Settings(s) = e {
                store.changed(&s);
                kit::apply(&ui, &store.current());
                general.changed(&s);
            }
        });
        for text in platform::take_sent() {
            nav.open(&text);
        }
        if platform::take_close() {
            break;
        }
        general.frame();
        store.flush(false);
        slint::platform::update_timers_and_animations();
        frame.render();

        let now = Instant::now();
        let mut wait = if frame.win.has_active_animations() { Some(Duration::from_millis(1000 / 60)) } else { slint::platform::duration_until_next_timer_update() };
        if let Some(d) = store.due() {
            let d = d.saturating_duration_since(now);
            wait = Some(wait.map_or(d, |w| w.min(d)));
        }
        sleeper.sleep(wait);
    }
    store.flush(true);
    drop(frame);
}

/// Which page shows: the rail, the tabs, `--settings <page>`. A group opens on the page last seen
/// in it.
struct Navigation {
    ui: slint::Weak<SettingsUi>,
    /// Per rail item, the page last seen in it.
    last: Rc<RefCell<Vec<Option<i32>>>>,
}

impl Navigation {
    fn new(ui: &SettingsUi) -> Self {
        let n = Navigation { ui: ui.as_weak(), last: Default::default() };
        let nav = ui.global::<Nav>();
        let (weak, last) = (n.ui.clone(), n.last.clone());
        nav.on_go(move |i| go(&weak, &last, i));
        let (weak, last) = (n.ui.clone(), n.last.clone());
        nav.on_open_rail(move |r| {
            let Some(ui) = weak.upgrade() else { return };
            let seen = last.borrow().get(r as usize).copied().flatten();
            let first = ui.global::<Nav>().get_pages().iter().position(|p| p.rail == r).map(|i| i as i32);
            if let Some(i) = seen.or(first) {
                go(&weak, &last, i);
            }
        });
        n
    }

    /// "page\titem" (a launch's, a second launch's): that page, if there's one by that id.
    fn open(&self, text: &str) {
        let Some(ui) = self.ui.upgrade() else { return };
        let page = text.split('\t').next().unwrap_or_default();
        // A `lumbak:news` link (the bar's notifications) is page "news".
        let page = page.strip_prefix("lumbak:").map_or(page, |p| p.trim_matches('/'));
        if let Some(i) = ui.global::<Nav>().get_pages().iter().position(|p| p.id.as_str() == page) {
            go(&self.ui, &self.last, i as i32);
        }
    }
}

/// Show page `i`: from the side of the tab picked within a group, from below from another one.
fn go(weak: &slint::Weak<SettingsUi>, last: &Rc<RefCell<Vec<Option<i32>>>>, i: i32) {
    let Some(ui) = weak.upgrade() else { return };
    let nav = ui.global::<Nav>();
    let pages = nav.get_pages();
    let (Some(to), Some(at)) = (pages.row_data(i as usize), pages.row_data(nav.get_page() as usize)) else { return };
    let from = if to.rail != at.rail { 0 } else { (i - nav.get_page()).signum() };
    nav.set_from(from);
    nav.set_page(i);
    let mut l = last.borrow_mut();
    let r = to.rail as usize;
    if l.len() <= r {
        l.resize(r + 1, None);
    }
    l[r] = Some(i);
}
