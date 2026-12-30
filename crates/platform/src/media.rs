//! What is playing on the PC (Spotify, a browser, a video player...), its picture, and its buttons: Windows' media
//! sessions, the ones its own volume flyout shows. From v1's `media/now_playing.rs`.
//!
//! - **What blocks**: [`now`], [`cover`], [`watch`] and the buttons wait on other programs, so they belong
//!   on a worker thread, never on the loop's. Each says how long it took here; a player that hangs may hold it longer.
//!   Any thread will do, with COM initialised on it or not. [`now`] may leave the calling thread initialised as an
//!   apartment, as everything in `wins` does.
//! - **What is told**: [`watch`] says that something changed, not what: read [`sources`] and [`now`] again, and [`cover`], which
//!   costs nothing when the picture is known to be the same.
//! - **Which one**: several programs may have something to play at once. Each is a source, by a number that is its as long as it is
//!   there, and `lumbak_core::sources` says which of them shows. What is asked of one goes to that one, never to another. Of those
//!   that don't show only their names and whether they play are heard.
//! - **At rest** there is no thread of ours, no timer and no polling. The position is not told as it advances:
//!   [`Track::position_at`] counts it forward.

use lumbak_core::line_up::LineUp;
use crate::{icons::Icon, wins};
use lumbak_core::sources::Sources;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, Once, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Media::MediaPlaybackAutoRepeatMode as Mode;
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory, WICBitmapInterpolationModeFant,
    WICConvertBitmapSource, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoIncrementMTAUsage};
use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName};
use windows::Win32::UI::WindowsAndMessaging::EnumWindows;
use windows::core::{BOOL, Error, HSTRING, Result};

/// What a player does at the end: goes on, begins the list again, or the track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Off,
    All,
    One,
}

#[derive(Clone, Debug)]
pub struct Track {
    pub title: String,
    pub artist: String,
    /// The player, as `wins` names apps (compare with `wins::same_key`) when it can be told; else the session's id.
    pub app: String,
    pub playing: bool,
    /// Where it was at `read`; None when the player doesn't say (a live stream). [`Track::position_at`] counts on.
    pub position: Option<Duration>,
    pub length: Option<Duration>,
    pub can_next: bool,
    pub can_previous: bool,
    /// It can be asked to go elsewhere in the track ([`seek`]).
    pub can_seek: bool,
    /// Whether it plays in no order, and what it does at the end; None where it can't be asked for another ([`shuffle`],
    /// [`repeat`]).
    pub shuffle: Option<bool>,
    pub repeat: Option<Repeat>,
    /// How fast it plays: 1.5 for a video at one and a half.
    pub rate: f64,
    /// When this was read.
    pub read: Instant,
}

impl Track {
    /// Where the track is at `when`, if nobody touches it meanwhile.
    pub fn position_at(&self, when: Instant) -> Option<Duration> {
        let gone = if self.playing { when.saturating_duration_since(self.read).mul_f64(self.rate) } else { Duration::ZERO };
        Some((self.position? + gone).min(self.length.unwrap_or(Duration::MAX)))
    }
}

/// COM for the whole process (its multithreaded apartment), for good: whoever calls in needs no `CoInitializeEx`,
/// and what `watch` registered doesn't die with the thread that did it.
fn com() {
    static UP: Once = Once::new();
    UP.call_once(|| unsafe { _ = CoIncrementMTAUsage() });
}

/// Instead of a source's number: the one that shows.
pub const SHOWN: u32 = 0;

/// Which one shows. Held for an instant and never while Windows is asked, so the loop may look too.
static RULE: Mutex<Sources> = Mutex::new(Sources::new());

fn rule() -> MutexGuard<'static, Sources> {
    RULE.lock().unwrap()
}

/// The source that shows: [`SHOWN`] itself when none is known.
pub fn shown() -> u32 {
    rule().shown().unwrap_or(SHOWN)
}

/// The user went to that one: it shows from now on, as long as the rule lets it. At once, on any thread; nobody is told.
pub fn choose(of: u32) {
    rule().choose(of);
}

/// All there are, in an order that stays, and which of them shows. None until [`watch`] is on. Blocks.
pub fn sources() -> (Vec<u32>, usize) {
    if let Some(h) = HOOKS.lock().unwrap().as_mut() {
        h.tend();
    }
    let rule = rule();
    let ids = rule.ids();
    let at = ids.iter().position(|id| Some(*id) == rule.shown()).unwrap_or(0);
    (ids, at)
}

