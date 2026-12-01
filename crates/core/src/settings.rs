//! The dock's settings: a mirror of src/lib/settings.ts (same fields, JSON names and defaults),
//! stored in %APPDATA%\lumbak\settings.json. Only the Settings process writes that file (write a
//! temp file and rename it over, so a reader never sees half a file); the dock reads it with
//! [`get`] and follows changes with [`watch`] (`Event::Settings`).
//! Dock-owned state (pins, icon order, tray pins...) lives next to it in state.json ([`DockState`]),
//! written only by the dock.
use crate::bus::{Event, emit};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Once, OnceLock, RwLock};
use std::{fs, io, thread, time::Duration};
use windows::Win32::Foundation::WAIT_OBJECT_0;
use windows::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FindFirstChangeNotificationW, FindNextChangeNotification,
};
use windows::Win32::System::Threading::{INFINITE, WaitForSingleObject};
use windows::core::HSTRING;

/// Every knob of the glass (src/lib/glass.ts `Glass`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Glass {
    pub tint: String,
    pub tint_alpha: f32,
    /// Mip level, 0–6.
    pub blur: f32,
    pub sat: f32,
    /// Rim refraction, logical px.
    pub refract: f32,
    pub aberration: f32,
    pub bevel: f32,
    pub glow: f32,
    pub edge: f32,
}

impl Glass {
    /// The presets of glass.ts `STYLES`; unknown names give "glass".
    pub fn preset(style: &str) -> Glass {
        let (tint, tint_alpha, blur, sat, glow) = match style {
            "clear" => ("#ffffff", 0.0, 0.0, 1.15, 1.0),
            "frosted" => ("#d9e0f2", 0.18, 4.5, 1.5, 1.0),
            "midnight" => ("#080d1f", 0.6, 3.2, 1.2, 1.0),
            "black" => ("#050508", 0.88, 3.5, 1.0, 0.5),
            "white" => ("#f7f7fa", 0.62, 3.2, 1.1, 1.0),
            _ => ("#ffffff", 0.04, 1.2, 1.4, 1.0),
        };
        Glass { tint: tint.into(), tint_alpha, blur, sat, refract: 26.0, aberration: 4.0, bevel: 18.0, glow, edge: 0.22 }
    }
}

impl Default for Glass {
    fn default() -> Self {
        Glass::preset("glass")
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    #[default]
    Bottom,
    Top,
}

/// Inside the bar, in its own bubble, or embedded next to the tray (where the clock goes).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Dock,
    #[default]
    Bubble,
    Tray,
}

/// src/lib/widgets/types.ts `WidgetInstance`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct WidgetInstance {
    pub id: String,
    /// One of [`WIDGET_TYPES`].
    #[serde(rename = "type")]
    pub kind: String,
    pub place: Place,
    /// Bubble widgets with the same group share one card; None = a card of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// The type's own options (its `defaults()` in src/lib/widgets/<type>/index.ts), parsed by
    /// the widget itself.
    #[serde(default)]
    pub opts: Value,
}

/// Widget types the dock knows; instances of others are dropped on load (so are those of retired
/// types: "toggles", whose switches moved to the bar's menu and the tray's status icons).
pub const WIDGET_TYPES: &[&str] = &["ai", "clock", "media", "weather", "system", "sound", "display", "agenda", "battery", "network"];

/// One of Windows' own tray icons, or one of lumbak's status icons ("mic": the microphone is muted,
/// "awake": keep awake is on; shown only meanwhile, their click fixed: only `show` and `hover`
/// apply). `click`: "flyout" (Windows' Quick Settings) | "settings" (its page in Windows' Settings)
/// | "mute" / "micmute" / "mixer" / "outputs" (volume) | "networks" (Windows' Wi-Fi list) / "wifi"
/// (Wi-Fi on / off) / "wifisettings" (network) | "battery" / "mode" / "awake" (power: its settings
/// page / the next power mode / keep awake on or off) | "none" | "custom" (runs `command`: a path,
/// URL or URI).
/// `hover`: "panel" (a widget's popover: volume the sound widget's, network the network widget's,
/// power the battery widget's) | "tip" | "none". `pop`: that widget's options
/// (its `hover` object is what the panel shows; the dock reads them with the type's schema).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct SysIcon {
    pub show: bool,
    pub click: String,
    pub command: String,
    pub hover: String,
    #[serde(skip_serializing_if = "Value::is_null")]
    pub pop: Value,
}

