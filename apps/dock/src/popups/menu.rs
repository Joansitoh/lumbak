//! P6 — lumbak's context menus (src/lib/menu.ts + the `*Menu` functions of +page.svelte +
//! src/routes/menu). The items are built by pure functions ([`app_items`], [`start_items`],
//! [`dock_items`], [`widget_items`]); each carries a [`Cmd`] that app.rs runs on pick.
//!
//! One `Layered` window ([`MenuUi`]), made on open and dropped on close. Unlike every other
//! popup it takes the focus: that gives it the keyboard, and losing the activation
//! (`Msg::Deactivate`: a click anywhere else, Alt+Tab...) closes it, with no hook and no polling.
//! Clicks on the dock itself don't move the focus (it is NOACTIVATE): app.rs closes it then.
// ponytail: a click on another program's never-activating window (an on-screen keyboard, another
// overlay) leaves the menu up; tray.rs' mouse hook, while open, would cover that if it matters.
//!
//! The dock's quick toggles (position, style, shape, magnification, the Start separator, a
//! widget's place) are `Cmd::Set`: written to settings.json right away (`settings::update`), and
//! the menu stays open with the switch / choice moving. A widget's group edits (order, join /
//! leave, removal) are `Cmd::Set` too, but close the menu (its rows no longer fit).
use crate::apps::Apps;
use crate::platform::{self, Button, Layered, Msg};
use crate::ui::{MenuChoice, MenuColors, MenuRow, MenuUi};
use crate::widgets::{card_key, text_w};
use lumbak_core::shell::apps as core;
use lumbak_core::settings::{self as cfg, Glass, Place, Position, Settings, WIDGET_TYPES, WidgetInstance};
use slint::{Color, ComponentHandle, Image, Model, ModelRc, Timer, TimerMode, VecModel};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::Globalization::GetUserDefaultLocaleName;
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_BACK, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_UP};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, PostQuitMessage};

/// "Run…" (the shell's Run dialog).
const RUN: &str = "shell:::{2559a1f3-21d7-11d4-bdaf-00c04f60b9f0}";

/// What picking an item does.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Activate(isize),
    Launch(String),
    /// Pin / unpin this app (state.json).
    TogglePin(String),
    /// (app, name, pin): lumbak's Start menu pins (state.json).
    StartPin(String, String, bool),
    Minimize(Vec<isize>),
    Close(Vec<isize>),
    /// Windows' Start.
    Start,
    /// lumbak's own Start menu (start.rs); app.rs opens it.
    Classic,
    /// The Settings process, on this section (and widget).
    Settings(&'static str, Option<String>),
    /// Change settings.json in place; the menu stays open (unless `Edit::closes`).
    Set(Edit),
    Quit,
}

/// A quick settings change from a menu.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Position(Position),
    Style(&'static str),
    /// (floating, full width): Centred (true, false), Full width (true, true), Attached (false, true).
    Shape(bool, bool),
    Magnify,
    StartSeparator,
    Place(String, Place),
    /// Widget group edits (src/lib/widgets/index.ts), by instance id.
    Remove(String),
    /// Join `.0` to `.1`'s group.
    Join(String, String),
    Leave(String),
    /// Swap with the neighbour in its group: right (true) or left.
    Move(String, bool),
}

/// A fresh group name (index.ts `joinCard`: `g` + the time; any unused name does).
fn new_group() -> String {
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    format!("g{ms:x}")
}

impl Edit {
    fn apply(&self, s: &mut Settings) {
        match self {
            Edit::Position(p) => s.position = *p,
            // Like settings.ts `withStyle`: the preset's glass comes along.
            Edit::Style(k) => (s.style, s.glass) = ((*k).into(), Glass::preset(k)),
            // Spread is a Centred-only variant: the other two shapes turn it off.
            Edit::Shape(f, fw) => {
                (s.floating, s.full_width) = (*f, *fw);
                s.spread &= *f && !*fw;
            }
            Edit::Magnify => s.magnify ^= true,
            Edit::StartSeparator => s.start_separator ^= true,
            Edit::Place(id, p) => s.widgets.iter_mut().filter(|w| w.id == *id).for_each(|w| w.place = *p),
            Edit::Remove(id) => s.widgets.retain(|w| w.id != *id),
            // joinCard: to the end of the target's group (made if needed); the group keeps its spot.
            Edit::Join(id, to) => {
                let (Some(wi), Some(ti)) = (s.widgets.iter().position(|w| w.id == *id), s.widgets.iter().position(|w| w.id == *to)) else { return };
                let old = card_key(&s.widgets[ti]);
                let t = &s.widgets[ti];
                let group = t.group.clone().filter(|g| t.place == Place::Bubble && !g.is_empty()).unwrap_or_else(new_group);
                for i in [ti, wi] {
                    (s.widgets[i].place, s.widgets[i].group) = (Place::Bubble, Some(group.clone()));
                }
                let new = card_key(&s.widgets[ti]);
                s.bubble_order.iter_mut().filter(|k| **k == old).for_each(|k| *k = new.clone());
                let w = s.widgets.remove(wi);
                let at = s.widgets.iter().rposition(|x| x.group.as_ref() == Some(&group)).map_or(s.widgets.len(), |i| i + 1);
                s.widgets.insert(at, w);
            }
            // leaveCard: a group of its own, right after the one it leaves.
            Edit::Leave(id) => {
                let Some(w) = s.widgets.iter_mut().find(|w| w.id == *id) else { return };
                let old = card_key(w);
                w.group = None;
                let new = card_key(w);
                s.bubble_order.retain(|k| *k != new);
                if let Some(at) = s.bubble_order.iter().position(|k| *k == old) {
                    s.bubble_order.insert(at + 1, new);
                }
            }
            // A group's order is its widgets' order in the list.
            Edit::Move(id, right) => {
                let Some(w) = s.widgets.iter().find(|w| w.id == *id) else { return };
                let key = card_key(w);
                let group: Vec<usize> = (0..s.widgets.len()).filter(|&i| s.widgets[i].place == Place::Bubble && card_key(&s.widgets[i]) == key).collect();
                let Some(a) = group.iter().position(|&i| s.widgets[i].id == *id) else { return };
                let b = if *right { a + 1 } else { a.wrapping_sub(1) };
                if let Some(&j) = group.get(b) {
                    s.widgets.swap(group[a], j);
                }
            }
        }
    }