/// Whose session that is, its session, and its count of pictures (0: nobody counts them). An error when it is there no longer.
/// Before anything is known, the one that shows is the one Windows calls current.
fn session(of: u32) -> Result<(u32, Session, u32)> {
    com();
    let of = if of == SHOWN { shown() } else { of };
    if of == SHOWN {
        return Ok((SHOWN, Manager::RequestAsync()?.join()?.GetCurrentSession()?, 0));
    }
    let hooks = HOOKS.lock().unwrap();
    let one = hooks.as_ref().and_then(|h| h.players.iter().find(|p| p.id == of)).ok_or_else(Error::empty)?;
    Ok((of, one.session.clone(), one.turn.load(Relaxed)))
}

// ---- What is playing

/// The track of that source; None when it has none. Blocks: 93 ms the first time in the process (it loads Windows' media library),
/// then 3.
pub fn now(of: u32) -> Option<Track> {
    let read = || -> Result<Track> {
        let (_, s, _) = session(of)?;
        let (title, artist) = names(&s)?;
        let app = app(&s.SourceAppUserModelId()?.to_string());
        Ok(Track { title, artist, app, ..state(&s)? })
    };
    read().ok().filter(|t| !t.title.is_empty() || !t.artist.is_empty())
}

/// The title and the artist.
fn names(s: &Session) -> Result<(String, String)> {
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    Ok((named(&p.Title()?), named(&p.Artist()?)))
}

/// What a page calls what it plays may be a whole post, with its lines: here it is one, and no longer than anybody reads.
fn named(name: &HSTRING) -> String {
    lumbak_core::mail::header::clean(&name.to_string_lossy(), 300)
}

/// The cheap half, what changes while a track plays; its names are left empty.
fn state(s: &Session) -> Result<Track> {
    let info = s.GetPlaybackInfo()?;
    let playing = info.PlaybackStatus()? == Status::Playing;
    let rate = info.PlaybackRate().and_then(|r| r.Value()).ok().filter(|r| (0.01..=100.0).contains(r)).unwrap_or(1.0);
    let can = info.Controls()?;
    // (Both from where the track begins, which is hardly ever other than 0.)
    let times = || -> Result<(i64, i64, i64)> {
        let t = s.GetTimelineProperties()?;
        let start = t.StartTime()?.Duration;
        Ok((t.Position()?.Duration.saturating_sub(start), t.EndTime()?.Duration.saturating_sub(start), t.LastUpdatedTime()?.UniversalTime))
    };
    let (position, length) = match times() {
        Ok((at, end, updated)) if end > 0 => {
            // 100 ns since 1601, as Windows counts.
            let clock = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as i64 / 100 + 116_444_736_000_000_000;
            (Some(ticks(caught_up(at, end, updated, clock, if playing { rate } else { 0.0 }))), Some(ticks(end)))
        }
        _ => (None, None),
    };
    Ok(Track {
        title: String::new(),
        artist: String::new(),
        app: String::new(),
        playing,
        position,
        length,
        can_next: can.IsNextEnabled().unwrap_or(false),
        can_previous: can.IsPreviousEnabled().unwrap_or(false),
        can_seek: can.IsPlaybackPositionEnabled().unwrap_or(false),
        shuffle: can.IsShuffleEnabled().unwrap_or(false).then(|| info.IsShuffleActive().and_then(|on| on.Value()).unwrap_or(false)),
        repeat: can.IsRepeatEnabled().unwrap_or(false).then(|| match info.AutoRepeatMode().and_then(|mode| mode.Value()) {
            Ok(Mode::List) => Repeat::All,
            Ok(Mode::Track) => Repeat::One,
            _ => Repeat::Off,
        }),
        rate,
        read: Instant::now(),
    })
}

/// 100 ns units, not negative.
fn ticks(t: i64) -> Duration {
    Duration::from_micros(t.max(0) as u64 / 10)
}

