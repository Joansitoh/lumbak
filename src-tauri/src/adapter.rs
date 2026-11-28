//! lumbak-core behind Tauri: the bus sink that turns core events into webview events, and the
//! `#[tauri::command]` wrappers (same names and arguments as before, so the web side is unchanged).
//! Blocking core calls run on Tauri's blocking pool, as they did when they lived here.
use lumbak_core::bus::{Event, Sink};
use lumbak_core::{ai, apps, audio, autostart, media, secrets, sound, system, tray, wallpaper, weather};
use tauri::async_runtime::spawn_blocking;
use tauri::{AppHandle, Emitter, Manager, Webview};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow};

pub struct TauriSink(pub AppHandle);

impl Sink for TauriSink {
    fn emit(&self, event: Event) {
        let app = &self.0;
        _ = match event {
            Event::Windows => app.emit("windows", ()),
            Event::Foreground(h) => app.emit("foreground", h),
            Event::Tray => app.emit("tray", ()),
            Event::Media(m) => app.emit("media", m),
            Event::Sound(s) => app.emit("sound", s),
            Event::Wallpaper => app.emit("wallpaper", ()),
            Event::System { to, sample } => app.emit_to(to.as_str(), "system", sample),
            Event::MediaLevels { to, levels } => app.emit_to(to.as_str(), "media-levels", levels),
            Event::Fullscreen { dock, full } => {
                let h = HWND(dock as _);
                if !full {
                    webview_visible(app, h, true);
                }
                unsafe { _ = ShowWindow(h, if full { SW_HIDE } else { SW_SHOWNOACTIVATE }) };
                if full {
                    webview_visible(app, h, false);
                }
                Ok(())
            }
            // The web side still keeps its settings in localStorage (settings::watch isn't started).
            Event::Settings(_) => Ok(()),
        };
    }
    fn alive(&self, label: &str) -> bool {
        self.0.get_webview_window(label).is_some()
    }
}

/// Pause/resume the webview of the window `hwnd` (its renderer, timers and rAF). Hiding the HWND
/// alone doesn't: WebView2 keeps rendering. Call with true before showing and false after hiding.
pub fn webview_visible(app: &AppHandle, hwnd: HWND, visible: bool) {
    for w in app.webview_windows().values() {
        if w.hwnd().is_ok_and(|h| h.0 as isize == hwnd.0 as isize) {
            _ = w.with_webview(move |p| unsafe {
                use webview2_com::Microsoft::Web::WebView2::Win32::{
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, ICoreWebView2_19,
                };
                use windows::core::Interface;
                let c = p.controller();
                // Hidden: let WebView2 trim the renderer's memory; back to normal before showing.
                // Errors (runtime too old for ICoreWebView2_19) are ignored.
                let level = if visible { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW };
                let set = || c.CoreWebView2()?.cast::<ICoreWebView2_19>()?.SetMemoryUsageTargetLevel(level);
                if visible {
                    _ = set();
                }
                _ = c.SetIsVisible(visible);
                if !visible {
                    _ = set();
                }
            });
        }
    }
}

/* ---------------- commands ---------------- */

#[tauri::command]
pub fn list_windows() -> apps::Snapshot {
    apps::list_windows()
}
#[tauri::command]
pub fn activate(hwnd: isize) {
    apps::activate(hwnd)
}
#[tauri::command]
pub fn minimize(hwnd: isize) {
    apps::minimize(hwnd)
}
#[tauri::command]
pub fn close_window(hwnd: isize) {
    apps::close_window(hwnd)
}
#[tauri::command]
pub fn launch(app: String) {
    apps::launch(app)
}
#[tauri::command]
pub fn start_menu() {
    apps::start_menu()
}
#[tauri::command]
pub fn calendar() {
    apps::calendar()
}
#[tauri::command]
pub fn app_icon(app: String) -> Option<String> {
    apps::app_icon(app)
}

#[tauri::command]
pub async fn ai_usage(sources: Vec<String>) -> Vec<ai::Provider> {
    spawn_blocking(move || ai::ai_usage(sources)).await.unwrap_or_default()
}
#[tauri::command]
pub fn secret_set(key: String, value: Option<String>) -> Result<(), String> {
    secrets::secret_set(key, value)
}
#[tauri::command]
pub fn secret_has(key: String) -> bool {
    secrets::secret_has(key)
}

#[tauri::command]
pub async fn media_now() -> Option<media::MediaNow> {
    spawn_blocking(media::media_now).await.ok().flatten()
}
#[tauri::command]
pub async fn media_control(action: String, position: Option<f64>) -> Result<(), String> {
    spawn_blocking(move || media::media_control(action, position)).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub fn media_levels_watch(webview: Webview, id: u32, fps: u32, bands: usize) {
    audio::media_levels_watch(webview.label(), id, fps, bands)
}
#[tauri::command]
pub fn media_levels_unwatch(webview: Webview, id: u32) {
    audio::media_levels_unwatch(webview.label(), id)
}

#[tauri::command]
pub async fn sound_state(details: bool) -> Option<sound::Sound> {
    sound::sound_state(details)
}
#[tauri::command]
pub async fn sound_set(target: String, app: Option<String>, volume: Option<f32>, muted: Option<bool>) {
    sound::sound_set(target, app, volume, muted)
}
#[tauri::command]
pub async fn sound_output(id: String) -> Result<(), String> {
    sound::sound_output(id)
}

#[tauri::command]
pub async fn system_stats(want: Option<Vec<String>>) -> system::SystemStats {
    spawn_blocking(move || system::system_stats(want)).await.unwrap_or_default()
}
#[tauri::command]
pub fn system_watch(webview: Webview, id: u32) -> Vec<system::Sample> {
    system::system_watch(webview.label(), id)
}
#[tauri::command]
pub fn system_unwatch(webview: Webview, id: u32) {
    system::system_unwatch(webview.label(), id)
}

#[tauri::command]
pub async fn geocode(query: String, lang: String) -> Result<Vec<weather::GeoPlace>, String> {
    spawn_blocking(move || weather::geocode(query, lang)).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn weather(lat: f64, lon: f64) -> Result<weather::Weather, String> {
    spawn_blocking(move || weather::weather(lat, lon)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn tray_icons() -> Vec<tray::TrayItem> {
    tray::tray_icons()
}
#[tauri::command]
pub fn tray_click(key: String, button: String) {
    tray::tray_click(key, button)
}
#[tauri::command]
pub fn menu_open() -> bool {
    tray::menu_open()
}
#[tauri::command]
pub fn dismiss_menu() {
    tray::dismiss_menu()
}

#[tauri::command]
pub fn wallpaper(since: String) -> Option<wallpaper::Wallpaper> {
    wallpaper::wallpaper(since)
}

#[tauri::command]
pub fn autostart_get() -> bool {
    autostart::autostart_get()
}
#[tauri::command]
pub fn autostart_set(enabled: bool) -> Result<(), String> {
    autostart::autostart_set(enabled)
}