impl Default for SysIcon {
    fn default() -> Self {
        SysIcon { show: true, click: "flyout".into(), command: String::new(), hover: "panel".into(), pop: Value::Null }
    }
}

/// settings.ts `Settings`. Lengths are logical px.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// A glass.ts style name or "custom".
    pub style: String,
    pub glass: Glass,
    pub icon_size: f32,
    pub magnify: bool,
    /// 1.2 – 2.
    pub magnify_scale: f32,
    pub position: Position,
    pub full_width: bool,
    /// Single-bar shapes (full width / attached): "center" | "left" (Start and apps from the left
    /// edge, the tray stays at the right, like the Windows 10 taskbar). The pill ignores it.
    pub align: String,
    /// Full-width strip, bubbles pushed to the edges, the main bar centred on screen.
    pub spread: bool,
    /// Each dock lists only the windows on its own monitor.
    pub per_monitor: bool,
    /// Which monitors get a dock: "all" | "primary".
    pub monitors: String,
    /// Hovering an open app shows its windows' thumbnails...
    pub previews: bool,
    /// ...after this many ms.
    pub preview_delay: f32,
    /// Hovering a thumbnail shows that window full size.
    pub peek: bool,
    /// Hovering a tile shows its name above it.
    pub hover_label: bool,
    /// Without the magnifier, what marks the hovered tile: "slide" (a soft backdrop gliding
    /// between tiles) | "button" (that tile lights up as a Windows 7 taskbar button).
    pub hover_style: String,
    /// Open apps: "dots" (one per window under the icon) | "button" (a Windows 7 button frame).
    pub indicator: String,
    /// A "show desktop" strip at the screen's right end of the bar.
    pub show_desktop: bool,
    /// App tile menu: "End task" / "Properties" rows.
    pub menu_end_task: bool,
    pub menu_properties: bool,
    /// Notification area: "modern" (lumbak's) | "win7" (Windows 7's sizes, its white panel).
    pub tray_style: String,
    /// Tray icons' size in px (bar and menu), 0: the style's own.
    pub tray_icon_size: f32,
    /// Columns of the hidden-icons menu, 0: the style's own.
    pub tray_cols: u32,
    /// What marks the hovered tray icon: "soft" (rounded backdrop) | "square" | "circle" | "none".
    pub tray_hover: String,
    /// Icons can be dragged (pin, reorder) and the arrow slid.
    pub tray_movable: bool,
    /// Windows' own icons by name (volume, network, power, hardware) and lumbak's status icons (mic,
    /// awake): shown or hidden, and their click.
    pub tray_system: BTreeMap<String, SysIcon>,
    /// The battery icon's percentage: "none" | "inside" (digits in the battery) | "beside" (next to it).
    pub tray_battery: String,
    /// The battery's level colour: "auto" (green charging, red when low, else white) | "level"
    /// (green / amber / red by charge) | "mono" (always white).
    pub tray_battery_color: String,
    /// The Start button in its own bubble.
    pub split_start: bool,
    /// Line between Start and the apps (when not split).
    pub start_separator: bool,
    /// Tray icons + clock in their own bubble.
    pub split_tray: bool,
    /// Off: an attached Windows-style taskbar (full width, flush with the edge, square, one bar).
    pub floating: bool,
    /// start-icons.ts `StartIcon`: a START_ICONS key, "lumbak" or "custom".
    pub start_icon: String,
    /// data: URL of the user's own Start image (startIcon "custom").
    pub start_image: String,
    /// "auto" (dock text color), "accent" or a hex color; SVG icons only.
    pub start_color: String,
    /// What the Start button opens: "windows" (Windows' Start) | "classic" | "grid" | "full"
    /// (lumbak's own menus).
    pub start_menu: String,
    /// "auto" (follows Windows) | "en" | "es".
    pub lang: String,
    /// Updates offered in Settings: "all" (nightlies too) | "stable" (official releases only).
    pub updates: String,
    pub widgets: Vec<WidgetInstance>,
    /// Order of the bubbles around the bar: "start", "main", "tray", "w:<widget id>" / "g:<group>".
    pub bubble_order: Vec<String>,
    pub radius: f32,
    pub accent: String,
    pub schema: u32,
}

