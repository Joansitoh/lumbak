//! The sound of an app by itself (Windows' volume mixer has the same): how loud what a window plays is, and changing it.
//! The volume of the whole PC is `status`'s. Whose sound is whose is decided in `lumbak_core::sounds`.
//!
//! - **What blocks** is all on a thread of ours, which lives as long as the [`Follow`] that started it: from the
//!   window previews opening to their going, or while the volume mixer shows. Between two changes it sleeps; Windows calls back.
//! - **At rest** (no `Follow`) nothing is open, nothing is registered and nobody is asked.
//! - An app that has gone quiet still counts, as in v1 and in Windows' mixer: its session stays until it lets go of
//!   the output. One that never played has none.
// ponytail: only the output that is the default when the previews open (the mixer asks [`again`](Follow::again) when it is
// another): an app sent to another one shows no volume. Every active output's sessions if that is missed.

use crate::{icons, status, wins};
use lumbak_core::sounds::{self, Sound};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::S_OK;
use windows::Win32::Media::Audio::{
    AudioSessionDisconnectReason, AudioSessionState, AudioSessionStateExpired, IAudioSessionControl, IAudioSessionControl2, IAudioSessionEvents,
    IAudioSessionEvents_Impl, IAudioSessionManager2, IAudioSessionNotification, IAudioSessionNotification_Impl, ISimpleAudioVolume, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::core::{BOOL, GUID, Interface, PCWSTR, Ref, Result, implement};

/// The windows that have a sound, each with it; or, of all that sounds, the numbers of the apps.
pub type Sounds = Vec<(isize, Sound)>;

/// An app that has a sound.
pub struct App {
    /// Its key, as its windows' (`wins::app_key`). Empty: Windows' own sounds.
    pub app: String,
    pub name: String,
    pub icon: Option<icons::Icon>,
}

impl App {
    /// The apps of those keys, each with its icon at `px`. Blocks (files, the shell), on a thread of its own: the shell's
    /// objects want another kind than the sound's.
    pub fn read(keys: Vec<String>, px: u32) -> Vec<Arc<App>> {
        let read = move || {
            unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            let one = |app: String| match app.is_empty() {
                true => App { app, name: String::new(), icon: None },
                false => App { name: wins::name(&app, None), icon: icons::icon(&app, px), app },
            };
            keys.into_iter().map(|key| Arc::new(one(key))).collect()
        };
        std::thread::spawn(read).join().unwrap_or_default()
    }
}

/// Whose sounds are followed: some windows', or everybody's, with their icons so many px big. Of the second the apps heard so
/// far, each at its number for as long as the [`Follow`] lives.
enum Whose {
    Windows(Vec<isize>),
    All(u32, Arc<Mutex<Vec<Arc<App>>>>),
}

/// What the thread is told. (`talk`'s too: of those it has no use for `Set`.)
pub(crate) enum Say {
    /// A volume or a mute moved.
    Moved,
    /// A sound came or went.
    Others,
    /// That window's app is to be this loud, or muted or not.
    Set(isize, Option<f32>, Option<bool>),
    End,
}

/// The sound of some windows, for as long as this lives.
pub struct Follow {
    to: Sender<Say>,
    heard: Arc<Mutex<Option<(Sounds, Duration)>>>,
    apps: Arc<Mutex<Vec<Arc<App>>>>,
}

impl Follow {
    /// Of those windows. `tell` runs on a thread of ours when there is something new to [`take`](Self::take), the first
    /// time also when none has a sound, and must only post a message. Returns at once.
    pub fn new(windows: Vec<isize>, tell: fn()) -> Self {
        Self::of(Whose::Windows(windows), Arc::default(), tell)
    }

    /// Of every app that has one on the default output, with their icons at `px`, and Windows' own. In
    /// [`take`](Self::take) and [`set`](Self::set) an app goes by its place in [`apps`](Self::apps).
    pub fn all(px: u32, tell: fn()) -> Self {
        let apps = Arc::<Mutex<_>>::default();
        Self::of(Whose::All(px, apps.clone()), apps, tell)
    }

    fn of(whose: Whose, apps: Arc<Mutex<Vec<Arc<App>>>>, tell: fn()) -> Self {
        let ((to, from), heard) = (channel(), Arc::<Mutex<_>>::default());
        let (callbacks, there) = (to.clone(), heard.clone());
        lumbak_core::aside::spawn(move || run(&whose, callbacks, from, &there, tell));
        Follow { to, heard, apps }
    }

    /// The apps heard so far. One keeps its place when its sound has gone.
    pub fn apps(&self) -> Vec<Arc<App>> {
        self.apps.lock().unwrap().clone()
    }

    /// The default output is another: its sounds, from now on. Returns at once.
    pub fn again(&self) {
        _ = self.to.send(Say::Others);
    }

    /// The sounds as last heard, and how long the last look for them took. None: it is still looking.
    pub fn take(&self) -> Option<(Sounds, Duration)> {
        self.heard.lock().unwrap().clone()
    }

    /// All that the app of `window` plays is this loud from now on (0 to 1), or muted or not. Returns at once; of several
    /// in a row only the newest is done.
    pub fn set(&self, window: isize, level: Option<f32>, muted: Option<bool>) {
        _ = self.to.send(Say::Set(window, level, muted));
    }
}

impl Drop for Follow {
    fn drop(&mut self) {
        _ = self.to.send(Say::End);
    }
}

fn run(whose: &Whose, to: Sender<Say>, from: Receiver<Say>, heard: &Mutex<Option<(Sounds, Duration)>>, tell: fn()) {
    let events: (IAudioSessionEvents, IAudioSessionNotification) = (OnSession(to.clone()).into(), OnCreated(to).into());
    let mut open = None;
    let (mut others, mut told, mut took) = (true, None, Duration::ZERO);
    loop {
        if others {
            let started = Instant::now();
            drop(open.take()); // it stops hearing of the old ones first
            open = Open::new(whose, &events).ok();
            took = started.elapsed();
        }
        let now = open.as_ref().map(|open| open.sounds(whose)).unwrap_or_default();
        if told.as_ref() != Some(&now) {
            *heard.lock().unwrap() = Some((now.clone(), took));
            told = Some(now);
            tell();
        }
        let Ok(first) = from.recv() else { return };
        let mut asked: Vec<(isize, Option<f32>, Option<bool>)> = Vec::new();
        others = false;
        for say in std::iter::once(first).chain(from.try_iter()) {
            match say {
                Say::Moved => {}
                Say::Others => others = true,
                Say::Set(window, level, muted) => match asked.iter_mut().find(|a| a.0 == window) {
                    Some(a) => (a.1, a.2) = (level.or(a.1), muted.or(a.2)),
                    None => asked.push((window, level, muted)),
                },
                Say::End => return,
            }
        }
        for (window, level, muted) in asked {
            open.iter().for_each(|open| open.set(window, level, muted));
        }
    }
}

/// One of Windows' sessions, and the windows (or the app, by its number) it is the sound of.
struct Session {
    of: Vec<isize>,
    control: IAudioSessionControl2,
    volume: ISimpleAudioVolume,
}

/// What is registered with Windows while the sounds are followed.
struct Open<'a> {
    manager: IAudioSessionManager2,
    sessions: Vec<Session>,
    events: &'a (IAudioSessionEvents, IAudioSessionNotification),
}