    /// Group edits change the menu's own rows: it closes instead of staying up.
    fn closes(&self) -> bool {
        matches!(self, Edit::Remove(_) | Edit::Join(..) | Edit::Leave(_) | Edit::Move(..))
    }

    /// Whether this item reads as on (checked switch, picked choice, ticked style) in `s`.
    fn on(&self, s: &Settings) -> bool {
        match self {
            Edit::Position(p) => s.position == *p,
            Edit::Style(k) => s.style == *k,
            // Attached is attached whatever full_width says.
            Edit::Shape(f, fw) => s.floating == *f && (!*f || s.full_width == *fw),
            Edit::Magnify => s.magnify,
            Edit::StartSeparator => s.start_separator,
            Edit::Place(id, p) => s.widgets.iter().any(|w| w.id == *id && w.place == *p),
            Edit::Remove(_) | Edit::Join(..) | Edit::Leave(_) | Edit::Move(..) => false,
        }
    }
}

impl Cmd {
    /// Run it for the menu of dock `dock`. True: the dock's tiles changed.
    pub fn run(self, apps: &mut Apps, dock: &str) -> bool {
        match self {
            Cmd::Activate(h) => core::activate(h),
            Cmd::Launch(a) => core::launch(a),
            Cmd::TogglePin(a) => {
                // By app, not by index: the list may have changed while the menu was open.
                if let Some(i) = apps.view(dock).iter().position(|t| *t.app == *a) {
                    apps.toggle_pin(dock, i);
                    return true;
                }
            }
            Cmd::StartPin(a, n, on) => lumbak_core::shell::startdata::set_start_pin(&a, &n, on),
            Cmd::Minimize(w) => w.into_iter().for_each(core::minimize),
            Cmd::Close(w) => w.into_iter().for_each(core::close_window),
            Cmd::Start => apps.start_click(),
            Cmd::Classic => {}
            Cmd::Settings(section, widget) => crate::app::open_settings(section, widget.as_deref()),
            Cmd::Set(e) => {
                if let Err(err) = cfg::update(|s| e.apply(s)) {
                    eprintln!("settings.json: {err}");
                }
            }
            Cmd::Quit => unsafe { PostQuitMessage(0) },
        }
        false
    }
}

