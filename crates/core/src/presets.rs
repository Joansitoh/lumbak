//! The bar's designs ([`TEMPLATES`], Settings' Bar page), each one
//! fixed set of settings. lumbak's own set the layout only (never the glass or the accent); the
//! Windows natives (`native`) also the style, to look like that Windows. The design in use is
//! whichever's `matches` keys equal the settings: nothing extra is stored, and tweaking the icon
//! size or the corners keeps it picked.
//!
//! The full templates ([`THEMES`], Settings' Templates page) set every lumbak setting at once, from
//! a fresh install's: a design, then their own look, Start, notifications and widgets.
use crate::settings::{self, Glass, Place, Settings, WidgetInstance};
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

pub struct Template {
    pub id: &'static str,
    /// Imitates a Windows version's bar, its style included.
    pub native: bool,
    /// The few shape keys that identify it.
    pub matches: Map<String, Value>,
    /// What it sets (settings.json's keys).
    pub set: Map<String, Value>,
    /// Over the options of the clock next to the tray.
    pub clock: Map<String, Value>,
}

/// The parts' keys, each over the ones before (as `{ ...a, ...b }` in JavaScript).
fn merge(parts: &[&Value]) -> Map<String, Value> {
    let mut m = Map::new();
    for p in parts {
        if let Value::Object(o) = p {
            m.extend(o.clone());
        }
    }
    m
}

/// Style `style`'s glass (`Glass::preset`) with `over`'s knobs changed.
fn glass(style: &str, over: Value) -> Value {
    let mut g = serde_json::to_value(Glass::preset(style)).unwrap_or_default();
    if let (Some(g), Value::Object(o)) = (g.as_object_mut(), over) {
        g.extend(o);
    }
    g
}

fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