/// The position at `clock` of a track that was at `at` when its player last said so. Players (Spotify...) only update
/// their timeline on events: the time since then is added. One that never said when (0) is taken at its word.
fn caught_up(at: i64, end: i64, updated: i64, clock: i64, rate: f64) -> i64 {
    let since = if updated > 0 { clock.saturating_sub(updated).max(0) } else { 0 };
    at.saturating_add((since as f64 * rate) as i64).clamp(0, end.max(0))
}

/// The app key of the player whose session is `id`: "Contoso.Player_abc!App", "MSEdge", "Spotify.exe".
fn app(id: &str) -> String {
    /// Those told, the last ones: each session's id and its key.
    static KNOWN: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
    const MOST: usize = 8;
    if let Some((_, key)) = KNOWN.lock().unwrap().iter().find(|(i, _)| i == id) {
        return key.clone();
    }
    // Packaged apps and browsers name their session by their AppUserModelID, which the Apps folder lists. Desktop
    // players name it after their program file: their window says which one.
    let entry = format!(r"shell:AppsFolder\{id}");
    let listed = !id.is_empty() && unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(&entry), None) }.is_ok();
    match if listed { Some(entry) } else { window_app(id) } {
        Some(key) => {
            let mut known = KNOWN.lock().unwrap();
            if known.len() >= MOST {
                known.remove(0);
            }
            known.push((id.to_string(), key.clone()));
            key
        }
        // Not kept: a player in the tray may open its window later.
        None => id.to_string(),
    }
}

/// The app of an open window whose program is the one session `id` is named after.
fn window_app(id: &str) -> Option<String> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        unsafe { &mut *(out.0 as *mut Vec<HWND>) }.push(h);
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe { _ = EnumWindows(Some(each), LPARAM(&raw mut all as isize)) };
    let h = all.into_iter().find(|h| wins::is_app_window(*h) && wins::exe_path(*h).is_some_and(|exe| named_after(id, &exe)))?;
    wins::app_key(h)
}

/// Session `id` is named after the program file `exe`: "Spotify.exe", or "Player.Main" from `player.exe`.
fn named_after(id: &str, exe: &str) -> bool {
    let file = |p: &str| {
        let f = p.rsplit(['\\', '/']).next().unwrap_or(p).to_ascii_lowercase();
        f.strip_suffix(".exe").map(str::to_string).unwrap_or(f)
    };
    let (id, exe) = (file(id), file(exe));
    !exe.is_empty() && (id == exe || id.split(['.', '!']).next() == Some(exe.as_str()))
}

// ---- Its picture

/// The last picture read of a source, at the sizes it was asked for.
struct Cover {
    of: u32,
    /// [`Player::turn`] when it was read.
    turn: u32,
    /// Of the file's bytes: the same picture or another.
    hash: u64,
    sizes: Vec<(u32, Arc<Icon>)>,
}
static COVERS: Mutex<Vec<Cover>> = Mutex::new(Vec::new());

/// The pictures of any other are no longer needed.
pub fn keep(of: &[u32]) {
    COVERS.lock().unwrap().retain(|c| of.contains(&c.of));
}

/// The picture of that source, `px` pixels on its longer side; smaller if it came smaller. The same `Arc` while
/// the picture is the same. None: it has none, or not yet. That isn't kept: browsers send the picture a moment after
/// the title, and `watch` tells again when it may be there.
///
/// Blocks, but not when it is known (`watch` is on, nothing changed, and that size was asked for before): 3 ms to
/// learn that there is none; one that is there also has to be handed over by the player and decoded.
pub fn cover(of: u32, px: u32) -> Option<Arc<Icon>> {
    if px == 0 {
        return None;
    }
    let has = |c: &Cover| c.sizes.iter().find(|(p, _)| *p == px).map(|(_, i)| i.clone());
    // By turn and not by title as v1 did: a player may send the new title first, with the last track's picture.
    let (of, session, turn) = session(of).ok()?;
    if let Some(i) = COVERS.lock().unwrap().iter().find(|c| turn != 0 && (c.of, c.turn) == (of, turn)).and_then(has) {
        return Some(i);
    }
    let picture = || contents(&session.TryGetMediaPropertiesAsync()?.join()?.Thumbnail()?);
    let file = picture().ok().filter(|f| !f.is_empty()); // not under the lock: it waits on the player
    if of == shown() {
        NO_COVER.store(file.is_none(), Relaxed);
    }
    let mut kept = COVERS.lock().unwrap();
    let Some(file) = file else {
        kept.retain(|c| c.of != of);
        return None;
    };
    let mut hasher = DefaultHasher::new();
    file.hash(&mut hasher);
    let hash = hasher.finish();
    kept.retain(|c| c.of != of || c.hash == hash);
    if !kept.iter().any(|c| c.of == of) {
        kept.push(Cover { of, turn, hash, sizes: Vec::new() });
    }
    let c = kept.iter_mut().find(|c| c.of == of)?;
    c.turn = turn;
    if let Some(i) = has(c) {
        return Some(i);
    }
    let i = Arc::new(pixels(&file, px)?);
    c.sizes.push((px, i.clone()));
    Some(i)
}


