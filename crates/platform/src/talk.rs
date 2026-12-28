//! The call going on: an app people talk with (`lumbak_core::talk`) that hears a microphone, how long it has, and muting its
//! microphone or its sound. It is Windows that mutes them, as its volume mixer does: the app isn't asked, nor does it know. But for
//! Discord, whose own two keys are pressed and read (`discord.rs`); while they can't be found, it is as any other.
//!
//! - **What blocks** is all on a thread of ours, which lives as long as the [`Follow`]: while the widget is on, or while an
//!   app is still to be given back what was muted of it. It sleeps until Windows calls back; only while a call may have ended
//!   does it wait for a time (`talk::GRACE`).
//! - **With no call** all that is registered is every microphone's list of sessions, and those of the apps of that list. The
//!   outputs are looked at only during a call.
//! - **At rest** (no `Follow`) nothing is open, nothing is registered and nobody is asked.
// ponytail: an app that hears the microphone out of a call (its settings' test of it, one that never lets go of it) counts as
// one, and one that lets go of it when muted from within has ended it after the grace. Windows says no more than this.

use crate::discord::Discord;
use crate::sessions::{OnCreated, OnSession, Say};
use crate::{status, tray, wins};
use lumbak_core::sounds::{self, Sound};
use lumbak_core::talk::{Calls, Owed, Says, What, mutes_itself, talks};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, AudioSessionStateExpired, DEVICE_STATE_ACTIVE, EDataFlow, IAudioSessionControl2, IAudioSessionEvents, IAudioSessionManager2, IAudioSessionNotification, IMMDevice,
    ISimpleAudioVolume, eCapture, eRender,
};
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::core::{Interface, Result};

/// The call that is told, as Windows has it.
#[derive(Clone, Debug, PartialEq)]
pub struct Now {
    /// The app's key, as `wins` and `icons` name apps.
    pub app: String,
    pub began: Instant,
    /// None: it has none open now.
    pub microphone: Option<Sound>,
    pub sound: Option<Sound>,
    /// It is the app's own mute, and nothing is owed of it.
    pub own: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    pub call: Option<Now>,
    /// What is muted by us and not given back yet, to be written down (`Owed::lines`).
    pub owed: Vec<String>,
    /// How many of the [`mute`](Follow::mute)s asked for are already in this.
    pub done: u32,
}

#[derive(Default)]
struct Shared {
    on: bool,
    /// Nobody sees a bar.
    unseen: bool,
    asked: Vec<(What, String, bool)>,
    heard: Heard,
}

/// The calls, for as long as this lives.
pub struct Follow {
    to: Sender<Say>,
    shared: Arc<Mutex<Shared>>,
    /// It says nothing: it closes when the thread is over.
    over: Receiver<()>,
}

/// The thread there is, for `status` to say that a device came or went.
static THERE: Mutex<Option<Sender<Say>>> = Mutex::new(None);

