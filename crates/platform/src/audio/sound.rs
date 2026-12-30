//! A microphone that is heard and a voice that is played, a piece at a time, for a conversation with Lumbi. Both tell by an
//! event when there is something to do, so one thread waits for both. **Nothing of it is kept**: what is heard goes to who
//! asks for it, and dropping a [`Microphone`] closes it.
use crate::status;
use lumbak_core::lumbi::live::loud;
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
    AudioCategory_Communications, AudioClientProperties, IAudioCaptureClient, IAudioClient2, IAudioRenderClient, IMMDevice, WAVE_FORMAT_PCM, WAVEFORMATEX, eCapture, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoTaskMemFree};
use windows::Win32::System::Threading::CreateEventW;
use windows::core::{HSTRING, Owned, Result};

/// 100 ns each.
const MS: i64 = 10_000;

/// A device of Windows' in our format, whatever its own is: one channel of 16 bits. As a call's, so that Windows takes the echo
/// of one out of the other, where it can.
fn client(device: &IMMDevice, rate: u32, room_ms: i64) -> Result<(IAudioClient2, Owned<HANDLE>)> {
    unsafe {
        let client: IAudioClient2 = device.Activate(CLSCTX_ALL, None)?;
        let how = AudioClientProperties { cbSize: size_of::<AudioClientProperties>() as u32, eCategory: AudioCategory_Communications, ..Default::default() };
        _ = client.SetClientProperties(&how);
        let format = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 1, nSamplesPerSec: rate, nAvgBytesPerSec: rate * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
        let flags = AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, room_ms * MS, 0, &format, None)?;
        let ready = Owned::new(CreateEventW(None, false, false, None)?);
        client.SetEventHandle(*ready)?;
        Ok((client, ready))
    }
}

fn id(device: &IMMDevice) -> String {
    unsafe {
        let Ok(p) = device.GetId() else { return String::new() };
        let id = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0.cast()));
        id
    }
}

/// The one chosen, or (`true`) Windows' default one because that one isn't there.
fn device(chosen: &str) -> Result<(IMMDevice, bool)> {
    let all = status::enumerator()?;
    let default = || unsafe { all.GetDefaultAudioEndpoint(eCapture, eConsole) };
    if chosen.is_empty() { return Ok((default()?, false)) }
    // (One that was unplugged is still known, and can't be opened.)
    match unsafe { all.GetDevice(&HSTRING::from(chosen)).and_then(|d| d.GetState().map(|s| (d, s))) } {
        Ok((device, windows::Win32::Media::Audio::DEVICE_STATE_ACTIVE)) => Ok((device, false)),
        _ => Ok((default()?, true)),
    }
}

pub struct Microphone { client: IAudioClient2, from: IAudioCaptureClient, ready: Owned<HANDLE>, id: String, pub instead: bool }

impl Drop for Microphone {
    fn drop(&mut self) { _ = unsafe { self.client.Stop() }; }
}

impl Microphone {
    pub fn open(chosen: &str, rate: u32) -> Result<Self> {
        let (device, instead) = device(chosen)?;
        // (Half a second of room: whoever listens may be a moment late.)
        let (client, ready) = client(&device, rate, 500)?;
        let from = unsafe { client.GetService()? };
        unsafe { client.Start()? };
        Ok(Self { client, from, ready, id: id(&device), instead })
    }

    pub fn ready(&self) -> HANDLE { *self.ready }

    /// It isn't any more the one there would be now.
    pub fn another(&self, chosen: &str) -> bool { device(chosen).is_ok_and(|(d, _)| id(&d) != self.id) }

    /// All it has heard since the last time.
    pub fn hears(&self, to: &mut Vec<i16>) -> Result<()> {
        unsafe {
            while self.from.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                self.from.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                if data.is_null() || flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 { to.resize(to.len() + frames as usize, 0); }
                else { to.extend_from_slice(std::slice::from_raw_parts(data.cast::<i16>(), frames as usize)); }
                self.from.ReleaseBuffer(frames)?;
            }
            Ok(())
        }
    }
}

/// The most that waits to be played, in seconds: who answers for longer isn't heard to the end.
const WAITS: usize = 180;
/// How long after it was given to Windows a sound may still come back by the microphone.
const ECHO: Duration = Duration::from_millis(350);

/// What is to be played, with no device: how loud it is as it goes, and how much went.
pub struct Queue { rate: u32, waits: VecDeque<i16>, went: u64, loud: VecDeque<(Instant, f32)> }

impl Queue {
    pub fn new(rate: u32) -> Self { Self { rate, waits: VecDeque::new(), went: 0, loud: VecDeque::new() } }

    pub fn add(&mut self, samples: impl Iterator<Item = i16>) {
        let room = (self.rate as usize * WAITS).saturating_sub(self.waits.len());
        self.waits.extend(samples.take(room));
    }

