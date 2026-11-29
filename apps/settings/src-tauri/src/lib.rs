//! lumbak's Settings process. The dock is `lumbak-dock` (apps/dock); this app only shows the
//! Settings window: `lumbak-settings --settings [section [widget]]`. No docks, no taskbar, no tray,
//! no hooks: it exits when the window closes. A second launch focuses the open window (and
//! switches section) instead. It reads and writes %APPDATA%\lumbak\settings.json, which the dock
//! follows live.
mod adapter;
mod backup;

use lumbak_core::settings::{self, DockState, Pin, Settings};
use lumbak_core::media::levels;
use lumbak_core::sources::system;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;
use std::{fs, io};
use tauri::{AppHandle, Emitter, Manager, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, SwitchToThisWindow, WM_CLOSE};
use windows::core::w;

/// Section (and widget id) to open on. A launch without `--settings` and no dock next to us (dev)
/// opens Settings too.
fn parse_args(args: impl IntoIterator<Item = String>) -> Option<(String, Option<String>)> {
    let mut it = args.into_iter().skip_while(|a| a != "--settings").skip(1).filter(|a| !a.starts_with("--"));
    Some((it.next()?, it.next()))
}

/// Settings page to open on: taken by the page once it loads. A window that's already open gets a
/// "settings-go" event instead.
static GO: Mutex<Option<(String, Option<String>)>> = Mutex::new(None);

#[tauri::command]
fn settings_go_take() -> Option<(String, Option<String>)> {
    GO.lock().unwrap().take()
}