/// The picture's file (PNG, JPEG...) as the player gave it.
fn contents(picture: &IRandomAccessStreamReference) -> Result<Vec<u8>> {
    /// Nobody's cover is this big; what another program says its size is, is not to be allocated blindly.
    const MOST: u64 = 32 << 20;
    let stream = picture.OpenReadAsync()?.join()?;
    let reader = DataReader::CreateDataReader(&stream)?;
    let size = reader.LoadAsync(stream.Size()?.min(MOST) as u32)?.join()?;
    let mut file = vec![0; size as usize];
    reader.ReadBytes(&mut file)?;
    Ok(file)
}

/// Decoded by WIC, premultiplied, and scaled down to fit `px` if it is bigger.
// ponytail: `icons::pixels` over again, which is private there. Make that one `pub(crate)` and this one goes.
fn pixels(file: &[u8], px: u32) -> Option<Icon> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let stream = wic.CreateStream().ok()?;
        stream.InitializeFromMemory(file).ok()?;
        let decoder = wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        // Premultiplied before scaling: the colour of clear pixels must not leak into the edges.
        let mut image: IWICBitmapSource = WICConvertBitmapSource(&GUID_WICPixelFormat32bppPBGRA, &decoder.GetFrame(0).ok()?).ok()?;
        let (mut w, mut h) = (0, 0);
        image.GetSize(&mut w, &mut h).ok()?;
        let to = fit(w, h, px)?;
        if to != (w, h) {
            (w, h) = to;
            let scaler = wic.CreateBitmapScaler().ok()?;
            scaler.Initialize(&image, w, h, WICBitmapInterpolationModeFant).ok()?;
            image = scaler.into();
        }
        let mut bgra = vec![0; w as usize * h as usize * 4];
        image.CopyPixels(std::ptr::null(), w * 4, &mut bgra).ok()?;
        Some(Icon { w, h, bgra })
    }
}

/// The size of a `w` x `h` picture with `px` on its longer side, or as it is when that would enlarge it.
fn fit(w: u32, h: u32, px: u32) -> Option<(u32, u32)> {
    let side = w.max(h);
    if w == 0 || h == 0 {
        return None;
    }
    let scale = |n: u32| (n as u64 * px as u64 / side as u64).max(1) as u32;
    Some(if side > px { (scale(w), scale(h)) } else { (w, h) })
}


// ---- Word of changes

static CHANGED: OnceLock<fn()> = OnceLock::new();

fn tell() {
    if let Some(changed) = CHANGED.get() {
        changed();
    }
}

/// A program with something to play, or that may have it: one of Windows' sessions.
struct Player {
    id: u32,
    session: Session,
    /// What Windows calls it by, which is its program's.
    app: String,
    /// Moves on when its picture may be another one.
    turn: Arc<AtomicU32>,
    /// What is registered with it: its names and its playback.
    hears: [i64; 2],
    /// And its timeline, only of the one that shows.
    times: Option<i64>,
    /// It has a title or an artist. One that has none is no source: a browser keeps one for a page that played something.
    named: bool,
    playing: bool,
}

/// What `watch` keeps registered: with Windows, and with each session.
struct Hooks {
    manager: Manager,
    players: Vec<Player>,
    last: u32,
}
static HOOKS: Mutex<Option<Hooks>> = Mutex::new(None);

/// The state of the one that shows as last told, and when its track came. None: tell the next event whatever it says.
static TOLD: Mutex<(Option<Track>, Option<Instant>)> = Mutex::new((None, None));
/// The last look for a picture found none.
static NO_COVER: AtomicBool = AtomicBool::new(false);

