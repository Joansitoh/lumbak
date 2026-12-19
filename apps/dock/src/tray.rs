//! The notification area. `lumbak_core::shell::tray` owns `Shell_TrayWnd` (apps register their icons
//! with us, we forward to Explorer so nothing is lost if we die); this module draws what the
//! user pinned on the bar (+ the chevron) and the hidden-icons panel, and turns clicks into
//! `tray_click`. Only in shell mode: with --dev-overlay `start()` would take Shell_TrayWnd from the
//! running lumbak, so there the row stays empty.
//!
//! - Bar row: inside the dock's `TrayRow` (ui/tray.slint), at the right end of the main row. The
//!   dock reserves [`Tray::width`] there and reports the pointer as `Action::Tray`.
//! - Panel: its own `Layered` window (`TrayPanel`), made on open and dropped on close, so nothing
//!   stays alive while it's shut. It closes on a click outside (a low-level mouse hook that only
//!   exists while it's open), or when the pointer has been away for a grace period (one-shot
//!   timer), unless an app's tray menu is still up. No polling.
//! - Pins / panel order / chevron slot: `DockState` (state.json), written on change.
//! - Drag: the chevron along the row; an icon from the panel onto the bar (pin), along the bar
//!   (reorder), off it (unpin), or inside the panel (reorder), with a small ghost window.
//! - Hover on a pinned icon: its tooltip after a moment (apps' own text, ours for network and
//!   battery), or for Windows' volume, network and battery icons a widget's popover (setting
//!   `traySystem.<icon>.hover`): the tray says which icon is hovered (`take_hover`) and app.rs
//!   hands it to the widget registry, which owns those popovers (widgets/mod.rs `HOSTED`).
//! - Status icons: lumbak's own, made here (`made`) and shown only while their state is on, as
//!   Windows does with its own: the microphone while an app uses it or it's muted (`Event::Sound`,
//!   through app.rs: the mute button Windows 11's taskbar shows during calls; a click mutes or
//!   unmutes it) and keep awake (awake.rs: a click turns it off; its tooltip says until when, and
//!   `frame` follows its changes from anywhere through `awake::version`). On the bar the first time they show.
//! - Bluetooth and the notifications bell: Windows 11 draws them inside its own taskbar, so they are
//!   made here too, from core's watchers (sources::bluetooth / sources::notifications `watch`: no
//!   polling, their threads wake on Windows' events and hand the state over through `BT_NOW` /
//!   `NOTE_NOW`). Bluetooth starts in the hidden icons, as Windows' does; the bell goes on the bar
//!   the first time it shows, at the end (Windows 11 puts it after the clock).
//! - The input language ("ESP", "ENG"): Windows 11's indicator, made here while the PC has several keyboard
//!   layouts (`sources::keyboard`; Windows tells the shell through HSHELL_LANGUAGE -> `Event::Tray`, and
//!   `foreground` re-reads it: each window keeps its own). Its text is GDI's (`sysicons::text_icon`):
//!   the user's own for the layout, or Windows' code with the keyboard under it when a language has
//!   several (widgets/keyboard.rs `label`). Its click is set like the others' (the next layout by
//!   default); its panel lists the layouts (widgets/keyboard.rs).
//! - A click that opens the icon's panel (`click`: "panel", any icon with one): hovering it then
//!   shows its tooltip; the click asks app.rs (`take_click_panel`), the panel closes on the next
//!   click or when the pointer leaves the icon and the panel.
//! - Text with an icon (its options, `widgets::icon_look`): the battery's percentage on it or
//!   beside it, or its time left; the volume beside it (`Event::Sound`); the connection's name.
//! - Taken out of the tray (volume, network, battery, Bluetooth, the bell, the language: core's `TRAY_ICONS`, a widget instance holds
//!   where it is): such an icon is made here like the others but kept apart (`out`): not in the
//!   row nor the panel. Its picture and text go to its card (`take_glyphs`, through app.rs to
//!   widgets/mod.rs), so it looks exactly as it would here; its tooltip, clicks and wheel are still
//!   these (`out_hover`, `out_click`, `out_wheel`).
//! Tray widgets (the clock embedded next to the tray, `Place::Tray`) are widgets.rs': they take their
//! room next to these slots when merged.
use crate::bar::dock::{Dock, TrayCtx, TrayIn, TrayWhat};
use crate::platform::{self, Button, Layered, Msg};
use crate::ui::{DockUi, PanelIcon, TrayGhost, TrayPanel, TraySlot, TrayTip, WData};
use crate::widgets::notifications::BellLook;
use crate::widgets::keyboard as kbd;
use crate::widgets::{HOSTED, IconLook, IconText, has_panel, icon_look, on_click, text_w};
use lumbak_core::media::volume;
use lumbak_core::settings::{Position, Settings, SysIcon, load_state, save_state};
use lumbak_core::shell::flyouts::{self, Flyout};
use lumbak_core::shell::sysicons::{self, Tint};
use lumbak_core::sources::{battery, bluetooth, keyboard, network, notifications, toggles};
use std::collections::BTreeMap;
use lumbak_core::shell::tray as core;
use slint::{ComponentHandle, Image, Model, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode, VecModel};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, LazyLock, Mutex};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetDoubleClickTime, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VK_ESCAPE, keybd_event};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetCursorPos, HHOOK, MSLLHOOKSTRUCT, SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL,
    WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_RBUTTONDOWN,
};

/// Sizes of the row and the hidden-icons panel (setting `trayStyle`), logical px.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Look {
    pin_w: f32,
    chev_w: f32,
    slot_gap: f32,
    /// A tray icon pinned on the bar and in the panel (each has its own resampled image).
    pin_icon: f32,
    panel_icon: f32,
    cols: usize,
    cell: f32,
    cell_gap: f32,
    /// From the panel's edge to its grid.
    pad: f32,
    /// Below the grid: lumbak's tip line, Windows 7's "Customize..." footer and frame.
    foot: f32,
    win7: bool,
    /// Windows 10's: flat cells, the panel square and sitting on the bar (tray.slint `win10`).
    win10: bool,
    /// Windows 8.1's: flat boxes the bar's height, a filled triangle for the arrow, the panel a
    /// frame in the bar's colour a few px over the bar (tray.slint `win8`).
    win8: bool,
}

impl Look {
    // lumbak's own sizes.
    const MODERN: Look = Look { pin_w: 28.0, chev_w: 26.0, slot_gap: 2.0, pin_icon: 18.0, panel_icon: 20.0, cols: 4, cell: 38.0, cell_gap: 4.0, pad: 8.0, foot: 22.0, win7: false, win10: false, win8: false };
    // Windows 7's, measured on its screenshots: 16 px icons every 24 px, the chevron's button 20
    // wide; the panel: a 6 px glass frame, 3 columns of 32 px cells 8 px in, a 42 px footer.
    // ponytail: 3 columns always; Windows 7 widens the grid past some count (unmeasured).
    const WIN7: Look = Look { pin_w: 24.0, chev_w: 20.0, slot_gap: 0.0, pin_icon: 16.0, panel_icon: 16.0, cols: 3, cell: 32.0, cell_gap: 0.0, pad: 14.0, foot: 8.0 + 42.0 + 7.0, win7: true, win10: false, win8: false };
    // Windows 10's at 100 %: 16 px icons every 24 px; the overflow panel 32 px cells side by side,
    // 4 px in from its edge, no footer (its tooltips are windows of their own, as everywhere).
    const WIN10: Look = Look { pin_w: 24.0, chev_w: 24.0, slot_gap: 0.0, pin_icon: 16.0, panel_icon: 16.0, cols: 4, cell: 32.0, cell_gap: 0.0, pad: 4.0, foot: 4.0, win7: false, win10: true, win8: false };
    // Windows 8.1's, measured on its screenshots: 16 px icons every 24 px, the arrow 9 x 6 px with
    // 12 px before the first icon (a 24 px slot centres it). Its hidden-icons window was never
    // captured: assumed 4 columns of 24 px cells (the bar's step) inside an 8 px frame (as its other
    // flyouts have) and 4 px more of padding, no footer (`foot` = `pad`).
    const WIN8: Look = Look { pin_w: 24.0, chev_w: 24.0, slot_gap: 0.0, pin_icon: 16.0, panel_icon: 16.0, cols: 4, cell: 24.0, cell_gap: 0.0, pad: 12.0, foot: 12.0, win7: false, win10: false, win8: true };

    fn of(style: &str) -> Look {
        match style {
            "win7" => Look::WIN7,
            "win10" => Look::WIN10,
            "win8" => Look::WIN8,
            _ => Look::MODERN,
        }
    }

    /// The style's sizes, then the user's own icon size and columns over them.
    fn from(s: &Settings) -> Look {
        let mut l = Look::of(&s.tray_style);
        if s.tray_icon_size > 0.0 {
            let z = s.tray_icon_size.clamp(12.0, 28.0);
            l.pin_icon = z;
            l.panel_icon = z;
            l.pin_w = l.pin_w.max(z + 8.0);
            l.cell = l.cell.max(z + if l.win7 { 4.0 } else if l.win10 { 16.0 } else if l.win8 { 8.0 } else { 14.0 });
        }
        if s.tray_cols > 0 {
            l.cols = (s.tray_cols as usize).clamp(1, 8);
        }
        l
    }

    /// The panel cell under logical (x, y), among `n` icons.
    fn cell_at(&self, x: f32, y: f32, n: usize) -> Option<usize> {
        let (x, y) = (x - self.pad, y - self.pad);
        if x < 0.0 || y < 0.0 {
            return None;
        }
        let step = self.cell + self.cell_gap;
        let (c, r) = ((x / step) as usize, (y / step) as usize);
        let i = r * self.cols + c;
        (c < self.cols && x - c as f32 * step < self.cell && y - r as f32 * step < self.cell && i < n).then_some(i)
    }

    /// The panel's size for `n` icons.
    fn panel(&self, n: usize) -> (f32, f32) {
        let rows = n.div_ceil(self.cols);
        let grid_h = if rows == 0 { 0.0 } else { rows as f32 * self.cell + (rows - 1) as f32 * self.cell_gap };
        (2.0 * self.pad + self.cols as f32 * self.cell + (self.cols - 1) as f32 * self.cell_gap, self.pad + grid_h + self.foot)
    }

    /// An icon's slot on the bar: its button, wider for a wide icon, plus its text after it.
    fn slot_w(&self, it: &Item) -> f32 {
        self.pin_w + (it.aspect - 1.0) * self.pin_icon + it.label_w
    }

    /// Icon `it` as a slot of the row, `w` wide (its x is the caller's).
    fn slot(&self, it: &Item, w: f32) -> TraySlot {
        TraySlot {
            img: it.pin.clone(),
            alt: Image::default(),
            x: 0.0,
            w,
            a: w,
            size: self.pin_icon,
            aspect: it.aspect,
            mono: false,
            ghost: false,
            active: false,
            label: it.label.as_str().into(),
            inside: it.inside,
            label_w: it.label_w,
            text_l: it.text_box.0,
            text_w: it.text_box.1,
            flat: self.win8,
        }
    }
}
/// The panel's open / close animation (tray.slint).
const PANEL_ANIM: Duration = Duration::from_millis(150);
const CHEV_ICON: f32 = 14.0;
/// Space between the panel and the bar.
const PANEL_GAP: f32 = 6.0;
const DRAG_PX: f32 = 6.0;
const GHOST: f32 = 30.0;
/// Between an icon and its text beside it (the battery's percentage, the volume, the network's name).
const LABEL_GAP: f32 = 6.0;
/// The text beside an icon of `icon` px: as tall as tray.slint draws it.
fn label_px(icon: f32) -> f32 {
    (icon * 0.7).round()
}

/// Icon `r` with its text (`label_of`) as the row and the panel draw it for `look` at scale `k`;
/// its pictures are `old`'s when it has them (the same pixels).
fn item(r: core::RawItem, (label, inside, text_box): Label, look: &Look, k: f32, old: Option<&Item>) -> Item {
    let (cpx, cw, ch) = centred(&r.icon);
    let aspect = (cw as f32 / ch.max(1) as f32).clamp(1.0, 3.0);
    // Windows 8.1 draws its white system icons with a dark halo (`halo`).
    let halo_on = look.win8 && System::of(&r.id).is_some();
    let (img, pin) = old.map(|i| (i.img.clone(), i.pin.clone())).unwrap_or_else(|| {
        // Drawn 1:1 at the sizes they are shown at (resample.rs), for `k`.
        let at = |size: f32| {
            let px = (size * k).round() as u32;
            let mut buf = crate::platform::resample::resize(&cpx, cw, ch, (px as f32 * aspect).round() as u32, px);
            if halo_on {
                halo(&mut buf, (k.round() as usize).max(1));
            }
            Image::from_rgba8(buf)
        };
        (at(look.panel_icon), at(look.pin_icon))
    });
    // Measured as tray.slint draws it (`TrayGlyph`).
    let label_w = if label.is_empty() || inside { 0.0 } else { LABEL_GAP + text_w(&label, label_px(look.pin_icon), 600) };
    Item { key: r.key, id: r.id, tip: r.tip, img, pin, px: r.icon.px, aspect, label, inside, label_w, text_box }
}

/// The battery's text as its option `text` asks (`label_of`): its percentage on it or beside it,
/// or its time left (its percentage while plugged in).
pub(crate) fn power_label(text: IconText, b: &sysicons::BatteryNow) -> Label {
    let pct = || format!("{}%", b.pct);
    match text {
        IconText::Inside => {
            let t = sysicons::inside_text(b.plugged);
            (b.pct.to_string(), true, (t.0, t.2))
        }
        IconText::Beside => (pct(), false, (0.0, 0.0)),
        IconText::Time => (b.left.filter(|_| !b.plugged).map_or_else(pct, hours), false, (0.0, 0.0)),
        IconText::None => (String::new(), false, (0.0, 0.0)),
    }
}

/// Windows' icon `name` (`traySystem`) taken out onto the bar as its card draws it (widgets/mod.rs
/// `glyph`, hover `shape` 0): picture `icon` with its text, made as `on_changed` and `take_glyphs`
/// make the real one for settings `s`, at the system's scale. Settings' previews draw these on
/// sample states (the types of widgets/mod.rs `HOSTED`, their `demo`).
pub(crate) fn sample_card(s: &Settings, name: &str, icon: core::Rgba, label: Label) -> WData {
    let look = Look::from(s);
    let k = (unsafe { windows::Win32::UI::HiDpi::GetDpiForSystem() } as f32 / 96.0).max(1.0);
    let id = SYS_IDS.iter().find(|&&(_, n)| n == name).map_or(name, |&(g, _)| g);
    let it = item(core::RawItem { key: id.into(), id: id.into(), tip: String::new(), icon }, label, &look, k, None);
    let g = look.slot(&it, look.slot_w(&it));
    let mut d = crate::widgets::data(g.w, &[g.label.as_str()], &[g.size, g.aspect, g.inside as u8 as f32, g.label_w, g.text_l, g.text_w, 0.0]);
    d.img = g.img;
    d
}