/// In the order Settings shows them: the natives (oldest first), then lumbak's.
pub static TEMPLATES: LazyLock<Vec<Template>> = LazyLock::new(|| {
    // Every template: no bubbles apart, Start where its menu puts it, the bar as thick as its icons.
    let solo = json!({ "spread": false, "splitStart": false, "splitTray": false, "startPosition": "", "barSize": 0 });
    // How tiles react and show open apps: lumbak's own, or Windows 7's taskbar buttons.
    let modern = json!({ "hoverLabel": true, "hoverStyle": "slide", "indicator": "dots", "showDesktop": false, "trayStyle": "modern" });
    let aero = json!({ "hoverLabel": false, "hoverStyle": "button", "indicator": "button", "showDesktop": true, "trayStyle": "win7", "previews": true, "previewDelay": 400 });
    // Windows 8.1's taskbar buttons: a flat box on open apps (no Aero glow), the button lit when
    // pointed at, no hover labels (it shows thumbnails instead), "show desktop" a click zone only.
    let metro = json!({ "hoverLabel": false, "hoverStyle": "button", "indicator": "flat", "showDesktop": true, "trayStyle": "win8", "previews": true, "previewDelay": 400 });
    // The Windows bars: attached, at the bottom, square, no magnifier.
    let flat = Value::Object(merge(&[
        &json!({ "position": "bottom", "floating": false, "fullWidth": true }),
        &solo,
        &json!({ "magnify": false, "iconSize": 24, "radius": 0, "startSeparator": false }),
    ]));
    // lumbak's: centred, floating (a pill) or attached.
    let lumbak = |floating: bool| json!({ "position": "bottom", "align": "center", "floating": floating, "fullWidth": !floating });
    // The clock as two lines: the time over the short numeric date.
    let stacked = |align: &str, scale: f64| {
        json!({ "show": "both", "dateStyle": "numeric", "weekday": false, "layout": "stack", "align": align, "weight": "normal", "scale": scale })
    };
    let both = json!({ "show": "both" });
    let t = |id: &'static str, native: bool, matches: Value, set: Map<String, Value>, clock: Value| Template { id, native, matches: obj(matches), set, clock: obj(clock) };
    vec![
        t(
            "win7",
            true,
            json!({ "align": "left", "floating": false, "indicator": "button", "startMenu": "classic" }),
            // Aero: translucent blue-grey glass.
            merge(&[
                &flat,
                &aero,
                &json!({ "iconSize": 26, "align": "left", "startIcon": "orb", "startMenu": "classic", "style": "custom",
                         "glass": glass("frosted", json!({ "tint": "#4a6a8f", "tintAlpha": 0.45 })) }),
            ]),
            // Time over the date, centred, plain weight.
            Value::Object(merge(&[&stacked("center", 1.0), &json!({ "highlight": true })])),
        ),
        t(
            "win81",
            true,
            // Its flat box on open apps and its own Start screen tell it from 7 (button) and 10 (line).
            json!({ "align": "left", "floating": false, "indicator": "flat", "startMenu": "win8" }),
            // A 40 px bar (32 px icons), flat and square, the accent tinted at ~61% over the
            // wallpaper with no blur, no sheen and no top glow; the flat white Start logo.
            merge(&[
                &flat,
                &metro,
                &json!({ "iconSize": 32, "align": "left", "startIcon": "win8", "startMenu": "win8", "style": "custom",
                         "glass": glass("clear", json!({ "tint": "#4617b4", "tintAlpha": 0.61, "blur": 0, "sat": 1, "glow": 0, "edge": 0 })) }),
            ]),
            stacked("center", 1.1),
        ),
        t(
            "win10",
            true,
            json!({ "align": "left", "floating": false, "indicator": "line", "startMenu": "win10" }),
            merge(&[
                &flat,
                &modern,
                &json!({ "trayStyle": "win10", "showDesktop": true, "align": "left", "startIcon": "win10", "startMenu": "win10", "indicator": "line",
                         "hoverLabel": false, "previews": true, "previewDelay": 400, "style": "black", "glass": glass("black", json!({})) }),
            ]),
            stacked("right", 1.0),
        ),
        t(
            "win11",
            true,
            json!({ "align": "center", "floating": false, "startIcon": "win11", "startMenu": "windows" }),
            merge(&[
                &flat,
                &modern,
                &json!({ "align": "center", "startIcon": "win11", "startMenu": "windows", "style": "midnight", "glass": glass("midnight", json!({})) }),
            ]),
            both.clone(),
        ),
        t(
            "dock",
            false,
            json!({ "align": "center", "floating": true, "fullWidth": false, "startSeparator": true }),
            merge(&[
                &modern,
                &lumbak(true),
                &solo,
                &json!({ "magnify": true, "iconSize": 28, "radius": 22, "startIcon": "grid", "startSeparator": true, "startMenu": "windows" }),
            ]),
            both.clone(),
        ),
        t(
            "bar",
            false,
            json!({ "align": "center", "fullWidth": true, "startMenu": "classic" }),
            merge(&[
                &modern,
                &lumbak(false),
                &solo,
                &json!({ "magnify": false, "iconSize": 20, "radius": 4, "startIcon": "orb", "startSeparator": true, "startMenu": "classic" }),
            ]),
            stacked("right", 1.0),
        ),
        t(
            "grid",
            false,
            json!({ "align": "center", "fullWidth": true, "startMenu": "grid" }),
            merge(&[
                &modern,
                &lumbak(false),
                &solo,
                &json!({ "magnify": false, "iconSize": 24, "radius": 0, "startIcon": "grid", "startSeparator": true, "startMenu": "grid" }),
            ]),
            both.clone(),
        ),
        t(
            "minimal",
            false,
            json!({ "align": "center", "floating": true, "fullWidth": false, "startSeparator": false }),
            merge(&[
                &modern,
                &lumbak(true),
                &solo,
                &json!({ "magnify": false, "iconSize": 22, "radius": 14, "startIcon": "dots", "startSeparator": false, "startMenu": "windows" }),
            ]),
            both,
        ),
    ]
});

/// The template by its id.
pub fn template(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.id == id)
}