/// "Quit lumbak": close the dock the way `taskkill` does (WM_CLOSE: it gives the shell back), then
/// this window.
#[tauri::command]
fn quit(app: AppHandle) {
    unsafe {
        if let Ok(h) = FindWindowW(w!("lumbak-notify"), None) {
            _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    app.exit(0);
}

/// settings.json, parsed as the dock parses it. First run (no settings.json yet): the old webview
/// kept everything in localStorage; `local` is that (key → raw value) and gets migrated, once.
/// ponytail: reads the file instead of `settings::get()`, whose process-wide cache would go stale
/// after our own saves (a page reload would show old values).
#[tauri::command]
fn settings_get(local: HashMap<String, String>) -> Result<Settings, String> {
    migrate(&local).map_err(|e| e.to_string())?;
    Ok(settings::parse(fs::read_to_string(settings::path()).ok().as_deref()))
}

/// Atomic write (temp + rename), so the dock's watcher never reads half a file. Parsed key by key
/// like a load: a bad value keeps its default instead of failing the whole save.
#[tauri::command]
fn settings_save(settings: Value) -> Result<(), String> {
    settings::save(&settings::parse(Some(&settings.to_string()))).map_err(|e| e.to_string())
}

/// Write settings.json / state.json from the old localStorage, if settings.json doesn't exist yet.
/// Never overwrites: state.json may already be the dock's.
fn migrate(local: &HashMap<String, String>) -> io::Result<()> {
    if settings::path().exists() {
        return Ok(());
    }
    let (s, st) = from_local(local);
    if let Some(s) = s {
        settings::save(&s)?;
    }
    let state = settings::dir().join("state.json");
    if let Some(st) = st
        && !state.exists()
    {
        settings::save_state(&st)?;
    }
    Ok(())
}

/// The old webview's localStorage keys → (settings.json, state.json). `layout:<label>` was the
/// per-monitor order, labelled like the native dock's monitor keys ("dock:x:y").
fn from_local(local: &HashMap<String, String>) -> (Option<Settings>, Option<DockState>) {
    let s = local.get("settings").map(|t| settings::parse(Some(t)));
    let list = |k: &str| local.get(k).and_then(|t| serde_json::from_str::<Vec<Value>>(t).ok()).unwrap_or_default();
    let strings = |k: &str| list(k).into_iter().filter_map(|v| v.as_str().map(String::from)).collect::<Vec<_>>();
    let keys = ["pins", "layout", "trayPins", "trayOrder", "chevronAt"];
    if !local.keys().any(|k| keys.contains(&k.as_str()) || k.starts_with("layout:")) {
        return (s, None);
    }
    let st = DockState {
        // One bad pin is dropped, not all of them.
        pins: list("pins").into_iter().filter_map(|v| serde_json::from_value::<Pin>(v).ok()).collect(),
        layout: strings("layout"),
        layouts: local.keys().filter_map(|k| Some((k.strip_prefix("layout:")?.to_string(), strings(k)))).collect(),
        tray_pins: strings("trayPins"),
        tray_order: strings("trayOrder"),
        chevron_at: local.get("chevronAt").and_then(|v| v.trim().parse::<f64>().ok()).map_or(-1, |n| n as i32),
        ..Default::default()
    };
    (s, Some(st))
}

/// The dock never takes focus, so the window it asks for would open behind everything: switch to
/// it like a dock click does (the dock also allows us the foreground before launching).
fn front(w: &WebviewWindow) {
    _ = w.unminimize();
    if let Ok(h) = w.hwnd() {
        unsafe { SwitchToThisWindow(HWND(h.0 as _), true) };
    }
}

pub fn run() {
    // Installer shortcuts, its "Run lumbak" box and /R all start this exe (Tauri's main binary)
    // with no args: that means "start lumbak" → the dock, which opens Settings if it's running.
    if !std::env::args().any(|a| a == "--settings") {
        let dock = adapter::dock_exe();
        if dock.exists() && std::process::Command::new(dock).spawn().is_ok() {
            return;
        }
    }
    *GO.lock().unwrap() = parse_args(std::env::args());
    tauri::Builder::default()
        // A second `--settings`: it exits right away and we get its args.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _| {
            if let Some(go) = parse_args(argv) {
                _ = app.emit_to("settings", "settings-go", go);
            }
            if let Some(w) = app.get_webview_window("settings") {
                front(&w);
            }
        }))
        // A (re)loading page drops its old subscriptions to the shared producers.
        .on_page_load(|w, p| {
            if matches!(p.event(), tauri::webview::PageLoadEvent::Started) {
                system::forget(w.label());
                levels::forget(w.label());
            }
        })
        .invoke_handler(tauri::generate_handler![
            quit,
            settings_go_take,
            settings_get,
            settings_save,
            adapter::app_icon,
            adapter::calendar,
            adapter::ai_usage,
            adapter::secret_set,
            adapter::secret_has,
            adapter::media_now,
            adapter::media_control,
            adapter::media_levels_watch,
            adapter::media_levels_unwatch,
            adapter::sound_state,
            adapter::sound_set,
            adapter::sound_output,
            adapter::system_stats,
            adapter::system_watch,
            adapter::system_unwatch,
            adapter::geocode,
            adapter::weather,
            adapter::autostart_get,
            adapter::autostart_set,
            adapter::update_check,
            adapter::update_install,
            backup::config_export,
            backup::config_import,
            backup::profiles_list,
            backup::profile_save,
            backup::profile_get,
            backup::profile_delete,
        ])
        .setup(|app| {
            lumbak_core::bus::set_sink(adapter::TauriSink(app.handle().clone()));
            let w = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings".into()))
                .title("Ajustes de lumbak")
                .inner_size(960.0, 680.0)
                .min_inner_size(640.0, 420.0)
                .center()
                .theme(Some(Theme::Dark))
                // ponytail: opaque dark page instead of Mica; transparent+Mica rendered a blank white window.
                .background_color(tauri::window::Color(28, 29, 34, 255))
                .build()?;
            front(&w);
            Ok(())
        })
        // Closing the (only) window exits the process: no webview stays alive.
        .run(tauri::generate_context!())
        .expect("error while running lumbak settings");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &str) -> Option<(String, Option<String>)> {
        parse_args(a.split_whitespace().map(String::from))
    }

    #[test]
    fn parses_args() {
        assert_eq!(args("lumbak-settings.exe"), None);
        assert_eq!(args("lumbak-settings.exe --settings"), None);
        assert_eq!(args("x --settings dock"), Some(("dock".into(), None)));
        assert_eq!(args("x --autostart --settings widgets w1"), Some(("widgets".into(), Some("w1".into()))));
        assert_eq!(args("x --settings --foo look"), Some(("look".into(), None)));
    }

    fn local(kv: &[(&str, &str)]) -> HashMap<String, String> {
        kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn maps_local_storage() {
        assert_eq!(from_local(&local(&[])), (None, None));
        let (s, st) = from_local(&local(&[
            ("settings", r#"{"schema":1,"iconSize":40,"position":"top"}"#),
            ("pins", r#"[{"app":"a.exe","name":"A"},{"app":"broken"},{"app":"b.exe","name":"B","extra":1}]"#),
            ("layout", r#"["a.exe","b.exe"]"#),
            ("layout:dock:1920:0", r#"["b.exe"]"#),
            ("trayPins", r#"["{GUID}"]"#),
            ("trayOrder", "garbage"),
            ("chevronAt", "3"),
        ]));
        let s = s.unwrap();
        assert_eq!((s.icon_size, s.position), (40.0, settings::Position::Top));
        let st = st.unwrap();
        assert_eq!(st.pins.iter().map(|p| p.app.as_str()).collect::<Vec<_>>(), ["a.exe", "b.exe"]);
        assert_eq!(st.layout, ["a.exe", "b.exe"]);
        assert_eq!(st.layouts["dock:1920:0"], ["b.exe"]);
        assert_eq!((st.tray_pins.len(), st.tray_order.len(), st.chevron_at), (1, 0, 3));
        // Only dock state: settings.json stays as it is (defaults), state still migrates.
        let (s, st) = from_local(&local(&[("chevronAt", "-1")]));
        assert!(s.is_none() && st.unwrap().chevron_at == -1);
    }

    /// Writes into a temp %APPDATA%: once, and never over existing files.
    #[test]
    fn migrates_once() {
        let dir = std::env::temp_dir().join(format!("lumbak-migrate-{}", std::process::id()));
        _ = fs::remove_dir_all(&dir);
        unsafe { std::env::set_var("APPDATA", &dir) }; // only this test touches APPDATA
        let ls = local(&[("settings", r#"{"schema":1,"iconSize":40}"#), ("pins", r#"[{"app":"a","name":"A"}]"#)]);
        migrate(&ls).unwrap();
        assert_eq!(settings::parse(fs::read_to_string(settings::path()).ok().as_deref()).icon_size, 40.0);
        assert_eq!(settings::load_state().pins.len(), 1);
        // settings.json exists now: a second run (other values) changes nothing.
        migrate(&local(&[("settings", r#"{"schema":1,"iconSize":10}"#), ("pins", "[]")])).unwrap();
        assert_eq!(settings::parse(fs::read_to_string(settings::path()).ok().as_deref()).icon_size, 40.0);
        assert_eq!(settings::load_state().pins.len(), 1);
        // No settings.json but a state.json of the dock's: state.json is kept.
        fs::remove_file(settings::path()).unwrap();
        migrate(&local(&[("settings", "{}"), ("pins", "[]")])).unwrap();
        assert!(settings::path().exists());
        assert_eq!(settings::load_state().pins.len(), 1);
        _ = fs::remove_dir_all(&dir);
    }
}