    /// The next ones, up to so many.
    fn take(&mut self, most: usize, now: Instant) -> Vec<i16> {
        let next: Vec<i16> = self.waits.drain(..most.min(self.waits.len())).collect();
        if !next.is_empty() {
            self.went += next.len() as u64;
            self.loud.push_back((now, loud(&next)));
        }
        next
    }

    pub fn is_empty(&self) -> bool { self.waits.is_empty() }

    /// How loud what may be heard now is. None: nothing is.
    pub fn sounds(&mut self, now: Instant) -> Option<f32> {
        while self.loud.front().is_some_and(|(at, _)| now.duration_since(*at) > ECHO) { self.loud.pop_front(); }
        self.loud.iter().map(|l| l.1).reduce(f32::max).or((!self.waits.is_empty()).then_some(-20.0))
    }

    /// Nothing more of it. How much of it went, ms.
    fn hush(&mut self) -> u32 {
        self.waits.clear();
        self.anew()
    }

    /// What comes from here on is something else.
    pub fn anew(&mut self) -> u32 { (std::mem::take(&mut self.went) * 1000 / u64::from(self.rate)) as u32 }
}

struct Out { client: IAudioClient2, to: IAudioRenderClient, ready: Owned<HANDLE>, size: u32, on: bool }

/// (Its device is asked for with the first sound, and given back when it is dropped.)
pub struct Speaker { pub queue: Queue, out: Option<Out>, /// There is none, or it can't be used: what is said is only read.
    mute: bool }

impl Speaker {
    pub fn new(rate: u32) -> Self { Self { queue: Queue::new(rate), out: None, mute: false } }

    pub fn ready(&self) -> Option<HANDLE> { self.out.as_ref().filter(|o| o.on).map(|o| *o.ready) }

    pub fn rate(&self) -> u32 { self.queue.rate }

    /// The device it plays on may be another now.
    pub fn again(&mut self) { (self.out, self.mute) = (None, false); }

    /// What there is room for goes to Windows; and with nothing left it stops.
    pub fn plays(&mut self, now: Instant) {
        if self.out.is_none() && (self.mute || self.queue.is_empty()) {
            // (What nobody can hear isn't kept waiting.)
            if self.mute { self.queue.hush(); }
            return
        }
        if self.fills(now).is_err() { (self.out, self.mute) = (None, self.out.is_none()); }
    }

    fn fills(&mut self, now: Instant) -> Result<()> {
        let rate = self.queue.rate;
        if self.out.is_none() {
            let device = unsafe { status::enumerator()?.GetDefaultAudioEndpoint(eRender, eConsole)? };
            let (client, ready) = client(&device, rate, 80)?;
            let (to, size) = unsafe { (client.GetService()?, client.GetBufferSize()?) };
            self.out = Some(Out { client, to, ready, size, on: false });
        }
        let Some(out) = &mut self.out else { return Ok(()) };
        unsafe {
            let has = out.client.GetCurrentPadding()?;
            let next = self.queue.take(out.size.saturating_sub(has) as usize, now);
            if next.is_empty() {
                if has == 0 && std::mem::take(&mut out.on) { out.client.Stop()?; }
                return Ok(())
            }
            let room = out.to.GetBuffer(next.len() as u32)?;
            std::ptr::copy_nonoverlapping(next.as_ptr(), room.cast::<i16>(), next.len());
            out.to.ReleaseBuffer(next.len() as u32, 0)?;
            if !std::mem::replace(&mut out.on, true) { out.client.Start()?; }
        }
        Ok(())
    }

    /// It is quiet from this moment on. How much of it was heard, ms.
    pub fn hush(&mut self) -> u32 {
        let mut left = 0;
        if let Some(out) = &mut self.out {
            unsafe {
                left = out.client.GetCurrentPadding().unwrap_or(0);
                _ = out.client.Stop();
                _ = out.client.Reset();
            }
            out.on = false;
        }
        self.queue.hush().saturating_sub(left * 1000 / self.queue.rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It is known how loud what sounds is, also a moment after; how much went; and it has an end.
    #[test]
    fn what_is_to_be_played_is_counted() {
        let (mut q, now) = (Queue::new(1000), Instant::now());
        assert!(q.sounds(now).is_none());
        q.add([8000i16; 500].into_iter());
        assert!(q.sounds(now).is_some());
        assert_eq!(q.take(300, now).len(), 300);
        assert!(q.sounds(now).is_some_and(|l| (-13.0..-12.0).contains(&l)));
        assert_eq!((q.hush(), q.take(300, now).len()), (300, 0));
        assert!(q.sounds(now + ECHO / 2).is_some() && q.sounds(now + ECHO * 2).is_none());
        q.add(std::iter::repeat_n(1i16, 1000 * WAITS + 50));
        assert_eq!(q.waits.len(), 1000 * WAITS);
    }
}