/// The design `s` is in (None: none of them, the user's own).
pub fn active(s: &Settings) -> Option<&'static Template> {
    let v = serde_json::to_value(s).ok()?;
    TEMPLATES.iter().find(|t| t.matches.iter().all(|(k, x)| v.get(k) == Some(x)))
}

/// The settings after applying `tp` (`s` is untouched).
pub fn apply(s: &Settings, tp: &Template) -> Settings {
    let mut v = serde_json::to_value(s).unwrap_or_default();
    if let Some(o) = v.as_object_mut() {
        o.extend(tp.set.clone());
    }
    let Ok(mut out) = serde_json::from_value::<Settings>(v) else { return s.clone() };
    // The user's own Start image survives a design (e.g. a Windows 7 orb picture they chose).
    if s.start_icon == "custom" && !s.start_image.is_empty() {
        out.start_icon = "custom".into();
    }
    for w in out.widgets.iter_mut().filter(|w| w.kind == "clock" && w.place == Place::Tray) {
        let mut o = w.opts.as_object().cloned().unwrap_or_default();
        o.extend(tp.clock.clone());
        w.opts = Value::Object(o);
    }
    // A "show desktop" widget placed by the user stays the one: no strip at the bar's end as well.
    if out.widgets.iter().any(|w| w.kind == "desktop") {
        out.show_desktop = false;
    }
    out
}

/// A widget a full template adds: its type, the card it shares with the template's others of the
/// same `group`, and its options over the type's defaults.
pub struct ThemeWidget {
    pub kind: &'static str,
    pub group: Option<&'static str>,
    pub opts: Value,
}

/// A full template (one of [`THEMES`]).
pub struct Theme {
    pub id: &'static str,
    /// A Windows version's setup; listed with the designs' natives.
    pub native: bool,
    /// Listed under "For gaming".
    pub gaming: bool,
    /// The neon colours its card offers (the first is the default): the one picked becomes the
    /// accent, which lights the bar's neon and the widgets set to it.
    pub colors: &'static [&'static str],
    /// The design it starts from ([`TEMPLATES`]).
    pub base: &'static str,
    pub set: Map<String, Value>,
    /// Over every clock's options (None: the design's stay).
    pub clock: Option<Map<String, Value>>,
    pub widgets: Vec<ThemeWidget>,
}