/// A sound device came or went. (Inside Windows' call: it only leaves word.)
pub(crate) fn again() {
    if let Some(to) = &*lock(&THERE) {
        _ = to.send(Say::Others);
    }
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Follow {
    /// `on`: calls are told; if not, it is only here to give back what is `owed` (as [`Heard::owed`]). `tell` runs on a
    /// thread of ours when there is something new to [`take`](Self::take), and must only post a message. Returns at once.
    pub fn new(on: bool, owed: &[String], tell: fn()) -> Self {
        let ((to, from), (ends, over)) = (channel(), channel::<()>());
        let shared = Arc::new(Mutex::new(Shared { on, heard: Heard { owed: owed.to_vec(), ..Heard::default() }, ..Shared::default() }));
        *lock(&THERE) = Some(to.clone());
        let (callbacks, there, owed) = (to.clone(), shared.clone(), Owed::from_lines(owed));
        std::thread::spawn(move || {
            run(callbacks, from, &there, owed, tell);
            drop(ends);
        });
        Follow { to, shared, over }
    }

    pub fn take(&self) -> Heard {
        lock(&self.shared).heard.clone()
    }

    /// Calls are told from now on, or not: then what was muted is given back.
    pub fn turn(&self, on: bool) {
        lock(&self.shared).on = on;
        _ = self.to.send(Say::Moved);
    }

    /// Discord's picture in the tray says something else.
    pub fn tray(&self) {
        _ = self.to.send(Say::Moved);
    }

    /// Whether somebody sees a bar: with nobody there, no app is asked how it is.
    pub fn seen(&self, seen: bool) {
        if std::mem::replace(&mut lock(&self.shared).unseen, !seen) == seen {
            _ = self.to.send(Say::Moved);
        }
    }

    /// Mute that of the app in a call, or let it be heard again. Returns at once; it has been written down before, unless the
    /// app mutes itself ([`Now::own`]).
    pub fn mute(&self, what: What, app: &str, muted: bool) {
        lock(&self.shared).asked.push((what, app.to_string(), muted));
        _ = self.to.send(Say::Moved);
    }

    /// Give everything back and end. What is still owed then, for its app lets nobody or Windows took too long.
    pub fn end(self) -> Vec<String> {
        _ = self.to.send(Say::End);
        _ = self.over.recv_timeout(Duration::from_secs(2));
        self.take().owed
    }
}

impl Drop for Follow {
    fn drop(&mut self) {
        *lock(&THERE) = None;
        _ = self.to.send(Say::End);
    }
}

fn run(to: Sender<Say>, from: Receiver<Say>, shared: &Mutex<Shared>, mut owed: Owed, tell: fn()) {
    let events: Events = (OnSession(to.clone()).into(), OnCreated(to.clone()).into());
    let mut discord: Option<Discord> = None;
    let (mut microphones, mut outputs): (Vec<Open>, Option<Vec<Open>>) = (Vec::new(), None);
    let (mut calls, mut others, mut ends, mut told, mut done) = (Calls::default(), true, false, false, 0);
    loop {
        if others {
            // (They stop hearing of the old ones first.)
            microphones.clear();
            microphones = open(eCapture, &events);
        }
        let (on, seen, asked) = {
            let mut shared = lock(shared);
            (shared.on && !ends, !shared.unseen, std::mem::take(&mut shared.asked))
        };
        if on {
            let mut hear = active(&microphones);
            // (Muted by itself it may let go of the microphone, and is still in the call as long as it plays.)
            hear.extend(discord.iter().filter(|d| d.is_muted(What::Microphone) == Some(true) && active(outputs.as_deref().unwrap_or_default()).contains(&d.app)).map(|d| d.app.clone()));
            // (Discord may keep it open with the call over: that it is, it says in the tray.)
            hear.retain(|app| {
                let over = mutes_itself(app) && tray::talks(|its| wins::same_key(its, app)) == Some(Says::Out);
                if over {
                    calls.over(app);
                }
                !over
            });
            calls.heard(&hear, Instant::now());
        } else {
            calls = Calls::default();
        }
        let wanted = calls.now().is_some() || owed.of(What::Sound);
        let fresh = others || wanted && outputs.is_none();
        if fresh || !wanted {
            drop(outputs.take());
            outputs = wanted.then(|| open(eRender, &events));
        }
        let of = |what| match what {
            What::Microphone => &microphones[..],
            What::Sound => outputs.as_deref().unwrap_or_default(),
        };
        // The keys of a Discord in a call. (One whose call ended is let go of last: that may wait for it.)
        let its = calls.now().map(|call| &call.app).filter(|app| mutes_itself(app));
        let gone = discord.take_if(|d| its != Some(&d.app));
        if let (Some(app), None) = (its, &discord) {
            discord = Discord::new(app, to.clone()).ok();
        }
        if let Some(discord) = &mut discord {
            discord.tray = tray::talks(|its| wins::same_key(its, &discord.app)).and_then(Says::muted);
            discord.look(seen);
        }
        // Another microphone or output of an app that is muted: that too.
        if fresh {
            owed.holds().iter().for_each(|(what, app)| _ = set(of(*what), app, true));
        }
        done += asked.len() as u32;
        for (n, (what, app, muted)) in asked.iter().enumerate() {
            // (Of several quick ones that waited, only the last counts.)
            if asked[n + 1..].iter().any(|(w, a, _)| w == what && a == app) {
                continue;
            }
            let (what, muted) = (*what, *muted);
            // (Of a call that ended meanwhile, nothing: nobody would give it back.)
            let own = discord.as_mut().filter(|d| wins::same_key(&d.app, app)).is_some_and(|d| d.turn(what, muted));
            if own {
                // (Muted by Windows before the keys were found, it stays so until this click: given back by itself, a
                // microphone that the user had muted would be heard.)
                owed.let_go(what, app);
            } else if !muted || calls.of(app) {
                owed.set(what, app, muted);
                set(of(what), app, muted);
            }
        }
        owed.end(|app| calls.of(app));
        for (what, app) in owed.due() {
            if set(of(what), &app, false) {
                owed.heard(what, &app);
            }
        }
        for (what, app) in owed.holds() {
            if sound(of(what), &app).is_some_and(|s| !s.muted) {
                owed.heard(what, &app);
            }
        }
        let call = calls.now().map(|call| {
            let held = |what| owed.holds().iter().any(|(w, app)| *w == what && wins::same_key(app, &call.app));
            let own = |what| discord.as_ref().and_then(|d| d.is_muted(what)).map(|muted| muted || held(what));
            let says = |what| match (sound(of(what), &call.app), own(what)) {
                (sound, Some(muted)) => Some(Sound { level: sound.map_or(1.0, |s| s.level), muted }),
                (sound, None) => sound,
            };
            Now { app: call.app.clone(), began: call.began, microphone: says(What::Microphone), sound: says(What::Sound), own: discord.as_ref().is_some_and(Discord::has_keys) }
        });
        let now = Heard { call, owed: owed.lines(), done };
        let news = std::mem::replace(&mut lock(shared).heard, now.clone()) != now;
        if ends {
            return;
        }
        if news || !std::mem::replace(&mut told, true) {
            tell();
        }
        drop(gone);
        let first = match calls.wait(Instant::now()).into_iter().chain(discord.as_ref().and_then(|d| d.wait(seen))).min() {
            Some(wait) => from.recv_timeout(wait + Duration::from_millis(5)),
            None => from.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        others = false;
        match first {
            Ok(first) => {
                for say in std::iter::once(first).chain(from.try_iter()) {
                    match say {
                        Say::Others => others = true,
                        Say::End => ends = true,
                        _ => {}
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => ends = true,
        }
    }
}

type Events = (IAudioSessionEvents, IAudioSessionNotification);

/// What an app people talk with hears or plays on a device.
struct Session {
    app: String,
    control: IAudioSessionControl2,
    volume: ISimpleAudioVolume,
}

/// A device, and what is registered with Windows of it.
struct Open<'a> {
    manager: IAudioSessionManager2,
    sessions: Vec<Session>,
    events: &'a Events,
}

/// All the active ones of that kind. (One that goes while it is read is left out.)
fn open(kind: EDataFlow, events: &Events) -> Vec<Open<'_>> {
    let all = || -> Result<Vec<Open>> {
        unsafe {
            let devices = status::enumerator()?.EnumAudioEndpoints(kind, DEVICE_STATE_ACTIVE)?;
            let processes = wins::processes();
            Ok((0..devices.GetCount()?).filter_map(|i| Open::new(&devices.Item(i).ok()?, &processes, events).ok()).collect())
        }
    };
    all().unwrap_or_default()
}

impl<'a> Open<'a> {
    fn new(device: &IMMDevice, processes: &[sounds::Process], events: &'a Events) -> Result<Self> {
        unsafe {
            let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
            manager.RegisterSessionNotification(&events.1)?;
            let mut open = Open { manager, sessions: Vec::new(), events };
            let list = open.manager.GetSessionEnumerator()?;
            for i in 0..list.GetCount()? {
                let Ok(control) = list.GetSession(i).and_then(|c| c.cast::<IAudioSessionControl2>()) else { continue };
                if control.GetState().is_ok_and(|s| s == AudioSessionStateExpired) {
                    continue;
                }
                let root = sounds::root(processes, control.GetProcessId().unwrap_or_default());
                let app = if root == 0 { continue } else { wins::key_of(processes, root) };
                if !talks(&app) {
                    continue;
                }
                let volume = control.cast()?;
                control.RegisterAudioSessionNotification(&events.0)?;
                open.sessions.push(Session { app, control, volume });
            }
            Ok(open)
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

/// The apps that hear a microphone right now.
fn active(devices: &[Open]) -> Vec<String> {
    let hears = |s: &&Session| unsafe { s.control.GetState() }.is_ok_and(|state| state == AudioSessionStateActive);
    devices.iter().flat_map(|d| &d.sessions).filter(hears).map(|s| s.app.clone()).collect()
}

fn of<'a>(devices: &'a [Open], app: &'a str) -> impl Iterator<Item = &'a ISimpleAudioVolume> {
    devices.iter().flat_map(|d| &d.sessions).filter(|s| wins::same_key(&s.app, app)).map(|s| &s.volume)
}

fn sound(devices: &[Open], app: &str) -> Option<Sound> {
    sounds::together(of(devices, app).filter_map(|v| unsafe { Some(Sound { level: v.GetMasterVolume().ok()?, muted: v.GetMute().ok()?.as_bool() }) }))
}

/// Whether there was one to do it to, and Windows did it to all of them.
fn set(devices: &[Open], app: &str, muted: bool) -> bool {
    let done: Vec<bool> = of(devices, app).map(|v| unsafe { v.SetMute(muted, std::ptr::null()) }.is_ok()).collect();
    !done.is_empty() && done.iter().all(|done| *done)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It answers, and it ends when let go, whatever goes on in this PC. Nothing is muted: nothing was asked for, and what is
    /// owed is of an app that isn't there, and stays so.
    #[test]
    fn answers_and_ends() {
        static TOLD: Mutex<Option<Sender<()>>> = Mutex::new(None);
        let (to, from) = channel();
        *lock(&TOLD) = Some(to);
        let owed = [r"microphone|C:\Made up\that is not there\Discord.exe".to_string()];
        let follow = Follow::new(false, &owed, || _ = lock(&TOLD).as_ref().map(|to| to.send(())));
        from.recv_timeout(Duration::from_secs(20)).expect("it told");
        let heard = follow.take();
        assert_eq!((heard.call, &heard.owed[..], heard.done), (None, &owed[..], 0));
        let there = Arc::downgrade(&follow.shared);
        assert_eq!(follow.end(), owed);
        // (Windows' audio service may take its time, and it is not waited for as it ends.)
        let long = std::time::Instant::now();
        while there.strong_count() > 0 && long.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(there.strong_count(), 0, "the thread is still there");
    }
}
