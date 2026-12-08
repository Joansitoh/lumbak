//! Now playing (Windows media session: Spotify, browsers, …) and its transport controls.
//! One thread follows the session's events and emits `Event::Media` on a change.
use base64::Engine;
use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    CurrentSessionChangedEventArgs, MediaPropertiesChangedEventArgs, PlaybackInfoChangedEventArgs,
    TimelinePropertiesChangedEventArgs,
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::core::RuntimeType;

#[derive(Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaNow {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub app: String,
    /// The session's AppUserModelId (what `shell::apps::source_icon` resolves).
    pub source: String,
    pub playing: bool,
    pub cover: Option<String>,
    pub position: Option<f64>,
    pub duration: Option<f64>,
}

/// Last cover, keyed by (title, artist), so the thumbnail is read once per track.
static COVER: Mutex<Option<((String, String), Option<String>)>> = Mutex::new(None);

fn app_name(id: &str) -> String {
    let l = id.to_lowercase();
    for (k, v) in [("spotify", "Spotify"), ("msedge", "Edge"), ("chrome", "Chrome"), ("firefox", "Firefox")] {
        if l.contains(k) {
            return v.into();
        }
    }
    let base = id.split('!').next().unwrap_or(id);
    base.strip_suffix(".exe").unwrap_or(base).to_string()
}

fn session() -> windows::core::Result<Session> {
    // MTA for this pool thread; "already initialized" is fine.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    Manager::RequestAsync()?.join()?.GetCurrentSession()
}

fn read_cover(s: &Session) -> windows::core::Result<String> {
    let stream = s.TryGetMediaPropertiesAsync()?.join()?.Thumbnail()?.OpenReadAsync()?.join()?;
    let size = stream.Size()? as u32;
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size)?.join()?;
    let mut buf = vec![0u8; size as usize];
    reader.ReadBytes(&mut buf)?;
    let mut ct = stream.ContentType()?.to_string();
    if ct.is_empty() {
        ct = "image/png".into();
    }
    Ok(format!("data:{ct};base64,{}", base64::engine::general_purpose::STANDARD.encode(buf)))
}

fn now() -> windows::core::Result<MediaNow> {
    let s = session()?;
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    let (title, artist) = (p.Title()?.to_string(), p.Artist()?.to_string());
    let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;
    let (mut position, mut duration) = (None, None);
    if let Ok(t) = s.GetTimelineProperties() {
        let end = t.EndTime()?.Duration;
        if end > 0 {
            duration = Some(end as f64 / 1e7);
            let mut pos = t.Position()?.Duration;
            // Players (Spotify...) only update the timeline on events: add the time since then.
            if playing {
                let unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
                let now = unix.as_nanos() as i64 / 100 + 116_444_736_000_000_000; // 100 ns since 1601
                pos += (now - t.LastUpdatedTime()?.UniversalTime).max(0);
            }
            position = Some((pos.min(end) as f64 / 1e7).max(0.));
        }
    }
    let key = (title.clone(), artist.clone());
    let mut cache = COVER.lock().unwrap();
    let cover = match &*cache {
        Some((k, c)) if *k == key => c.clone(),
        _ => {
            // Only a cover that was read is kept: browsers send the artwork a moment after the title.
            let c = read_cover(&s).ok();
            if c.is_some() {
                *cache = Some((key, c.clone()));
            }
            c
        }
    };
    let source = s.SourceAppUserModelId()?.to_string();
    Ok(MediaNow {
        title,
        artist,
        album: p.AlbumTitle()?.to_string(),
        app: app_name(&source),
        source,
        playing,
        cover,
        position,
        duration,
    })
}

/// A handler that wakes the watch thread; `session`: the current session changed (re-hook).
fn ping<S: RuntimeType + 'static, A: RuntimeType + 'static>(tx: &Sender<bool>, session: bool) -> TypedEventHandler<S, A> {
    let tx = tx.clone();
    TypedEventHandler::new(move |_, _| {
        _ = tx.send(session);
        Ok(())
    })
}