/// In the order Settings lists them: the natives, the ones for each use, the gaming ones.
pub static THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| {
    // The gaming bars: dark glass (the neon needs the dark to glow), lit by the accent.
    let neon_glass = |tint: &str, tint_alpha: f64, neon: f64| glass("black", json!({ "tint": tint, "tintAlpha": tint_alpha, "glow": 0.3, "edge": 0, "neon": neon }));
    // Their widgets: the hardware as rings in the accent, the peripherals' battery, the music only
    // while it plays.
    let rigs = |show: &[&str]| ThemeWidget {
        kind: "system",
        group: Some("rig"),
        opts: json!({ "show": show, "format": "rings", "colors": "accent", "spacing": "compact", "hover": { "colors": "accent" } }),
    };
    let pads = |only_low: bool| ThemeWidget { kind: "peripherals", group: Some("rig"), opts: json!({ "onlyLow": only_low }) };
    let music = |style: &str| ThemeWidget {
        kind: "media",
        group: None,
        opts: json!({ "idle": "hide", "maxWidth": 170, "viz": { "on": true, "style": style, "color": "accent" } }),
    };
    let th = |id: &'static str, base: &'static str, set: Value| Theme { id, native: false, gaming: false, colors: &[], base, set: obj(set), clock: None, widgets: Vec::new() };
    vec![
        Theme { native: true, ..th("win7", "win7", json!({ "accent": "#3a8ee6", "notifyPanel": "lumbak", "notifyStyle": "win7", "notifyBannerStyle": "win7" })) },
        // 8.1: accent #4617B4, its Start screen's default colour. Its clock flyout rises from the bar
        // over the clock, with no Action Center. The toasts' corner and banners stay the user's.
        Theme {
            native: true,
            ..th(
                "win81",
                "win81",
                json!({ "accent": "#4617b4", "notifyPanel": "lumbak", "notifyStyle": "win8", "notifyBannerStyle": "win8", "notifySide": "right", "notifyFrom": "bar" }),
            )
        },
        Theme {
            native: true,
            ..th("win10", "win10", json!({ "accent": "#0078d7", "notifyPanel": "lumbak", "notifyStyle": "win10", "notifySide": "right", "notifyCalendar": false }))
        },
        Theme { native: true, ..th("win11", "win11", json!({ "accent": "#4cc2ff", "previewDelay": 400 })) },
        Theme {
            clock: Some(obj(json!({ "hours": "24", "seconds": true, "dateStyle": "numeric", "weekday": false }))),
            widgets: vec![
                ThemeWidget { kind: "system", group: None, opts: json!({ "show": ["cpu", "ram"], "format": "text", "spacing": "compact" }) },
                ThemeWidget { kind: "media", group: None, opts: json!({ "idle": "hide", "maxWidth": 160, "viz": { "on": false } }) },
            ],
            ..th(
                "code",
                "win10",
                json!({ "style": "black", "accent": "#4ec9b0", "iconSize": 22, "startMenu": "grid", "startIcon": "grid", "indicator": "line", "hoverLabel": true,
                        "peek": false, "previewDelay": 300, "notifyPanel": "lumbak", "panelOpacity": 0.92 }),
            )
        },
        Theme {
            widgets: vec![ThemeWidget { kind: "media", group: None, opts: json!({ "format": "cover", "buttons": { "on": true } }) }],
            ..th(
                "studio",
                "dock",
                json!({ "style": "clear", "accent": "#ff7a59", "iconSize": 34, "magnifyScale": 1.8, "splitStart": true, "splitTray": true, "startMenu": "full", "notifyPanel": "lumbak" }),
            )
        },
        Theme {
            clock: Some(obj(json!({ "show": "time", "weekday": false }))),
            ..th(
                "focus",
                "minimal",
                json!({ "style": "frosted", "accent": "#8b9cff", "iconSize": 22, "hoverLabel": false, "previews": false, "peek": false, "notifyPanel": "lumbak", "notifyCalendar": false }),
            )
        },
        // For gaming: neon bars, each with its own colours to pick from.
        // A floating pill in black glass, its edge a neon tube; full-screen Start.
        Theme {
            gaming: true,
            colors: &["#00e5ff", "#ff2bd6", "#39ff14", "#a259ff", "#ff6a00", "#ff1744"],
            clock: Some(obj(json!({ "show": "time", "hours": "24", "weekday": false }))),
            widgets: vec![rigs(&["cpu", "gpu"]), pads(false), music("bars")],
            ..th(
                "neon",
                "minimal",
                json!({ "style": "custom", "glass": neon_glass("#040409", 0.9, 1.0), "iconSize": 26, "radius": 18, "startIcon": "grid", "startMenu": "full",
                        "previews": true, "peek": false, "notifyPanel": "lumbak", "panelOpacity": 0.94 }),
            )
        },
        // An attached bar of deep violet glass with a glowing top edge, like an 80s skyline.
        Theme {
            gaming: true,
            colors: &["#ff2bd6", "#b026ff", "#ff7b00", "#00e5ff", "#ff3864", "#ffd319"],
            clock: Some(obj(json!({ "show": "both", "hours": "24", "dateStyle": "numeric", "weekday": false, "layout": "stack", "align": "right", "weight": "normal", "scale": 1 }))),
            widgets: vec![music("wave"), rigs(&["cpu", "gpu", "ram"]), pads(false)],
            ..th(
                "synthwave",
                "bar",
                json!({ "style": "custom", "glass": neon_glass("#1a0636", 0.78, 0.85), "iconSize": 24, "startIcon": "grid", "startMenu": "full", "indicator": "line",
                        "previews": true, "peek": false, "notifyPanel": "lumbak" }),
            )
        },
        // Esports: Start and the apps in one neon bubble, the tray in another, no magnifier.
        Theme {
            gaming: true,
            colors: &["#ff1744", "#ff6a00", "#ffc400", "#00e676", "#2979ff", "#d500f9"],
            clock: Some(obj(json!({ "show": "time", "hours": "24" }))),
            widgets: vec![rigs(&["cpu", "gpu", "ram"]), pads(false)],
            ..th(
                "arena",
                "dock",
                json!({ "style": "custom", "glass": neon_glass("#07080f", 0.86, 0.7), "iconSize": 26, "radius": 12, "magnify": false, "splitStart": false, "splitTray": true,
                        "startIcon": "grid", "startMenu": "full", "previews": false, "peek": false }),
            )
        },
        // Almost nothing: a small black pill with a faint thread of neon; the peripherals only when
        // one runs low.
        Theme {
            gaming: true,
            colors: &["#39ff14", "#00e5ff", "#ff1744", "#ffc400", "#a259ff", "#ffffff"],
            clock: Some(obj(json!({ "show": "time", "hours": "24", "weekday": false }))),
            widgets: vec![rigs(&["cpu", "gpu"]), pads(true)],
            ..th(
                "stealth",
                "minimal",
                json!({ "style": "custom", "glass": neon_glass("#000000", 0.95, 0.35), "iconSize": 22, "radius": 12, "hoverLabel": false, "previews": false, "peek": false,
                        "startIcon": "dots", "notifyPanel": "lumbak", "notifyCalendar": false }),
            )
        },
    ]
});

