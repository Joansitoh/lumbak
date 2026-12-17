//! lumbak's Settings process. The dock is `lumbak-dock` (apps/dock); this app only shows the
//! Settings window: `lumbak-settings --settings [section [widget]]`, or the quick editor of one
//! widget beside its panel: `--quick <id> <x> <y> <w> <h>` (`--quick-warm`: load it hidden, for
//! one about to be asked). No docks, no taskbar, no tray,
//! no hooks: it exits when the window closes. A second launch focuses the open window (and
//! switches section) instead. It reads and writes %APPDATA%\lumbak\settings.json, which the dock
//! follows live.
mod adapter;
mod backup;

use lumbak_core::settings::{self, Settings};
use lumbak_core::media::levels;
use lumbak_core::sources::system;
use serde_json::Value;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Emitter, Manager, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::SwitchToThisWindow;

/// Section (and widget id) to open on. A launch without `--settings` and no dock next to us (dev)
/// opens Settings too.
/// news.json has a release newer than `seen` (the id of the last one shown).
fn unseen_news(seen: &str) -> bool {
    let v: serde_json::Value = serde_json::from_str(include_str!("../../src/lib/news.json")).unwrap_or_default();
    v[0]["id"].as_str().is_some_and(|id| id != seen)
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Option<(String, Option<String>)> {
    let mut it = args.into_iter().skip_while(|a| a != "--settings").skip(1).filter(|a| !a.starts_with("--"));
    // A `lumbak:news` link (a notification from the dock: intro.rs) is page "news".
    let page = it.next()?;
    let page = page.strip_prefix("lumbak:").map_or(page.as_str(), |p| p.trim_matches('/')).to_string();
    Some((page, it.next()))
}

/// The quick widget editor the dock asks for: `--quick <id> <x> <y> <w> <h>` (screen px, where the
/// dock wants it: beside the widget's panel).
#[derive(Clone, Debug, PartialEq)]
struct Quick {
    id: String,
    at: [i32; 4],
}

fn parse_quick(args: impl IntoIterator<Item = String>) -> Option<Quick> {
    let mut it = args.into_iter().skip_while(|a| a != "--quick").skip(1);
    let id = it.next()?;
    let mut at = [0; 4];
    for v in &mut at {
        *v = it.next()?.parse().ok()?;
    }
    Some(Quick { id, at })
}

/// Settings page to open on: taken by the page once it loads. A window that's already open gets a
/// "settings-go" event instead.
static GO: Mutex<Option<(String, Option<String>)>> = Mutex::new(None);

#[tauri::command]
fn settings_go_take() -> Option<(String, Option<String>)> {
    GO.lock().unwrap().take()
}

/// The widget the quick editor shows (it asks once loaded; later ones come as "quick-go").
static QUICK_ID: Mutex<String> = Mutex::new(String::new());

#[tauri::command]
fn quick_id() -> String {
    QUICK_ID.lock().unwrap().clone()
}

/// The quick editor's "Open in Settings": the Settings window on widget `id` (made, or brought up
/// and switched to it). The quick editor then closes (it lost the focus).
#[tauri::command]
fn open_settings(app: AppHandle, id: String) -> Result<(), String> {
    let go = ("widgets".to_string(), Some(id));
    match app.get_webview_window("settings") {
        Some(w) => {
            _ = app.emit_to("settings", "settings-go", go);
            front(&w);
        }
        None => {
            *GO.lock().unwrap() = Some(go);
            front(&settings_window(&app).map_err(|e| e.to_string())?);
        }
    }
    Ok(())
}

/// "Quit lumbak": close the dock the way `taskkill` does (WM_CLOSE: it gives the shell back), then
/// this window.
#[tauri::command]
fn quit(app: AppHandle) {
    lumbak_core::shell::dock::close();
    app.exit(0);
}

/// settings.json, parsed as the dock parses it.
/// ponytail: reads the file instead of `settings::get()`, whose process-wide cache would go stale
/// after our own saves (a page reload would show old values).
#[tauri::command]
fn settings_get() -> Settings {
    settings::load()
}

/// Atomic write (temp + rename), so the dock's watcher never reads half a file. Parsed key by key
/// like a load: a bad value keeps its default instead of failing the whole save.
#[tauri::command]
fn settings_save(settings: Value) -> Result<(), String> {
    settings::save(&settings::parse(Some(&settings.to_string()))).map_err(|e| e.to_string())
}

/// The dock never takes focus, so the window it asks for would open behind everything: switch to
/// it like a dock click does (the dock also allows us the foreground before launching).
fn front(w: &WebviewWindow) {
    _ = w.unminimize();
    if let Ok(h) = w.hwnd() {
        unsafe { SwitchToThisWindow(HWND(h.0 as _), true) };
    }
}

fn settings_window(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings".into()))
        .title("lumbak") // neutral: the page is in the user's language, the title bar can't know it yet
        .inner_size(960.0, 680.0)
        .min_inner_size(640.0, 420.0)
        .center()
        .theme(Some(Theme::Dark))
        // ponytail: opaque dark page instead of Mica; transparent+Mica rendered a blank white window.
        .background_color(tauri::window::Color(28, 29, 34, 255))
        .build()
}

/// A hidden quick editor (warmed, or closed) lives this long, then goes with its webview's memory
/// (and the process with it, if Settings isn't open).
const QUICK_IDLE: std::time::Duration = std::time::Duration::from_secs(30);
/// Bumped whenever the quick editor is asked for or hidden: an idle timer only ends the one it saw.
static QUICK_GEN: AtomicU64 = AtomicU64::new(0);

/// The quick editor as a flyout: no frame, not on the taskbar, on top. It's made hidden and stays
/// hidden until its page has drawn the widget (`quick_ready`): a webview takes most of a second
/// to start, so the dock warms it (`--quick-warm`, `q` None) when a widget's menu opens, and a
/// closed one is only hidden (`quick_hide`) for a while. With `q`: show widget `q.id` where the
/// dock asked (the page gets "quick-go", or asks `quick_id` once loaded).
fn quick_window(app: &AppHandle, q: Option<&Quick>) -> tauri::Result<()> {
    let w = match app.get_webview_window("quick") {
        Some(w) => w,
        None => WebviewWindowBuilder::new(app, "quick", WebviewUrl::App("quick".into()))
            .title("lumbak")
            .decorations(false)
            .skip_taskbar(true)
            .always_on_top(true)
            .resizable(false)
            .visible(false)
            .theme(Some(Theme::Dark))
            .background_color(tauri::window::Color(28, 29, 34, 255))
            .build()?,
    };
    let Some(q) = q else {
        idle_later(app); // warmed: gone again if nobody asks
        return Ok(());
    };
    QUICK_GEN.fetch_add(1, Ordering::SeqCst);
    *QUICK_ID.lock().unwrap() = q.id.clone();
    let [x, y, cx, cy] = q.at;
    w.set_size(tauri::PhysicalSize::new(cx.max(1) as u32, cy.max(1) as u32))?;
    w.set_position(tauri::PhysicalPosition::new(x, y))?;
    _ = app.emit_to("quick", "quick-go", &q.id);
    Ok(())
}

/// End the quick editor once it has been hidden `QUICK_IDLE` (unless asked for again meanwhile).
fn idle_later(app: &AppHandle) {
    let mine = QUICK_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(QUICK_IDLE);
        if QUICK_GEN.load(Ordering::SeqCst) == mine
            && let Some(w) = app.get_webview_window("quick")
            && !w.is_visible().unwrap_or(true)
        {
            _ = w.destroy();
        }
    });
}

