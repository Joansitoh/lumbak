//! lumbak-core behind Tauri: the bus sink that turns core events into webview events, and the
//! `#[tauri::command]` wrappers Settings' pages and widget previews call. Blocking core calls run
//! on Tauri's blocking pool.
use lumbak_core::bus::{Event, Sink};
use lumbak_core::media::{levels, now_playing, volume};
use lumbak_core::secrets;
use lumbak_core::update::{self, Update};
use lumbak_core::settings::AppLook;
use lumbak_core::shell::{applook, apps, autostart};
use lumbak_core::sources::{agenda, ai, keyboard, system, weather};
use tauri::async_runtime::spawn_blocking;
use tauri::{AppHandle, Emitter, Manager, Webview};

pub struct TauriSink(pub AppHandle);

impl Sink for TauriSink {
    fn emit(&self, event: Event) {
        let app = &self.0;
        _ = match event {
            Event::Media(m) => app.emit("media", m),
            Event::Sound(s) => app.emit("sound", s),
            Event::System { to, sample } => app.emit_to(to.as_str(), "system", sample),
            Event::MediaLevels { to, levels } => app.emit_to(to.as_str(), "media-levels", levels),
            // The dock's events: Settings starts none of their watchers.
            _ => Ok(()),
        };
    }
    fn alive(&self, label: &str) -> bool {
        self.0.get_webview_window(label).is_some()
    }
}

/* ---------------- commands ---------------- */

/// An app's own icon, 64 px, a PNG data URL (cached). Off the UI thread: Settings lists many.
#[tauri::command]
pub async fn app_icon(app: String) -> Option<String> {
    spawn_blocking(move || apps::app_icon(app)).await.ok().flatten()
}

/// The bar's apps (pinned, then the rest of its order): (app key, name).
#[tauri::command]
pub async fn bar_apps() -> Vec<(String, String)> {
    spawn_blocking(applook::bar_apps).await.unwrap_or_default()
}

/// The apps with a window open now: (app key, name).
#[tauri::command]
pub async fn running_apps() -> Vec<(String, String)> {
    spawn_blocking(applook::running_apps).await.unwrap_or_default()
}

/// Every app Start lists, keyed as on the bar: (app key, name).
#[tauri::command]
pub async fn start_apps() -> Vec<(String, String)> {
    spawn_blocking(applook::start_apps).await.unwrap_or_default()
}

/// A program or shortcut picked in Windows' Open dialog over the Settings window: (app key, name).
#[tauri::command]
pub async fn pick_program(window: tauri::WebviewWindow, title: String, filter: String) -> Option<(String, String)> {
    let owner = window.hwnd().map_or(0, |h| h.0 as isize);
    spawn_blocking(move || applook::pick_program(owner, &title, &filter)).await.ok().flatten()
}

/// A folder picked in Windows' folder dialog over the Settings window (Start's search folders).
#[tauri::command]
pub async fn pick_folder(window: tauri::WebviewWindow, title: String) -> Option<String> {
    let owner = window.hwnd().map_or(0, |h| h.0 as isize);
    spawn_blocking(move || applook::pick_folder(owner, &title)).await.ok().flatten()
}

/// What Debloat saves now, per switch (Start, search, widgets, Copilot): its page shows it live.
#[tauri::command]
pub async fn debloat_usage() -> [lumbak_core::shell::debloat::Use; 4] {
    spawn_blocking(lumbak_core::shell::debloat::usage).await.unwrap_or_default()
}