/// settings.ts `DEFAULTS`.
impl Default for Settings {
    fn default() -> Self {
        Settings {
            style: "glass".into(),
            glass: Glass::default(),
            icon_size: 28.0,
            magnify: true,
            magnify_scale: 1.6,
            position: Position::Bottom,
            full_width: false,
            align: "center".into(),
            spread: false,
            per_monitor: false,
            monitors: "all".into(),
            previews: true,
            preview_delay: 500.0,
            peek: true,
            hover_label: true,
            hover_style: "slide".into(),
            indicator: "dots".into(),
            show_desktop: false,
            menu_end_task: false,
            menu_properties: false,
            tray_style: "modern".into(),
            tray_icon_size: 0.0,
            tray_cols: 0,
            tray_hover: "soft".into(),
            tray_movable: true,
            tray_system: BTreeMap::new(),
            tray_battery: "none".into(),
            tray_battery_color: "auto".into(),
            split_start: false,
            start_separator: true,
            split_tray: false,
            floating: true,
            start_icon: "grid".into(),
            start_image: String::new(),
            start_color: "auto".into(),
            start_menu: "windows".into(),
            lang: "auto".into(),
            updates: "all".into(),
            widgets: Vec::new(),
            bubble_order: Vec::new(),
            radius: 22.0,
            accent: "#4f9dff".into(),
            schema: 1,
        }
    }
}

/// The clock next to the tray is a regular clock widget, embedded there.
fn tray_clock() -> WidgetInstance {
    let opts = json!({ "show": "both", "hours": "auto", "seconds": false, "dateStyle": "short", "tz2": "", "tz2Label": "" });
    WidgetInstance { id: "clock-tray".into(), kind: "clock".into(), place: Place::Tray, group: None, opts }
}

/// The saved values over the defaults, key by key (a bad value keeps its default
/// instead of throwing the whole file away), plus its migrations. None / garbage: a fresh install.
pub fn parse(text: Option<&str>) -> Settings {
    let saved = text.and_then(|t| serde_json::from_str::<Value>(t).ok());
    let Some(Value::Object(mut saved)) = saved else {
        return Settings { widgets: vec![tray_clock()], ..Default::default() };
    };
    // Bad or unknown widgets are dropped one by one, not the whole list.
    let mut dropped = Vec::new();
    if let Some(Value::Array(ws)) = saved.get_mut("widgets") {
        ws.retain(|w| match serde_json::from_value::<WidgetInstance>(w.clone()) {
            Ok(w) if WIDGET_TYPES.contains(&w.kind.as_str()) => true,
            Ok(w) => {
                dropped.push(w);
                false
            }
            Err(_) => false,
        });
    }
    let Ok(Value::Object(mut base)) = serde_json::to_value(Settings::default()) else { unreachable!() };
    for (k, v) in &saved {
        // Unknown and legacy keys (aiWidget) are ignored.
        let Some(old) = base.insert(k.clone(), v.clone()) else {
            base.remove(k);
            continue;
        };
        if serde_json::from_value::<Settings>(Value::Object(base.clone())).is_err() {
            base.insert(k.clone(), old);
        }
    }
    let mut s: Settings = serde_json::from_value(Value::Object(base)).unwrap_or_default();
    forget_cards(&mut s, &dropped);
    // Before schema 1 the tray clock was fixed: it's now a widget the user can change or remove.
    if !(saved.get("schema").and_then(Value::as_f64).unwrap_or(0.0) >= 1.0) {
        s.widgets.push(tray_clock());
        s.schema = 1;
    }
    // Older settings had only a style name: start its glass from that preset.
    if saved.get("glass").is_none_or(Value::is_null) {
        s.glass = Glass::preset(&s.style);
    }
    s
}