const DEFAULT_TIP: &str = "Arrastra un icono a la barra para fijarlo";
/// How long the pointer rests on a pinned icon before its tooltip shows (Windows waits about as long).
const TIP_MS: u64 = 450;

struct Item {
    key: String,
    id: String,
    tip: String,
    /// In the panel (and the drag ghost).
    img: Image,
    /// Pinned on the bar.
    pin: Image,
    /// What `img` was made from: same Arc = same pixels.
    px: Arc<Vec<u8>>,
    /// Width over height of the icon: 1, more for a wide one (the battery).
    aspect: f32,
    /// Text drawn with the icon (`label_of`), and whether on it or after it.
    label: String,
    inside: bool,
    /// After it: the room it takes, gap included (0: none, or on it).
    label_w: f32,
    /// On it: the body's left and width as fractions of the icon (`sysicons::inside_text`).
    text_box: (f32, f32),
}

/// An icon's text, whether it goes on it, and its box there (`Item`).
pub(crate) type Label = (String, bool, (f32, f32));

/// A slot of the bar row at its layout position. `m`: its row in the Slint model (pins in pin
/// order, then the chevron), which stays put when the chevron moves so the slots glide.
struct Slot {
    m: usize,
    /// Where it starts along the row, how long it is along it (`w`, or a vertical bar's row
    /// height), and how wide it is drawn (its button and text).
    x: f32,
    a: f32,
    w: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Src {
    Bar,
    Panel,
}

/// A left button held on a slot, which may turn into a drag.
struct Press {
    /// The icon's id (empty: the chevron).
    id: String,
    src: Src,
    ctx: TrayCtx,
    start: POINT,
    moved: bool,
}

struct Tip {
    _ui: TrayTip,
    layer: Layered,
    /// Over a pinned icon on the bar (else over a panel cell).
    bar: bool,
}

struct Ghost {
    _ui: TrayGhost,
    layer: Layered,
}

struct Panel {
    ui: TrayPanel,
    layer: Layered,
    model: Rc<VecModel<PanelIcon>>,
    /// Ids, in panel order.
    list: Vec<String>,
    ctx: TrayCtx,
    /// Screen x (physical) of the chevron's right edge.
    right: i32,
    rect: RECT,
    hot: Option<usize>,
    /// Not drawn yet: render it closed first, then animate open.
    fresh: bool,
}

#[derive(Default)]
struct Flags {
    /// The network / battery state may have changed.
    virt: Cell<bool>,
    close: Cell<bool>,
    click: Cell<bool>,
    tip: Cell<bool>,
}

pub struct Tray {
    live: bool,
    items: Vec<Item>,
    pins: Vec<String>,
    order: Vec<String>,
    chevron_at: i32,
    /// Item index of each pinned slot (model rows 0..np; row np is the chevron).
    pinned: Vec<usize>,
    row: Vec<Slot>,
    slots: Rc<VecModel<TraySlot>>,
    /// Which icon each row of `slots` is (its id; "" the chevron), to change only what changed.
    slot_keys: RefCell<Vec<String>>,
    /// The row's length along the bar, and what the docks were last told.
    width: f32,
    sent: f32,
    /// A bar at the left or right edge: the row is a column, a slot per row this wide across the
    /// bar (widgets::column, as the cards).
    col: Option<f32>,
    /// Largest monitor scale: icons and the chevron are drawn for it (`set_scale`).
    /// ponytail: a mixed-DPI setup draws them scaled on the other monitors.
    scale: f32,
    chev: [Image; 2],
    look: Look,
    /// Windows 7's footer link, in the settings' language.
    link: &'static str,
    panel: Option<Panel>,
    /// A closed panel still fading out, and since when.
    closing: Option<(Panel, Instant)>,
    press: Option<Press>,
    drag: Option<(String, Ghost)>,
    last_click: Option<(String, Instant)>,
    /// A right click went out at this time: an app's menu may be up.
    menu: Option<Instant>,
    flags: Rc<Flags>,
    close_t: Timer,
    click_t: Timer,
    virt_t: Timer,
    /// The hovered icon's tooltip (a panel cell's, or a pinned icon's).
    tip: Option<Tip>,
    /// A pinned icon's tooltip waiting for `tip_t`: text, the icon's box, its dock.
    tip_next: Option<(String, RECT, TrayCtx)>,
    tip_t: Timer,
    /// The pinned icon under the pointer.
    bar_hot: Option<String>,
    /// Which of Windows' icons with a popover is hovered (its `traySystem` name), and what
    /// app.rs hasn't been told yet (`take_hover`).
    panel_hover: Option<&'static str>,
    hover_out: Option<Option<(&'static str, RECT)>>,
    /// An icon whose click opens its panel was clicked: its name and box on screen, for app.rs
    /// (`take_click_panel`); and that icon, until the pointer leaves it (its panel then closes as
    /// a hovered one does).
    click_panel: Option<(&'static str, RECT)>,
    click_hot: Option<&'static str>,
    /// Windows' own icons: shown or not, and their clicks (setting `traySystem`).
    sys: BTreeMap<String, SysIcon>,
    /// Icons can be dragged and the arrow slid (setting `trayMovable`).
    movable: bool,
    /// Hover shape (setting `trayHover`).
    shape: String,
    es: bool,
    /// When the network's details (name, signal, Internet) were last asked for (`read_net`).
    net_read: Option<Instant>,
    /// The network and battery icons made here, and the state each was drawn for (the battery:
    /// percent, plugged, energy saver, the percentage on it, its colours; and its last reading, for
    /// the tooltip and its text). (The network: its kind and Wi-Fi signal bars.)
    net: Option<((sysicons::Net, Option<u8>), core::Rgba)>,
    bat: Option<((u8, bool, bool, bool, Tint), core::Rgba, sysicons::BatteryNow)>,
    /// The volume, network and battery icons' look: what goes with them, the battery's colours,
    /// the volume's wheel (their options, `widgets::icon_look`).
    vol_look: IconLook,
    net_look: IconLook,
    bat_look: IconLook,
    /// The default output's volume (%) and mute, from `Event::Sound`: the text beside the volume
    /// icon, and the volume icon made here.
    vol: Option<u8>,
    vol_muted: bool,
    /// The volume icon made here (Explorer gave none that shows), and the waves and mute it was
    /// drawn for.
    vol_icon: Option<((u8, bool), core::Rgba)>,
    /// Those of them taken out onto the bar (their `traySystem` names), and their items: made like
    /// the others, in neither the row nor the panel.
    outs: Vec<&'static str>,
    /// A widget on the bar already shows the microphone in use (privacy) / Keep awake (awake): its
    /// status icon steps aside, as an icon taken out does.
    by_widgets: (bool, bool),
    out: Vec<Item>,
    /// `out` changed since app.rs took their pictures (`take_glyphs`).
    glyphs_new: bool,
    /// The icon taken out under the pointer (`out_hover`).
    out_hot: Option<&'static str>,
    /// The bell opens lumbak's notifications panel (`notifyPanel`).
    own_panel: bool,
    /// The bar's colour (glass tint) at the hidden-icons panel's opacity: Windows 8.1's panel is
    /// made of it.
    tint: slint::Color,
    /// The microphone in use is muted, and the apps using one (`Event::Sound`): its status icon
    /// shows while either is so (a call: the button Windows 11's taskbar has during calls).
    mic_muted: bool,
    mic_apps: Vec<String>,
    /// The Bluetooth icon and the bell made here, and the state each was drawn for.
    bt: Option<(sysicons::Bt, core::Rgba)>,
    bell: Option<(sysicons::Bell, core::Rgba)>,
    /// The language indicator made here, and the text it was drawn for ("ESP", "ESP\nINTL").
    kbd: Option<(String, core::Rgba)>,
    /// The bell's look (its options: the number on it, shown with nothing to tell).
    bell_look: BellLook,
    /// Keep awake's `version` the cup was drawn for (`frame`: a change from anywhere redraws it).
    awake_gen: u32,
}

impl Tray {
    pub fn new(shell: bool) -> Self {
        if shell {
            core::start();
            // Chromium / Electron apps (Discord, Steam, Edge...) miss the TaskbarCreated that start()
            // broadcasts right away (seen live: their icons stayed with Explorer until a second one).
            // One more, once, a moment later; apps already here just re-add (= modify).
            // ponytail: fixed 3 s; if some app is still slower, broadcast on its first NIM_* instead.
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_secs(3));
                core::rebroadcast();
            });
        }
        let st = load_state();
        let scale = crate::bar::dock::monitors().iter().map(|m| m.scale).fold(1.0, f32::max);
        let mut t = Tray {
            live: shell,
            items: Vec::new(),
            pins: st.tray_pins,
            order: st.tray_order,
            chevron_at: st.chevron_at,
            pinned: Vec::new(),
            row: Vec::new(),
            slots: Rc::new(VecModel::default()),
            slot_keys: RefCell::default(),
            width: 0.0,
            sent: 0.0,
            col: None,
            scale,
            chev: [chevron(false, scale), chevron(true, scale)],
            look: Look::MODERN,
            link: "Customize…",
            panel: None,
            closing: None,
            press: None,
            drag: None,
            last_click: None,
            menu: None,
            flags: Rc::default(),
            close_t: Timer::default(),
            click_t: Timer::default(),
            virt_t: Timer::default(),
            tip: None,
            tip_next: None,
            tip_t: Timer::default(),
            bar_hot: None,
            panel_hover: None,
            hover_out: None,
            click_panel: None,
            click_hot: None,
            sys: BTreeMap::new(),
            movable: true,
            shape: String::new(),
            es: false,
            net: None,
            net_read: None,
            bat: None,
            vol_look: IconLook::default(),
            net_look: IconLook::default(),
            bat_look: IconLook::default(),
            vol: None,
            vol_muted: false,
            vol_icon: None,
            outs: Vec::new(),
            by_widgets: (false, false),
            out: Vec::new(),
            glyphs_new: false,
            out_hot: None,
            own_panel: false,
            tint: slint::Color::from_argb_u8(0xf2, 0x3b, 0x5f, 0x8f),
            mic_muted: false,
            mic_apps: Vec::new(),
            bt: None,
            bell: None,
            kbd: None,
            bell_look: BellLook::default(),
            awake_gen: crate::awake::version(),
        };
        // Network and battery are made here (nothing registers them): look again every so often.
        let f = t.flags.clone();
        t.virt_t.start(TimerMode::Repeated, Duration::from_secs(15), move || f.virt.set(true));
        t.build_row();
        t
    }

    /// Width of the bar row (logical px; 0 when there is no tray): what the main row must make
    /// room for, or the tray bubble's content width with `splitTray` (its length down a vertical bar).
    pub fn width(&self) -> f32 {
        self.width
    }

    /// The new width, once, if it changed since the last call: tell the docks (`set_tray_width`).
    pub fn take_width(&mut self) -> Option<f32> {
        (self.width != self.sent).then(|| {
            self.sent = self.width;
            self.width
        })
    }

    /// Setting `trayStyle`: lumbak's look, Windows 7's, 10's or 8.1's (sizes here, the drawing in
    /// tray.slint).
    pub fn set_style(&mut self, s: &Settings) {
        self.es = crate::lang::is_es(&s.lang);
        self.link = crate::lang::tr(self.es)("Customize…", "Personalizar…");
        self.movable = s.tray_movable;
        // Windows 7's style is its clock flyout only: the bell opens Windows' center.
        // Windows 7's and 8.1's flyouts are the calendar alone: the bell opens Windows' center.
        self.own_panel = s.notify_panel == "lumbak" && !matches!(s.notify_style.as_str(), "win7" | "win8");
        self.shape = s.tray_hover.clone();
        let hidden = |m: &BTreeMap<String, SysIcon>| m.iter().filter(|(_, c)| !c.show).map(|(k, _)| k.clone()).collect::<Vec<_>>();
        let hide_changed = hidden(&self.sys) != hidden(&s.tray_system);
        // The language indicator's texts or click (its tooltip says what a click does).
        let kbd_changed = self.sys.get("keyboard") != s.tray_system.get("keyboard");
        self.sys = s.tray_system.clone();
        let look = |n: &str| icon_look(n, &s.tray_system.get(n).map(|c| c.opts.clone()).unwrap_or_default());
        let looks = (look("volume"), look("network"), look("power"));
        let outs: Vec<&'static str> = HOSTED.iter().map(|&(n, _)| n).filter(|n| s.taken_out(n).is_some()).collect();
        let bell_look = crate::widgets::notifications::look(&s.tray_system.get("notifications").map(|c| c.opts.clone()).unwrap_or_default());
        let by_widgets = (
            s.widgets.iter().any(|w| w.kind == "privacy" && w.opts.get("mic").and_then(|v| v.as_bool()) != Some(false)),
            s.widgets.iter().any(|w| w.kind == "awake"),
        );
        let hide_changed = hide_changed || looks != (self.vol_look, self.net_look, self.bat_look) || outs != self.outs || bell_look != self.bell_look || by_widgets != self.by_widgets;
        self.by_widgets = by_widgets;
        (self.vol_look, self.net_look, self.bat_look) = looks;
        self.bell_look = bell_look;
        self.outs = outs;
        // Bluetooth's state and the notifications follow Windows' events on core's threads, started
        // the first time their icon is shown (the bell's stops reading while it's hidden).
        if self.live && self.sys_shown("bluetooth") {
            bluetooth::watch(bt_changed);
        }
        if self.live {
            let bell = self.sys_shown("notifications");
            notifications::set_wanted(bell);
            if bell {
                notifications::watch(note_changed);
            }
        }
        // The microphone's icon, the volume icon made here and the volume beside it follow
        // Windows' sound notifications (`Event::Sound`, no polling).
        if self.live && (self.shown(MIC) || self.sys_shown("volume")) {
            volume::watch();
        }
        let c = crate::apps::hex(&s.glass.tint).unwrap_or_else(|| crate::widgets::util::accent(s));
        self.tint = slint::Color::from_argb_u8(0xf2, c.red(), c.green(), c.blue());
        let look = Look::from(s);
        let col = crate::widgets::column(s);
        if col != self.col {
            self.col = col;
            self.build_row();
        }
        if look == self.look && !hide_changed {
            if kbd_changed {
                self.on_changed(); // redrawn with its new text
            }
            return;
        }
        self.look = look;
        self.chev = chevs(&self.look, self.scale);
        self.close();
        self.items.clear(); // icons are resampled at the new sizes
        self.out.clear();
        self.on_changed();
        self.build_row();
    }