pub enum Item {
    Sep,
    Header { title: String, sub: String, img: Image, icon: &'static str, logo: bool },
    /// A row of mutually exclusive options: (label, on, what picking it does).
    Choices(Vec<(String, bool, Cmd)>),
    Row(Row),
}

pub struct Row {
    pub label: String,
    /// SVG path commands ("" none).
    pub icon: &'static str,
    pub check: Option<bool>,
    pub danger: bool,
    /// A submenu (then `cmd` is None).
    pub sub: Vec<Item>,
    pub cmd: Option<Cmd>,
}

fn entry(label: impl Into<String>, icon: &'static str, cmd: Cmd) -> Row {
    Row { label: label.into(), icon, check: None, danger: false, sub: Vec::new(), cmd: Some(cmd) }
}

fn row(label: impl Into<String>, icon: &'static str, cmd: Cmd) -> Item {
    Item::Row(entry(label, icon, cmd))
}

fn danger(label: &str, icon: &'static str, cmd: Cmd) -> Item {
    Item::Row(Row { danger: true, ..entry(label, icon, cmd) })
}

fn switch(label: &str, icon: &'static str, on: bool, cmd: Cmd) -> Item {
    Item::Row(Row { check: Some(on), ..entry(label, icon, cmd) })
}

/// menu.ts ICONS as path commands (circles and rects spelled out).
pub mod icon {
    pub const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";
    pub const SETTINGS: &str = "M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z";
    pub const SLIDERS: &str = "M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12 M14 6a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M8 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M16 18a2 2 0 1 0 4 0a2 2 0 1 0-4 0";
    pub const PIN: &str = "M12 17v5M8 3h8l-1 6 3 4H6l3-4z";
    pub const UNPIN: &str = "M12 17v5M8 3h8l-1 6 3 4H6l3-4zM3 3l18 18";
    pub const PLUS: &str = "M12 5v14M5 12h14";
    pub const WINDOW: &str = "M5.5 4h13a2.5 2.5 0 0 1 2.5 2.5v11a2.5 2.5 0 0 1-2.5 2.5h-13a2.5 2.5 0 0 1-2.5-2.5v-11a2.5 2.5 0 0 1 2.5-2.5z M3 9h18";
    pub const NEW_WINDOW: &str = "M5.5 7h9a2.5 2.5 0 0 1 2.5 2.5v8a2.5 2.5 0 0 1-2.5 2.5h-9a2.5 2.5 0 0 1-2.5-2.5v-8a2.5 2.5 0 0 1 2.5-2.5z M7 7V5.5A1.5 1.5 0 0 1 8.5 4H19.5A1.5 1.5 0 0 1 21 5.5V15a1.5 1.5 0 0 1-1.5 1.5H17M10 11v5M7.5 13.5h5";
    pub const CLOSE: &str = "M6 6l12 12M18 6L6 18";
    pub const MINIMIZE: &str = "M5 12h14";
    pub const OPEN: &str = "M14 4h6v6M20 4l-9 9M18 14v4.5A1.5 1.5 0 0 1 16.5 20h-11A1.5 1.5 0 0 1 4 18.5v-11A1.5 1.5 0 0 1 5.5 6H10";
    pub const TRASH: &str = "M4 7h16M9 7V4.5h6V7M6.5 7l1 13h9l1-13";
    pub const PALETTE: &str = "M12 3a9 9 0 1 0 0 18c1.1 0 1.6-.8 1.6-1.6 0-.5-.2-.8-.4-1.1-.3-.4-.4-.7-.4-1.1 0-.9.7-1.6 1.6-1.6H16a5 5 0 0 0 5-5c0-4.2-4-7.6-9-7.6z M6.5 11.5a1 1 0 1 0 2 0a1 1 0 1 0-2 0 M9.5 7.5a1 1 0 1 0 2 0a1 1 0 1 0-2 0 M14.5 8a1 1 0 1 0 2 0a1 1 0 1 0-2 0";
    pub const WIDTH: &str = "M3 12h18M7 8l-4 4 4 4M17 8l4 4-4 4";
    pub const MAGNIFY: &str = "M4 11a7 7 0 1 0 14 0a7 7 0 1 0-14 0 M20 20l-4-4M11 8v6M8 11h6";
    pub const POWER: &str = "M12 3v8M6.4 6.4a8 8 0 1 0 11.2 0";
    pub const GAUGE: &str = "M4 18a8 8 0 1 1 16 0M12 18l4-6";
    pub const FOLDER: &str = "M3 7.5A1.5 1.5 0 0 1 4.5 6H9l2 2.5h8.5A1.5 1.5 0 0 1 21 10v8.5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5z";
    pub const RUN: &str = "M5 6l6 6-6 6M13 18h6";
    pub const WINDOWS: &str = "M3 3h8v8H3z M13 3h8v8h-8z M3 13h8v8H3z M13 13h8v8h-8z";
    pub const WIDGETS: &str = "M5 3.5h4a1.5 1.5 0 0 1 1.5 1.5v4a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 9V5A1.5 1.5 0 0 1 5 3.5z M13.5 7a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0-7 0 M5 13.5h4a1.5 1.5 0 0 1 1.5 1.5v4a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 19v-4A1.5 1.5 0 0 1 5 13.5z M15 13.5h4a1.5 1.5 0 0 1 1.5 1.5v4a1.5 1.5 0 0 1-1.5 1.5h-4a1.5 1.5 0 0 1-1.5-1.5v-4a1.5 1.5 0 0 1 1.5-1.5z";
}

/// A widget type's name (en, es) and its icon (src/lib/widgets/<type>/index.ts, i18n.ts).
fn widget_def(kind: &str) -> (&'static str, &'static str, &'static str) {
    match kind {
        "ai" => ("AI usage", "Uso de IA", "M12 3.5a8.5 8.5 0 1 1-8.5 8.5 M12 7.5a4.5 4.5 0 1 1-4.5 4.5 M4.5 4.5l2 2M3 9h2.2M9 3v2.2"),
        "clock" => ("Clock", "Reloj", "M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0-17 0 M12 7.5V12l3 2"),
        "media" => ("Now playing", "Reproduciendo", "M9 18V5.5l11-2V16 M4 18a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0 M15 16a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0"),
        "display" => ("Display", "Pantalla", "M12 8.25a3.75 3.75 0 1 0 0 7.5a3.75 3.75 0 1 0 0-7.5z M12 3v1.5 M12 19.5V21 M3 12h1.5 M19.5 12H21 M5.64 5.64l1.06 1.06 M17.3 17.3l1.06 1.06 M5.64 18.36l1.06-1.06 M17.3 6.7l1.06-1.06"),
        "sound" => ("Sound", "Sonido", "M4 9.5h3.5L12 5.5v13l-4.5-4H4z M15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"),
        "system" => ("System", "Sistema", "M8.5 6h7A2.5 2.5 0 0 1 18 8.5v7a2.5 2.5 0 0 1-2.5 2.5h-7A2.5 2.5 0 0 1 6 15.5v-7A2.5 2.5 0 0 1 8.5 6z M9.5 9.5h5v5h-5z M9.5 2.5V6M14.5 2.5V6M9.5 18v3.5M14.5 18v3.5M2.5 9.5H6M2.5 14.5H6M18 9.5h3.5M18 14.5h3.5"),
        _ => ("Weather", "Tiempo", "M12.5 8.5a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M15.5 3v1M21 8.5h-1M19.4 4.6l-.7.7 M7 20h8.5a3.5 3.5 0 0 0 .5-6.97A4.8 4.8 0 0 0 7 13.6a3.2 3.2 0 0 0 0 6.4z"),
    }
}

/// `Settings::lang`, "auto" following Windows.
pub fn spanish(lang: &str) -> bool {
    match lang {
        "es" => true,
        "en" => false,
        _ => {
            let mut buf = [0u16; 85];
            let n = unsafe { GetUserDefaultLocaleName(&mut buf) };
            n > 2 && String::from_utf16_lossy(&buf[..2]).eq_ignore_ascii_case("es")
        }
    }
}

/// +page.svelte `appMenu`. `wins`: (hwnd, title).
pub fn app_items(es: bool, app: &str, name: &str, img: Image, pinned: bool, wins: &[(isize, String)]) -> Vec<Item> {
    let t = |en: &'static str, sp: &'static str| if es { sp } else { en };
    let n = wins.len();
    let sub = match n {
        0 => t("Not running", "No está abierta").to_string(),
        1 => t("1 window", "1 ventana").to_string(),
        _ => format!("{n} {}", t("windows", "ventanas")),
    };
    let all = || wins.iter().map(|w| w.0).collect::<Vec<_>>();
    let mut m = vec![Item::Header { title: name.into(), sub, img, icon: "", logo: false }, Item::Sep];
    // Several windows: jump straight to one.
    if n > 1 {
        m.extend(wins.iter().map(|(h, title)| row(if title.is_empty() { name } else { title }, icon::WINDOW, Cmd::Activate(*h))));
        m.push(Item::Sep);
    }
    m.push(if n > 0 {
        row(t("New window", "Nueva ventana"), icon::NEW_WINDOW, Cmd::Launch(app.into()))
    } else {
        row(t("Open", "Abrir"), icon::OPEN, Cmd::Launch(app.into()))
    });
    m.push(if pinned {
        row(t("Unpin from the dock", "Quitar del dock"), icon::UNPIN, Cmd::TogglePin(app.into()))
    } else {
        row(t("Pin to the dock", "Fijar en el dock"), icon::PIN, Cmd::TogglePin(app.into()))
    });
    // ponytail: reads state.json per menu open (tiny); a caller-passed flag if it ever shows.
    m.push(if cfg::load_state().start_pins.iter().any(|k| k == app) {
        row(t("Unpin from Start", "Quitar de Inicio"), icon::UNPIN, Cmd::StartPin(app.into(), name.into(), false))
    } else {
        row(t("Pin to Start", "Fijar en Inicio"), icon::PIN, Cmd::StartPin(app.into(), name.into(), true))
    });
    if n > 1 {
        m.push(row(t("Minimize all", "Minimizar todas"), icon::MINIMIZE, Cmd::Minimize(all())));
    }
    if n > 0 {
        m.push(Item::Sep);
        let label = if n > 1 { t("Close all windows", "Cerrar todas las ventanas") } else { t("Close window", "Cerrar ventana") };
        m.push(danger(label, icon::CLOSE, Cmd::Close(all())));
    }
    m
}

/// +page.svelte `startMenu`.
pub fn start_items(es: bool, s: &Settings) -> Vec<Item> {
    let t = |en: &'static str, sp: &'static str| if es { sp } else { en };
    let launch = |a: &str| Cmd::Launch(a.into());
    let mut m = vec![row(t("Open Start", "Abrir Inicio"), icon::WINDOWS, if s.start_menu != "windows" { Cmd::Classic } else { Cmd::Start })];
    if s.start_menu != "windows" {
        m.push(row(t("Open Windows Start", "Abrir Inicio de Windows"), icon::WINDOWS, Cmd::Start));
    }
    m.extend([
        Item::Sep,
        row(t("Windows settings", "Configuración de Windows"), icon::SETTINGS, launch("ms-settings:")),
        row(t("Task Manager", "Administrador de tareas"), icon::GAUGE, launch("taskmgr.exe")),
        row(t("File Explorer", "Explorador de archivos"), icon::FOLDER, launch("explorer.exe")),
        row(t("Run…", "Ejecutar…"), icon::RUN, launch(RUN)),
        Item::Sep,
    ]);
    // Only a centred dock splits Start off (dock.rs `configure`).
    if !(s.split_start && s.floating && !s.full_width) {
        m.push(switch(t("Separator after Start", "Separador tras Inicio"), "", s.start_separator, Cmd::Set(Edit::StartSeparator)));
    }
    m.push(row(t("Customize this button…", "Personalizar este botón…"), icon::SLIDERS, Cmd::Settings("start", None)));
    m
}

/// +page.svelte `dockMenu`.
pub fn dock_items(es: bool, s: &Settings) -> Vec<Item> {
    let t = |en: &'static str, sp: &'static str| if es { sp } else { en };
    let look = || Cmd::Settings("look", None);
    let dock = || Cmd::Settings("dock", None);
    let styles = [
        ("glass", t("Liquid Glass", "Cristal líquido")),
        ("clear", t("Clear", "Transparente")),
        ("frosted", t("Frosted", "Esmerilado")),
        ("midnight", t("Midnight", "Medianoche")),
        ("black", t("Black", "Negro")),
        ("white", t("White", "Blanco")),
    ];
    // Dock.svelte's three shapes.
    let shapes = [(true, false, t("Centred", "Centrada")), (true, true, t("Full width", "Ancho completo")), (false, true, t("Attached to the edge", "Pegada al borde"))];
    vec![
        Item::Header { title: "lumbak".into(), sub: String::new(), img: Image::default(), icon: "", logo: true },
        Item::Sep,
        row(t("lumbak settings…", "Ajustes de lumbak…"), icon::SETTINGS, dock()),
        row("Widgets…", icon::WIDGETS, Cmd::Settings("widgets", None)),
        Item::Sep,
        Item::Choices(vec![
            (t("Bottom", "Abajo").into(), s.position == Position::Bottom, Cmd::Set(Edit::Position(Position::Bottom))),
            (t("Top", "Arriba").into(), s.position == Position::Top, Cmd::Set(Edit::Position(Position::Top))),
        ]),
        Item::Row(Row {
            sub: styles.iter().map(|&(k, name)| row(name, if s.style == k { icon::CHECK } else { "" }, Cmd::Set(Edit::Style(k)))).collect(),
            cmd: None,
            ..entry(t("Style", "Estilo"), icon::PALETTE, look())
        }),
        Item::Row(Row {
            sub: shapes.iter().map(|&(f, fw, name)| row(name, if Edit::Shape(f, fw).on(s) { icon::CHECK } else { "" }, Cmd::Set(Edit::Shape(f, fw)))).collect(),
            cmd: None,
            ..entry(t("Shape", "Forma"), icon::WIDTH, dock())
        }),
        switch(t("Magnification", "Efecto lupa"), icon::MAGNIFY, s.magnify, Cmd::Set(Edit::Magnify)),
        Item::Sep,
        danger(t("Quit lumbak", "Salir de lumbak"), icon::POWER, Cmd::Quit),
    ]
}

/// +page.svelte `widgetMenu` for instance `id`. Empty: no such widget.
pub fn widget_items(es: bool, s: &Settings, id: &str) -> Vec<Item> {
    let t = |en: &'static str, sp: &'static str| if es { sp } else { en };
    let known = |w: &&WidgetInstance| WIDGET_TYPES.contains(&w.kind.as_str());
    let Some(w) = s.widgets.iter().filter(known).find(|w| w.id == id) else { return Vec::new() };
    let card_of = |w: &WidgetInstance| -> Vec<&WidgetInstance> {
        s.widgets.iter().filter(|x| if w.place == Place::Bubble { x.place == Place::Bubble && card_key(x) == card_key(w) } else { x.id == w.id }).collect()
    };
    let name = |w: &WidgetInstance| {
        let d = widget_def(&w.kind);
        if es { d.1 } else { d.0 }
    };
    let edit = || Cmd::Settings("widgets", Some(w.id.clone()));
    let card = card_of(w);
    let at = card.iter().position(|x| x.id == w.id).unwrap_or(0);
    let places = [(Place::Dock, "Dock", "Dock"), (Place::Bubble, "Bubble", "Burbuja"), (Place::Tray, "Tray", "Bandeja")];
    let mut m = vec![
        Item::Header { title: name(w).into(), sub: String::new(), img: Image::default(), icon: widget_def(&w.kind).2, logo: false },
        Item::Sep,
        row(t("Configure widget…", "Configurar widget…"), icon::SLIDERS, edit()),
        Item::Choices(places.iter().map(|&(p, en, sp)| ((if es { sp } else { en }).into(), w.place == p, Cmd::Set(Edit::Place(w.id.clone(), p)))).collect()),
        Item::Sep,
    ];
    if card.len() > 1 {
        if at > 0 {
            m.push(row(t("Move left in the group", "Mover a la izquierda"), "", Cmd::Set(Edit::Move(w.id.clone(), false))));
        }
        if at + 1 < card.len() {
            m.push(row(t("Move right in the group", "Mover a la derecha"), "", Cmd::Set(Edit::Move(w.id.clone(), true))));
        }
        m.push(row(t("Take out of the group", "Sacar del grupo"), icon::UNPIN, Cmd::Set(Edit::Leave(w.id.clone()))));
    }
    // Every other group (or lone widget) this one could join.
    let mut targets: Vec<(String, &WidgetInstance)> = Vec::new();
    for x in s.widgets.iter().filter(known).filter(|x| !card.iter().any(|c| c.id == x.id)) {
        let k = if x.place == Place::Bubble { card_key(x) } else { x.id.clone() };
        match targets.iter_mut().find(|t| t.0 == k) {
            Some(t) => t.1 = x,
            None => targets.push((k, x)),
        }
    }
    for (_, x) in targets {
        let names: Vec<&str> = card_of(x).into_iter().map(name).collect();
        m.push(row(format!("{} {}", t("Join with", "Juntar con"), names.join(" + ")), icon::PLUS, Cmd::Set(Edit::Join(w.id.clone(), x.id.clone()))));
    }
    // (Tauri shows two separators in a row when there is nothing between them; one is enough.)
    if !matches!(m.last(), Some(Item::Sep)) {
        m.push(Item::Sep);
    }
    m.extend([
        row(t("Add widget…", "Añadir widget…"), icon::PLUS, Cmd::Settings("widgets", None)),
        Item::Sep,
        danger(t("Remove widget", "Quitar widget"), icon::TRASH, Cmd::Set(Edit::Remove(w.id.clone()))),
    ]);
    m
}

/* ---------------- layout ---------------- */

/// Transparent margin around the boxes, for their shadow.
const PAD: f32 = 14.0;
const SUB_W: f32 = 220.0;
/// Between the menu and its submenu.
const SUB_GAP: f32 = 4.0;
const MIN_W: f32 = 220.0;
const MAX_W: f32 = 320.0;
/// Border + padding around the rows.
const EDGE: f32 = 6.0;

fn height(it: &Item) -> f32 {
    match it {
        Item::Sep => 9.0,
        Item::Header { .. } => 44.0,
        Item::Choices(_) => 34.0,
        Item::Row(_) => 32.0,
    }
}

fn box_h(items: &[Item]) -> f32 {
    2.0 * EDGE + items.iter().map(height).sum::<f32>()
}

/// Width a box needs (max-content between the CSS min and max widths).
fn box_w(items: &[Item]) -> f32 {
    let need = items.iter().map(|it| match it {
        Item::Sep => 0.0,
        Item::Header { title, sub, .. } => 52.0 + text_w(title, 13.0, 600).max(text_w(sub, 11.5, 400)),
        Item::Choices(c) => 10.0 + c.iter().map(|c| text_w(&c.0, 12.0, 600) + 22.0).fold(0.0, f32::max) * c.len() as f32,
        Item::Row(r) => 46.0 + text_w(&r.label, 13.0, 400) + if r.check.is_some() { 36.0 } else { 0.0 } + if r.sub.is_empty() { 0.0 } else { 24.0 },
    });
    (need.fold(0.0, f32::max) + 2.0 * EDGE).ceil().clamp(MIN_W, MAX_W)
}

/// Where the window goes (menu.rs `menu_place`): its corner at the pointer `at`, opening upwards
/// when `up`, inside the monitor. `size` / `side` physical px, `side`: extra room for submenus, on
/// the right, or on the left near the right edge so the menu itself stays at the pointer (true).
fn place(at: POINT, size: SIZE, side: i32, up: bool, mon: RECT) -> (POINT, bool) {
    let x = at.x.clamp(mon.left, (mon.right - size.cx).max(mon.left));
    let y = if up { at.y - size.cy } else { at.y }.clamp(mon.top, (mon.bottom - size.cy).max(mon.top));
    let flip = side > 0 && x + size.cx + side > mon.right;
    (POINT { x: if flip { x - side } else { x }, y }, flip)
}

/// The entry at `y` (box coords): rows and choices only.
fn hit(items: &[Item], y: f32) -> Option<usize> {
    let mut top = EDGE;
    for (i, it) in items.iter().enumerate() {
        let h = height(it);
        if y >= top && y < top + h {
            return matches!(it, Item::Row(_) | Item::Choices(_)).then_some(i);
        }
        top += h;
    }
    None
}

/// `n` choices in a box `w` wide: (x, width) of each inside the group (which starts `EDGE + 3` in).
fn choice_cells(n: usize, w: f32) -> impl Iterator<Item = (f32, f32)> {
    let cell = (w - 2.0 * EDGE - 6.0 - 4.0 - 2.0 * (n as f32 - 1.0)) / n as f32;
    (0..n).map(move |j| (2.0 + j as f32 * (cell + 2.0), cell))
}

/// Next / previous pickable row (arrow keys), wrapping.
fn step(items: &[Item], from: Option<usize>, by: isize) -> Option<usize> {
    let rows: Vec<usize> = items.iter().enumerate().filter(|(_, i)| matches!(i, Item::Row(_))).map(|(n, _)| n).collect();
    if rows.is_empty() {
        return None;
    }
    let n = rows.len() as isize;
    let next = match from.and_then(|f| rows.iter().position(|&r| r == f)) {
        Some(a) => (a as isize + by).rem_euclid(n),
        None if by > 0 => 0,
        None => n - 1,
    };
    Some(rows[next as usize])
}

fn rows(items: &[Item], w: f32, scale: f32) -> ModelRc<MenuRow> {
    let mut y = EDGE;
    let v: Vec<MenuRow> = items
        .iter()
        .map(|it| {
            let h = height(it);
            let mut r = MenuRow { y, h, check: -1, ..Default::default() };
            y += h;
            match it {
                Item::Sep => r.kind = 1,
                Item::Header { title, sub, img, icon, logo } => {
                    r.kind = 2;
                    (r.label, r.sub, r.icon, r.logo) = (title.into(), sub.into(), (*icon).into(), *logo);
                    r.img = crate::platform::resample::square(img, (26.0 * scale).round() as u32);
                }
                Item::Choices(c) => {
                    r.kind = 3;
                    let v: Vec<MenuChoice> = c.iter().zip(choice_cells(c.len(), w)).map(|(c, (x, w))| MenuChoice { label: c.0.as_str().into(), x, w, on: c.1 }).collect();
                    if let Some(on) = v.iter().find(|o| o.on) {
                        (r.sel_x, r.sel_w) = (on.x, on.w);
                    }
                    r.opts = ModelRc::new(VecModel::from(v));
                }
                Item::Row(it) => {
                    (r.label, r.icon, r.danger, r.more) = (it.label.as_str().into(), it.icon.into(), it.danger, !it.sub.is_empty());
                    r.check = it.check.map_or(-1, |c| c as i32);
                }
            }
            r
        })
        .collect();
    ModelRc::new(VecModel::from(v))
}

pub fn colors(light: bool, accent: Color) -> MenuColors {
    let a = |a: u8, v: u8| Color::from_argb_u8(a, v, v, v);
    // CSS color-mix(accent p%, base): premultiplied mix.
    let mix = |p: f32, base_a: f32, base: f32| {
        let al = p + base_a * (1.0 - p);
        let c = |v: u8| ((v as f32 * p + base * base_a * (1.0 - p)) / al).round() as u8;
        Color::from_argb_u8((al * 255.0).round() as u8, c(accent.red()), c(accent.green()), c(accent.blue()))
    };
    if light {
        MenuColors { bg: Color::from_argb_u8(250, 250, 250, 252), border: a(26, 0), fg: Color::from_rgb_u8(0x1b, 0x1c, 0x20), dim: a(128, 0), hover: mix(0.18, 0.03, 0.0), line: a(20, 0), accent }
    } else {
        MenuColors { bg: Color::from_argb_u8(247, 30, 31, 38), border: a(26, 255), fg: Color::from_rgb_u8(0xf2, 0xf3, 0xf5), dim: a(128, 255), hover: mix(0.22, 0.04, 255.0), line: a(20, 255), accent }
    }
}

/* ---------------- the window ---------------- */

/// Where a menu opens from.
#[derive(Clone)]
pub struct At {
    /// `dock::Monitor::key` of the dock it belongs to.
    pub dock: String,
    pub mon: RECT,
    pub scale: f32,
    pub hz: u32,
    /// A bottom dock: open above the pointer.
    pub up: bool,
}

struct Open {
    ui: MenuUi,
    layer: Layered,
    items: Vec<Item>,
    at: At,
    /// Root box: x, y, w, h (window, logical px).
    root: [f32; 4],
    /// Submenu on screen: the row that opened it, its box.
    sub: Option<(usize, [f32; 4])>,
    /// Submenus open to the left.
    flip: bool,
    focus: Option<usize>,
    choice: Option<usize>,
    sub_focus: Option<usize>,
    /// The row whose submenu opens (or closes) when `sub_t` fires.
    pending: Option<usize>,
    fresh: bool,
}

#[derive(Default)]
pub struct Menu {
    open: Option<Open>,
    due: Rc<Cell<bool>>,
    sub_t: Timer,
}

impl Menu {
    /// Show `items` at the pointer, replacing any open menu.
    pub fn show(&mut self, items: Vec<Item>, at: At, s: &Settings) {
        self.close();
        if items.is_empty() {
            return;
        }
        let mut p = POINT::default();
        unsafe { _ = GetCursorPos(&mut p) };
        let (ui, win) = platform::create(|| MenuUi::new().unwrap());
        ui.show().unwrap();
        let accent = crate::apps::hex(&s.accent).unwrap_or(Color::from_rgb_u8(0x4f, 0x9d, 0xff));
        ui.set_colors(colors(crate::bar::glass::is_light(&s.glass), accent));
        let k = at.scale;
        let (w, h) = (box_w(&items), box_h(&items));
        // The window also holds the room the submenus open into (transparent until one does).
        let subs: Vec<f32> = items
            .iter()
            .filter_map(|i| match i {
                Item::Row(r) if !r.sub.is_empty() => Some(box_h(&r.sub)),
                _ => None,
            })
            .collect();
        let side = if subs.is_empty() { 0.0 } else { SUB_W + SUB_GAP };
        let tall = subs.into_iter().fold(h, f32::max);
        let px = |v: f32| (v * k).round() as i32;
        let (pos, flip) = place(p, SIZE { cx: px(w + 2.0 * PAD), cy: px(tall + 2.0 * PAD) }, px(side), at.up, at.mon);
        // An upward menu hangs from the pointer: bottom of the (maybe taller) window.
        let root = [PAD + if flip { side } else { 0.0 }, PAD + if at.up { tall - h } else { 0.0 }, w, h];
        ui.set_rows(rows(&items, w, k));
        ui.set_root_x(root[0]);
        ui.set_root_y(root[1]);
        ui.set_root_w(w);
        ui.set_root_h(h);
        let mut layer = Layered::new(win);
        layer.place(pos, SIZE { cx: px(w + side + 2.0 * PAD), cy: px(tall + 2.0 * PAD) }, k);
        layer.show(true);
        layer.take_focus();
        self.open = Some(Open { ui, layer, items, at, root, sub: None, flip, focus: None, choice: None, sub_focus: None, pending: None, fresh: true });
    }