/// Call `changed` when there is another source or one less, when another shows, when a track or a picture changes, whether one
/// plays, and of the one that shows its buttons and its position (a seek, not playing on): time to read again. False if
/// Windows refused (call it again later), or if it was already on. Blocks (2 ms after a first [`now`], which else pays
/// that one's 90 ms); no thread waits afterwards.
///
/// `changed` runs on a thread of Windows' and may only post a message. A new track comes in a burst of several calls:
/// read once for all that wait.
// ponytail: it stays on for the life of the process; an `unwatch` when something needs one.
pub fn watch(changed: fn()) -> bool {
    com();
    let mut hooks = HOOKS.lock().unwrap();
    if hooks.is_some() {
        return false;
    }
    _ = CHANGED.set(changed);
    let start = || -> Result<Hooks> {
        let manager = Manager::RequestAsync()?.join()?;
        manager.SessionsChanged(&TypedEventHandler::new(|_, _| {
            // Not from inside Windows' call, which `follow` would call back into: a thread that does it and ends.
            std::thread::spawn(|| {
                follow();
                tell();
            });
            Ok(())
        }))?;
        Ok(Hooks { manager, players: Vec::new(), last: 0 })
    };
    let Ok(h) = start() else { return false };
    *hooks = Some(h);
    drop(hooks);
    follow();
    true
}

/// Listen to all the sessions there are now, and to none that is gone.
fn follow() {
    // (The lock first, then the question: of two changes in a row, the last to enter sees the newest. And not while the players
    // are asked for their names, which one that hangs may hold up.)
    let ids: Vec<u32> = match HOOKS.lock().unwrap().as_mut() {
        Some(h) => {
            h.all();
            h.players.iter().map(|p| p.id).collect()
        }
        None => return,
    };
    ids.iter().for_each(|id| look(*id, true));
    settle();
}

/// Which one shows, now that something was read of them. Whether anything is another.
fn settle() -> bool {
    let mut hooks = HOOKS.lock().unwrap();
    let Some(h) = hooks.as_mut() else { return false };
    let now: Vec<_> = h.players.iter().filter(|p| p.named).map(|p| (p.id, p.playing)).collect();
    let other = rule().are(&now);
    h.tend();
    other
}

impl Hooks {
    /// The sessions there are, Windows' current one first: of several that play when we come, that is the one to show.
    fn all(&mut self) {
        let name = |s: &Session| s.SourceAppUserModelId().map(|id| id.to_string()).unwrap_or_default();
        let there: Vec<Session> = self.manager.GetSessions().map(|all| all.into_iter().collect()).unwrap_or_default();
        let mut old = std::mem::take(&mut self.players);
        for session in &there {
            let app = name(session);
            // The same one may come as another object: then it is the one of that program that is there no longer.
            // ponytail: two of one program that both come anew are told apart by their order alone.
            let same = old.iter().position(|p| p.session == *session).or_else(|| old.iter().position(|p| p.app == app && !there.contains(&p.session)));
            let mut one = match same.map(|n| old.remove(n)) {
                Some(p) if p.session == *session => {
                    self.players.push(p);
                    continue;
                }
                Some(p) => {
                    p.quiet();
                    Player { session: session.clone(), times: None, ..p }
                }
                None => {
                    self.last += 1;
                    Player { id: self.last, session: session.clone(), app, turn: Arc::new(AtomicU32::new(1)), hears: [0; 2], times: None, named: false, playing: false }
                }
            };
            if let Ok(hears) = listen(&one) {
                one.hears = hears;
                self.players.push(one);
            }
        }
        old.iter().for_each(Player::quiet);
        let current = self.manager.GetCurrentSession().map(|s| name(&s)).unwrap_or_default();
        self.players.line_up_by_key(|p| p.app != current);
    }

    /// The timeline is heard of the one that shows, and of no other.
    fn tend(&mut self) {
        let shown = shown();
        for p in &mut self.players {
            match p.times {
                Some(times) if p.id != shown => {
                    _ = p.session.RemoveTimelinePropertiesChanged(times);
                    p.times = None;
                }
                None if p.id == shown => {
                    let id = p.id;
                    p.times = p.session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
                        moved(id, false);
                        Ok(())
                    })).ok();
                    new_track();
                }
                _ => {}
            }
        }
    }
}

