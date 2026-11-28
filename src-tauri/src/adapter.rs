//! lumbak-core behind Tauri: the bus sink that turns core events into webview events, and the
//! `#[tauri::command]` wrappers (same names and arguments as before, so the web side is unchanged).
//! Blocking core calls run on Tauri's blocking pool, as they did when they lived here.
use lumbak_core::bus::{Event, Sink};
use lumbak_core::{ai, apps, audio, autostart, media, secrets, sound, system, weather};
use tauri::async_runtime::spawn_blocking;
use tauri::{AppHandle, Emitter, Manager, Webview};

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
            // The Settings process starts no watchers of these: nothing to forward.
            Event::Fullscreen { .. } | Event::Settings(_) => Ok(()),
        };
    }
    fn alive(&self, label: &str) -> bool {
        self.0.get_webview_window(label).is_some()
    }
}

/* ---------------- commands ---------------- */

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
pub fn autostart_get() -> bool {
    autostart::autostart_get(&dock_exe())
}
#[tauri::command]
pub fn autostart_set(enabled: bool) -> Result<(), String> {
    autostart::autostart_set(&dock_exe(), enabled)
}

/// Autostart runs the dock, installed next to us as lumbak.exe (P8), not this Settings exe.
fn dock_exe() -> std::path::PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name("lumbak.exe")
}
