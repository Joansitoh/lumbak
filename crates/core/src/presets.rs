//! The bar's designs (Settings' Bar page; apps/settings/src/lib/presets.ts `TEMPLATES`), each one
//! fixed set of settings. lumbak's own set the layout only (never the glass or the accent); the
//! Windows natives (`native`) also the style, to look like that Windows. The design in use is
//! whichever's `matches` keys equal the settings: nothing extra is stored, and tweaking the icon
//! size or the corners keeps it picked.
use crate::settings::{Glass, Place, Settings};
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

/// The parts' keys, each over the ones before (the TypeScript's `{ ...a, ...b }`).
fn merge(parts: &[&Value]) -> Map<String, Value> {
    let mut m = Map::new();
    for p in parts {
        if let Value::Object(o) = p {
            m.extend(o.clone());
        }
    }
    m
}

/// Style `style`'s glass (glass.ts `STYLES`) with `over`'s knobs changed.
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
        // A fresh install is the Dock design (settings.ts' defaults are its layout).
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
        assert_eq!(s.glass.refract, Glass::preset("clear").refract);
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
}
