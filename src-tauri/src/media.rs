//! Now playing (Windows media session: Spotify, browsers, …) and its transport controls.
//! One thread follows the session's events and pushes "media" to every window on a change.
use base64::Engine;
use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use tauri::{AppHandle, Emitter};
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

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MediaNow {
    title: String,
    artist: String,
    album: String,
    app: String,
    playing: bool,
    cover: Option<String>,
    position: Option<f64>,
    duration: Option<f64>,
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
    Ok(MediaNow {
        title,
        artist,
        album: p.AlbumTitle()?.to_string(),
        app: app_name(&s.SourceAppUserModelId()?.to_string()),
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

/// Emits "media" (MediaNow or null) whenever the current session, its track, playback or timeline
/// changes. Runs for good once started; a failure (no media service) lets the next media_now retry.
fn watch(app: AppHandle) {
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
            let (mut rehook, mut last) = (true, String::new());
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
                let json = serde_json::to_string(&m).unwrap_or_default();
                if json != last {
                    _ = app.emit("media", m);
                    last = json;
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

/// The state now, and starts the watcher that pushes "media" from then on.
#[tauri::command]
pub async fn media_now(app: AppHandle) -> Option<MediaNow> {
    watch(app);
    tauri::async_runtime::spawn_blocking(|| now().ok()).await.ok().flatten()
}

#[tauri::command]
pub async fn media_control(action: String, position: Option<f64>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let s = session().map_err(|_| "no media session".to_string())?;
        let ok = match action.as_str() {
            "play_pause" => s.TryTogglePlayPauseAsync(),
            "next" => s.TrySkipNextAsync(),
            "previous" => s.TrySkipPreviousAsync(),
            "seek" => s.TryChangePlaybackPositionAsync((position.unwrap_or(0.) * 1e7) as i64),
            _ => return Err("unknown action".to_string()),
        }
        .and_then(|a| a.join())
        .map_err(|e| e.message())?;
        if ok { Ok(()) } else { Err("command rejected".into()) }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::app_name;
    #[test]
    fn names() {
        assert_eq!(app_name("Spotify.exe"), "Spotify");
        assert_eq!(app_name("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
        assert_eq!(app_name("MSEdge"), "Edge");
        assert_eq!(app_name("vlc.exe"), "vlc");
        assert_eq!(app_name("Foo.App!Main"), "Foo.App");
    }
}