    /// The docks were rebuilt: `k` is the largest monitor scale now. A new one redraws everything.
    pub fn set_scale(&mut self, k: f32) {
        if k == self.scale {
            return;
        }
        self.scale = k;
        self.chev = chevs(&self.look, k);
        self.close();
        self.items.clear(); // icons are resampled for the new scale
        self.out.clear();
        self.on_changed();
        self.build_row();
    }

    /// Give a dock the row's model.
    pub fn apply(&self, ui: &DockUi) {
        ui.set_tray_slots(self.slots.clone().into());
    }

    /// `Event::Tray`: icons were added, changed or removed.
    pub fn on_changed(&mut self) {
        if !self.live {
            return;
        }
        let mut raw = core::tray_raw();
        // Explorer's own Bluetooth icon (Windows' "Show the Bluetooth icon in the notification
        // area"): lumbak draws Bluetooth itself (`made`), so it would show twice.
        raw.retain(|r| !r.id.eq_ignore_ascii_case(WIN_BLUETOOTH));
        // Explorer's volume icon doesn't follow the mute (its picture stays the one it was given):
        // once the sound watcher has spoken (`Event::Sound`), lumbak draws it from that state.
        if self.vol.is_some() {
            raw.retain(|r| !r.id.eq_ignore_ascii_case(VOLUME));
        }
        // Explorer's battery and network icons: its SysTray registers them with the shell's tray on
        // some PCs (lumbak's, then), and their pictures stay the first ones it drew (seen: 67 % with
        // the PC at 98 % and charging, hours later); with them there `made` wouldn't read the state
        // and the text beside them froze too. lumbak draws both from what Windows says now.
        let bat = sysicons::battery().is_some();
        raw.retain(|r| !r.id.eq_ignore_ascii_case(NETWORK) && !(bat && r.id.eq_ignore_ascii_case(POWER)));
        let made = self.made(&raw);
        raw.extend(made);
        raw.retain(|r| self.shown(&r.id));
        // Those taken out onto the bar last (a stable sort): they become `out`.
        raw.sort_by_key(|r| self.is_out(&r.id));
        let n_out = raw.iter().filter(|r| self.is_out(&r.id)).count();
        let labels: Vec<Label> = raw.iter().map(|r| self.label_of(&r.id)).collect();
        let same = n_out == self.out.len()
            && raw.len() == self.items.len() + self.out.len()
            && raw.iter().zip(&labels).zip(self.items.iter().chain(&self.out)).all(|((r, l), i)| r.key == i.key && r.id == i.id && Arc::ptr_eq(&r.icon.px, &i.px) && l.0 == i.label && l.1 == i.inside);
        if same {
            for (r, i) in raw.into_iter().zip(self.items.iter_mut().chain(self.out.iter_mut())) {
                i.tip = r.tip; // a tooltip changed: nothing to redraw
            }
            return;
        }
        let mut items: Vec<Item> = raw
            .into_iter()
            .zip(labels)
            .map(|(r, l)| {
                let old = self.items.iter().chain(&self.out).find(|i| i.key == r.key && Arc::ptr_eq(&i.px, &r.icon.px));
                item(r, l, &self.look, self.scale, old)
            })
            .collect();
        self.out = items.split_off(items.len() - n_out);
        self.items = items;
        self.glyphs_new = true;
        self.pin_status();
        self.build_row();
        self.refresh_panel();
    }

    /// lumbak's status icons go on the bar the first time they show, where Windows keeps its own
    /// status icons; moved to the hidden icons they stay there (`order` has them then: `drop_icon`).
    /// The notifications bell likewise, at the end (where Windows 11 has it, after the clock).
    fn pin_status(&mut self) {
        let fresh = |end: bool| -> Vec<String> {
            self.items.iter().filter(|i| System::of(&i.id).and_then(System::auto_pin) == Some(end) && !self.pins.contains(&i.id) && !self.order.contains(&i.id)).map(|i| i.id.clone()).collect()
        };
        let (front, back) = (fresh(false), fresh(true));
        if !front.is_empty() || !back.is_empty() {
            self.pins = front.into_iter().chain(std::mem::take(&mut self.pins)).chain(back).collect();
            self.save();
        }
    }

    /// Whether the user shows this one of Windows' icons (in the tray, or taken out).
    fn shown(&self, id: &str) -> bool {
        sys_name(id).is_none_or(|n| self.sys_shown(n))
    }

    /// The same by its `traySystem` name.
    fn sys_shown(&self, name: &str) -> bool {
        self.sys.get(name).is_none_or(|c| c.show)
    }

    /// One of Windows' icons taken out onto the bar: its card shows it, not the tray.
    fn is_out(&self, id: &str) -> bool {
        sys_name(id).is_some_and(|n| self.outs.contains(&n))
    }

    /// The text with icon `id`, as its options say: the battery's percentage on it or beside it, or
    /// its time left (its percentage while plugged in); the volume beside it; the connection's name
    /// ("Wi-Fi" / "Ethernet" until its details are read).
    fn label_of(&self, id: &str) -> Label {
        let none = (String::new(), false, (0.0, 0.0));
        match System::of(id) {
            Some(System::Power) => {
                let Some((_, _, b)) = &self.bat else { return none };
                power_label(self.bat_look.text, b)
            }
            // Muted: its crossed speaker says it; the level would still read what it was before.
            Some(System::Volume) if self.vol_look.text != IconText::None && !self.vol_muted => self.vol.map_or(none, |v| (format!("{v}%"), false, (0.0, 0.0))),
            // The number of notifications in a badge over the bell's corner ("on it" with no box:
            // tray.slint `TrayGlyph`); not with Do not disturb, its own bell.
            Some(System::Notifications) if self.bell_look.count => {
                let n = NOTE_NOW.lock().unwrap().unwrap_or_default();
                match n.count.filter(|&c| c > 0 && !n.dnd) {
                    Some(c) => (if c > 9 { "9+".to_string() } else { c.to_string() }, true, (0.0, 0.0)),
                    None => none,
                }
            }
            Some(System::Network) if self.net_look.text != IconText::None => {
                use sysicons::Net;
                let name = match self.net.as_ref().map_or(Net::Off, |((k, _), _)| *k) {
                    Net::Off => (if self.es { "Sin conexión" } else { crate::lang::en("Not connected") }).to_string(),
                    k => NET_NOW.lock().unwrap().as_ref().filter(|d| d.kind == k && !d.name.is_empty()).map_or_else(|| (if k == Net::Wifi { "Wi-Fi" } else { "Ethernet" }).to_string(), |d| d.name.clone()),
                };
                (name, false, (0.0, 0.0))
            }
            _ => none,
        }
    }

    /// The pictures of the icons taken out onto the bar, once, if they changed since the last call:
    /// app.rs hands them to their cards (widgets/mod.rs `set_glyphs`). Each is its slot as the row
    /// would draw it: the same picture, size and text, as wide.
    pub fn take_glyphs(&mut self) -> Option<Vec<(&'static str, TraySlot)>> {
        if !std::mem::take(&mut self.glyphs_new) {
            return None;
        }
        Some(self.out.iter().filter_map(|it| Some((sys_name(&it.id)?, self.look.slot(it, self.look.slot_w(it))))).collect())
    }

    /// The pointer came onto an icon taken out onto the bar (its name, its card's box on screen,
    /// its dock), or left it (None): its tooltip after a moment, as on the row, if it's set to
    /// show one (its panel is the card's, widgets/mod.rs).
    pub fn out_hover(&mut self, on: Option<(&'static str, RECT, TrayCtx)>) {
        if on.map(|o| o.0) == self.out_hot {
            return;
        }
        self.out_hot = on.map(|o| o.0);
        self.forget_tip();
        let Some((n, r, ctx)) = on else { return };
        let tip = self.out.iter().find(|i| sys_name(&i.id) == Some(n)).map(|i| i.tip.clone()).filter(|t| !t.trim().is_empty());
        // Its tooltip: set to it, or "panel" on one without a panel (the bell) or whose click opens it.
        let wants = self.sys.get(n).map_or("panel", |c| c.hover.as_str());
        if let (true, Some(text)) = (wants == "tip" || (wants == "panel" && (!has_panel(n) || self.opens_on_click(n))), tip) {
            self.tip_next = Some((text, r, ctx));
            let f = self.flags.clone();
            self.tip_t.start(TimerMode::SingleShot, Duration::from_millis(TIP_MS), move || f.tip.set(true));
        }
    }

    /// A press on an icon taken out: as on the row (its tooltip and an app's menu go).
    pub fn out_press(&mut self) {
        self.forget_tip();
        self.dismiss_menu();
    }

    /// A left click on an icon taken out: what the user set for it, as on the row.
    pub fn out_click(&mut self, name: &str) {
        if let Some(s) = System::named(name) {
            self.system_click(s);
        }
    }

    /// The wheel over an icon taken out, as on the row.
    pub fn out_wheel(&self, name: &str, d: i32) {
        if let Some(s) = System::named(name) {
            self.wheel_sys(s, d);
        }
    }

    /// Network and battery (Explorer's, when it registers them, are left out: `on_changed`), the volume when it
    /// doesn't either (it does on some PCs only, or its picture can't be read), and Bluetooth and the
    /// bell, which Windows 11 draws inside its own taskbar; redrawn when their state changes.
    fn made(&mut self, raw: &[core::RawItem]) -> Vec<core::RawItem> {
        let has = |id: &str| raw.iter().any(|r| r.id.eq_ignore_ascii_case(id));
        let mut out = Vec::new();
        if has(VOLUME) {
            self.vol_icon = None;
        } else {
            let key = (sysicons::volume_waves(self.vol), self.vol_muted);
            if self.vol_icon.as_ref().is_none_or(|(o, _)| *o != key) {
                self.vol_icon = Some((key, sysicons::volume_icon(key.0, key.1)));
            }
            if let Some((_, icon)) = &self.vol_icon {
                out.push(core::RawItem { key: VOLUME.into(), id: VOLUME.into(), tip: volume_tip(self.vol, self.vol_muted, self.es), icon: icon.clone() });
            }
        }
        // The network: always lumbak's (Explorer's is left out, `on_changed`).
        {
            // The kind now (cheap); the details from the last worker reading, if it's of that kind.
            let n = sysicons::net();
            let d = NET_NOW.lock().unwrap().clone().filter(|d| d.kind == n);
            self.read_net(if d.is_none() { NET_RETRY } else { NET_EVERY });
            let key = (n, d.as_ref().and_then(|d| d.bars));
            if self.net.as_ref().is_none_or(|(o, _)| *o != key) {
                self.net = Some((key, sysicons::net_icon(key.0, key.1)));
            }
            if let Some((_, icon)) = &self.net {
                out.push(core::RawItem { key: NETWORK.into(), id: NETWORK.into(), tip: net_tip(n, d.as_ref(), self.es), icon: icon.clone() });
            }
        }
        if !has(POWER) {
            let (inside, tint) = (self.bat_look.text == IconText::Inside, self.bat_look.tint);
            let old = self.bat.take();
            self.bat = sysicons::battery().map(|b| {
                // What the picture depends on (charging or full: the same bolt; the tooltip says which).
                let key = (b.pct, b.plugged, b.saver, inside, tint);
                match old {
                    Some((o, i, _)) if o == key => (o, i, b),
                    _ => (key, sysicons::battery_icon(b.pct, b.plugged, b.saver, inside, tint), b),
                }
            });
            if let Some((_, icon, b)) = &self.bat {
                out.push(core::RawItem { key: POWER.into(), id: POWER.into(), tip: battery_tip(b, self.es), icon: icon.clone() });
            }
        }
        // Bluetooth, while the PC has a radio (`bt_changed`: none before the first reading).
        let bt = *BT_NOW.lock().unwrap();
        if let Some(b) = bt
            && let Some(on) = b.radio
        {
            use sysicons::Bt;
            let st = match (on, b.connected) {
                (false, _) => Bt::Off,
                (true, 0) => Bt::On,
                _ => Bt::Connected,
            };
            if self.bt.as_ref().is_none_or(|(o, _)| *o != st) {
                self.bt = Some((st, sysicons::bluetooth_icon(st)));
            }
            if let Some((_, icon)) = &self.bt {
                let tip = format!("Bluetooth: {}", crate::widgets::bluetooth::status(on, b.connected, self.es));
                out.push(core::RawItem { key: BLUETOOTH.into(), id: BLUETOOTH.into(), tip, icon: icon.clone() });
            }
        }
        // The bell: always (unless set otherwise), and whenever something waits or Do not disturb is on.
        let n = NOTE_NOW.lock().unwrap().unwrap_or_default();
        let waiting = n.count.is_some_and(|c| c > 0);
        if self.bell_look.always || waiting || n.dnd {
            use sysicons::Bell;
            let st = if n.dnd {
                Bell::Dnd
            } else if waiting && !self.bell_look.count {
                Bell::Full
            } else {
                // Nothing waits, or their number shows in a badge over the outline.
                Bell::Empty
            };
            if self.bell.as_ref().is_none_or(|(o, _)| *o != st) {
                self.bell = Some((st, sysicons::bell_icon(st)));
            }
            if let Some((_, icon)) = &self.bell {
                out.push(core::RawItem { key: NOTIFY.into(), id: NOTIFY.into(), tip: bell_tip(n, self.es), icon: icon.clone() });
            }
        }
        // The input language, while the PC has several layouts (as Windows' indicator): the user's
        // text for the layout, or its code with the keyboard under it when a language has several.
        match keyboard::now() {
            Some(l) => {
                let (top, bottom) = self.kbd_text(&l);
                let key = format!("{top}\n{bottom}");
                if self.kbd.as_ref().is_none_or(|(k, _)| *k != key) {
                    self.kbd = Some((key, sysicons::text_icon(&top, &bottom)));
                }
                if let Some((_, icon)) = &self.kbd {
                    let next = self.sys.get("keyboard").is_none_or(|c| c.click == "flyout");
                    out.push(core::RawItem { key: KEYBOARD.into(), id: KEYBOARD.into(), tip: kbd::tip(&l, next, self.es), icon: icon.clone() });
                }
            }
            None => self.kbd = None,
        }
        // lumbak's status icons, only while their state is on (the same pixels each time: nothing redraws).
        let status = |id: &str, icon: &core::Rgba, tip: &str| core::RawItem { key: id.into(), id: id.into(), tip: tip.into(), icon: icon.clone() };
        if (self.mic_muted || !self.mic_apps.is_empty()) && !self.by_widgets.0 {
            let icon = if self.mic_muted { &*MIC_ICON } else { &*MIC_ON_ICON };
            out.push(status(MIC, icon, &mic_tip(self.mic_muted, &self.mic_apps, self.es)));
        }
        if crate::awake::on() && !self.by_widgets.1 {
            out.push(status(AWAKE, &*AWAKE_ICON, &crate::awake::tip(self.es))); // until when, if it ends by itself
        }
        out
    }

    /// `Event::Sound`: whether the microphone in use is muted now and who uses it (its status
    /// icon), and the volume (beside its icon, if asked).
    pub fn sound_changed(&mut self, n: &volume::Sound) {
        let muted = n.mic_muted == Some(true);
        let vol = Some((n.volume * 100.0).round().clamp(0.0, 100.0) as u8);
        let label = self.vol_look.text != IconText::None && (vol != self.vol || n.muted != self.vol_muted);
        // The volume icon made here: its waves, its mute and its tooltip follow.
        let own = vol != self.vol || n.muted != self.vol_muted;
        self.vol = vol;
        self.vol_muted = n.muted;
        if muted != self.mic_muted || n.mic_apps != self.mic_apps || label || own {
            self.mic_muted = muted;
            self.mic_apps = n.mic_apps.clone();
            self.on_changed();
        }
    }

    /// The microphone's icon reads muted now (its menu's first row unmutes, else mutes).
    pub fn mic_muted(&self) -> bool {
        self.mic_muted
    }

    /// Keep awake was turned on or off (app.rs, after the bar's menu): its icon comes or goes.
    /// (`frame` also sees any change through `awake::version`.)
    pub fn awake_changed(&mut self) {
        self.awake_gen = crate::awake::version();
        self.on_changed();
    }

    /// Read the network's details again (name, signal, Internet: they block, so on a worker) when
    /// the last reading is `max_age` old; `frame` redraws when they come (`NET_NEW`).
    fn read_net(&mut self, max_age: Duration) {
        if self.net_read.is_some_and(|t| t.elapsed() < max_age) || NET_BUSY.swap(true, Ordering::AcqRel) {
            return;
        }
        self.net_read = Some(Instant::now());
        std::thread::spawn(|| {
            unsafe { _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) }; // WinRT
            let d = network::now();
            *NET_NOW.lock().unwrap() = Some(d);
            NET_BUSY.store(false, Ordering::Release);
            NET_NEW.store(true, Ordering::Release);
            _ = slint::invoke_from_event_loop(|| {}); // wake the loop
        });
    }