/// `app`'s icon as `look` draws it on the bar (the dock's own drawing), 64 px, a PNG data URL.
#[tauri::command]
pub async fn app_look(app: String, look: AppLook, accent: String) -> Option<String> {
    spawn_blocking(move || applook::icon_url(&app, &look, 64, &accent)).await.ok().flatten()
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

/// The agenda widget's "Check": its calendars read now (today and tomorrow, as the dock asks).
#[tauri::command]
pub async fn agenda_test(sources: Vec<String>, client: String, tenant: String) -> agenda::Agenda {
    spawn_blocking(move || {
        let now = agenda::now();
        let today = agenda::Tz::local().map_or(now - now.rem_euclid(86_400), |z| z.day_start(now));
        agenda::agenda(&sources, today, today + 2 * 86_400, &client, &tenant)
    })
    .await
    .unwrap_or_default()
}
/// Start a Microsoft 365 sign-in: the code to show. A thread waits for the user to finish and
/// saves the sign-in (Settings watches `secret_has("agenda_graph")`).
#[tauri::command]
pub async fn agenda_graph_start(client: String, tenant: String) -> Result<agenda::DeviceCode, String> {
    let (c, t) = (client.clone(), tenant.clone());
    let dc = spawn_blocking(move || agenda::graph_device_start(&c, &t)).await.map_err(|e| e.to_string())??;
    let wait = dc.clone();
    std::thread::spawn(move || {
        if let Err(e) = agenda::graph_device_wait(&client, &tenant, &wait) {
            eprintln!("agenda: Microsoft 365 sign-in: {e}");
        }
    });
    Ok(dc)
}
/// Open a web page in the browser (https only).
#[tauri::command]
pub fn open_link(url: String) {
    if url.starts_with("https://") {
        apps::launch(url);
    }
}

#[tauri::command]
pub async fn media_now() -> Option<now_playing::MediaNow> {
    spawn_blocking(now_playing::media_now).await.ok().flatten()
}
#[tauri::command]
pub fn media_levels_watch(webview: Webview, id: u32, fps: u32, bands: usize) {
    levels::media_levels_watch(webview.label(), id, fps, bands)
}
#[tauri::command]
pub fn media_levels_unwatch(webview: Webview, id: u32) {
    levels::media_levels_unwatch(webview.label(), id)
}

#[tauri::command]
pub async fn sound_state(details: bool) -> Option<volume::Sound> {
    volume::sound_state(details)
}

/// The installed keyboard layouts (the language indicator's editor names each one).
#[tauri::command]
pub async fn keyboard_layouts() -> Vec<keyboard::Layout> {
    keyboard::list()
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
/// Off the main thread: it registers the "at log on" task (Task Scheduler, COM).
#[tauri::command]
pub async fn autostart_set(enabled: bool) -> Result<(), String> {
    spawn_blocking(move || autostart::autostart_set(&dock_exe(), enabled)).await.map_err(|e| e.to_string())?
}

/// Autostart runs the dock, installed next to us as lumbak.exe, not this Settings exe.
pub fn dock_exe() -> std::path::PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name("lumbak.exe")
}

/// A newer lumbak on GitHub than this build (`nightly`: pre-releases count too).
#[tauri::command]
pub async fn update_check(app: AppHandle, nightly: bool) -> Result<Option<Update>, String> {
    let current = app.package_info().version.to_string();
    spawn_blocking(move || update::check(&current, nightly)).await.map_err(|e| e.to_string())?
}
/// How far it is, for the page's button ("update-progress"): bytes so far and the total (null: the
/// server didn't say); `installing`: downloaded, the installer is running.
fn progress(done: u64, total: Option<u64>, installing: bool) -> serde_json::Value {
    serde_json::json!({ "done": done, "total": total, "installing": installing })
}

/// Download installer `url` (telling the page how far it is: "update-progress"), then run it with no
/// window: it closes lumbak and this window, installs, and starts lumbak again with Settings open.
/// Returns only if it couldn't (this window is still here to say so).
async fn download_and_install(app: AppHandle, url: String) -> Result<(), String> {
    let a = app.clone();
    let path = spawn_blocking(move || {
        // One event per percent (per 256 KB with no total): the page redraws the button, no more.
        let mut last = u64::MAX;
        update::download(&url, |done, total| {
            let step = total.map_or(done >> 18, |t| done * 100 / t);
            if step != last {
                last = step;
                _ = a.emit("update-progress", progress(done, total, false));
            }
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    _ = app.emit("update-progress", progress(0, None, true));
    let status = spawn_blocking(move || update::run_installer(&path)?.wait().map_err(|e| e.to_string())).await.map_err(|e| e.to_string())??;
    // Still alive: the installer didn't close this window. Done anyway (it's installed elsewhere,
    // a dev build): it started lumbak again, go. Else it stopped before installing.
    if status.success() {
        app.exit(0);
        return Ok(());
    }
    Err(format!("The installer stopped ({status})"))
}

/// Update to the release whose installer is `url`.
#[tauri::command]
pub async fn update_install(app: AppHandle, url: String) -> Result<(), String> {
    download_and_install(app, url).await
}

/// "Restart lumbak": close the dock (it gives the shell back, 5 s at most) and start it again.
/// Settings stays open.
#[tauri::command]
pub async fn dock_restart() -> Result<(), String> {
    spawn_blocking(|| {
        let exe = lumbak_core::shell::dock::stop().flatten().filter(|e| e.exists()).unwrap_or_else(dock_exe);
        std::process::Command::new(exe).spawn().map(|_| ()).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// "Reinstall lumbak": this version's installer (the channel's newest if GitHub no longer has it)
/// run over the installed one, as an update does: settings kept, lumbak started again. Then exit.
#[tauri::command]
pub async fn reinstall(app: AppHandle, nightly: bool) -> Result<(), String> {
    let current = app.package_info().version.to_string();
    let url = spawn_blocking(move || update::reinstall_url(&current, nightly)).await.map_err(|e| e.to_string())??;
    download_and_install(app, url).await
}

/* ---------------- notification sound ---------------- */

/// Where uploaded notification sounds are kept (Windows plays them from there while lumbak runs).
fn sounds_dir() -> std::path::PathBuf {
    lumbak_core::settings::dir().join("sounds")
}

/// Keeps an uploaded sound (a .wav: all Windows' sound scheme plays) and returns its path. At most
/// 4 MB: a notification's sound is a moment long.
#[tauri::command]
pub fn sound_add(name: String, data: Vec<u8>) -> Result<String, String> {
    if data.len() > 4 << 20 {
        return Err("too big".into());
    }
    if data.len() < 12 || &data[..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return Err("not a wav".into());
    }
    // Its own name, letters, digits, spaces, - and _ only.
    let stem = std::path::Path::new(&name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let stem: String = stem.chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).take(60).collect();
    let stem = if stem.trim().is_empty() { "sound".to_string() } else { stem.trim().to_string() };
    let dir = sounds_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{stem}.wav"));
    std::fs::write(&path, data).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

/// The uploaded sounds, by path.
#[tauri::command]
pub fn sound_list() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(sounds_dir())
        .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav"))).map(|p| p.to_string_lossy().to_string()).collect())
        .unwrap_or_default();
    v.sort();
    v
}

/// A notification from lumbak, to see the banners (Settings' "Send a test notification").
#[tauri::command]
pub fn notify_test(title: String, body: String) -> Result<(), String> {
    lumbak_core::sources::notifications::test(&title, &body).map_err(|e| e.to_string())
}

/// Plays a sound once (the setting's preview): a file (%WINDIR% allowed), or "" for Windows' own
/// choice (what was set before lumbak changed it).
#[tauri::command]
pub fn sound_play(file: String) {
    use lumbak_core::sources::notifications;
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let st = lumbak_core::settings::load_state();
    let windows = if st.sound_taken { st.sound_was } else { notifications::sound() };
    let f = if file.is_empty() { windows.unwrap_or_else(|| r"%WINDIR%\Media\Windows Notify System Generic.wav".into()) } else { file };
    notifications::play(&f.replace("%WINDIR%", &windir).replace("%SystemRoot%", &windir));
}