impl Player {
    /// No longer listened to.
    fn quiet(&self) {
        _ = self.session.RemoveMediaPropertiesChanged(self.hears[0]);
        _ = self.session.RemovePlaybackInfoChanged(self.hears[1]);
        if let Some(times) = self.times {
            _ = self.session.RemoveTimelinePropertiesChanged(times);
        }
    }
}

fn listen(p: &Player) -> Result<[i64; 2]> {
    let (id, turn) = (p.id, p.turn.clone());
    Ok([
        p.session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
            // Another track, or the same with its picture now: the one kept no longer counts.
            turn.fetch_add(1, Relaxed);
            if id == shown() {
                new_track();
                tell();
            }
            moved(id, true);
            Ok(())
        }))?,
        p.session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
            moved(id, false);
            Ok(())
        }))?,
    ])
}

/// Whatever was told of the one that shows no longer counts.
fn new_track() {
    *TOLD.lock().unwrap() = (None, Some(Instant::now()));
}

/// Which moved, and whether their names did: a look at them is on its way.
static MOVED: Mutex<Vec<(u32, bool)>> = Mutex::new(Vec::new());
/// The thread that looks is there.
static LOOKING: AtomicBool = AtomicBool::new(false);
/// Between two looks: a browser reports its timeline several times a second.
const BETWEEN_LOOKS: Duration = Duration::from_millis(300);

/// Something of that one moved, said from inside Windows' call. Nothing is asked of Windows here: a call back into
/// its service from one of its own calls can leave the service waiting on itself for good, and then nobody on the PC
/// is told what plays. A thread asks, one for all that moved meanwhile, and ends when nothing more moves.
fn moved(id: u32, names: bool) {
    {
        let mut moved = MOVED.lock().unwrap();
        match moved.iter_mut().find(|m| m.0 == id) {
            Some(m) => m.1 |= names,
            None => moved.push((id, names)),
        }
    }
    if LOOKING.swap(true, Relaxed) {
        return;
    }
    std::thread::spawn(|| {
        loop {
            loop {
                let moved = std::mem::take(&mut *MOVED.lock().unwrap());
                if moved.is_empty() {
                    break;
                }
                moved.iter().for_each(|(id, names)| look(*id, *names));
                // (That the one that shows has other names was told at once.)
                let shown = shown();
                if settle() | moved.iter().any(|(id, names)| *names && *id != shown) {
                    tell();
                }
                if moved.iter().any(|(id, _)| *id == shown) && let Ok((_, s, _)) = session(shown) {
                    _ = on_state(&s);
                }
                std::thread::sleep(BETWEEN_LOOKS);
            }
            LOOKING.store(false, Relaxed);
            // (What moved between the last look and that is still to be seen, unless another thread came for it.)
            if MOVED.lock().unwrap().is_empty() || LOOKING.swap(true, Relaxed) {
                break;
            }
        }
    });
}

/// Whether that one plays, and with `names` whether it has any. [`settle`] is to follow.
fn look(id: u32, names_too: bool) {
    let Ok((_, s, _)) = session(id) else { return };
    let playing = s.GetPlaybackInfo().and_then(|info| info.PlaybackStatus());
    let has = names_too.then(|| names(&s).is_ok_and(|(title, artist)| !title.is_empty() || !artist.is_empty()));
    if let Some(p) = HOOKS.lock().unwrap().as_mut().and_then(|h| h.players.iter_mut().find(|p| p.id == id)) {
        // (Between two tracks it is neither one thing nor the other: it goes on as it was.)
        p.playing = match playing {
            Ok(Status::Changing | Status::Opened) => p.playing,
            now => now == Ok(Status::Playing),
        };
        // (Nor has it any names for a moment then.)
        p.named = has.unwrap_or(p.named) || p.named && p.playing;
    }
}

/// Where the one that shows is now. Only what isn't playing on as expected is told. And, for its first seconds, a track with
/// no picture yet: it can take a moment to be readable.
fn on_state(s: &Session) -> Result<()> {
    let now = state(s)?;
    let mut told = TOLD.lock().unwrap();
    let waiting = NO_COVER.load(Relaxed) && told.1.is_some_and(|t| t.elapsed() < Duration::from_secs(10));
    if waiting || !told.0.as_ref().is_some_and(|last| as_expected(last, &now)) {
        told.0 = Some(now);
        drop(told);
        tell();
    }
    Ok(())
}