/// The page drew the widget asked for: show it, in front.
#[tauri::command]
fn quick_ready(app: AppHandle) {
    if let Some(w) = app.get_webview_window("quick") {
        _ = w.show();
        front(&w);
    }
}

/// Done, Esc or a click elsewhere: hidden (kept warm a while), and the dock lets the panel go.
#[tauri::command]
fn quick_hide(app: AppHandle) {
    QUICK_ID.lock().unwrap().clear(); // a page loaded again later must not show it unasked
    if let Some(w) = app.get_webview_window("quick") {
        _ = w.hide();
    }
    lumbak_core::shell::dock::quick_closed();
    idle_later(&app);
}

pub fn run() {
    // Installer shortcuts and its "Run lumbak" box start this exe (Tauri's main binary) with no
    // args: that means "start lumbak" → the dock, which opens Settings if it's running. After an
    // update from Settings (`/R /ARGS --updated`, core update.rs) the dock starts and Settings
    // opens again where the update was asked, on General, now showing the new version.
    let updated = std::env::args().any(|a| a == "--updated");
    let quick = parse_quick(std::env::args());
    let warm = std::env::args().any(|a| a == "--quick-warm");
    if quick.is_none() && !warm && !std::env::args().any(|a| a == "--settings") {
        let dock = adapter::dock_exe();
        if dock.exists() && std::process::Command::new(dock).spawn().is_ok() && !updated {
            return;
        }
    }
    // After an update: its news if there are new ones (not seen yet), else General.
    let page = |p: &str| Some((p.to_string(), None));
    *GO.lock().unwrap() = if updated { page(if unseen_news(&settings::get().news_seen) { "news" } else { "general" }) } else { parse_args(std::env::args()) };
    tauri::Builder::default()
        // A second `--settings`: it exits right away and we get its args.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _| {
            if let Some(q) = parse_quick(argv.iter().cloned()) {
                _ = quick_window(app, Some(&q));
                return;
            }
            if argv.iter().any(|a| a == "--quick-warm") {
                _ = quick_window(app, None);
                return;
            }
            let go = parse_args(argv);
            match app.get_webview_window("settings") {
                Some(w) => {
                    if let Some(go) = go {
                        _ = app.emit_to("settings", "settings-go", go);
                    }
                    front(&w);
                }
                // Only the quick editor runs (open, or kept loaded): Settings opens now.
                None => {
                    *GO.lock().unwrap() = go;
                    if let Ok(w) = settings_window(app) {
                        front(&w);
                    }
                }
            }
        }))
        // A (re)loading page drops its old subscriptions to the shared producers.
        .on_page_load(|w, p| {
            if matches!(p.event(), tauri::webview::PageLoadEvent::Started) {
                system::forget(w.label());
                levels::forget(w.label());
            }
        })
        // The quick editor gone (closed, or lost the focus): the dock lets the panel it held go.
        .on_window_event(|w, e| {
            if w.label() == "quick" && matches!(e, tauri::WindowEvent::Destroyed) {
                lumbak_core::shell::dock::quick_closed();
            }
        })
        .invoke_handler(tauri::generate_handler![
            quit,
            settings_go_take,
            quick_id,
            quick_ready,
            quick_hide,
            open_settings,
            settings_get,
            settings_save,
            adapter::app_icon,
            adapter::bar_apps,
            adapter::running_apps,
            adapter::start_apps,
            adapter::pick_program,
            adapter::pick_folder,
            adapter::debloat_usage,
            adapter::app_look,
            adapter::ai_usage,
            adapter::agenda_test,
            adapter::agenda_graph_start,
            adapter::open_link,
            adapter::secret_set,
            adapter::secret_has,
            adapter::media_now,
            adapter::media_levels_watch,
            adapter::media_levels_unwatch,
            adapter::sound_state,
            adapter::keyboard_layouts,
            adapter::system_stats,
            adapter::system_watch,
            adapter::system_unwatch,
            adapter::geocode,
            adapter::weather,
            adapter::autostart_get,
            adapter::autostart_set,
            adapter::update_check,
            adapter::update_install,
            adapter::dock_restart,
            adapter::reinstall,
            adapter::sound_add,
            adapter::sound_list,
            adapter::sound_play,
            adapter::notify_test,
            backup::config_export,
            backup::config_import,
            backup::profiles_list,
            backup::profile_save,
            backup::profile_get,
            backup::profile_delete,
        ])
        .setup(move |app| {
            lumbak_core::bus::set_sink(adapter::TauriSink(app.handle().clone()));
            match &quick {
                Some(q) => quick_window(app.handle(), Some(q))?,
                None if warm => quick_window(app.handle(), None)?,
                None => front(&settings_window(app.handle())?),
            }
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
        assert_eq!(args("x --settings lumbak:news/"), Some(("news".into(), None))); // a notification's link
    }

    #[test]
    fn parses_quick() {
        let q = |a: &str| parse_quick(a.split_whitespace().map(String::from));
        assert_eq!(q("x --quick clock-k1 100 -20 380 620"), Some(Quick { id: "clock-k1".into(), at: [100, -20, 380, 620] }));
        assert_eq!(q("x --quick clock-k1 100 200"), None); // cut short
        assert_eq!(q("x --settings widgets w1"), None);
    }
}