/// The full template by its id.
pub fn theme(id: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.id == id)
}

/// The settings after full template `th`: a fresh install's, its design, then its own keys;
/// `color` (one of its `colors`, or any; None: its first) as the accent. Kept from `s`: the
/// language, updates, the Start image, the banners and their sound (they rewrite Windows' per-app
/// registry: previewing mustn't flip them), the bar's folders (their apps are pinned by being in
/// them, as the dock's pins, which state.json keeps) and whether the welcome was done. `defaults`:
/// a widget type's default options (its options.json), under the template's.
pub fn apply_theme(s: &Settings, th: &Theme, color: Option<&str>, defaults: &dyn Fn(&str) -> Value) -> Settings {
    let fresh = settings::parse(None);
    let mut out = Settings {
        lang: s.lang.clone(),
        updates: s.updates.clone(),
        start_image: s.start_image.clone(),
        notify_banners: s.notify_banners.clone(),
        notify_corner: s.notify_corner.clone(),
        notify_sound: s.notify_sound.clone(),
        folders: s.folders.clone(),
        onboarded: s.onboarded,
        ..fresh
    };
    if let Some(tp) = template(th.base) {
        out = apply(&out, tp);
    }
    let mut v = serde_json::to_value(&out).unwrap_or_default();
    if let Some(o) = v.as_object_mut() {
        o.extend(th.set.clone());
        // A preset style brings its glass; a custom one, the template's own.
        if !th.set.contains_key("glass")
            && let Some(style) = th.set.get("style").and_then(Value::as_str).filter(|st| *st != "custom")
        {
            o.insert("glass".into(), serde_json::to_value(Glass::preset(style)).unwrap_or_default());
        }
    }
    if let Ok(x) = serde_json::from_value::<Settings>(v) {
        out = x;
    }
    if let Some(c) = color.or(th.colors.first().copied()) {
        out.accent = c.to_owned();
    }
    if let Some(clock) = &th.clock {
        for w in out.widgets.iter_mut().filter(|w| w.kind == "clock") {
            let mut o = w.opts.as_object().cloned().unwrap_or_default();
            o.extend(clock.clone());
            w.opts = Value::Object(o);
        }
    }
    // Fixed ids: the same template gives the same widgets (no new bubble each time it's previewed).
    for tw in &th.widgets {
        out.widgets.push(WidgetInstance {
            id: format!("{}-{}", tw.kind, th.id),
            kind: tw.kind.into(),
            place: Place::Bubble,
            group: tw.group.map(|g| format!("{g}-{}", th.id)),
            opts: deep(&defaults(tw.kind), &tw.opts),
        });
    }
    out
}