/// The bubbles of dropped widgets leave the saved order: their own card ("w:<id>"), and their
/// group's ("g:<group>") when no widget is left in it.
fn forget_cards(s: &mut Settings, dropped: &[WidgetInstance]) {
    for w in dropped {
        let group = w.group.as_deref().filter(|g| !g.is_empty() && !s.widgets.iter().any(|x| x.group.as_deref() == Some(*g)));
        s.bubble_order.retain(|k| *k != format!("w:{}", w.id) && group.is_none_or(|g| *k != format!("g:{g}")));
    }
}

static DIR: OnceLock<PathBuf> = OnceLock::new();

/// Use this folder instead of %APPDATA%\lumbak (the dock's --config-dir, for trying widgets with
/// a fixture). Once, before anything reads settings.
pub fn set_dir(p: PathBuf) {
    _ = DIR.set(p);
}

/// %APPDATA%\lumbak, or the folder given to `set_dir`.
pub fn dir() -> PathBuf {
    match DIR.get() {
        Some(d) => d.clone(),
        None => PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("lumbak"),
    }
}

pub fn path() -> PathBuf {
    dir().join("settings.json")
}

static CURRENT: RwLock<Option<Arc<Settings>>> = RwLock::new(None);

/// settings.json as it is on disk now (no cache; see `get`).
pub fn load() -> Settings {
    parse(fs::read_to_string(path()).ok().as_deref())
}

/// The current settings (read from disk on the first call). Cheap: clone of an Arc.
pub fn get() -> Arc<Settings> {
    if let Some(s) = CURRENT.read().unwrap().clone() {
        return s;
    }
    let s = Arc::new(load());
    CURRENT.write().unwrap().get_or_insert(s).clone()
}

/// Follow settings.json: on every real change, update `get()` and emit `Event::Settings`.
/// One thread, asleep in the kernel until something in %APPDATA%\lumbak is written. Once.
pub fn watch() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        thread::spawn(|| unsafe {
            _ = fs::create_dir_all(dir());
            let mut last = fs::read(path()).ok();
            get();
            let flags = FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE;
            let Ok(h) = FindFirstChangeNotificationW(&HSTRING::from(dir().as_os_str()), false, flags) else { return };
            while WaitForSingleObject(h, INFINITE) == WAIT_OBJECT_0 {
                // Writers may touch it in steps (truncate, write): let them finish.
                thread::sleep(Duration::from_millis(40));
                if FindNextChangeNotification(h).is_err() {
                    return;
                }
                // Also wakes for state.json and temp files: only settings.json's bytes matter.
                let now = fs::read(path()).ok();
                if now == last {
                    continue;
                }
                let s = Arc::new(parse(now.as_deref().and_then(|b| std::str::from_utf8(b).ok())));
                last = now;
                if *s != *get() {
                    *CURRENT.write().unwrap() = Some(s.clone());
                    emit(Event::Settings(s));
                }
            }
        });
    });
}

/// A pinned app.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Pin {
    /// `shell:AppsFolder\<AUMID>` or the exe path (apps::Win::app).
    pub app: String,
    pub name: String,
}

