//! System audio levels for the media "waves" view: WASAPI loopback of the default output.
//! The capture thread starts on the first request and stops ~3 s after the last one.
use std::f32::consts::PI;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;

const N: usize = 2048;
struct Ring {
    buf: Vec<f32>,
    pos: usize,
    rate: u32,
}
static RING: Mutex<Ring> = Mutex::new(Ring { buf: Vec::new(), pos: 0, rate: 48000 });
static RUNNING: AtomicBool = AtomicBool::new(false);
static LAST_ASK: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}
fn wanted() -> bool {
    now_ms().saturating_sub(LAST_ASK.load(Relaxed)) < 3000
}

/// Captures until nobody asks or the default output device changes (then the caller reopens).
fn capture() -> windows::core::Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let id = dev.GetId()?.to_string()?;
        let client: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
        let fmt = client.GetMixFormat()?;
        let (ch, bits, rate) = ((*fmt).nChannels as usize, (*fmt).wBitsPerSample, (*fmt).nSamplesPerSec);
        let init = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, fmt, None);
        CoTaskMemFree(Some(fmt as _));
        init?;
        let cap: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        {
            let mut r = RING.lock().unwrap();
            *r = Ring { buf: vec![0.; N], pos: 0, rate };
        }
        let mut ticks = 0u32;
        while wanted() {
            std::thread::sleep(Duration::from_millis(15));
            ticks += 1;
            if ticks % 130 == 0 && en.GetDefaultAudioEndpoint(eRender, eConsole)?.GetId()?.to_string()? != id {
                return Ok(());
            }
            while cap.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                cap.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                // ponytail: shared-mode mix format is float32 in practice; anything else reads as silence.
                let ok = bits == 32 && flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 && !data.is_null();
                let s = if ok { std::slice::from_raw_parts(data as *const f32, frames as usize * ch) } else { &[] };
                let mut r = RING.lock().unwrap();
                for f in 0..frames as usize {
                    let v = if ok { s[f * ch..f * ch + ch].iter().sum::<f32>() / ch as f32 } else { 0. };
                    let p = r.pos;
                    r.buf[p] = v;
                    r.pos = (p + 1) % N;
                }
                drop(r);
                cap.ReleaseBuffer(frames)?;
            }
        }
        let _ = client.Stop();
        Ok(())
    }
}

fn run() {
    while wanted() {
        if capture().is_err() {
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    RING.lock().unwrap().buf.clear();
    RUNNING.store(false, Relaxed);
}

/// In-place radix-2 FFT (len must be a power of two).
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2. * PI / len as f32;
        for s in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (wi, wr) = (ang * k as f32).sin_cos();
                let (a, b) = (s + k, s + k + len / 2);
                let (xr, xi) = (re[b] * wr - im[b] * wi, re[b] * wi + im[b] * wr);
                re[b] = re[a] - xr;
                im[b] = im[a] - xi;
                re[a] += xr;
                im[a] += xi;
            }
        }
        len <<= 1;
    }
}

/// `bands` log-spaced levels (0–1) from 50 Hz to 14 kHz of the last N samples.
fn spectrum(samples: &[f32], rate: u32, bands: usize) -> Vec<f32> {
    let n = samples.len();
    let mut re: Vec<f32> =
        samples.iter().enumerate().map(|(i, v)| v * (0.5 - 0.5 * (2. * PI * i as f32 / (n - 1) as f32).cos())).collect();
    let mut im = vec![0.; n];
    fft(&mut re, &mut im);
    let bin = rate as f32 / n as f32;
    let (lo, hi) = (50f32, 14000f32.min(rate as f32 / 2.));
    let edge = |b: usize| lo * (hi / lo).powf(b as f32 / bands as f32);
    (0..bands)
        .map(|b| {
            let i0 = (edge(b) / bin) as usize;
            let i1 = ((edge(b + 1) / bin) as usize).max(i0 + 1).min(n / 2);
            let m = (i0..i1).map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt()).fold(0., f32::max);
            // Amplitude (Hann: peak ≈ A·n/4) in dB, tilted +3 dB/octave so highs aren't flat.
            let db = 20. * (m * 4. / n as f32 + 1e-9).log10() + 3. * (edge(b) / 1000.).log2();
            ((db + 55.) / 50.).clamp(0., 1.)
        })
        .collect()
}

#[tauri::command]
pub async fn media_levels(bands: usize) -> Vec<f32> {
    LAST_ASK.store(now_ms(), Relaxed);
    if !RUNNING.swap(true, Relaxed) {
        std::thread::spawn(run);
    }
    let bands = bands.clamp(1, 128);
    let (s, rate) = {
        let r = RING.lock().unwrap();
        if r.buf.len() != N {
            return vec![0.; bands];
        }
        ((0..N).map(|i| r.buf[(r.pos + i) % N]).collect::<Vec<_>>(), r.rate)
    };
    spectrum(&s, rate, bands)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sine_peaks_in_its_band() {
        let s: Vec<f32> = (0..N).map(|i| (2. * PI * 1000. * i as f32 / 48000.).sin() * 0.5).collect();
        let v = spectrum(&s, 48000, 32);
        let top = v.iter().enumerate().fold(0, |m, (i, x)| if *x > v[m] { i } else { m });
        // Band 17 spans ~998-1190 Hz.
        assert_eq!(top, 17, "{v:?}");
        assert!(v[17] > 0.8 && v[2] < 0.2);
        assert!(spectrum(&vec![0.; N], 48000, 8).iter().all(|x| *x == 0.));
    }
}