impl<'a> Open<'a> {
    fn new(whose: &Whose, events: &'a (IAudioSessionEvents, IAudioSessionNotification)) -> Result<Self> {
        unsafe {
            let manager: IAudioSessionManager2 = status::enumerator()?.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
            manager.RegisterSessionNotification(&events.1)?;
            let mut open = Open { manager, sessions: Vec::new(), events };
            let processes = wins::processes();
            let roots: Vec<(isize, u32)> = match whose {
                Whose::Windows(windows) => windows.iter().map(|w| (*w, sounds::root(&processes, wins::process_in(*w)))).collect(),
                Whose::All(..) => Vec::new(),
            };
            // (Of all: the key of each session's app, in their order.)
            let mut keys = Vec::new();
            let list = open.manager.GetSessionEnumerator()?;
            for i in 0..list.GetCount()? {
                // One that goes while it is read is left out.
                let Ok(control) = list.GetSession(i).and_then(|c| c.cast::<IAudioSessionControl2>()) else { continue };
                let windows_own = control.IsSystemSoundsSession() == S_OK;
                if control.GetState().is_ok_and(|s| s == AudioSessionStateExpired) || windows_own && matches!(whose, Whose::Windows(_)) {
                    continue;
                }
                // (Windows' own is of no one process, and that is said as a failure.)
                let root = if windows_own { 0 } else { sounds::root(&processes, control.GetProcessId().unwrap_or_default()) };
                if root == 0 && !windows_own {
                    continue;
                }
                let of = match whose {
                    Whose::Windows(_) => roots.iter().filter(|(_, r)| *r == root).map(|(w, _)| *w).collect(),
                    Whose::All(..) => Vec::new(), // (known below)
                };
                if of.is_empty() && matches!(whose, Whose::Windows(_)) {
                    continue;
                }
                let volume = control.cast()?;
                control.RegisterAudioSessionNotification(&events.0)?;
                keys.push(if windows_own { String::new() } else { wins::key_of(&processes, root) });
                open.sessions.push(Session { of, control, volume });
            }
            if let Whose::All(px, known) = whose {
                let mut apps = known.lock().unwrap().clone();
                let new = sounds::news(&keys, |key| apps.iter().any(|app| wins::same_key(&app.app, key)));
                if !new.is_empty() {
                    apps.extend(App::read(new, *px));
                    *known.lock().unwrap() = apps.clone();
                }
                for (session, key) in open.sessions.iter_mut().zip(&keys) {
                    session.of.extend(apps.iter().position(|app| wins::same_key(&app.app, key)).map(|n| n as isize));
                }
            }
            Ok(open)
        }
    }