/// What the dock itself remembers, in state.json.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct DockState {
    pub pins: Vec<Pin>,
    /// Order of dock icons (pinned + running app keys), shared by all docks...
    pub layout: Vec<String>,
    /// ...except with `per_monitor`: then per secondary dock, by monitor key.
    pub layouts: BTreeMap<String, Vec<String>>,
    /// Tray icons dragged onto the bar, by stable id (tray::RawItem::id), in order.
    pub tray_pins: Vec<String>,
    /// Order of the hidden-icons panel.
    pub tray_order: Vec<String>,
    /// Slot of the tray chevron; -1 = after the pinned icons.
    pub chevron_at: i32,
    /// lumbak's Start menu pins, by app key (shell::startdata).
    pub start_pins: Vec<String>,
}

impl Default for DockState {
    fn default() -> Self {
        DockState { pins: Vec::new(), layout: Vec::new(), layouts: BTreeMap::new(), tray_pins: Vec::new(), tray_order: Vec::new(), chevron_at: -1, start_pins: Vec::new() }
    }
}

pub fn load_state() -> DockState {
    let s: DockState = fs::read_to_string(dir().join("state.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    s.canonical()
}

impl DockState {
    /// App keys and tray icon ids as they're made now (`apps::canonical_app`): a packaged app
    /// saved by its versioned path becomes its AUMID; the duplicates that leaves are dropped.
    fn canonical(mut self) -> DockState {
        use crate::shell::apps::canonical_app;
        // "<exe>:<uid>" (a GUID id has no ':'; "shell:AppsFolder\..." is already canonical).
        let icon = |id: &str| match id.rsplit_once(':') {
            Some((exe, uid)) if uid.parse::<u32>().is_ok() => format!("{}:{uid}", canonical_app(exe)),
            _ => id.to_string(),
        };
        let mut pins: Vec<Pin> = Vec::with_capacity(self.pins.len());
        for p in std::mem::take(&mut self.pins) {
            let app = canonical_app(&p.app);
            if !pins.iter().any(|x| x.app.eq_ignore_ascii_case(&app)) {
                pins.push(Pin { app, ..p });
            }
        }
        self.pins = pins;
        self.layout = dedup(std::mem::take(&mut self.layout), canonical_app);
        for v in self.layouts.values_mut() {
            *v = dedup(std::mem::take(v), canonical_app);
        }
        self.start_pins = dedup(std::mem::take(&mut self.start_pins), canonical_app);
        self.tray_pins = dedup(std::mem::take(&mut self.tray_pins), icon);
        self.tray_order = dedup(std::mem::take(&mut self.tray_order), icon);
        self
    }
}

/// Each key through `f`, the first of equal ones (ignoring case) kept.
fn dedup(v: Vec<String>, f: impl Fn(&str) -> String) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(v.len());
    for x in v {
        let x = f(&x);
        if !out.iter().any(|o| o.eq_ignore_ascii_case(&x)) {
            out.push(x);
        }
    }
    out
}

/// Write %APPDATA%\lumbak\`name` atomically (temp file + rename), so a reader (the other
/// process, its watcher) never sees half a file.
fn write_atomic<T: Serialize>(name: &str, v: &T) -> io::Result<()> {
    fs::create_dir_all(dir())?;
    let tmp = dir().join(format!("{name}.tmp"));
    fs::write(&tmp, serde_json::to_vec_pretty(v)?)?;
    fs::rename(tmp, dir().join(name))
}

/// Call it when something changed, not per frame.
pub fn save_state(s: &DockState) -> io::Result<()> {
    write_atomic("state.json", s)
}

/// The dock's quick toggles (its context menu): change, write and apply at once, without
/// waiting for the watcher (which then finds nothing new). The Settings app rereads the file when
/// its window gets the focus back.
pub fn update(f: impl FnOnce(&mut Settings)) -> io::Result<()> {
    let mut s = (*get()).clone();
    f(&mut s);
    save(&s)?;
    let s = Arc::new(s);
    *CURRENT.write().unwrap() = Some(s.clone());
    emit(Event::Settings(s));
    Ok(())
}

/// For the Settings process (and `update`).
pub fn save(s: &Settings) -> io::Result<()> {
    write_atomic("settings.json", s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_keys_dedup() {
        assert_eq!(dedup(vec!["A".into(), "b".into(), "a".into()], |s| s.to_string()), ["A", "b"]);
        let s = DockState { tray_pins: vec![r"C:\x\app.exe:3".into(), "7820AE73-23E3-4229-82C1-E41CB67D5B9C".into()], ..Default::default() }.canonical();
        assert_eq!(s.tray_pins, [r"C:\x\app.exe:3", "7820AE73-23E3-4229-82C1-E41CB67D5B9C"]);
    }
    #[test]
    fn loads_like_settings_ts() {
        let fresh = parse(None);
        assert_eq!(fresh.widgets, vec![tray_clock()]);
        assert_eq!((fresh.icon_size, fresh.radius, fresh.magnify_scale), (28.0, 22.0, 1.6));
        // The "Dock" template's layout (presets.ts): centred, floating, nothing split off.
        assert!(fresh.floating && !fresh.full_width && !fresh.spread && !fresh.split_start && !fresh.split_tray);
        assert!(fresh.magnify && fresh.start_separator && fresh.start_icon == "grid" && fresh.start_menu == "windows");
        assert_eq!((fresh.monitors.as_str(), fresh.align.as_str()), ("all", "center"));
        assert_eq!(parse(Some(r#"{"schema":1,"align":"left"}"#)).align, "left");
        assert!(fresh.floating && parse(Some(r#"{"schema":1}"#)).floating && !parse(Some(r#"{"schema":1,"floating":false}"#)).floating);
        // A corrupt file (half written, not an object) is a fresh install, never a panic.
        for bad in [r#"{"iconSize": 4"#, "[1,2]", "null", "", "\u{feff}garbage"] {
            assert_eq!(parse(Some(bad)), fresh);
        }
        // Pre-schema file: gets the tray clock; no glass: the style's preset.
        let old = parse(Some(r#"{"style":"midnight","iconSize":48}"#));
        assert_eq!((old.icon_size, old.schema, old.widgets.len()), (48.0, 1, 1));
        assert_eq!(old.glass, Glass::preset("midnight"));
        // A bad value keeps its default, the rest still loads; unknown widget types are dropped.
        let s = parse(Some(
            r##"{"schema":1,"iconSize":"big","radius":10,"position":"top","aiWidget":true,
                "glass":{"tint":"#000000"},
                "widgets":[{"id":"a","type":"clock","place":"bubble","opts":{}},{"id":"b","type":"nope","place":"dock"},{"id":"c"}]}"##,
        ));
        assert_eq!((s.icon_size, s.radius, s.position), (28.0, 10.0, Position::Top));
        assert_eq!(s.glass.tint, "#000000");
        assert_eq!(s.glass.tint_alpha, 0.04); // missing glass fields: defaults
        assert_eq!(s.widgets.iter().map(|w| w.id.as_str()).collect::<Vec<_>>(), ["a"]);
        // A retired type (the quick toggles widget) goes, and its bubbles with it; a group someone
        // else is still in stays.
        let r = parse(Some(
            r#"{"schema":1,"bubbleOrder":["main","w:t1","g:g1","g:g2"],
                "widgets":[{"id":"t1","type":"toggles","place":"bubble"},{"id":"t2","type":"toggles","place":"bubble","group":"g1"},
                           {"id":"t3","type":"toggles","place":"bubble","group":"g2"},{"id":"c","type":"clock","place":"bubble","group":"g2"}]}"#,
        ));
        assert_eq!((r.widgets.len(), r.bubble_order.join(" ")), (1, "main g:g2".into()));
        // Round trip keeps settings.ts' JSON names.
        let j = serde_json::to_value(&s).unwrap();
        assert!(j.get("iconSize").is_some() && j.get("magnifyScale").is_some() && j["widgets"][0]["type"] == "clock");
        assert_eq!(parse(Some(&j.to_string())), s);
    }
}