    pub fn close(&mut self) {
        self.sub_t.stop();
        self.due.set(false);
        self.open = None;
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn owns(&self, h: HWND) -> bool {
        self.open.as_ref().is_some_and(|o| o.layer.hwnd == h)
    }

    /// Input on the menu's window. A pick closes it and returns (the command, its dock's key).
    pub fn msg(&mut self, m: Msg) -> Option<(Cmd, String)> {
        let o = self.open.as_mut()?;
        let k = o.at.scale;
        let inside = |b: [f32; 4], x: f32, y: f32| x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3];
        let mut pick = None;
        let mut close = false;
        match m {
            Msg::Move(x, y) => {
                let (x, y) = (x as f32 / k, y as f32 / k);
                if let Some((at, b)) = o.sub.filter(|s| inside(s.1, x, y)) {
                    self.sub_t.stop();
                    o.pending = None;
                    o.focus = Some(at);
                    o.choice = None;
                    o.sub_focus = hit(sub_of(&o.items, at), y - b[1]);
                } else {
                    o.sub_focus = None;
                    let i = inside(o.root, x, y).then(|| hit(&o.items, y - o.root[1])).flatten();
                    o.choice = i.and_then(|i| match &o.items[i] {
                        Item::Choices(c) => {
                            let lx = x - o.root[0] - EDGE - 3.0;
                            choice_cells(c.len(), o.root[2]).position(|(cx, cw)| lx >= cx && lx < cx + cw)
                        }
                        _ => None,
                    });
                    if i != o.focus {
                        o.focus = i;
                        // After a moment: the way to a submenu may cross the rows below.
                        if let Some(i) = i {
                            o.pending = Some(i);
                            let due = self.due.clone();
                            let ms = if o.sub.is_some() { 220 } else { 80 };
                            self.sub_t.start(TimerMode::SingleShot, Duration::from_millis(ms), move || due.set(true));
                        }
                    }
                }
            }
            Msg::Leave => {
                o.sub_focus = None;
                o.focus = None;
                o.choice = None;
            }
            // The transparent room around the boxes is outside.
            Msg::Down(_, x, y) => {
                let (x, y) = (x as f32 / k, y as f32 / k);
                close = !inside(o.root, x, y) && !o.sub.is_some_and(|s| inside(s.1, x, y));
            }
            Msg::Up(Button::Left, x, y) => {
                let (x, y) = (x as f32 / k, y as f32 / k);
                if let Some((at, b)) = o.sub.filter(|s| inside(s.1, x, y)) {
                    let sub = sub_of(&o.items, at);
                    pick = hit(sub, y - b[1]).and_then(|i| match &sub[i] {
                        Item::Row(r) => r.cmd.clone(),
                        _ => None,
                    });
                } else if inside(o.root, x, y)
                    && let Some(i) = hit(&o.items, y - o.root[1])
                {
                    match &o.items[i] {
                        Item::Row(r) if !r.sub.is_empty() => {
                            self.sub_t.stop();
                            o.open_sub(i);
                        }
                        Item::Row(r) => pick = r.cmd.clone(),
                        Item::Choices(c) => pick = o.choice.and_then(|j| c.get(j)).map(|c| c.2.clone()),
                        _ => {}
                    }
                }
            }
            Msg::Key(key) => {
                let is = |v: VIRTUAL_KEY| key == v.0 as u32;
                let in_sub = o.sub.filter(|_| o.sub_focus.is_some()).map(|s| s.0);
                let items = in_sub.map_or(&o.items[..], |at| sub_of(&o.items, at));
                let cur = if in_sub.is_some() { o.sub_focus } else { o.focus };
                let row = cur.and_then(|i| match items.get(i) {
                    Some(Item::Row(r)) => Some((i, r)),
                    _ => None,
                });
                if is(VK_DOWN) || is(VK_UP) {
                    let next = step(items, cur, if is(VK_DOWN) { 1 } else { -1 });
                    if in_sub.is_some() {
                        o.sub_focus = next;
                    } else {
                        o.focus = next;
                        o.close_sub();
                    }
                } else if is(VK_RETURN) || is(VK_SPACE) || (is(VK_RIGHT) && row.is_some_and(|r| !r.1.sub.is_empty())) {
                    if let Some((i, r)) = row {
                        if r.sub.is_empty() {
                            pick = r.cmd.clone();
                        } else {
                            let first = step(&r.sub, None, 1);
                            self.sub_t.stop();
                            o.open_sub(i);
                            o.sub_focus = first;
                        }
                    }
                } else if is(VK_LEFT) || is(VK_BACK) {
                    o.close_sub();
                } else if is(VK_ESCAPE) {
                    close = true;
                }
            }
            Msg::Deactivate => close = true,
            _ => {}
        }
        if let Some(Cmd::Set(e)) = &pick {
            o.mark(e);
        }
        o.sync();
        let dock = o.at.dock.clone();
        if close || pick.as_ref().is_some_and(|c| !matches!(c, Cmd::Set(e) if !e.closes())) {
            // Closed before the command runs: what it opens (Start, a window) isn't covered or
            // disturbed by our window going away.
            self.close();
        }
        pick.map(|c| (c, dock))
    }