/// Emits `Event::Media` whenever the current session, its track, playback or timeline
/// changes. Runs for good once started; a failure (no media service) lets the next media_now retry.
pub fn watch() {
    static ON: AtomicBool = AtomicBool::new(false);
    if ON.swap(true, Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        let run = || -> windows::core::Result<()> {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            let manager = Manager::RequestAsync()?.join()?;
            let (tx, rx) = channel();
            manager.CurrentSessionChanged(&ping::<Manager, CurrentSessionChangedEventArgs>(&tx, true))?;
            let mut hooked: Option<(Session, [i64; 3])> = None;
            let (mut rehook, mut last): (bool, Option<Option<MediaNow>>) = (true, None);
            loop {
                if rehook {
                    if let Some((s, [a, b, c])) = hooked.take() {
                        _ = s.RemoveMediaPropertiesChanged(a);
                        _ = s.RemovePlaybackInfoChanged(b);
                        _ = s.RemoveTimelinePropertiesChanged(c);
                    }
                    if let Ok(s) = manager.GetCurrentSession()
                        && let (Ok(a), Ok(b), Ok(c)) = (
                            s.MediaPropertiesChanged(&ping::<Session, MediaPropertiesChangedEventArgs>(&tx, false)),
                            s.PlaybackInfoChanged(&ping::<Session, PlaybackInfoChangedEventArgs>(&tx, false)),
                            s.TimelinePropertiesChanged(&ping::<Session, TimelinePropertiesChangedEventArgs>(&tx, false)),
                        )
                    {
                        hooked = Some((s, [a, b, c]));
                    }
                }
                let m = now().ok();
                if last.as_ref() != Some(&m) {
                    crate::bus::emit(crate::bus::Event::Media(m.clone()));
                    last = Some(m);
                }
                // Asleep until the next event; a new track fires a burst of them: coalesced.
                rehook = rx.recv().unwrap_or(false);
                std::thread::sleep(std::time::Duration::from_millis(150));
                while let Ok(r) = rx.try_recv() {
                    rehook |= r;
                }
            }
        };
        if run().is_err() {
            ON.store(false, Relaxed);
        }
    });
}

/// The state now, and starts the watcher that emits `Event::Media` from then on.
/// Blocks (WinRT calls): not on a UI thread.
pub fn media_now() -> Option<MediaNow> {
    watch();
    now().ok()
}

/// One app's media session (any of them, not only the current one): what a window preview's
/// transport buttons need.
#[derive(Clone, PartialEq, Debug)]
pub struct AppMedia {
    /// The session's AppUserModelId (what [`app_control`] takes back).
    pub source: String,
    pub playing: bool,
    /// The player takes these now (a first track has no "previous"...).
    pub prev: bool,
    pub toggle: bool,
    pub next: bool,
}

/// Whether media session `source` (an AUMID: "Spotify.exe", "MSEdge", "Chrome",
/// "<family>!<app>") belongs to the dock's app `app` (`shell:AppsFolder\<AUMID>` or an exe path)
/// whose windows run from the exe `exe` (its path). Desktop players name their session after their
/// exe ("Spotify.exe"), browsers after themselves ("MSEdge" from msedge.exe), packaged apps by
/// their AUMID, which is their key.
pub fn source_matches(source: &str, app: &str, exe: &str) -> bool {
    let s = source.to_ascii_lowercase();
    if s.is_empty() {
        return false;
    }
    let app = app.to_ascii_lowercase();
    if app.strip_prefix(r"shell:appsfolder\").is_some_and(|id| id == s) {
        return true;
    }
    let file = |p: &str| -> String {
        let f = p.rsplit(['\\', '/']).next().unwrap_or(p).to_ascii_lowercase();
        f.strip_suffix(".exe").map(str::to_string).unwrap_or(f)
    };
    let e = file(exe);
    !e.is_empty() && (file(&s) == e || s.split(['.', '!']).next() == Some(e.as_str()))
}