    /// The language indicator's text for layout `l` (its options' `labels`, keyboard.rs `label`).
    fn kbd_text(&self, l: &keyboard::Layout) -> (String, String) {
        let labels = self.sys.get("keyboard").map(|c| kbd::labels(&c.opts)).unwrap_or_default();
        kbd::label(l, &labels)
    }

    /// The foreground changed: an app's menu may have closed.
    pub fn foreground(&mut self) {
        // Each window keeps its own layout: the indicator follows the one in front.
        if self.live && self.sys_shown("keyboard") {
            let now = keyboard::now().map(|l| {
                let (top, bottom) = self.kbd_text(&l);
                format!("{top}\n{bottom}")
            });
            if now != self.kbd.as_ref().map(|(k, _)| k.clone()) {
                self.on_changed();
            }
        }
        if self.menu.is_some_and(|t| t.elapsed() > Duration::from_millis(300)) && !core::menu_open() {
            self.menu = None;
            self.maybe_close();
        }
    }

    /// The panel is animating open or closed: the loop must keep drawing frames.
    pub fn animating(&self) -> bool {
        self.closing.is_some() || self.panel.as_ref().is_some_and(|p| p.fresh || p.layer.win.has_active_animations())
    }

    /// After Slint's timers ran: what they and the mouse hook flagged, then draw the popups.
    pub fn frame(&mut self) {
        if CLICKED.swap(false, Ordering::Acquire) {
            let p = POINT { x: CLICK_X.load(Ordering::Relaxed), y: CLICK_Y.load(Ordering::Relaxed) };
            if self.panel.as_ref().is_some_and(|pn| !inside(&pn.rect, p) && !inside(&pn.ctx.bar, p)) {
                self.close();
            }
        }
        // `|`, not `||`: every flag is taken.
        let new = NET_NEW.swap(false, Ordering::Acquire) | BT_NEW.swap(false, Ordering::Acquire) | NOTE_NEW.swap(false, Ordering::Acquire);
        // Keep awake: a timed one whose time came ends, and a change from anywhere (the bar's menu,
        // the widget, its timer) brings the cup, takes it away or changes its tooltip.
        crate::awake::check();
        let g = crate::awake::version();
        let awake = g != std::mem::replace(&mut self.awake_gen, g);
        if self.flags.virt.take() || new || awake {
            self.on_changed();
        }
        if self.flags.close.take() {
            self.maybe_close();
        }
        if self.flags.click.take() {
            self.close();
        }
        if self.flags.tip.take()
            && let Some((text, r, ctx)) = self.tip_next.take()
        {
            // Over the icon, beside the bar (above a bottom one).
            let at = if ctx.edge.vertical() { RECT { top: r.top, bottom: r.bottom, ..ctx.bar } } else { RECT { left: r.left, right: r.right, ..ctx.bar } };
            self.show_tip(text, at, ctx.edge, ctx.mon, ctx.scale, 8.0, true);
        }
        if let Some(p) = &mut self.panel {
            p.layer.render();
            if std::mem::take(&mut p.fresh) {
                p.ui.set_open(true); // animates in
            }
        }
        if self.closing.as_ref().is_some_and(|(_, t)| t.elapsed() >= PANEL_ANIM) {
            self.closing = None;
        }
        if let Some((p, _)) = &mut self.closing {
            p.layer.render();
        }
        if let Some((_, g)) = &mut self.drag {
            g.layer.render();
        }
        if let Some(t) = &mut self.tip {
            t.layer.render();
        }
    }

    /// A tooltip over the hovered panel cell `i`, centred on it, as big as its text needs (None: gone).
    fn set_tip(&mut self, tip: Option<(String, usize)>) {
        self.tip = None;
        let (Some((text, i)), Some(p)) = (tip.filter(|t| !t.0.trim().is_empty()), &self.panel) else { return };
        let (k, lk, mon) = (p.ctx.scale, self.look, p.ctx.mon);
        let step = lk.cell + lk.cell_gap;
        let (c, r) = ((i % lk.cols) as f32, (i / lk.cols) as f32);
        let cell_x = p.rect.left as f32 + (lk.pad + c * step + lk.cell / 2.0) * k;
        let cell_y = p.rect.top as f32 + (lk.pad + r * step) * k;
        let at = RECT { left: cell_x.round() as i32, top: cell_y.round() as i32, right: cell_x.round() as i32, bottom: cell_y.round() as i32 };
        self.show_tip(text, at, Position::Bottom, mon, k, 4.0, false);
    }

    /// A tooltip next to `at` (screen px), centred on it, `gap` logical px off it on the side away
    /// from a bar at `edge` (above it for `Bottom`), inside monitor `mon`, as big as its text needs.
    #[allow(clippy::too_many_arguments)]
    fn show_tip(&mut self, text: String, at: RECT, edge: Position, mon: RECT, k: f32, gap: f32, bar: bool) {
        let (ui, win) = platform::create(|| TrayTip::new().unwrap());
        crate::ui::panel(&ui);
        ui.set_text(text.into());
        ui.show().unwrap();
        let (w, h) = (ui.get_need_w().max(40.0), ui.get_need_h());
        let size = SIZE { cx: (w * k).round() as i32, cy: (h * k).round() as i32 };
        let pos = crate::bar::beside(at, size, edge, (gap * k).round() as i32, mon, 0);
        let mut layer = Layered::new(win);
        layer.place(pos, size, k);
        layer.show(true);
        self.tip = Some(Tip { _ui: ui, layer, bar });
    }

    /// The pointer came onto pinned icon `id` (None: onto none of them, or off the row): its
    /// tooltip after a moment, or its popover (through app.rs, `take_hover`).
    fn hover_icon(&mut self, id: Option<String>, ctx: &TrayCtx) {
        if id == self.bar_hot {
            return;
        }
        self.tip_t.stop();
        self.tip_next = None;
        if self.tip.as_ref().is_some_and(|t| t.bar) {
            self.tip = None;
        }
        let panel = id.as_deref().and_then(|i| self.panel_of(i));
        let rect = id.as_deref().and_then(|i| self.rect_of(i, ctx));
        // Off an icon whose panel its click opened: that panel closes as a hovered one does.
        let clicked = self.click_hot.take().is_some();
        if self.panel_hover.is_some() || panel.is_some() || clicked {
            self.hover_out = Some(panel.zip(rect));
        }
        self.panel_hover = panel;
        if panel.is_none()
            && let (Some(i), Some(r)) = (id.as_deref(), rect)
            && self.wants_tip(i)
            && let Some(text) = self.items.iter().find(|it| it.id == i).map(|it| it.tip.clone()).filter(|t| !t.trim().is_empty())
        {
            self.tip_next = Some((text, r, *ctx));
            let f = self.flags.clone();
            self.tip_t.start(TimerMode::SingleShot, Duration::from_millis(TIP_MS), move || f.tip.set(true));
        }
        self.bar_hot = id;
    }

