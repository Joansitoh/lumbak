//! Settings drawn in memory, no window: its keyboard use as a test, and its pages as pictures to
//! look at (`shots`, run by hand).
use super::{Navigation, preview, themes};
use crate::platform;
use crate::popups::quick::kit;
use crate::ui::{Cfg, KitSheets, Search, SettingsUi, Themes};
use lumbak_core::settings::Settings;
use slint::platform::software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor};
use slint::platform::{Key, Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, Model, PhysicalSize};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_TAB};

struct Memory(Instant);

impl Platform for Memory {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(platform::new_window())
    }
    fn duration_since_start(&self) -> Duration {
        self.0.elapsed()
    }
}

/// Settings on a `w` x `h` picture, with settings `s`.
struct Page {
    ui: SettingsUi,
    win: Rc<MinimalSoftwareWindow>,
    px: RefCell<Vec<PremultipliedRgbaColor>>,
    w: u32,
}

impl Page {
    fn new(s: &Settings, w: u32, h: u32) -> Self {
        slint::platform::set_platform(Box::new(Memory(Instant::now()))).unwrap();
        let (ui, win) = platform::create(|| SettingsUi::new().unwrap());
        kit::apply(&ui, s);
        win.set_size(PhysicalSize::new(w, h));
        ui.show().unwrap();
        win.dispatch_event(WindowEvent::WindowActiveChanged(true));
        Page { ui, win, px: RefCell::new(vec![Default::default(); (w * h) as usize]), w }
    }

    fn draw(&self) {
        slint::platform::update_timers_and_animations();
        self.win.draw_if_needed(|r| {
            r.render(&mut self.px.borrow_mut(), self.w as usize);
        });
    }

    fn press(&self, vk: u16) {
        platform::refocus(&self.win);
        platform::key(&self.win, vk.into(), true);
        platform::key(&self.win, vk.into(), false);
        self.draw();
    }

    fn typed(&self, c: char) {
        platform::text(&self.win, c);
        self.draw();
    }

    /// Where the focused element starts, from the window's left.
    fn focus_x(&self) -> f32 {
        let inner = i_slint_core::window::WindowInner::from_pub(self.win.window());
        let item = inner.focus_item.borrow().upgrade();
        item.map_or(-1.0, |i| i.map_to_window(i.geometry().origin).x)
    }
}

#[test]
fn the_keyboard_reaches_every_control() {
    let p = Page::new(&Settings::default(), 1040, 760);
    let nav = Navigation::new(&p.ui);
    let wrote: Rc<RefCell<Vec<String>>> = Rc::default();
    let w = wrote.clone();
    p.ui.global::<Cfg>().on_write_bool(move |k, _| w.borrow_mut().push(k.into()));
    nav.open("dock");
    p.draw();

    // Tab goes through the page's controls and Space presses them.
    for _ in 0..80 {
        p.press(VK_TAB.0);
        if p.focus_x() > 238.0 {
            p.typed(' ');
        }
    }
    let mut keys = wrote.borrow().clone();
    keys.sort();
    keys.dedup();
    assert!(keys.len() >= 3, "switches pressed with the keyboard: {keys:?}");

    // Over a sheet it stays in the sheet, and Esc closes it.
    p.ui.global::<KitSheets>().set_open("welcome".into());
    p.draw();
    for _ in 0..40 {
        p.press(VK_TAB.0);
        assert!(p.focus_x() > 238.0 / 2.0 && !p.ui.global::<KitSheets>().get_open().is_empty());
    }
    p.press(VK_ESCAPE.0);
    assert_eq!(p.ui.global::<KitSheets>().get_open(), "");

    // What had the focus went with the sheet: the window's keys still answer.
    let query: Rc<RefCell<String>> = Rc::default();
    let q = query.clone();
    p.ui.global::<Search>().on_edited(move |t| *q.borrow_mut() = t.into());
    platform::refocus(&p.win);
    let ctrl = slint::SharedString::from(char::from(Key::Control));
    p.win.dispatch_event(WindowEvent::KeyPressed { text: ctrl.clone() });
    p.win.dispatch_event(WindowEvent::KeyPressed { text: "k".into() });
    p.win.dispatch_event(WindowEvent::KeyReleased { text: "k".into() });
    p.win.dispatch_event(WindowEvent::KeyReleased { text: ctrl });
    p.typed('x');
    assert_eq!(*query.borrow(), "x");
}

/// Settings opens on Templates, on screen before Rust wires it: its cards are there all the same.
#[test]
fn templates_fill_when_settings_opens_on_them() {
    let s = Settings::default();
    let p = Page::new(&s, 1040, 760);
    p.draw();
    let store = super::cfg::Store::new(&p.ui, &s);
    let preview = preview::Previewer::new(&p.ui, &store);
    let _themes = themes::ThemesPage::new(&p.ui, &store, &preview);
    p.draw();
    assert!(p.ui.global::<Themes>().get_cards().row_count() > 0);
}

/// Every page as a PNG in the folder `LUMBAK_SHOTS`, to look at a change without opening Settings:
/// `APPDATA=<an empty folder> LUMBAK_SHOTS=<folder> cargo test -p lumbak-dock shots -- --ignored`
/// (that APPDATA: the pages read the settings there, never yours).
#[test]
#[ignore = "writes pictures, for a person to look at"]
fn shots() {
    let out = std::path::PathBuf::from(std::env::var_os("LUMBAK_SHOTS").expect("LUMBAK_SHOTS: where the pictures go"));
    let s = Settings { lang: std::env::var("LUMBAK_LANG").unwrap_or("es".into()), ..lumbak_core::settings::parse(None) };
    let (w, h) = (1040, 2400);
    let p = Page::new(&s, w, h);
    let store = super::cfg::Store::new(&p.ui, &s);
    let nav = Navigation::new(&p.ui);
    let preview = preview::Previewer::new(&p.ui, &store);
    let _themes = themes::ThemesPage::new(&p.ui, &store, &preview);
    let _dock = super::dock::DockPage::new(&p.ui, &store);
    let _start = super::start::StartPage::new(&p.ui, &store);
    let _tray = super::tray::TrayPage::new(&p.ui, &store);
    let _widgets = super::widgets::WidgetsPage::new(&p.ui, &store);
    let catalog = super::catalog::Catalog::new();
    let _icons = super::icons::IconsPage::new(&p.ui, &store, &catalog);
    let _folders = super::folders::FoldersPage::new(&p.ui, &store, &catalog);
    super::look::bind(&p.ui, &store);
    super::debloat::bind(&p.ui);
    for id in ["themes", "look", "icons", "dock", "folders", "widgets", "tray", "start", "notify", "debloat", "general"] {
        nav.open(id);
        // Its entrance is over.
        for _ in 0..20 {
            p.draw();
            std::thread::sleep(Duration::from_millis(20));
        }
        p.press(VK_TAB.0);
        let px = p.px.borrow();
        let bytes: Vec<u8> = px.iter().flat_map(|c| [c.red, c.green, c.blue]).collect();
        let file = std::fs::File::create(out.join(format!("{id}.png"))).unwrap();
        let mut e = png::Encoder::new(std::io::BufWriter::new(file), w, h);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&bytes).unwrap();
    }
}
