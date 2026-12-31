//! How strong each note of what is sounding is, for the pill's waves: Windows' own mix, listened to while somebody
//! looks at them. From v1's `media/levels.rs`.
//!
//! - **What is heard** is everything the default output plays, before its volume. Nothing is recorded or kept:
//!   512 samples at a time go through `lumbak_core::waves` and are gone.
//! - **At rest** (not [`listen`]ing) there is no thread and nothing open. Listening is one thread of ours that wakes
//!   fifteen times a second, and Windows' own for the sound.
//! - The endpoint's peak meter would be cheaper still, but it is one number: every bar would do the same.

use crate::status;
use lumbak_core::waves::{A_SECOND, Ear, Levels, still};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, IAudioCaptureClient, IAudioClient, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoTaskMemFree};
use windows::core::Result;

/// What is told at once: two steps. (Fewer wakes would show the sound later: at a tenth of a second the
/// bars start to miss the beat.)
pub const BEAT: Duration = Duration::from_millis(1000 / A_SECOND as u64 * STEPS as u64);
const STEPS: usize = 2;
/// From one step to the next.
pub const STEP: Duration = Duration::from_nanos(1_000_000_000 / A_SECOND as u64);
/// Silent for as many beats, it looks up less often: something may say it plays and not sound for hours.
const DROWSY: u32 = 30;
const NAP: Duration = Duration::from_millis(250);

/// Where the levels come from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Sound,
    /// A made-up beat, for trials: nothing of the PC's sound is touched.
    MadeUp,
}

/// What is wanted, and whether the thread is there.
static ASKED: Mutex<(Option<Source>, bool)> = Mutex::new((None, false));
/// The steps not yet taken.
static HEARD: Mutex<Vec<Levels>> = Mutex::new(Vec::new());
/// How many times `tell` was called, for a trial to count.
pub static BEATS: AtomicU32 = AtomicU32::new(0);

/// Listen to `source` from now on, or no more. `tell` runs on a thread of ours when there is something new to
/// [`take`] and must only post a message; in silence it isn't called. Returns at once.
pub fn listen(source: Option<Source>, tell: fn()) {
    let mut asked = ASKED.lock().unwrap();
    asked.0 = source;
    // (One that was told to stop a moment ago and hasn't yet goes on.)
    if source.is_some() && !std::mem::replace(&mut asked.1, true) {
        lumbak_core::aside::spawn(move || run(tell));
    }
}

/// The steps since the last time, oldest first: what the bars go through in the next [`BEAT`].
pub fn take() -> Vec<Levels> {
    std::mem::take(&mut HEARD.lock().unwrap())
}

fn wanted() -> Option<Source> {
    ASKED.lock().unwrap().0
}

fn run(tell: fn()) {
    loop {
        let source = {
            let mut asked = ASKED.lock().unwrap();
            let Some(source) = asked.0 else {
                asked.1 = false;
                return;
            };
            source
        };
        let ended = match source {
            Source::Sound => sound(tell),
            Source::MadeUp => {
                made_up(tell);
                Ok(())
            }
        };
        // No output, one a program keeps for itself, or one that changed its format.
        // ponytail: it tries again each second, only while something says it plays with the waves in sight.
        if ended.is_err() {
            std::thread::sleep(Duration::from_secs(1));
        }
    }
}

/// Says the steps of each beat, but once all is still only that, once.
struct Teller {
    tell: fn(),
    /// Beats without a sound.
    quiet: u32,
}

impl Teller {
    fn new(tell: fn()) -> Self {
        Teller { tell, quiet: 0 }
    }

    fn say(&mut self, steps: Vec<Levels>) {
        let nothing = steps.iter().all(still);
        self.quiet = if nothing { self.quiet + 1 } else { 0 };
        if self.quiet > 1 || steps.is_empty() {
            return;
        }
        *HEARD.lock().unwrap() = steps;
        BEATS.fetch_add(1, Relaxed);
        (self.tell)();
    }

    /// Until the next beat: `due` moves on by one, and after a late one starts from now.
    fn wait(&self, due: &mut Instant) {
        let now = Instant::now();
        *due = if self.quiet > DROWSY { now + NAP } else { (*due + BEAT).max(now) };
        std::thread::sleep(*due - now);
    }
}