    /// After Slint's timers ran: the submenu due, then draw.
    pub fn frame(&mut self) {
        let Some(o) = &mut self.open else { return };
        if self.due.take()
            && let Some(i) = o.pending.take()
        {
            o.open_sub(i);
            o.sync();
        }
        o.layer.render();
        if std::mem::take(&mut o.fresh) {
            o.ui.set_shown(true);
        }
    }

    /// The refresh rate to animate at while it fades in (None: still).
    pub fn animating(&self) -> Option<u32> {
        self.open.as_ref().filter(|o| o.fresh || o.layer.win.has_active_animations()).map(|o| o.at.hz)
    }
}

fn sub_of(items: &[Item], at: usize) -> &[Item] {
    match &items[at] {
        Item::Row(r) => &r.sub,
        _ => &[],
    }
}

impl Open {
    /// Row `i`'s submenu beside it (rows without one close whatever is open).
    fn open_sub(&mut self, i: usize) {
        if self.sub.is_some_and(|s| s.0 == i) {
            return;
        }
        let sub = sub_of(&self.items, i);
        if sub.is_empty() {
            return self.close_sub();
        }
        let h = box_h(sub);
        let row_y = EDGE + self.items[..i].iter().map(height).sum::<f32>();
        let tall = self.layer.size.cy as f32 / self.at.scale - 2.0 * PAD;
        let y = PAD + (self.root[1] - PAD + row_y - EDGE).min(tall - h).max(0.0);
        let x = if self.flip { PAD } else { PAD + self.root[2] + SUB_GAP };
        self.ui.set_sub_rows(rows(sub, SUB_W, self.at.scale));
        self.ui.set_sub_x(x);
        self.ui.set_sub_y(y);
        self.ui.set_sub_w(SUB_W);
        self.ui.set_sub_h(h);
        self.sub = Some((i, [x, y, SUB_W, h]));
        self.sub_focus = None;
    }