    /// Which of Windows' icons shows a popover on hover: volume, network, battery, Bluetooth and
    /// the language, unless set otherwise (or their click opens it instead).
    fn panel_of(&self, id: &str) -> Option<&'static str> {
        let n = System::of(id)?.name();
        let on = self.sys.get(n).is_none_or(|c| c.hover == "panel");
        (on && has_panel(n) && !self.opens_on_click(n)).then_some(n)
    }

    /// Icon `name`'s click opens its panel (`click`: "panel"), hovering doesn't.
    fn opens_on_click(&self, name: &str) -> bool {
        self.sys.get(name).is_some_and(|c| on_click(name, c))
    }

    /// An icon whose click opens its panel was clicked since the last call: its name and box on
    /// screen. app.rs opens its panel there, or closes it (widgets/mod.rs `toggle`).
    pub fn take_click_panel(&mut self) -> Option<(&'static str, RECT)> {
        self.click_panel.take()
    }

    /// Shows its tooltip: apps' icons always (as Windows does), Windows' own unless set to nothing
    /// ("panel" on an icon whose panel is missing is its tooltip).
    fn wants_tip(&self, id: &str) -> bool {
        System::of(id).is_none_or(|s| self.sys.get(s.name()).is_none_or(|c| c.hover != "none"))
    }

    /// The hovered icon with a popover changed since the last call: Some((its name, its box on
    /// screen)), or None when the pointer left it. app.rs hands it to the widget registry.
    pub fn take_hover(&mut self) -> Option<Option<(&'static str, RECT)>> {
        self.hover_out.take()
    }

    /// The icon with a popover under the pointer now (a press there closes the popover).
    pub fn hovered_panel(&self) -> Option<&'static str> {
        self.panel_hover
    }

    /// Windows says the power status changed (plugged in or out, the charge): redraw the battery now.
    pub fn power_changed(&mut self) {
        self.on_changed();
    }

    /* ---------------- the bar row ---------------- */

    fn pinned_items(&self) -> Vec<usize> {
        self.pins.iter().filter_map(|id| self.items.iter().position(|i| i.id == *id)).collect()
    }

    /// Layout from the pins and the chevron's slot, then the model.
    fn build_row(&mut self) {
        self.pinned = self.pinned_items();
        let np = self.pinned.len();
        let at = if self.chevron_at < 0 { np } else { (self.chevron_at as usize).min(np) };
        self.row.clear();
        let mut x = 0.0;
        for k in 0..=np {
            let m = if k < at { k } else if k == at { np } else { k - 1 };
            let w = if m == np { self.look.chev_w } else { self.look.slot_w(&self.items[self.pinned[m]]) };
            // Down a vertical bar each slot is a row across the bar (Windows 10's vertical taskbar
            // stacks them so), as tall as an icon's button is wide, its text under the icon
            // (tray.slint `TrayGlyph.below`).
            let (a, w) = match self.col {
                None => (w, w),
                Some(col) if m == np => (self.look.chev_w, col),
                Some(col) => {
                    let it = &self.items[self.pinned[m]];
                    let below = if it.inside || it.label.is_empty() { 0.0 } else { (self.look.pin_icon * 0.7).round() + 3.0 };
                    (self.look.pin_w + below, col)
                }
            };
            self.row.push(Slot { m, x, a, w });
            x += a + self.look.slot_gap;
        }
        self.width = if self.live { x - self.look.slot_gap } else { 0.0 };
        self.sync_slots();
    }

    fn sync_slots(&self) {
        if !self.live {
            return;
        }
        let np = self.pinned.len();
        let dragged = self.drag.as_ref().map(|d| d.0.as_str());
        let rows: Vec<TraySlot> = (0..=np)
            .map(|m| {
                let s = self.row.iter().find(|s| s.m == m).unwrap();
                match self.pinned.get(m) {
                    Some(&i) => {
                        let it = &self.items[i];
                        TraySlot { x: s.x, a: s.a, ghost: dragged == Some(it.id.as_str()), ..self.look.slot(it, s.w) }
                    }
                    None => TraySlot {
                        img: self.chev[0].clone(),
                        alt: self.chev[1].clone(),
                        x: s.x,
                        w: s.w,
                        a: s.a,
                        size: CHEV_ICON,
                        aspect: 1.0,
                        mono: true,
                        ghost: false,
                        active: self.panel.is_some(),
                        label: Default::default(),
                        inside: false,
                        label_w: 0.0,
                        text_l: 0.0,
                        text_w: 0.0,
                        flat: self.look.win8,
                    },
                }
            })
            .collect();
        let keys: Vec<String> = (0..=np).map(|m| self.pinned.get(m).map_or_else(String::new, |&i| self.items[i].id.clone())).collect();
        let mut old = self.slot_keys.borrow_mut();
        match patch(&old, &keys) {
            // The icons that stay keep their elements (their x glides); only one that comes is
            // made (tray.slint fades it in) and only one that goes is dropped. Replacing the whole
            // model instead made every icon again: the whole tray flashed for one new icon.
            Some(ops) => {
                for op in ops {
                    match op {
                        Patch::Remove(i) => _ = self.slots.remove(i),
                        Patch::Insert(i) => self.slots.insert(i, rows[i].clone()),
                    }
                }
                for (i, r) in rows.into_iter().enumerate() {
                    if self.slots.row_data(i).as_ref() != Some(&r) {
                        self.slots.set_row_data(i, r);
                    }
                }
            }
            None => self.slots.set_vec(rows),
        }
        *old = keys;
    }

    fn slot_at(&self, x: f32) -> Option<&Slot> {
        let g = self.look.slot_gap / 2.0;
        self.row.iter().find(|s| x >= s.x - g && x < s.x + s.a + g)
    }

    /* ---------------- input ---------------- */

    /// The pointer on a dock's tray row (see `Action::Tray`). Some: a right click on one of
    /// Explorer's icons, app.rs shows lumbak's menu for it.
    pub fn input(&mut self, d: &mut Dock, ev: TrayIn) -> Option<System> {
        if !self.live {
            return None;
        }
        let np = self.pinned.len();
        let m = self.slot_at(ev.x).map(|s| s.m);
        match ev.what {
            TrayWhat::Move => {
                d.ui.set_tray_hot(m.map_or(-1, |m| m as i32));
                self.close_t.stop(); // back on the bar
                self.move_press(ev.screen);
                // Not while a button is held (a press, a drag): nothing pops up meanwhile.
                if self.press.is_none() {
                    let id = m.filter(|&m| m < np).and_then(|m| self.pinned.get(m)).map(|&i| self.items[i].id.clone());
                    self.hover_icon(id, &d.tray_ctx());
                }
            }
            TrayWhat::Out => {
                d.ui.set_tray_hot(-1);
                self.hover_icon(None, &d.tray_ctx());
                if self.panel.is_some() {
                    self.close_later();
                }
            }
            TrayWhat::Down(Button::Left) => {
                self.forget_tip();
                self.dismiss_menu();
                if let Some(m) = m {
                    let id = self.pinned.get(m).map(|&i| self.items[i].id.clone()).unwrap_or_default();
                    self.press = Some(Press { id, src: Src::Bar, ctx: d.tray_ctx(), start: ev.screen, moved: false });
                    d.set_tray_grab(true);
                }
            }
            TrayWhat::Down(_) => {
                self.forget_tip();
                self.dismiss_menu();
            }
            TrayWhat::Up(Button::Left) => {
                d.set_tray_grab(false);
                self.release(ev.screen);
            }
            TrayWhat::Up(Button::Right) => {
                if let Some(&i) = m.filter(|&m| m < np).and_then(|m| self.pinned.get(m)) {
                    let id = self.items[i].id.clone();
                    return self.right_click(&id, &d.tray_ctx());
                }
            }
            TrayWhat::Up(_) => {}
            TrayWhat::Wheel(d) => {
                if let Some(&i) = m.and_then(|m| self.pinned.get(m)) {
                    self.wheel(&self.items[i].id, d);
                }
            }
        }
        None
    }

    /// A press hides the hovered icon's tooltip (and the pending one) until the pointer moves to
    /// another icon, as Windows does.
    fn forget_tip(&mut self) {
        self.tip_t.stop();
        self.tip_next = None;
        if self.tip.as_ref().is_some_and(|t| t.bar) {
            self.tip = None;
        }
    }

    /// Input on the panel's window.
    pub fn owns(&self, h: windows::Win32::Foundation::HWND) -> bool {
        self.panel.as_ref().is_some_and(|p| p.layer.hwnd == h)
    }

    /// Input on the panel's window; Some as in [`Tray::input`].
    pub fn panel_msg(&mut self, m: Msg) -> Option<System> {
        let Some(p) = &mut self.panel else { return None };
        let (k, base) = (p.ctx.scale, p.layer.pos);
        let screen = |x: i32, y: i32| POINT { x: base.x + x, y: base.y + y };
        let lk = self.look;
        let cell = |x: i32, y: i32, n: usize| lk.cell_at(x as f32 / k, y as f32 / k, n);
        let mut new_tip: Option<Option<(String, usize)>> = None;
        match m {
            Msg::Move(x, y) => {
                let hot = cell(x, y, p.list.len());
                if hot != p.hot {
                    p.hot = hot;
                    p.ui.set_hot(hot.map_or(-1, |i| i as i32));
                    new_tip = Some(hot.and_then(|i| self.items.iter().find(|it| it.id == p.list[i]).map(|it| (it.tip.clone(), i))));
                }
                self.close_t.stop();
                self.move_press(screen(x, y));
            }
            Msg::Leave => {
                p.hot = None;
                p.ui.set_hot(-1);
                new_tip = Some(None);
                self.close_later();
            }
            Msg::Down(Button::Left, x, y) => {
                let id = cell(x, y, p.list.len()).map(|i| p.list[i].clone());
                let ctx = p.ctx;
                self.dismiss_menu();
                if let Some(id) = id {
                    self.press = Some(Press { id, src: Src::Panel, ctx, start: screen(x, y), moved: false });
                }
            }
            Msg::Down(..) => self.dismiss_menu(),
            // Windows 7's "Customize...": lumbak's own tray settings.
            Msg::Up(Button::Left, _, y) if lk.win7 && self.press.is_none() && y as f32 / k >= p.layer.size.cy as f32 / k - lk.foot + 8.0 => {
                self.close();
                crate::settings_proc::open_settings(Some("tray"));
            }
            Msg::Up(Button::Left, x, y) => self.release(screen(x, y)),
            Msg::Up(Button::Right, x, y) => {
                if let Some(id) = cell(x, y, p.list.len()).map(|i| p.list[i].clone()) {
                    let ctx = p.ctx;
                    return self.right_click(&id, &ctx);
                }
            }
            Msg::Wheel(d, x, y) => {
                if let Some(id) = cell(x, y, p.list.len()).map(|i| p.list[i].clone()) {
                    self.wheel(&id, d);
                }
            }
            _ => {}
        }
        if let Some(t) = new_tip {
            self.set_tip(t);
        }
        None
    }

    /// Pointer moved (screen px) with the button held: the chevron slides, an icon starts a drag.
    fn move_press(&mut self, p: POINT) {
        let Some(mut pr) = self.press.take() else { return };
        if !self.movable {
            self.press = Some(pr); // a click still opens the menu or starts the icon; nothing drags
            return;
        }
        let k = pr.ctx.scale;
        let (dx, dy) = ((p.x - pr.start.x) as f32, (p.y - pr.start.y) as f32);
        if pr.id.is_empty() {
            let along = if pr.ctx.edge.vertical() { dy } else { dx }; // the chevron slides along the bar
            if pr.moved || along.abs() >= DRAG_PX * k {
                if !pr.moved {
                    pr.moved = true;
                    self.close();
                }
                // Slot among the other slots whose middle is right of the pointer.
                let x = pr.ctx.along(p);
                let others: Vec<&Slot> = self.row.iter().filter(|s| s.m != self.pinned.len()).collect();
                let at = others.iter().position(|s| x < s.x + s.a / 2.0).unwrap_or(others.len()) as i32;
                if at != self.chevron_at {
                    self.chevron_at = at;
                    self.build_row();
                }
            }
        } else {
            if !pr.moved && dx.hypot(dy) >= DRAG_PX * k {
                pr.moved = true;
                if let Some(it) = self.items.iter().find(|i| i.id == pr.id) {
                    self.drag = Some((pr.id.clone(), ghost(it.img.clone(), k, p)));
                    self.sync_slots();
                    self.fill_panel();
                }
            }
            if let Some((_, g)) = &mut self.drag {
                let s = (GHOST * k).round() as i32;
                g.layer.place(POINT { x: p.x - s / 2, y: p.y - s / 2 }, SIZE { cx: s, cy: s }, k);
            }
        }
        self.press = Some(pr);
    }

    /// Left button up.
    fn release(&mut self, p: POINT) {
        let Some(pr) = self.press.take() else { return };
        if pr.id.is_empty() {
            if pr.moved {
                self.save();
            } else if self.panel.is_some() {
                self.close();
            } else {
                self.open(pr.ctx);
            }
        } else if self.drag.is_some() {
            self.drop_icon(pr, p);
        } else {
            self.left_click(&pr.id, pr.src == Src::Panel, &pr.ctx);
        }
    }

    /// An icon was dragged and dropped at `p`.
    fn drop_icon(&mut self, pr: Press, p: POINT) {
        let Some((id, _)) = self.drag.take() else { return };
        let mut rest: Vec<String> = self.pins.iter().filter(|x| **x != id).cloned().collect();
        if inside(&pr.ctx.bar, p) {
            // Before the first shown icon whose middle is right of the pointer, the dragged one aside
            // (by id: the pins also hold icons not shown now, so a count of shown ones is no index).
            let next = self
                .row
                .iter()
                .filter_map(|s| self.pinned.get(s.m).map(|&i| (s, &self.items[i].id)))
                .find(|(s, x)| **x != id && s.x + s.a / 2.0 >= pr.ctx.along(p))
                .and_then(|(_, x)| rest.iter().position(|r| r == x));
            rest.insert(next.unwrap_or(rest.len()), id);
            self.pins = rest;
        } else {
            self.pins = rest;
            // A status icon (or the bell) taken off the bar stays in the hidden icons (`pin_status`
            // skips those in `order`).
            if System::of(&id).and_then(System::auto_pin).is_some() && !self.order.contains(&id) {
                self.order.push(id.clone());
            }
            // Dropped inside the panel: that is where it lands in the panel's order.
            if let Some(pn) = self.panel.as_ref().filter(|pn| inside(&pn.rect, p)) {
                let cell = |j: usize| self.cell_box(pn, j);
                let others: Vec<(usize, &String)> = pn.list.iter().enumerate().filter(|(_, x)| **x != id).collect();
                let (px, py) = (p.x as f32, p.y as f32);
                let at = others
                    .iter()
                    .position(|&(j, _)| {
                        let (l, t, r, b) = cell(j);
                        py < t || (py <= b && px < (l + r) / 2.0)
                    })
                    .unwrap_or(others.len());
                let mut ids: Vec<String> = others.into_iter().map(|(_, x)| x.clone()).collect();
                ids.insert(at, id);
                self.order = ids;
            }
        }
        self.save();
        self.build_row();
        self.refresh_panel();
    }

    /// Writes only the tray's fields: apps/mod.rs keeps its own copy of the pins in the same file.
    fn save(&self) {
        let mut s = load_state();
        s.tray_pins = self.pins.clone();
        s.tray_order = self.order.clone();
        s.chevron_at = self.chevron_at;
        _ = save_state(&s);
    }

    /// Panel cell `j` on screen (physical px): left, top, right, bottom.
    fn cell_box(&self, pn: &Panel, j: usize) -> (f32, f32, f32, f32) {
        let (lk, k) = (self.look, pn.ctx.scale);
        let (c, r) = ((j % lk.cols) as f32, (j / lk.cols) as f32);
        let step = lk.cell + lk.cell_gap;
        let (l, t) = (pn.rect.left as f32 + (lk.pad + c * step) * k, pn.rect.top as f32 + (lk.pad + r * step) * k);
        (l, t, l + lk.cell * k, t + lk.cell * k)
    }

    /// Where icon `id` is on screen (physical px): its panel cell while the panel shows it, else
    /// its slot on the bar. Apps that place their menu by the icon ask for it (`tray_click`).
    fn rect_of(&self, id: &str, ctx: &TrayCtx) -> Option<RECT> {
        let r = |(l, t, r, b): (f32, f32, f32, f32)| RECT { left: l.round() as i32, top: t.round() as i32, right: r.round() as i32, bottom: b.round() as i32 };
        if let Some(pn) = &self.panel
            && let Some(j) = pn.list.iter().position(|x| x == id)
        {
            return Some(r(self.cell_box(pn, j)));
        }
        let i = self.items.iter().position(|it| it.id == id)?;
        let m = self.pinned.iter().position(|&p| p == i)?;
        let s = self.row.iter().find(|s| s.m == m)?;
        Some(ctx.slot(s.x, s.a))
    }

    /* ---------------- clicks ---------------- */

    fn left_click(&mut self, id: &str, from_panel: bool, ctx: &TrayCtx) {
        if let Some(s) = System::of(id) {
            if self.opens_on_click(s.name()) {
                if !from_panel {
                    // Its panel, over it (app.rs, `take_click_panel`); the next click closes it.
                    self.forget_tip();
                    self.click_panel = self.rect_of(id, ctx).map(|r| (s.name(), r));
                    self.click_hot = Some(s.name());
                    return;
                }
                // From the hidden icons, which close: what the icon does by default.
                self.run_click(s, "flyout", "");
                return self.close();
            }
            self.system_click(s);
            if from_panel {
                self.close();
            }
            return;
        }
        let Some(key) = self.items.iter().find(|i| i.id == id).map(|i| i.key.clone()) else { return };
        let at = self.rect_of(id, ctx);
        let now = Instant::now();
        let dbl_ms = unsafe { GetDoubleClickTime() } as u64;
        let dbl = self.last_click.take().is_some_and(|(k, t)| k == key && now.duration_since(t) < Duration::from_millis(dbl_ms));
        if dbl {
            // What a real double click on the taskbar sends: the second press arrives as DBLCLK.
            self.click_t.stop();
            send(key, core::Click::Double, at);
            if from_panel {
                self.close();
            }
        } else {
            self.last_click = Some((key.clone(), now));
            send(key, core::Click::Left, at);
            if from_panel {
                // Many apps (Epic, SteelSeries...) open on double click: closing right away
                // would remove the icon before the second click lands.
                let f = self.flags.clone();
                self.click_t.start(TimerMode::SingleShot, Duration::from_millis(500), move || f.click.set(true));
            }
        }
    }

    /// A left click on one of Windows' icons (or one taken out): what the user set for it (Windows'
    /// panel by default).
    /// lumbak's status icons: the microphone's mutes or unmutes it, keep awake's turns it off.
    fn system_click(&mut self, s: System) {
        match s {
            System::Mic => return set_mic_muted(!self.mic_muted),
            System::Awake => {
                crate::awake::set(false);
                return self.on_changed();
            }
            _ => {}
        }
        let c = self.sys.get(s.name()).cloned().unwrap_or_default();
        self.run_click(s, &c.click, &c.command);
    }

    /// Click `click` (a `SysIcon::click`) on Windows' icon `s`; `command` for "custom".
    fn run_click(&mut self, s: System, click: &str, command: &str) {
        let open = |u: &str| lumbak_core::shell::apps::launch(u.into());
        // This click's press closed Windows' Quick Settings (flyouts::press): don't open it again.
        let qs_closed = flyouts::pressed() == Some(Flyout::QuickSettings);
        match click {
            "none" => {}
            // Its panel: the bar's row asked app.rs (`left_click`); taken out, its card opens it
            // (widgets/mod.rs).
            "panel" => {}
            // The language: the next layout, as Alt+Shift.
            "flyout" if s == System::Keyboard => keyboard::next(),
            "settings" => open(s.settings()),
            "mixer" => open("ms-settings:apps-volume"),
            // Quick Settings' sound outputs page; a second click closes it (see below).
            "outputs" if !qs_closed => open("ms-controlcenter:volume"),
            // A program or link; none typed yet: nothing (not the default click).
            "custom" => {
                if !command.trim().is_empty() {
                    open(command.trim());
                }
            }
            "battery" => open("ms-settings:batterysaver"),
            "mode" => {
                // The next power mode (efficiency → balanced → performance → ...), like Windows' slider.
                std::thread::spawn(|| {
                    if let Some(m) = battery::power_mode() {
                        let all = battery::PowerMode::ALL;
                        let i = all.iter().position(|&x| x == m).unwrap_or(0);
                        battery::set_power_mode(all[(i + 1) % all.len()]);
                    }
                });
            }
            "awake" => {
                crate::awake::toggle();
                self.on_changed(); // its cup comes or goes
            }
            "wifi" => {
                std::thread::spawn(|| {
                    unsafe { _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) }; // WinRT radios
                    if let Some(on) = toggles::wifi_radio()
                        && toggles::toggle_set(toggles::Toggle::Wifi, !on).is_ok()
                    {
                        crate::popups::osd::post(crate::popups::osd::Note::Toggle(crate::popups::osd::Kind::Wifi, !on));
                    }
                });
            }
            "wifisettings" => open("ms-settings:network-wifi"),
            // Windows' Wi-Fi list (Windows 11: Quick Settings on its Wi-Fi page); a second click
            // closes it, as for the panel below.
            "networks" if !qs_closed => open(crate::widgets::network::NETWORKS),
            "bluetooth" => {
                std::thread::spawn(|| {
                    unsafe { _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) }; // WinRT radios
                    if let Some(on) = toggles::bluetooth_radio()
                        && toggles::toggle_set(toggles::Toggle::Bluetooth, !on).is_ok()
                    {
                        crate::popups::osd::post(crate::popups::osd::Note::Toggle(crate::popups::osd::Kind::Bluetooth, !on));
                    }
                });
            }
            // Windows' "Add a device" (what Settings' Bluetooth & devices > Add device opens).
            "add" => open("ms-settings-connectabledevices:devicediscovery"),
            // The notification center; a second click closes it (the press does: flyouts::press).
            _ if s == System::Notifications && self.own_panel => crate::popups::notify::request(),
            _ if s == System::Notifications => {
                if flyouts::pressed() != Some(Flyout::Notifications) {
                    open(s.flyout());
                }
            }
            k @ ("mute" | "micmute") => {
                let target = if k == "mute" { volume::Target::Output } else { volume::Target::Mic };
                std::thread::spawn(move || {
                    if let Some(st) = volume::sound_state(false) {
                        let now = if target == volume::Target::Mic { st.mic_muted.unwrap_or(false) } else { st.muted };
                        volume::sound_set(target, None, None, Some(!now));
                    }
                });
            }
            // A second click: the press closed Windows' panel, don't open it again.
            _ if qs_closed => {}
            _ => open(s.flyout()),
        }
    }

    /// Some: one of Explorer's icons, whose menu is lumbak's (app.rs shows it).
    fn right_click(&mut self, id: &str, ctx: &TrayCtx) -> Option<System> {
        if let Some(s) = System::of(id) {
            return Some(s);
        }
        if let Some(key) = self.items.iter().find(|i| i.id == id).map(|i| i.key.clone()) {
            send(key, core::Click::Right, self.rect_of(id, ctx));
            self.menu = Some(Instant::now());
        }
        None
    }

    /// Clicking the dock or the panel while an app's menu is up closes the menu (the dock never
    /// takes focus, so the menu would never notice).
    fn dismiss_menu(&mut self) {
        if self.menu.take().is_some() {
            std::thread::spawn(core::dismiss_menu);
        }
    }

    /* ---------------- the panel ---------------- */

    /// Panel order: unpinned icons by `order`, new ones after.
    fn panel_ids(&self) -> Vec<String> {
        let mut v: Vec<(usize, &str)> = self
            .items
            .iter()
            .filter(|i| !self.pins.contains(&i.id))
            .enumerate()
            .map(|(n, i)| (self.order.iter().position(|o| *o == i.id).unwrap_or(self.order.len() + n), i.id.as_str()))
            .collect();
        v.sort();
        v.into_iter().map(|(_, id)| id.to_owned()).collect()
    }

    fn open(&mut self, ctx: TrayCtx) {
        let Some(s) = self.row.iter().find(|s| s.m == self.pinned.len()) else { return };
        let right = ctx.at(s.x + s.a); // its far end along the bar (its bottom down a vertical one)
        let (ui, win) = platform::create(|| TrayPanel::new().unwrap());
        crate::ui::panel(&ui);
        ui.show().unwrap();
        let model = Rc::new(VecModel::default());
        ui.set_icons(model.clone().into());
        ui.set_tip(DEFAULT_TIP.into());
        ui.set_win7(self.look.win7);
        ui.set_win10(self.look.win10);
        ui.set_win8(self.look.win8);
        ui.set_tint(self.tint);
        ui.set_link(self.link.into());
        ui.set_cols(self.look.cols as i32);
        ui.set_glyph(self.look.panel_icon);
        ui.set_shape(shape(&self.shape));
        ui.set_cell(self.look.cell);
        ui.set_pad(self.look.pad);
        let layer = Layered::new(win);
        self.closing = None;
        self.panel = Some(Panel { ui, layer, model, list: self.panel_ids(), ctx, right, rect: RECT::default(), hot: None, fresh: true });
        self.place_panel();
        self.fill_panel();
        if let Some(p) = &self.panel {
            p.layer.show(true);
        }
        hook(true);
        self.sync_slots();
    }

    /// Also when the docks are rebuilt (monitors changed): the panel's anchor is gone.
    pub fn close(&mut self) {
        self.tip = None;
        if let Some(p) = self.panel.take() {
            p.ui.set_open(false); // fades out, then `frame` drops it
            self.closing = Some((p, Instant::now()));
            hook(false);
            self.close_t.stop();
            self.click_t.stop();
            if self.press.as_ref().is_some_and(|p| p.src == Src::Panel) {
                self.press = None;
                self.drag = None;
            }
            self.sync_slots();
        }
    }

    fn close_later(&mut self) {
        let f = self.flags.clone();
        self.close_t.start(TimerMode::SingleShot, Duration::from_millis(600), move || f.close.set(true));
    }

    /// The grace period ran out (or a menu closed): close unless the pointer is back, a drag is
    /// on, or an app's menu is still up (then the next foreground change asks again).
    fn maybe_close(&mut self) {
        let Some(p) = &self.panel else { return };
        let mut at = POINT::default();
        unsafe { _ = GetCursorPos(&mut at) };
        if self.press.is_some() || inside(&p.rect, at) || inside(&p.ctx.bar, at) || (self.menu.is_some() && core::menu_open()) {
            return;
        }
        self.close();
    }

    /// Icons changed under an open panel.
    fn refresh_panel(&mut self) {
        let ids = self.panel_ids();
        let Some(p) = &mut self.panel else { return };
        if p.list != ids {
            p.list = ids;
        }
        self.place_panel();
        self.fill_panel();
    }

    fn fill_panel(&self) {
        let Some(p) = &self.panel else { return };
        let dragged = self.drag.as_ref().map(|d| d.0.as_str());
        let rows: Vec<PanelIcon> = p
            .list
            .iter()
            .filter_map(|id| self.items.iter().find(|i| i.id == *id))
            // In a cell there is no room beside the icon: only a percentage on it shows (the tip has it).
            .map(|i| PanelIcon {
                img: i.img.clone(),
                aspect: i.aspect,
                ghost: dragged == Some(i.id.as_str()),
                label: if i.inside { i.label.as_str().into() } else { Default::default() },
                text_l: i.text_box.0,
                text_w: i.text_box.1,
            })
            .collect();
        p.model.set_vec(rows);
    }

    /// Size from the icon count; sits right-aligned above the chevron (below it on a top dock),
    /// kept inside the monitor.
    fn place_panel(&mut self) {
        let Some(p) = &mut self.panel else { return };
        let (k, ctx) = (p.ctx.scale, p.ctx);
        let (w, h) = self.look.panel(p.list.len());
        let size = SIZE { cx: (w * k).round() as i32, cy: (h * k).round() as i32 };
        let edge = (8.0 * k) as i32; // the panel's right edge overhangs the chevron by 8 px
        // Windows 10's sits on the bar; Windows 8.1's flyouts stand ~8 px off it (measured on its
        // jump list and clock flyout; its hidden-icons window was never captured).
        let gap = if self.look.win10 { 0 } else if self.look.win8 { (8.0 * k).round() as i32 } else { (PANEL_GAP * k).round() as i32 };
        // Beside a vertical bar its bottom overhangs the chevron's the same way.
        let (x, y) = match ctx.edge {
            Position::Left | Position::Right => (
                if ctx.edge == Position::Left { ctx.bar.right + gap } else { ctx.bar.left - size.cx - gap },
                (p.right + edge - size.cy).clamp(ctx.mon.top + edge, (ctx.mon.bottom - size.cy - edge).max(ctx.mon.top)),
            ),
            _ => (
                (p.right + edge - size.cx).clamp(ctx.mon.left + edge, (ctx.mon.right - size.cx - edge).max(ctx.mon.left)),
                if ctx.edge == Position::Top { ctx.bar.bottom + gap } else { ctx.bar.top - size.cy - gap },
            ),
        };
        p.layer.place(POINT { x, y }, size, k);
        p.rect = RECT { left: x, top: y, right: x + size.cx, bottom: y + size.cy };
    }
}