/// Nothing to tell since `last` was: the same state, where playing on has taken it. Whoever shows the position counts
/// on from the last one told, so only a jump (a seek, a stall) is news.
fn as_expected(last: &Track, now: &Track) -> bool {
    /// More than a player's clock wanders, less than a seek anyone makes.
    const JUMP: Duration = Duration::from_millis(500);
    let there = match (last.position_at(now.read), now.position) {
        (Some(a), Some(b)) => a.abs_diff(b) < JUMP,
        (a, b) => a == b,
    };
    let rest = |t: &Track| (t.playing, t.length, t.can_next, t.can_previous, t.can_seek, t.shuffle, t.repeat, t.rate);
    there && rest(last) == rest(now)
}

// ---- Its buttons

/// Pause what that source plays, or play it. As all of these: blocks until the player answers, false if it is gone or
/// it refused, and `watch` tells the effect. To do something with one is to have gone to it: it doesn't leave for being paused.
pub fn play_pause(of: u32) -> bool {
    ask(of, |s| s.TryTogglePlayPauseAsync()?.join())
}

pub fn next(of: u32) -> bool {
    ask(of, |s| s.TrySkipNextAsync()?.join())
}

pub fn previous(of: u32) -> bool {
    ask(of, |s| s.TrySkipPreviousAsync()?.join())
}

/// Go to that place of the track, counted from its beginning.
pub fn seek(of: u32, to: Duration) -> bool {
    let to = i64::try_from(to.as_nanos() / 100).unwrap_or(i64::MAX);
    ask(of, |s| {
        let start = s.GetTimelineProperties()?.StartTime()?.Duration;
        s.TryChangePlaybackPositionAsync(start.saturating_add(to))?.join()
    })
}

pub fn shuffle(of: u32, on: bool) -> bool {
    ask(of, |s| s.TryChangeShuffleActiveAsync(on)?.join())
}

pub fn repeat(of: u32, what: Repeat) -> bool {
    let mode = match what {
        Repeat::Off => Mode::None,
        Repeat::All => Mode::List,
        Repeat::One => Mode::Track,
    };
    ask(of, |s| s.TryChangeAutoRepeatModeAsync(mode)?.join())
}