    /// `e` was picked: show the settings it leads to in place (every switch, choice and style
    /// tick, since one change can flip another), so they slide while the menu stays up.
    fn mark(&mut self, e: &Edit) {
        let mut s = (*cfg::get()).clone();
        e.apply(&mut s);
        let set = |c: &Option<Cmd>| match c {
            Some(Cmd::Set(x)) => Some(x.on(&s)),
            _ => None,
        };
        let k = self.at.scale;
        for i in 0..self.items.len() {
            let changed = match &mut self.items[i] {
                Item::Choices(c) => c.iter_mut().fold(false, |ch, c| match set(&Some(c.2.clone())) {
                    Some(v) if v != c.1 => {
                        c.1 = v;
                        true
                    }
                    _ => ch,
                }),
                Item::Row(r) => {
                    let mut sub = false;
                    for x in &mut r.sub {
                        if let Item::Row(x) = x
                            && let Some(v) = set(&x.cmd)
                        {
                            let ic = if v { icon::CHECK } else { "" };
                            sub |= x.icon != ic;
                            x.icon = ic;
                        }
                    }
                    if sub && self.sub.is_some_and(|s| s.0 == i) {
                        self.ui.set_sub_rows(rows(&r.sub, SUB_W, k));
                    }
                    match (set(&r.cmd), r.check) {
                        (Some(v), Some(c)) if v != c => {
                            r.check = Some(v);
                            true
                        }
                        _ => false,
                    }
                }
                _ => false,
            };
            if changed && let Some(row) = rows(&self.items[i..=i], self.root[2], k).row_data(0) {
                let old = self.ui.get_rows().row_data(i).unwrap_or_default();
                // Same row instance, new data: Slint animates the knob / the pill.
                self.ui.get_rows().set_row_data(i, MenuRow { y: old.y, ..row });
            }
        }
    }