/// Windows 11's Quick Settings (ShellHost's `ControlCenterWindow`, any of its pages: Wi-Fi,
/// Bluetooth, sound outputs) has the focus, as it does while open. Only the foreground counts:
/// the Escape that closes it goes to the focused window, so if that's anything else (a dialog in
/// the user's app) it must not be sent.
fn quick_settings_open() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow};
    unsafe {
        let mut buf = [0u16; 64];
        let n = GetClassNameW(GetForegroundWindow(), &mut buf) as usize;
        String::from_utf16_lossy(&buf[..n.min(buf.len())]) == "ControlCenterWindow"
    }
}

/// Close Windows' Quick Settings if it's on screen (Escape: it has the focus while open). For
/// lumbak's own panels opening over it (notify.rs).
pub fn close_quick_settings() {
    // Not twice: the press of this click already did (flyouts::press), and it may still be fading.
    if flyouts::pressed() != Some(Flyout::QuickSettings) && quick_settings_open() {
        unsafe {
            keybd_event(VK_ESCAPE.0 as u8, 0, KEYBD_EVENT_FLAGS(0), lumbak_core::shell::apps::SENT);
            keybd_event(VK_ESCAPE.0 as u8, 0, KEYEVENTF_KEYUP, lumbak_core::shell::apps::SENT);
        }
    }
}

fn inside(r: &RECT, p: POINT) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}

/// Forward a click to the app, off the UI thread (it borrows the foreground, which can wait on
/// a busy app).
fn send(key: String, button: core::Click, at: Option<RECT>) {
    std::thread::spawn(move || core::tray_click(&key, button, at));
}

const VOLUME: &str = "7820AE73-23E3-4229-82C1-E41CB67D5B9C";
const NETWORK: &str = "7820AE74-23E3-4229-82C1-E41CB67D5B9C";
const POWER: &str = "7820AE75-23E3-4229-82C1-E41CB67D5B9C";
/// "Safely remove hardware".
const HARDWARE: &str = "7820AE78-23E3-4229-82C1-E41CB67D5B9C";
/// Explorer's Bluetooth icon, registered when Windows' "Show the Bluetooth icon in the
/// notification area" is on; dropped (`on_changed`): lumbak's own `BLUETOOTH` replaces it.
const WIN_BLUETOOTH: &str = "6DA68F06-00F1-4E6E-8158-7F1FFD4F9DB9";
/// lumbak's status icons (made here, not GUIDs: no app can register these ids).
const MIC: &str = "lumbak.mic";
const AWAKE: &str = "lumbak.awake";
/// lumbak's drawings of Windows 11's Bluetooth icon and notifications bell (same: not GUIDs).
const BLUETOOTH: &str = "lumbak.bluetooth";
const NOTIFY: &str = "lumbak.notifications";
/// The input language indicator (Windows 11's, left of its other icons).
const KEYBOARD: &str = "lumbak.keyboard";
static MIC_ICON: LazyLock<core::Rgba> = LazyLock::new(sysicons::mic_muted_icon);
static MIC_ON_ICON: LazyLock<core::Rgba> = LazyLock::new(|| sysicons::mic_icon(false));
static AWAKE_ICON: LazyLock<core::Rgba> = LazyLock::new(sysicons::awake_icon);

/// Bluetooth's state and the notifications, from core's watcher threads (`bt_changed`,
/// `note_changed`): the last one, and a newer one waiting for `frame`.
static BT_NOW: Mutex<Option<bluetooth::BtNow>> = Mutex::new(None);
static BT_NEW: AtomicBool = AtomicBool::new(false);
static NOTE_NOW: Mutex<Option<notifications::NotifyNow>> = Mutex::new(None);
static NOTE_NEW: AtomicBool = AtomicBool::new(false);

fn bt_changed(n: bluetooth::BtNow) {
    *BT_NOW.lock().unwrap() = Some(n);
    BT_NEW.store(true, Ordering::Release);
    _ = slint::invoke_from_event_loop(|| {}); // wake the loop
}