pub(crate) fn ask(of: u32, button: impl Fn(&Session) -> Result<bool>) -> bool {
    choose(of);
    let took = session(of).and_then(|(_, s, _)| button(&s)).unwrap_or(false);
    // Whoever pressed it may already show its effect, so what the player says next is told even if it is what was
    // expected before (a player that ignored it).
    TOLD.lock().unwrap().0 = None;
    took
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: i64 = 10_000_000;

    fn at(secs: f64, playing: bool, read: Instant) -> Track {
        Track {
            title: String::new(),
            artist: String::new(),
            app: String::new(),
            playing,
            position: Some(Duration::from_secs_f64(secs)),
            length: Some(Duration::from_secs(200)),
            can_next: true,
            can_previous: true,
            can_seek: true,
            shuffle: Some(false),
            repeat: None,
            rate: 1.0,
            read,
        }
    }

    #[test]
    fn a_name_is_one_line() {
        assert_eq!(named(&"A whole post,\r\n\nof several\tlines\u{2028}and more".into()), "A whole post, of several lines and more");
        assert_eq!(named(&"long ".repeat(1000).into()).chars().count(), 299);
    }

    #[test]
    fn only_a_jump_is_news() {
        let t = Instant::now();
        let after = |secs| t + Duration::from_secs(secs);
        assert!(as_expected(&at(10., true, t), &at(12.05, true, after(2)))); // played on
        assert!(!as_expected(&at(10., true, t), &at(60., true, after(2)))); // a seek
        assert!(!as_expected(&at(10., true, t), &at(10., true, after(2)))); // stalled
        assert!(!as_expected(&at(10., true, t), &at(12., false, after(2)))); // paused
        assert!(as_expected(&at(10., false, t), &at(10., false, after(60)))); // still paused
        assert!(as_expected(&at(199., true, t), &at(200., true, after(30)))); // waits at its end
        let fast = |secs, read| Track { rate: 1.5, ..at(secs, true, read) };
        assert!(as_expected(&fast(10., t), &fast(13., after(2))));
        assert!(!as_expected(&at(10., true, t), &fast(12., after(2)))); // another speed
        let last = Track { can_next: false, ..at(12., true, after(2)) };
        assert!(!as_expected(&at(10., true, t), &last)); // a button went
        assert!(!as_expected(&at(10., true, t), &Track { can_seek: false, ..at(12., true, after(2)) }));
        assert!(!as_expected(&at(10., true, t), &Track { shuffle: Some(true), ..at(12., true, after(2)) }));
        let live = |read| Track { position: None, length: None, ..at(0., true, read) };
        assert!(as_expected(&live(t), &live(after(9))));
        assert!(!as_expected(&live(t), &at(0., true, after(9))));
    }

    #[test]
    fn position_since_the_player_said_it() {
        let clock = 1000 * S;
        assert_eq!(caught_up(10 * S, 200 * S, clock - 5 * S, clock, 1.0), 15 * S);
        assert_eq!(caught_up(10 * S, 200 * S, clock - 4 * S, clock, 1.5), 16 * S);
        assert_eq!(caught_up(10 * S, 200 * S, clock - 5 * S, clock, 0.0), 10 * S); // paused
        assert_eq!(caught_up(199 * S, 200 * S, clock - 5 * S, clock, 1.0), 200 * S); // not past its end
        assert_eq!(caught_up(10 * S, 200 * S, clock + S, clock, 1.0), 10 * S); // a clock ahead of ours
        assert_eq!(caught_up(10 * S, 200 * S, 0, clock, 1.0), 10 * S); // never said when
        assert_eq!(caught_up(-S, 200 * S, 0, clock, 1.0), 0);
        assert_eq!(ticks(15 * S), Duration::from_secs(15));
    }

    #[test]
    fn sessions_and_programs() {
        assert!(named_after("Spotify.exe", r"C:\Users\Jane\AppData\Roaming\Spotify\Spotify.exe"));
        assert!(named_after("Player.Main", r"C:\Apps\player.exe"));
        assert!(!named_after("MSEdge", r"C:\Apps\player.exe"));
        assert!(!named_after("", r"C:\Apps\player.exe"));
        assert!(!named_after("", ""));
    }

    #[test]
    fn shrunk_never_enlarged() {
        assert_eq!(fit(640, 640, 64), Some((64, 64)));
        assert_eq!(fit(1280, 720, 64), Some((64, 36)));
        assert_eq!(fit(720, 1280, 64), Some((36, 64)));
        assert_eq!(fit(48, 30, 64), Some((48, 30)));
        assert_eq!(fit(5000, 3, 64), Some((64, 1)));
        assert_eq!(fit(100_000, 50_000, 60_000), Some((60_000, 30_000))); // past 32 bits on the way
        assert_eq!(fit(0, 10, 64), None);
    }


    /// A 4x2 picture as a player hands it over, through Windows' decoder: smaller, and the same when it isn't bigger
    /// than asked.
    #[test]
    fn a_picture_read_and_shrunk() {
        use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference};
        com();
        let mut bmp = b"BM".to_vec();
        for v in [54 + 32u32, 0, 54, 40, 4, 2, 1 | 32 << 16, 0, 32, 0, 0, 0, 0] {
            bmp.extend(v.to_le_bytes());
        }
        bmp.extend([10, 20, 200, 255].repeat(8));
        let given = InMemoryRandomAccessStream::new().unwrap();
        let writer = DataWriter::CreateDataWriter(&given).unwrap();
        writer.WriteBytes(&bmp).unwrap();
        writer.StoreAsync().unwrap().join().unwrap();
        let read = contents(&RandomAccessStreamReference::CreateFromStream(&given).unwrap().into()).unwrap();
        assert_eq!(read, bmp);
        let i = pixels(&read, 2).expect("decodes");
        assert_eq!((i.w, i.h, i.bgra.len()), (2, 1, 8));
        assert_eq!(i.bgra, [10, 20, 200, 255].repeat(2));
        let i = pixels(&bmp, 64).expect("decodes");
        assert_eq!((i.w, i.h), (4, 2));
        assert!(pixels(b"not a picture", 64).is_none());
    }
}