/// `b` over `a`, objects merged key by key (a widget's nested options keep their other defaults).
fn deep(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut m = x.clone();
            for (k, v) in y {
                let merged = x.get(k).map_or_else(|| v.clone(), |old| deep(old, v));
                m.insert(k.clone(), merged);
            }
            Value::Object(m)
        }
        _ => b.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{WidgetInstance, parse};

    /// The same, numbers as the settings keep them (f32).
    fn same(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => x.as_f64().map(|x| x as f32) == y.as_f64().map(|y| y as f32),
            (Value::Object(x), Value::Object(y)) => x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
            _ => a == b,
        }
    }

    #[test]
    fn each_design_is_recognized_once_applied() {
        let fresh = parse(None);
        // A fresh install is the Dock design (the default settings are its layout).
        assert_eq!(active(&fresh).map(|t| t.id), Some("dock"));
        for tp in TEMPLATES.iter() {
            let s = apply(&fresh, tp);
            assert_eq!(active(&s).map(|t| t.id), Some(tp.id), "{}", tp.id);
            // Every key it sets is one the settings have (a typo would be lost on the way).
            let v = serde_json::to_value(&s).unwrap();
            for (k, x) in &tp.set {
                assert!(v.get(k).is_some_and(|y| same(x, y)), "{}: {k}", tp.id);
            }
        }
        // Tweaking the size keeps it.
        let mut s = apply(&fresh, template("win10").unwrap());
        s.icon_size = 30.0;
        assert_eq!(active(&s).map(|t| t.id), Some("win10"));
        s.align = "center".into();
        assert!(active(&s).is_none());
    }

    #[test]
    fn natives_bring_their_glass() {
        let fresh = parse(None);
        let s = apply(&fresh, template("win81").unwrap());
        assert_eq!((s.style.as_str(), s.glass.tint.as_str(), s.glass.blur, s.glass.glow), ("custom", "#4617b4", 0.0, 0.0));
        // What the template doesn't set is its base preset's.
        assert_eq!(s.glass.neon, Glass::preset("clear").neon);
        assert_eq!(apply(&fresh, template("win10").unwrap()).glass, Glass::preset("black"));
        // lumbak's own leave the style alone.
        let mut mine = fresh.clone();
        mine.style = "frosted".into();
        mine.glass = Glass::preset("frosted");
        let s = apply(&mine, template("minimal").unwrap());
        assert_eq!((s.style.as_str(), &s.glass), ("frosted", &Glass::preset("frosted")));
    }

    #[test]
    fn what_the_user_placed_stays() {
        let mut s = parse(None);
        s.start_icon = "custom".into();
        s.start_image = "data:image/png;base64,AA==".into();
        s.widgets.push(WidgetInstance { id: "clock-b".into(), kind: "clock".into(), place: Place::Bubble, group: None, opts: json!({ "show": "time" }) });
        s.widgets.push(WidgetInstance { id: "desktop-1".into(), kind: "desktop".into(), place: Place::Tray, group: None, opts: json!({}) });
        let out = apply(&s, template("win7").unwrap());
        assert_eq!(out.start_icon, "custom");
        // The desktop widget is the one: no strip as well.
        assert!(!out.show_desktop);
        // Only the tray's clock takes the design's.
        let tray = out.widgets.iter().find(|w| w.kind == "clock" && w.place == Place::Tray).unwrap();
        assert_eq!((tray.opts["layout"].as_str(), tray.opts["highlight"].as_bool()), (Some("stack"), Some(true)));
        assert_eq!(out.widgets.iter().find(|w| w.id == "clock-b").unwrap().opts, json!({ "show": "time" }));
    }

    /// A widget type's defaults, as options.json would give them (invented for the tests).
    fn defaults(kind: &str) -> Value {
        match kind {
            "system" => json!({ "show": ["cpu"], "format": "text", "colors": "auto", "hover": { "colors": "auto", "rows": 3 } }),
            "media" => json!({ "idle": "show", "maxWidth": 200, "viz": { "on": false, "style": "bars", "color": "auto" } }),
            _ => json!({}),
        }
    }

    #[test]
    fn each_theme_sets_what_it_says() {
        let fresh = parse(None);
        for th in THEMES.iter() {
            let s = apply_theme(&fresh, th, None, &defaults);
            let v = serde_json::to_value(&s).unwrap();
            // Every key it sets is one the settings have.
            for (k, x) in &th.set {
                assert!(v.get(k).is_some_and(|y| same(x, y)), "{}: {k}", th.id);
            }
            // Its design, unless it changes the keys that tell it.
            let tp = template(th.base).unwrap();
            if !tp.matches.keys().any(|k| th.set.contains_key(k)) {
                assert_eq!(active(&s).map(|t| t.id), Some(th.base), "{}", th.id);
            }
            // A preset style brings its glass; a custom one the template's.
            match th.set.get("style").and_then(Value::as_str) {
                Some("custom") => assert!(s.glass.neon > 0.0 && s.style == "custom", "{}", th.id),
                Some(st) => assert_eq!(s.glass, Glass::preset(st), "{}", th.id),
                None => {}
            }
            // Applied twice, the same: its widgets have fixed ids.
            assert_eq!(apply_theme(&s, th, None, &defaults).widgets, s.widgets, "{}", th.id);
        }
    }

    #[test]
    fn a_theme_keeps_what_is_the_users() {
        let mut s = parse(None);
        s.lang = "es".into();
        s.updates = "stable".into();
        s.start_image = "data:image/png;base64,AA==".into();
        s.notify_banners = "off".into();
        s.onboarded = true;
        s.icon_size = 50.0;
        let out = apply_theme(&s, theme("focus").unwrap(), None, &defaults);
        assert_eq!((out.lang.as_str(), out.updates.as_str(), out.start_image.as_str(), out.notify_banners.as_str()), ("es", "stable", s.start_image.as_str(), "off"));
        assert!(out.onboarded);
        // The rest is the template's.
        assert_eq!((out.icon_size, out.style.as_str(), out.accent.as_str()), (22.0, "frosted", "#8b9cff"));
        let clock = out.widgets.iter().find(|w| w.kind == "clock").unwrap();
        assert_eq!((clock.opts["show"].as_str(), clock.opts["weekday"].as_bool()), (Some("time"), Some(false)));
    }

    #[test]
    fn gaming_colours_and_widgets() {
        let fresh = parse(None);
        let neon = theme("neon").unwrap();
        // Its first colour, unless another is picked (any colour).
        assert_eq!(apply_theme(&fresh, neon, None, &defaults).accent, neon.colors[0]);
        assert_eq!(apply_theme(&fresh, neon, Some("#123456"), &defaults).accent, "#123456");
        // A non-gaming one keeps its own accent.
        assert_eq!(apply_theme(&fresh, theme("win10").unwrap(), None, &defaults).accent, "#0078d7");
        let s = apply_theme(&fresh, neon, None, &defaults);
        let rig = s.widgets.iter().find(|w| w.id == "system-neon").unwrap();
        // In one card with the peripherals; the template's options over the type's defaults.
        assert_eq!((rig.place, rig.group.as_deref()), (Place::Bubble, Some("rig-neon")));
        assert_eq!(s.widgets.iter().find(|w| w.id == "peripherals-neon").unwrap().group.as_deref(), Some("rig-neon"));
        assert_eq!(rig.opts["show"], json!(["cpu", "gpu"]));
        assert_eq!(rig.opts["hover"], json!({ "colors": "accent", "rows": 3 }));
        let music = s.widgets.iter().find(|w| w.id == "media-neon").unwrap();
        assert_eq!(music.opts["viz"], json!({ "on": true, "style": "bars", "color": "accent" }));
        assert_eq!(music.opts["maxWidth"], json!(170));
    }
}