/// Every app's media session now. Blocks (WinRT): not on a UI thread.
pub fn app_sessions() -> Vec<AppMedia> {
    let read = || -> windows::core::Result<Vec<AppMedia>> {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let list = Manager::RequestAsync()?.join()?.GetSessions()?;
        let mut out = Vec::new();
        for i in 0..list.Size()? {
            let Ok(s) = list.GetAt(i) else { continue };
            let Ok(info) = s.GetPlaybackInfo() else { continue };
            let Ok(c) = info.Controls() else { continue };
            let on = |r: windows::core::Result<bool>| r.unwrap_or(false);
            out.push(AppMedia {
                source: s.SourceAppUserModelId()?.to_string(),
                playing: info.PlaybackStatus().is_ok_and(|p| p == Status::Playing),
                prev: on(c.IsPreviousEnabled()),
                toggle: on(c.IsPlayPauseToggleEnabled()) || on(c.IsPlayEnabled()) || on(c.IsPauseEnabled()),
                next: on(c.IsNextEnabled()),
            });
        }
        Ok(out)
    };
    read().unwrap_or_default()
}

/// `action` on the session of `source` (an [`AppMedia::source`]), not the current one. Blocks.
pub fn app_control(source: &str, action: MediaAction) -> Result<(), String> {
    let run = || -> windows::core::Result<bool> {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let list = Manager::RequestAsync()?.join()?.GetSessions()?;
        for i in 0..list.Size()? {
            let s = list.GetAt(i)?;
            if s.SourceAppUserModelId()?.to_string() != source {
                continue;
            }
            return match action {
                MediaAction::PlayPause => s.TryTogglePlayPauseAsync(),
                MediaAction::Next => s.TrySkipNextAsync(),
                MediaAction::Previous => s.TrySkipPreviousAsync(),
                MediaAction::Seek(pos) => s.TryChangePlaybackPositionAsync((pos * 1e7) as i64),
            }?
            .join();
        }
        Ok(false)
    };
    match run() {
        Ok(true) => Ok(()),
        Ok(false) => Err("no such session, or command rejected".into()),
        Err(e) => Err(e.message()),
    }
}

#[derive(Clone, Copy, Debug)]
pub enum MediaAction {
    PlayPause,
    Next,
    Previous,
    /// To this position, s.
    Seek(f64),
}

/// Blocks: not on a UI thread.
pub fn media_control(action: MediaAction) -> Result<(), String> {
    let s = session().map_err(|_| "no media session".to_string())?;
    let ok = match action {
        MediaAction::PlayPause => s.TryTogglePlayPauseAsync(),
        MediaAction::Next => s.TrySkipNextAsync(),
        MediaAction::Previous => s.TrySkipPreviousAsync(),
        MediaAction::Seek(pos) => s.TryChangePlaybackPositionAsync((pos * 1e7) as i64),
    }
    .and_then(|a| a.join())
    .map_err(|e| e.message())?;
    if ok { Ok(()) } else { Err("command rejected".into()) }
}

#[cfg(test)]
mod tests {
    use super::{app_name, source_matches};
    #[test]
    fn sources_to_apps() {
        let spotify = r"C:\Users\Jane\AppData\Roaming\Spotify\Spotify.exe";
        assert!(source_matches("Spotify.exe", spotify, spotify));
        let edge = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
        assert!(source_matches("MSEdge", edge, edge));
        assert!(!source_matches("MSEdge", spotify, spotify));
        let chrome = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
        assert!(source_matches("Chrome", chrome, chrome));
        // A packaged app: by its AUMID, whatever its exe.
        let pkg = r"shell:AppsFolder\Contoso.Player_abc123!App";
        assert!(source_matches("Contoso.Player_abc123!App", pkg, r"C:\Program Files\WindowsApps\Contoso.Player_1.0_x64__abc123\Player.exe"));
        assert!(!source_matches("Other.App_xyz!App", pkg, ""));
        assert!(!source_matches("", spotify, spotify));
    }
    #[test]
    fn names() {
        assert_eq!(app_name("Spotify.exe"), "Spotify");
        assert_eq!(app_name("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
        assert_eq!(app_name("MSEdge"), "Edge");
        assert_eq!(app_name("vlc.exe"), "vlc");
        assert_eq!(app_name("Foo.App!Main"), "Foo.App");
    }
}