    fn of(&self, window: isize) -> impl Iterator<Item = &ISimpleAudioVolume> {
        self.sessions.iter().filter(move |s| s.of.contains(&window)).map(|s| &s.volume)
    }

    fn sounds(&self, whose: &Whose) -> Sounds {
        let all: Vec<isize>;
        let of = match whose {
            Whose::Windows(windows) => windows,
            Whose::All(_, apps) => {
                all = (0..apps.lock().unwrap().len() as isize).collect();
                &all
            }
        };
        let read = |v: &ISimpleAudioVolume| unsafe { Some(Sound { level: v.GetMasterVolume().ok()?, muted: v.GetMute().ok()?.as_bool() }) };
        of.iter().filter_map(|w| Some((*w, sounds::together(self.of(*w).filter_map(read))?))).collect()
    }

    fn set(&self, window: isize, level: Option<f32>, muted: Option<bool>) {
        for volume in self.of(window) {
            unsafe {
                if let Some(level) = level {
                    _ = volume.SetMasterVolume(level.clamp(0.0, 1.0), std::ptr::null());
                }
                if let Some(muted) = muted {
                    _ = volume.SetMute(muted, std::ptr::null());
                }
            }
        }
    }
}

impl Drop for Open<'_> {
    fn drop(&mut self) {
        // (Documented: before the last hold on them is let go, and never from inside a call of theirs.)
        unsafe {
            for s in &self.sessions {
                _ = s.control.UnregisterAudioSessionNotification(&self.events.0);
            }
            _ = self.manager.UnregisterSessionNotification(&self.events.1);
        }
    }
}

/// An app that had no sound has one now.
#[implement(IAudioSessionNotification)]
pub(crate) struct OnCreated(pub Sender<Say>);
impl IAudioSessionNotification_Impl for OnCreated_Impl {
    fn OnSessionCreated(&self, _: Ref<'_, IAudioSessionControl>) -> Result<()> {
        _ = self.0.send(Say::Others);
        Ok(())
    }
}

#[implement(IAudioSessionEvents)]
pub(crate) struct OnSession(pub Sender<Say>);
impl IAudioSessionEvents_Impl for OnSession_Impl {
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> Result<()> {
        _ = self.0.send(Say::Moved);
        Ok(())
    }
    fn OnStateChanged(&self, state: AudioSessionState) -> Result<()> {
        // (That it began or stopped is only `talk`'s to know: for the rest it is one look more, at what is the same.)
        _ = self.0.send(if state == AudioSessionStateExpired { Say::Others } else { Say::Moved });
        Ok(())
    }
    fn OnSessionDisconnected(&self, _: AudioSessionDisconnectReason) -> Result<()> {
        _ = self.0.send(Say::Others);
        Ok(())
    }
    fn OnDisplayNameChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnIconPathChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnChannelVolumeChanged(&self, _: u32, _: *const f32, _: u32, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnGroupingParamChanged(&self, _: *const GUID, _: *const GUID) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    /// Of everybody: whatever sounds on this PC (nothing, on one with no output), each has an app. Only read, never set nor said.
    #[test]
    fn everybodys_sounds_are_of_the_apps_it_tells() {
        let (to, from) = channel::<()>();
        static TOLD: Mutex<Option<Sender<()>>> = Mutex::new(None);
        *TOLD.lock().unwrap() = Some(to);
        let follow = Follow::all(16, || _ = TOLD.lock().unwrap().as_ref().map(|to| to.send(())));
        from.recv_timeout(Duration::from_secs(20)).expect("it told");
        let ((sounds, _), apps) = (follow.take().expect("it told"), follow.apps());
        assert!(sounds.iter().all(|(id, _)| apps.get(*id as usize).is_some_and(|app| app.app.is_empty() || !app.name.is_empty())));
        assert!(apps.iter().enumerate().all(|(n, app)| apps[..n].iter().all(|other| !wins::same_key(&other.app, &app.app))), "each app once");
    }

    /// Of a window that isn't there: it answers, that there is no sound, and ends when let go. Only read, never set.
    /// (The first look in a process loads Windows' audio library: the later ones say what previews opening cost.)
    #[test]
    fn answers_and_ends() {
        static TOLD: AtomicU32 = AtomicU32::new(0);
        for n in 1..=4 {
            let follow = Follow::new(vec![1], || _ = TOLD.fetch_add(1, Relaxed));
            let until = Instant::now() + Duration::from_secs(10);
            while TOLD.load(Relaxed) < n && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(2));
            }
            let (sounds, took) = follow.take().expect("it told");
            eprintln!("looked for the sounds in {:.2} ms", took.as_secs_f64() * 1e3);
            assert_eq!((TOLD.load(Relaxed), sounds), (n, Vec::new()));
            let there = Arc::downgrade(&follow.heard);
            drop(follow);
            while there.strong_count() > 0 && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(2));
            }
            assert_eq!(there.strong_count(), 0, "the thread is still there");
        }
    }
}