fn note_changed(n: notifications::NotifyNow) {
    *NOTE_NOW.lock().unwrap() = Some(n);
    NOTE_NEW.store(true, Ordering::Release);
    _ = slint::invoke_from_event_loop(|| {}); // wake the loop
}

/// The bell's tooltip: "3 notificaciones", "No hay notificaciones", "No molestar activado · 2
/// notificaciones"; "Centro de notificaciones" when Windows doesn't let lumbak count them.
fn bell_tip(n: notifications::NotifyNow, es: bool) -> String {
    let t = crate::lang::tr(es);
    let count = match n.count {
        None => t("Notification center", "Centro de notificaciones").to_string(),
        Some(0) => t("No notifications", "No hay notificaciones").to_string(),
        Some(1) => t("1 notification", "1 notificación").to_string(),
        Some(c) => t("{n} notifications", "{n} notificaciones").replace("{n}", &c.to_string()),
    };
    let dnd = t("Do not disturb is on", "No molestar activado");
    match (n.dnd, n.count) {
        (true, Some(c)) if c > 0 => format!("{dnd} · {count}"),
        (true, _) => dnd.to_string(),
        (false, _) => count,
    }
}

/// The name Windows' icons and lumbak's status icons go by in the settings (`traySystem`).
fn sys_name(id: &str) -> Option<&'static str> {
    SYS_IDS.into_iter().find(|(g, _)| id.eq_ignore_ascii_case(g)).map(|(_, n)| n)
}

/// Windows' icons and lumbak's status icons: (id, `traySystem` name).
const SYS_IDS: [(&str, &str); 9] =
    [(VOLUME, "volume"), (NETWORK, "network"), (POWER, "power"), (HARDWARE, "hardware"), (MIC, "mic"), (AWAKE, "awake"), (BLUETOOTH, "bluetooth"), (NOTIFY, "notifications"), (KEYBOARD, "keyboard")];

/// The microphone icon's tooltip: who uses it, whether it's muted, what a click does.
fn mic_tip(muted: bool, apps: &[String], es: bool) -> String {
    let t = crate::lang::tr(es);
    let text = match (muted, apps.is_empty()) {
        (true, true) => t("Microphone muted · click to unmute", "Micrófono silenciado · clic para activarlo"),
        (true, false) => t("Microphone muted ({who}) · click to unmute", "Micrófono silenciado ({who}) · clic para activarlo"),
        (false, _) => t("{who} is using your microphone · click to mute", "{who} está usando el micrófono · clic para silenciarlo"),
    };
    text.replace("{who}", &apps.join(", "))
}

/// Mute or unmute the microphone in use (a call's, else the default), off the UI thread (COM);
/// `Event::Sound` then tells the tray.
fn set_mic_muted(on: bool) {
    std::thread::spawn(move || volume::sound_set(volume::Target::Mic, None, None, Some(on)));
}

/// Setting `trayHover` as the .slint files take it.
pub fn shape(s: &str) -> i32 {
    match s {
        "square" => 1,
        "circle" => 2,
        "none" => 3,
        _ => 0,
    }
}

/// Explorer's own icons (their GUIDs are the same on every Windows). Windows 11's taskbar handles
/// their clicks itself (a right click forwarded to Explorer's icon does nothing), so lumbak does
/// what Windows 11 does: its flyouts by URI (no synthesized keystrokes) and its menus.
/// Plus lumbak's status icons, made here and shown only while their state is on, as Windows shows
/// its own (the microphone in use or muted: a click mutes / unmutes it; keep awake: a click turns
/// it off); their menu is lumbak's too.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum System {
    Volume,
    Network,
    Power,
    Mic,
    Awake,
    /// lumbak's drawing of Windows 11's Bluetooth state (in its Quick Settings).
    Bluetooth,
    /// lumbak's drawing of Windows 11's notifications bell (after its clock).
    Notifications,
    /// lumbak's drawing of Windows 11's input language indicator ("ESP"): its click is set like the
    /// others' ("flyout", the default, moves to the next layout); its panel lists the layouts.
    Keyboard,
}

impl System {
    const ALL: [System; 8] = [System::Volume, System::Network, System::Power, System::Mic, System::Awake, System::Bluetooth, System::Notifications, System::Keyboard];

    fn of(id: &str) -> Option<System> {
        const IDS: [(&str, System); 8] = [
            (VOLUME, System::Volume),
            (NETWORK, System::Network),
            (POWER, System::Power),
            (MIC, System::Mic),
            (AWAKE, System::Awake),
            (BLUETOOTH, System::Bluetooth),
            (NOTIFY, System::Notifications),
            (KEYBOARD, System::Keyboard),
        ];
        IDS.iter().find(|(g, _)| id.eq_ignore_ascii_case(g)).map(|&(_, s)| s)
    }

    /// One of lumbak's status icons.
    fn status(self) -> bool {
        matches!(self, System::Mic | System::Awake)
    }

    /// Goes on the bar by itself the first time it shows (`pin_status`): Some(false) at the start
    /// of the pins (the status icons), Some(true) at the end (the bell, as Windows 11 places it).
    fn auto_pin(self) -> Option<bool> {
        match self {
            s if s.status() => Some(false),
            System::Notifications => Some(true),
            // Windows 11 puts it first, before the network and volume.
            System::Keyboard => Some(false),
            _ => None,
        }
    }

    /// Left click. `ms-controlcenter:` (ShellHost.exe) opens Quick Settings, as Windows 11's
    /// own three icons do (its "volume" page, the sound output list, is the "outputs" click).
    /// Bluetooth: Quick Settings on its Bluetooth page (ShellExperienceHost's `ms-actioncenter:`
    /// takes `controlcenter/<page>`). The bell: the notification center (Win + N).
    fn flyout(self) -> &'static str {
        match self {
            System::Bluetooth => "ms-actioncenter:controlcenter/bluetooth",
            System::Notifications => "ms-actioncenter:",
            _ => "ms-controlcenter:",
        }
    }

    /// By its name in the settings.
    pub fn named(n: &str) -> Option<System> {
        System::ALL.into_iter().find(|s| s.name() == n)
    }

    /// The name in the settings (`traySystem`, Settings' Tray page).
    pub fn name(self) -> &'static str {
        match self {
            System::Volume => "volume",
            System::Network => "network",
            System::Power => "power",
            System::Mic => "mic",
            System::Awake => "awake",
            System::Bluetooth => "bluetooth",
            System::Notifications => "notifications",
            System::Keyboard => "keyboard",
        }
    }

    /// Its page in Windows' Settings.
    fn settings(self) -> &'static str {
        match self {
            System::Volume | System::Mic => "ms-settings:sound",
            System::Network => "ms-settings:network",
            System::Power | System::Awake => "ms-settings:powersleep",
            System::Bluetooth => "ms-settings:bluetooth",
            System::Notifications => "ms-settings:notifications",
            System::Keyboard => "ms-settings:regionlanguage",
        }
    }
}

impl Tray {
    /// Icons never get the wheel (Explorer does it for the taskbar): over the volume one (in the
    /// tray or taken out), move the default output's volume by its step (its options' `wheel`,
    /// `wheelStep`). Off the UI thread (COM).
    fn wheel(&self, id: &str, d: i32) {
        if let Some(s) = System::of(id) {
            self.wheel_sys(s, d);
        }
    }

    fn wheel_sys(&self, s: System, d: i32) {
        let Some(step) = self.vol_look.wheel.filter(|_| d != 0 && s == System::Volume) else { return };
        std::thread::spawn(move || {
            if let Some(v) = volume::sound_state(false) {
                volume::sound_set(volume::Target::Output, None, Some(v.volume + step * d.signum() as f32), None);
            }
        });
    }
}

/// How often the network icon's details are read again, and sooner when the connection changed
/// under the last reading (or there is none yet).
const NET_EVERY: Duration = Duration::from_secs(10);
const NET_RETRY: Duration = Duration::from_secs(2);
/// The network's details, read on a worker (`Tray::read_net`): the last reading, a newer one
/// waiting for `frame`, a read under way.
static NET_NOW: Mutex<Option<network::NetNow>> = Mutex::new(None);
static NET_NEW: AtomicBool = AtomicBool::new(false);
static NET_BUSY: AtomicBool = AtomicBool::new(false);

/// The network icon's tooltip: "Home-WiFi\nWi-Fi, excellent signal", "Ethernet\nConnected by
/// cable", with "No Internet access" under either when it's so; "Not connected". `d`: the last
/// details, used when they're of the connection the PC has now (else the kind alone).
fn net_tip(kind: sysicons::Net, d: Option<&network::NetNow>, es: bool) -> String {
    use crate::widgets::network::signal;
    use sysicons::Net;
    let t = crate::lang::tr(es);
    let d = d.filter(|d| d.kind == kind);
    let line = match (kind, d.and_then(|d| d.bars)) {
        (Net::Off, _) => return t("Not connected", "Sin conexión").into(),
        // The signal's word: "excellent", "excelente" (its English one translated here).
        (Net::Wifi, Some(b)) => t("Wi-Fi, {signal} signal", "Wi-Fi, señal {signal}").replace("{signal}", if es { signal(b, true) } else { crate::lang::en(signal(b, false)) }),
        (Net::Wifi, None) => t("Connected over Wi-Fi", "Conectado por Wi-Fi").to_string(),
        (Net::Wired, _) => t("Connected by cable", "Conectado por cable").to_string(),
    };
    let mut s = match d.map(|d| d.name.as_str()).filter(|n| !n.is_empty()) {
        Some(name) => format!("{name}\n{line}"),
        None => line,
    };
    if d.and_then(|d| d.internet) == Some(false) {
        s.push('\n');
        s.push_str(t("No Internet access", "Sin acceso a Internet"));
    }
    s
}

/// The battery icon's tooltip: "Battery: 87% (charging)", "..., 3 h 20 min left", and energy
/// saver when it's on (it turns the icon amber). Same words as the battery panel's status line.
/// The volume icon's tooltip (when lumbak makes it): "Volumen: 45%", "Volumen: silenciado".
fn volume_tip(pct: Option<u8>, muted: bool, es: bool) -> String {
    let t = crate::lang::tr(es);
    match (pct, muted) {
        (_, true) => t("Volume: muted", "Volumen: silenciado").into(),
        (Some(p), false) => t("Volume: {n}%", "Volumen: {n}%").replace("{n}", &p.to_string()),
        (None, false) => t("Volume", "Volumen").into(),
    }
}

fn battery_tip(b: &sysicons::BatteryNow, es: bool) -> String {
    let t = crate::lang::tr(es);
    let state = match (b.charging, b.plugged, b.left) {
        (true, ..) => t(" (charging)", " (cargando)").to_string(),
        (false, true, _) if b.pct >= 99 => t(" (fully charged)", " (cargada)").to_string(),
        (false, true, _) => t(" (plugged in, not charging)", " (enchufada, sin cargar)").to_string(),
        (false, false, Some(s)) => t(", {t} left", ", quedan {t}").replace("{t}", &hours(s)),
        _ => String::new(),
    };
    let saver = if b.saver { t(" · energy saver", " · ahorro de energía") } else { "" };
    format!("{}: {}%{state}{saver}", t("Battery", "Batería"), b.pct)
}

/// "3 h 20 min", "45 min".
fn hours(s: u32) -> String {
    let (h, m) = (s / 3600, s % 3600 / 60);
    if h > 0 { format!("{h} h {m} min") } else { format!("{m} min") }
}

fn ghost(img: Image, k: f32, at: POINT) -> Ghost {
    let (ui, win) = platform::create(|| TrayGhost::new().unwrap());
    ui.set_img(img);
    ui.show().unwrap();
    let mut layer = Layered::new(win);
    let s = (GHOST * k).round() as i32;
    layer.place(POINT { x: at.x - s / 2, y: at.y - s / 2 }, SIZE { cx: s, cy: s }, k);
    layer.show(true);
    Ghost { _ui: ui, layer }
}

/// The arrow's pictures for `look`: Windows 8.1's filled triangle, else the thin chevron.
fn chevs(look: &Look, k: f32) -> [Image; 2] {
    if look.win8 { [triangle(false, k), triangle(true, k)] } else { [chevron(false, k), chevron(true, k)] }
}

/// Windows 8.1's "Show hidden icons" arrow: a filled triangle 9 x 6 px (measured), pointing up or
/// down, as a white mask centred in the chevron's square (4 x 4 samples a pixel).
fn triangle(down: bool, k: f32) -> Image {
    let n = (CHEV_ICON * k).round() as u32;
    let s = n as f32 / CHEV_ICON;
    let (half_w, h) = (4.5 * s, 6.0 * s);
    let (cx, top) = (n as f32 / 2.0, (n as f32 - h) / 2.0);
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(n, n);
    for (i, px) in buf.make_mut_slice().iter_mut().enumerate() {
        let (x, y) = ((i as u32 % n) as f32, (i as u32 / n) as f32);
        let mut hit = 0u32;
        for sy in 0..4 {
            for sx in 0..4 {
                let (fx, fy) = (x + (sx as f32 + 0.5) / 4.0, y + (sy as f32 + 0.5) / 4.0);
                let raw = (fy - top) / h; // 0 at the top, 1 at the bottom
                let t = if down { 1.0 - raw } else { raw }; // 0 at the apex
                if (0.0..=1.0).contains(&t) && (fx - cx).abs() <= half_w * t {
                    hit += 1;
                }
            }
        }
        *px = Rgba8Pixel { r: 255, g: 255, b: 255, a: (hit * 255 / 16) as u8 };
    }
    Image::from_rgba8(buf)
}

/// A dark halo `r` px wide round a glyph (black at 0.35 of the glyph's coverage nearby, under it):
/// Windows 8.1's white system icons have one so they read on a light bar (measured: a 1 px
/// #5d523c ring on #bda678).
fn halo(buf: &mut SharedPixelBuffer<Rgba8Pixel>, r: usize) {
    let (w, h) = (buf.width() as usize, buf.height() as usize);
    let alpha: Vec<u8> = buf.as_slice().iter().map(|p| p.a).collect();
    for (i, p) in buf.make_mut_slice().iter_mut().enumerate() {
        let (x, y) = (i % w, i / w);
        let mut near = 0u8;
        for yy in y.saturating_sub(r)..=(y + r).min(h - 1) {
            for xx in x.saturating_sub(r)..=(x + r).min(w - 1) {
                near = near.max(alpha[yy * w + xx]);
            }
        }
        let a = p.a as f32 / 255.0;
        let out = a + near as f32 / 255.0 * 0.35 * (1.0 - a);
        if out > 0.0 {
            let share = a / out; // the glyph's part of the result; the halo is black
            p.r = (p.r as f32 * share).round() as u8;
            p.g = (p.g as f32 * share).round() as u8;
            p.b = (p.b as f32 * share).round() as u8;
            p.a = (out * 255.0).round() as u8;
        }
    }
}