    fn close_sub(&mut self) {
        self.sub_focus = None;
        if self.sub.take().is_some() {
            self.ui.set_sub_rows(ModelRc::default());
        }
    }

    fn sync(&self) {
        let n = |v: Option<usize>| v.map_or(-1, |v| v as i32);
        // The row whose submenu is up stays lit.
        self.ui.set_lit(n(self.focus.or(self.sub.map(|s| s.0))));
        self.ui.set_choice(n(self.choice));
        self.ui.set_sub_lit(n(self.sub_focus.filter(|_| self.ui.get_sub_rows().row_count() > 0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(m: &[Item]) -> Vec<&str> {
        m.iter()
            .map(|i| match i {
                Item::Sep => "-",
                Item::Header { title, .. } => title,
                Item::Choices(_) => "(choices)",
                Item::Row(r) => &r.label,
            })
            .collect()
    }

    #[test]
    fn items_per_menu() {
        let m = app_items(false, "a.exe", "A", Image::default(), false, &[]);
        assert_eq!(labels(&m), ["A", "-", "Open", "Pin to the dock", "Pin to Start"]);
        let wins = [(1, "one".to_string()), (2, String::new())];
        let m = app_items(false, "a.exe", "A", Image::default(), true, &wins);
        assert_eq!(labels(&m), ["A", "-", "one", "A", "-", "New window", "Unpin from the dock", "Pin to Start", "Minimize all", "-", "Close all windows"]);
        assert!(matches!(&m[10],Item::Row(r) if r.danger && r.cmd == Some(Cmd::Close(vec![1, 2]))));

        let w = |id: &str, kind: &str, place, group: Option<&str>| WidgetInstance { id: id.into(), kind: kind.into(), place, group: group.map(Into::into), opts: Default::default() };
        let s = Settings { widgets: vec![w("a", "clock", Place::Bubble, Some("g")), w("b", "sound", Place::Bubble, Some("g")), w("c", "media", Place::Tray, None)], ..Default::default() };
        assert_eq!(
            labels(&widget_items(false, &s, "a")),
            ["Clock", "-", "Configure widget…", "(choices)", "-", "Move right in the group", "Take out of the group", "Join with Now playing", "-", "Add widget…", "-", "Remove widget"]
        );
        // Alone in the tray: it can join the card of the other two.
        assert!(labels(&widget_items(false, &s, "c")).contains(&"Join with Clock + Sound"));
        assert!(widget_items(false, &s, "nope").is_empty());
        // Group edits (index.ts joinCard / leaveCard), applied in place.
        let ids = |s: &Settings| s.widgets.iter().map(|w| format!("{}{}", w.id, w.group.as_deref().unwrap_or(""))).collect::<Vec<_>>().join(" ");
        let mut e = s.clone();
        Edit::Move("a".into(), true).apply(&mut e);
        assert_eq!(ids(&e), "bg ag c");
        Edit::Join("c".into(), "a".into()).apply(&mut e);
        assert_eq!((ids(&e).as_str(), e.widgets[2].place), ("bg ag cg", Place::Bubble));
        e.bubble_order = vec!["g:g".into(), "main".into()];
        Edit::Leave("b".into()).apply(&mut e);
        assert_eq!((ids(&e).as_str(), e.bubble_order.join(" ")), ("b ag cg", "g:g w:b main".into()));
        Edit::Remove("a".into()).apply(&mut e);
        assert_eq!(ids(&e), "b cg");
        // Shapes: Attached ignores full width; leaving Centred turns spread off.
        let mut e = Settings { spread: true, ..Default::default() };
        assert!(Edit::Shape(true, false).on(&e) && !Edit::Shape(false, true).on(&e));
        Edit::Shape(false, true).apply(&mut e);
        assert!(!e.spread && Edit::Shape(false, true).on(&Settings { floating: false, full_width: false, ..e.clone() }));
        // Split Start: no separator switch.
        let split = Settings { split_start: true, ..Default::default() };
        assert_eq!(start_items(false, &split).len() + 1, start_items(false, &Settings::default()).len());
        // Our Start menu: "Open Start" opens it, plus a way to Windows' one.
        let classic = start_items(false, &Settings { start_menu: "classic".into(), ..Default::default() });
        assert!(matches!(&classic[..2], [Item::Row(a), Item::Row(b)] if a.cmd == Some(Cmd::Classic) && b.cmd == Some(Cmd::Start)));
    }

    #[test]
    fn placement_hits_and_keys() {
        let mon = RECT { left: 0, top: 0, right: 1000, bottom: 800 };
        let size = SIZE { cx: 250, cy: 300 };
        let at = |x, y, side, up| {
            let (p, f) = place(POINT { x, y }, size, side, up, mon);
            (p.x, p.y, f)
        };
        assert_eq!(at(100, 780, 0, true), (100, 480, false)); // above the pointer
        assert_eq!(at(100, 5, 0, false), (100, 5, false)); // below it
        assert_eq!(at(990, 100, 0, true), (750, 0, false)); // clamped into the monitor
        assert_eq!(at(700, 780, 224, true), (700 - 224, 480, true)); // no room for the submenu: left
        let m = app_items(false, "a", "A", Image::default(), false, &[]);
        assert_eq!(hit(&m, 10.0), None); // header
        assert_eq!(hit(&m, EDGE + 44.0 + 9.0 + 1.0), Some(2));
        assert_eq!(hit(&m, 1000.0), None);
        // Arrows move over the rows only, wrapping.
        assert_eq!((step(&m, None, 1), step(&m, Some(4), 1), step(&m, Some(2), -1), step(&m, None, -1)), (Some(2), Some(2), Some(4), Some(4)));
    }
}