/// Until it is wanted no more or the default output is another (Ok), or this one fails.
fn sound(tell: fn()) -> Result<()> {
    _ = status::watch_sound(); // who tells of another output
    let output = status::OUTPUT.load(Relaxed);
    unsafe {
        let device = status::enumerator()?.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let format = client.GetMixFormat()?;
        let (channels, bits, rate) = ((*format).nChannels as usize, (*format).wBitsPerSample, (*format).nSamplesPerSec);
        // Room for half a second, twice the longest wait.
        let ready = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 5_000_000, 0, format, None);
        CoTaskMemFree(Some(format as _));
        ready?;
        let capture: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        // ponytail: Windows mixes in 32-bit floats everywhere we know of; anything else reads as silence.
        let readable = bits == 32 && channels > 0;
        let (mut ear, mut teller, mut due) = (Ear::new(rate), Teller::new(tell), Instant::now());
        let mut listen = || -> Result<()> {
            while wanted() == Some(Source::Sound) && status::OUTPUT.load(Relaxed) == output {
                teller.wait(&mut due);
                let (mut steps, mut played) = (Vec::with_capacity(STEPS + 1), false);
                while capture.GetNextPacketSize()? > 0 {
                    let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                    capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                    played = true;
                    if readable && !data.is_null() && flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 {
                        let samples = std::slice::from_raw_parts(data as *const f32, frames as usize * channels);
                        steps.extend(samples.chunks_exact(channels).filter_map(|s| ear.hear(s.iter().sum::<f32>() / channels as f32)));
                    } else {
                        steps.extend((0..frames).filter_map(|_| ear.hear(0.0)));
                    }
                    capture.ReleaseBuffer(frames)?;
                }
                // With nobody playing Windows gives nothing at all.
                if !played {
                    steps.extend((0..STEPS).map(|_| ear.silence()));
                }
                // (After a nap there are more than a beat's: the last ones count.)
                steps.drain(..steps.len().saturating_sub(STEPS + 1));
                teller.say(steps);
            }
            Ok(())
        };
        let ended = listen();
        _ = client.Stop();
        ended
    }
}

/// A made-up song: a low beat twice a second, a chord that comes and goes, and a second of silence every eight.
fn made_up(tell: fn()) {
    const RATE: u32 = 48_000;
    let (mut ear, mut teller, mut due, mut n) = (Ear::new(RATE), Teller::new(tell), Instant::now(), 0u32);
    while wanted() == Some(Source::MadeUp) {
        teller.wait(&mut due);
        let mut steps = Vec::with_capacity(STEPS);
        while steps.len() < STEPS {
            let t = n as f32 / RATE as f32 % 8.0;
            n = n.wrapping_add(1);
            let note = |hz: f32| (std::f32::consts::TAU * hz * t).sin();
            let beat = note(70.0) * (-(t % 0.5) * 9.0).exp() * 0.7;
            let chord = (note(330.0) + note(415.0) + note(660.0)) * (0.5 + 0.5 * (t * 2.3).sin()) * 0.12;
            let hiss = (note(2600.0) + note(3700.0)) * (-((t + 0.25) % 0.5) * 14.0).exp() * 0.08;
            steps.extend(ear.hear(if t < 7.0 { beat + chord + hiss } else { 0.0 }));
        }
        teller.say(steps);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On and off quickly is one thread, which tells while it is wanted and is gone soon after.
    #[test]
    fn listens_only_while_asked() {
        static TOLD: AtomicU32 = AtomicU32::new(0);
        let told = || TOLD.load(Relaxed);
        let tell = || _ = TOLD.fetch_add(1, Relaxed);
        let running = || ASKED.lock().unwrap().1;
        listen(Some(Source::MadeUp), tell);
        listen(None, tell);
        listen(Some(Source::MadeUp), tell);
        std::thread::sleep(BEAT * 8);
        let beats = told();
        assert!((4..=9).contains(&beats), "{beats} in 8 beats: one thread");
        let steps = take();
        assert_eq!(steps.len(), STEPS);
        assert!(steps.iter().any(|s| !still(s)));
        listen(None, tell);
        std::thread::sleep(BEAT * 3);
        assert!(!running());
        let beats = told();
        std::thread::sleep(BEAT * 3);
        assert_eq!(told(), beats, "nothing after");
    }

    #[test]
    fn silence_is_said_once() {
        static TOLD: AtomicU32 = AtomicU32::new(0);
        let mut teller = Teller::new(|| _ = TOLD.fetch_add(1, Relaxed));
        let (loud, quiet) = (vec![[0.5; lumbak_core::waves::BARS]], vec![[0.0; lumbak_core::waves::BARS]]);
        for steps in [&loud, &quiet, &quiet, &quiet, &loud, &loud, &quiet] {
            teller.say(steps.clone());
        }
        assert_eq!(TOLD.load(Relaxed), 5);
    }
}
