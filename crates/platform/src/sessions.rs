//! The sound of an app by itself (Windows' volume mixer has the same): how loud what a window plays is, and changing it.
//! The volume of the whole PC is `status`'s. Whose sound is whose is decided in `lumbak_core::sounds`.
//!
//! - **What blocks** is all on a thread of ours, which lives as long as the [`Follow`] that started it: from the
//!   window previews opening to their going. Between two changes it sleeps; Windows calls back.
//! - **At rest** (no `Follow`) nothing is open, nothing is registered and nobody is asked.
//! - An app that has gone quiet still counts, as in v1 and in Windows' mixer: its session stays until it lets go of
//!   the output. One that never played has none.
// ponytail: only the output that is the default when the previews open: an app sent to another one shows no
// volume. Every active output's sessions if that is missed.

use crate::{status, wins};
use lumbak_core::sounds::{self, Sound};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::S_OK;
use windows::Win32::Media::Audio::{
    AudioSessionDisconnectReason, AudioSessionState, AudioSessionStateExpired, IAudioSessionControl, IAudioSessionControl2, IAudioSessionEvents,
    IAudioSessionEvents_Impl, IAudioSessionManager2, IAudioSessionNotification, IAudioSessionNotification_Impl, ISimpleAudioVolume, eConsole, eRender,
};
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::core::{BOOL, GUID, Interface, PCWSTR, Ref, Result, implement};

/// The windows that have a sound, each with it.
pub type Sounds = Vec<(isize, Sound)>;

/// What the thread is told.
enum Say {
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
}

impl Follow {
    /// Of those windows. `tell` runs on a thread of ours when there is something new to [`take`](Self::take), the first
    /// time also when none has a sound, and must only post a message. Returns at once.
    pub fn new(windows: Vec<isize>, tell: fn()) -> Self {
        let ((to, from), heard) = (channel(), Arc::<Mutex<_>>::default());
        let (callbacks, there) = (to.clone(), heard.clone());
        std::thread::spawn(move || run(&windows, callbacks, from, &there, tell));
        Follow { to, heard }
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

fn run(windows: &[isize], to: Sender<Say>, from: Receiver<Say>, heard: &Mutex<Option<(Sounds, Duration)>>, tell: fn()) {
    let events: (IAudioSessionEvents, IAudioSessionNotification) = (OnSession(to.clone()).into(), OnCreated(to).into());
    let mut open = None;
    let (mut others, mut told, mut took) = (true, None, Duration::ZERO);
    loop {
        if others {
            let started = Instant::now();
            drop(open.take()); // it stops hearing of the old ones first
            open = Open::new(windows, &events).ok();
            took = started.elapsed();
        }
        let now = open.as_ref().map(|open| open.sounds(windows)).unwrap_or_default();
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

/// One of Windows' sessions, and the windows it is the sound of.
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
    fn new(windows: &[isize], events: &'a (IAudioSessionEvents, IAudioSessionNotification)) -> Result<Self> {
        unsafe {
            let manager: IAudioSessionManager2 = status::enumerator()?.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
            manager.RegisterSessionNotification(&events.1)?;
            let mut open = Open { manager, sessions: Vec::new(), events };
            let processes = wins::processes();
            let roots: Vec<(isize, u32)> = windows.iter().map(|w| (*w, sounds::root(&processes, wins::process_in(*w)))).collect();
            let list = open.manager.GetSessionEnumerator()?;
            for i in 0..list.GetCount()? {
                // One that goes while it is read is left out.
                let Ok(control) = list.GetSession(i).and_then(|c| c.cast::<IAudioSessionControl2>()) else { continue };
                if control.GetState().is_ok_and(|s| s == AudioSessionStateExpired) || control.IsSystemSoundsSession() == S_OK {
                    continue;
                }
                let Ok(process) = control.GetProcessId() else { continue };
                let root = sounds::root(&processes, process);
                let of: Vec<isize> = roots.iter().filter(|(_, r)| *r == root && root != 0).map(|(w, _)| *w).collect();
                if of.is_empty() {
                    continue;
                }
                let volume = control.cast()?;
                control.RegisterAudioSessionNotification(&events.0)?;
                open.sessions.push(Session { of, control, volume });
            }
            Ok(open)
        }
    }

    fn of(&self, window: isize) -> impl Iterator<Item = &ISimpleAudioVolume> {
        self.sessions.iter().filter(move |s| s.of.contains(&window)).map(|s| &s.volume)
    }

    fn sounds(&self, windows: &[isize]) -> Sounds {
        let read = |v: &ISimpleAudioVolume| unsafe { Some(Sound { level: v.GetMasterVolume().ok()?, muted: v.GetMute().ok()?.as_bool() }) };
        windows.iter().filter_map(|w| Some((*w, sounds::together(self.of(*w).filter_map(read))?))).collect()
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
struct OnCreated(Sender<Say>);
impl IAudioSessionNotification_Impl for OnCreated_Impl {
    fn OnSessionCreated(&self, _: Ref<'_, IAudioSessionControl>) -> Result<()> {
        _ = self.0.send(Say::Others);
        Ok(())
    }
}

#[implement(IAudioSessionEvents)]
struct OnSession(Sender<Say>);
impl IAudioSessionEvents_Impl for OnSession_Impl {
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> Result<()> {
        _ = self.0.send(Say::Moved);
        Ok(())
    }
    fn OnStateChanged(&self, state: AudioSessionState) -> Result<()> {
        if state == AudioSessionStateExpired {
            _ = self.0.send(Say::Others);
        }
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