/// The chevron (pointing up, or down) as a white mask, drawn once at the exact size it is shown
/// at (the renderer scales images nearest-neighbour; no SVG support in this build).
fn chevron(down: bool, k: f32) -> Image {
    let n = (CHEV_ICON * k).round() as u32;
    let s = n as f32 / 16.0; // the 16-unit viewBox of the CSS icon: M4 10 l4 -4 l4 4
    let y = |v: f32| if down { 16.0 - v } else { v };
    let pts = [(4.0 * s, y(10.0) * s), (8.0 * s, y(6.0) * s), (12.0 * s, y(10.0) * s)];
    let seg = |p: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
    };
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(n, n);
    for (i, px) in buf.make_mut_slice().iter_mut().enumerate() {
        let p = ((i as u32 % n) as f32 + 0.5, (i as u32 / n) as f32 + 0.5);
        let d = seg(p, pts[0], pts[1]).min(seg(p, pts[1], pts[2]));
        let cover = (0.5 + 0.9 * s - d).clamp(0.0, 1.0); // 1.8 units wide, round caps
        *px = Rgba8Pixel { r: 255, g: 255, b: 255, a: (cover * 255.0) as u8 };
    }
    Image::from_rgba8(buf)
}

/* ---------------- outside clicks ---------------- */

// While the panel is open a low-level mouse hook reports every button press (a popup that never
// takes focus can't be told it lost it). It only flags and wakes the loop; `frame` decides.
static CLICKED: AtomicBool = AtomicBool::new(false);
static CLICK_X: AtomicI32 = AtomicI32::new(0);
static CLICK_Y: AtomicI32 = AtomicI32::new(0);
/// The icon with its transparent columns trimmed off both sides and the content centred (width
/// kept at least its height): an icon with a margin on one side leaves a gap beside its slot.
fn centred(i: &core::Rgba) -> (Vec<u8>, u32, u32) {
    let (w, h) = (i.w as usize, i.h as usize);
    let lit = |x: usize| (0..h).any(|y| i.px[(y * w + x) * 4 + 3] > 12);
    let (Some(l), Some(r)) = ((0..w).find(|&x| lit(x)), (0..w).rev().find(|&x| lit(x))) else { return (i.px.to_vec(), i.w, i.h) };
    let cw = (r - l + 1).max(h);
    let off = (cw - (r - l + 1)) / 2;
    let mut out = vec![0u8; cw * h * 4];
    for y in 0..h {
        out[(y * cw + off) * 4..][..(r - l + 1) * 4].copy_from_slice(&i.px[(y * w + l) * 4..][..(r - l + 1) * 4]);
    }
    (out, cw as u32, i.h)
}

static HOOK: AtomicIsize = AtomicIsize::new(0);

unsafe extern "system" fn on_mouse(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 && matches!(wp.0 as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
        let pt = unsafe { (*(lp.0 as *const MSLLHOOKSTRUCT)).pt };
        CLICK_X.store(pt.x, Ordering::Relaxed);
        CLICK_Y.store(pt.y, Ordering::Relaxed);
        CLICKED.store(true, Ordering::Release);
        _ = slint::invoke_from_event_loop(|| {}); // wake the loop
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

fn hook(on: bool) {
    if on {
        if HOOK.load(Ordering::Relaxed) == 0 {
            let inst = unsafe { GetModuleHandleW(None).unwrap_or_default() };
            if let Ok(h) = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), Some(inst.into()), 0) } {
                HOOK.store(h.0 as isize, Ordering::Relaxed);
            }
        }
    } else {
        let h = HOOK.swap(0, Ordering::Relaxed);
        if h != 0 {
            unsafe { _ = UnhookWindowsHookEx(HHOOK(h as _)) };
        }
    }
}

/// A step turning a row of icons into another ([`patch`]).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Patch {
    Remove(usize),
    Insert(usize),
}

/// The removals then insertions (indices as they are when each is applied) that turn the row
/// `old` into `new`, keeping the icons in both. Icons that stay in the same order but are
/// reordered among themselves (a drag) need none: their rows are only rewritten. None: neither
/// works (the row must be made again).
fn patch(old: &[String], new: &[String]) -> Option<Vec<Patch>> {
    let mut ops = Vec::new();
    let mut now: Vec<&String> = Vec::with_capacity(old.len());
    for (i, k) in old.iter().enumerate().rev() {
        if !new.contains(k) {
            ops.push(Patch::Remove(i));
        }
    }
    for k in old {
        if new.contains(k) {
            now.push(k);
        }
    }
    if now.len() == new.len() {
        return Some(ops); // the same icons (maybe in another order): rewritten in place
    }
    // Insert where they go, if the icons that stay kept their order.
    if !new.iter().filter(|k| now.contains(k)).eq(now.iter().copied()) {
        return None;
    }
    for (i, k) in new.iter().enumerate() {
        if now.get(i) != Some(&k) {
            ops.push(Patch::Insert(i));
            now.insert(i, k);
        }
    }
    Some(ops)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_icons() {
        assert_eq!(System::of("7820ae73-23e3-4229-82c1-e41cb67d5b9c"), Some(System::Volume));
        assert_eq!(System::of("7820AE75-23E3-4229-82C1-E41CB67D5B9C"), Some(System::Power));
        assert_eq!(System::of(r"C:\app.exe:1"), None);
        assert!(System::of(MIC).is_some_and(System::status) && !System::Volume.status());
        assert_eq!((sys_name(AWAKE), sys_name(HARDWARE)), (Some("awake"), Some("hardware")));
        // Every icon's settings name round-trips; the bell pins itself at the end, Bluetooth doesn't.
        for s in System::ALL {
            assert_eq!(System::named(s.name()), Some(s));
        }
        assert_eq!((System::of(NOTIFY).and_then(System::auto_pin), System::Bluetooth.auto_pin(), System::Mic.auto_pin()), (Some(true), None, Some(false)));
        assert_eq!(sys_name(BLUETOOTH), Some("bluetooth"));
    }

    #[test]
    fn bell_tips() {
        use notifications::NotifyNow;
        assert_eq!(bell_tip(NotifyNow { count: Some(3), dnd: false }, true), "3 notificaciones");
        assert_eq!(bell_tip(NotifyNow { count: Some(1), dnd: false }, false), "1 notification");
        assert_eq!(bell_tip(NotifyNow { count: Some(0), dnd: false }, true), "No hay notificaciones");
        assert_eq!(bell_tip(NotifyNow { count: Some(2), dnd: true }, true), "No molestar activado · 2 notificaciones");
        assert_eq!(bell_tip(NotifyNow { count: None, dnd: true }, false), "Do not disturb is on");
        assert_eq!(bell_tip(NotifyNow { count: None, dnd: false }, true), "Centro de notificaciones");
    }

    #[test]
    fn the_row_changes_only_what_changed() {
        let k = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // One icon comes: only it is made.
        assert_eq!(patch(&k(&["a", "b", ""]), &k(&["a", "dnd", "b", ""])), Some(vec![Patch::Insert(1)]));
        // One goes: only it is dropped.
        assert_eq!(patch(&k(&["a", "dnd", "b", ""]), &k(&["a", "b", ""])), Some(vec![Patch::Remove(1)]));
        // One goes and another comes.
        assert_eq!(patch(&k(&["a", "b", ""]), &k(&["b", "c", ""])), Some(vec![Patch::Remove(0), Patch::Insert(1)]));
        // A drag: the same icons, rewritten in place.
        assert_eq!(patch(&k(&["a", "b", ""]), &k(&["b", "a", ""])), Some(vec![]));
        // Reordered while one comes: made again.
        assert_eq!(patch(&k(&["a", "b", ""]), &k(&["b", "a", "c", ""])), None);
        // The first time: everything comes.
        assert_eq!(patch(&[], &k(&["a", ""])), Some(vec![Patch::Insert(0), Patch::Insert(1)]));
    }

    #[test]
    fn mic_tips() {
        let call = ["Contoso Meet".to_string()];
        assert_eq!(mic_tip(false, &call, true), "Contoso Meet está usando el micrófono · clic para silenciarlo");
        assert_eq!(mic_tip(true, &call, false), "Microphone muted (Contoso Meet) · click to unmute");
        assert_eq!(mic_tip(true, &[], true), "Micrófono silenciado · clic para activarlo");
    }

    #[test]
    fn net_tips() {
        use sysicons::Net;
        let wifi = network::NetNow { kind: Net::Wifi, name: "Home-WiFi".into(), bars: Some(4), internet: Some(true), ..Default::default() };
        assert_eq!(net_tip(Net::Wifi, Some(&wifi), false), "Home-WiFi\nWi-Fi, excellent signal");
        assert_eq!(net_tip(Net::Wifi, Some(&wifi), true), "Home-WiFi\nWi-Fi, señal excelente");
        // Details of another connection: the kind alone.
        assert_eq!(net_tip(Net::Wired, Some(&wifi), false), "Connected by cable");
        let lost = network::NetNow { kind: Net::Wired, name: "Ethernet".into(), internet: Some(false), ..Default::default() };
        assert_eq!(net_tip(Net::Wired, Some(&lost), true), "Ethernet\nConectado por cable\nSin acceso a Internet");
        assert_eq!(net_tip(Net::Off, None, true), "Sin conexión");
    }

    #[test]
    fn battery_tips() {
        let b = |charging, plugged, left| sysicons::BatteryNow { pct: 87, plugged, charging, saver: false, left };
        assert_eq!(battery_tip(&b(true, true, None), false), "Battery: 87% (charging)");
        assert_eq!(battery_tip(&b(false, true, None), true), "Batería: 87% (enchufada, sin cargar)");
        assert_eq!(battery_tip(&sysicons::BatteryNow { pct: 100, ..b(false, true, None) }, true), "Batería: 100% (cargada)");
        assert_eq!(battery_tip(&sysicons::BatteryNow { saver: true, ..b(false, false, None) }, false), "Battery: 87% · energy saver");
        assert_eq!(battery_tip(&b(false, false, Some(12_000)), false), "Battery: 87%, 3 h 20 min left");
        assert_eq!(battery_tip(&b(false, false, None), false), "Battery: 87%");
        // The text with the icon (taken out too: Settings' previews draw it the same way).
        assert_eq!(power_label(IconText::Time, &b(false, false, Some(7800))), ("2 h 10 min".to_string(), false, (0.0, 0.0)));
        assert_eq!(power_label(IconText::Time, &b(true, true, Some(7800))).0, "87%");
        assert_eq!(power_label(IconText::Inside, &b(false, false, None)), ("87".to_string(), true, (0.5 / 30.0, 26.0 / 30.0)));
        assert_eq!(volume_tip(Some(45), false, true), "Volumen: 45%");
        assert_eq!(volume_tip(Some(45), true, false), "Volume: muted");
        assert_eq!(volume_tip(None, false, true), "Volumen");
        let waves: Vec<u8> = [None, Some(0), Some(1), Some(33), Some(34), Some(66), Some(67), Some(100)].map(sysicons::volume_waves).into();
        assert_eq!(waves, [3, 0, 1, 1, 2, 2, 3, 3]);
        let icon = sysicons::volume_icon(3, false);
        assert!((icon.w, icon.h) == (32, 32) && icon.px.chunks(4).any(|p| p[3] > 0));
        assert_eq!(hours(45 * 60), "45 min");
    }

    #[test]
    fn windows_8_1_look() {
        let l = Look::of("win8");
        assert_eq!(l, Look::WIN8);
        assert!(l.win8 && !l.win7 && !l.win10);
        assert_eq!((l.pin_icon, l.pin_w, l.chev_w), (16.0, 24.0, 24.0)); // 16 px icons every 24 px
        // 4 columns of 24 px cells, 12 px in: 12 + 96 + 12 wide; one row, no footer.
        assert_eq!(l.panel(3), (120.0, 12.0 + 24.0 + 12.0));
        assert_eq!(l.cell_at(12.0 + 25.0, 13.0, 3), Some(1));
        assert_eq!(l.cell_at(12.0 + 73.0, 13.0, 3), None); // no fourth icon
        // The other styles don't take it.
        assert!(!Look::of("win10").win8 && !Look::of("modern").win8 && !Look::of("").win8);
    }

    #[test]
    fn halo_rings_a_glyph() {
        let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(3, 3);
        buf.make_mut_slice()[4] = Rgba8Pixel { r: 255, g: 255, b: 255, a: 255 }; // the middle pixel
        halo(&mut buf, 1);
        let px = buf.as_slice();
        assert_eq!((px[4].r, px[4].a), (255, 255)); // the glyph is untouched
        assert!(px.iter().enumerate().all(|(i, p)| i == 4 || (p.r == 0 && p.a == 89))); // 0.35 black all round
        let mut empty = SharedPixelBuffer::<Rgba8Pixel>::new(2, 2);
        halo(&mut empty, 1);
        assert!(empty.as_slice().iter().all(|p| p.a == 0));
    }

    #[test]
    fn panel_cells() {
        let m = Look::MODERN;
        assert_eq!(m.cell_at(10.0, 10.0, 5), Some(0));
        assert_eq!(m.cell_at(8.0 + 42.0 + 1.0, 9.0, 5), Some(1));
        assert_eq!(m.cell_at(8.0 + 38.5, 9.0, 5), None); // the gap between cells
        assert_eq!(m.cell_at(9.0, 8.0 + 42.0 + 1.0, 5), Some(4));
        assert_eq!(m.cell_at(9.0, 8.0 + 42.0 + 1.0, 4), None); // no fifth icon
        assert_eq!(m.cell_at(2.0, 2.0, 5), None); // padding
        assert_eq!(m.panel(5), (180.0, 8.0 + 80.0 + 22.0));
        // Windows 7's: 6 + 8 px in, 32 px cells, 3 columns; 6 + 8 + 96 + 8 + 6 wide.
        let w = Look::WIN7;
        assert_eq!(w.cell_at(14.0 + 33.0, 15.0, 5), Some(1));
        assert_eq!(w.cell_at(15.0, 14.0 + 33.0, 5), Some(3));
        assert_eq!(w.panel(4).0, 124.0);
    }
}
