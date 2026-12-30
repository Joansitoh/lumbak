//! What it costs the compositor to move glasses: a measure, by hand and with the PC quiet; and that at rest it is nothing.
//!
//!   cargo test -p lumbak-compose --lib what_moving_costs -- --ignored --nocapture
//!
//! On no window, by the frames there are of it to be taken; or, with PACE=window, on a small one of its own on the main monitor, which
//! takes no focus and no clicks, shows made-up stripes for some 8 s, and says how many of that monitor's frames are lost.
use crate::{Engine, Glass, Look, Screen, Shape};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::UI::Color;
use windows::Win32::Foundation::{E_FAIL, HMODULE, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
use windows::Win32::Graphics::Direct3D11::{D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice};
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::CreateDirect3D11DeviceFromDXGIDevice;
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW};
use windows::core::{Interface, Result};
use windows_numerics::Vector2;

/// When each frame was shown, in ms from any moment; and how long one lasts.
type Shown = (Vec<f64>, f64);

/// The compositor's own word on the frames of the fastest monitor there is, on another thread for as long as `on`.
fn frames(on: Arc<AtomicBool>) -> std::thread::JoinHandle<Shown> {
    std::thread::spawn(move || {
        let (mut last, mut shown, mut period) = (0, Vec::new(), f64::MAX);
        let mut target: Option<COMPOSITION_TARGET_ID> = None;
        while on.load(Relaxed) {
            std::thread::sleep(Duration::from_micros(900));
            let Ok(done) = (unsafe { DCompositionGetFrameId(COMPOSITION_FRAME_ID_COMPLETED) }) else { continue };
            for frame in (if last == 0 { done } else { last + 1 })..=done {
                let (mut stats, mut all, mut many) = (COMPOSITION_FRAME_STATS::default(), [COMPOSITION_TARGET_ID::default(); 8], 0);
                if unsafe { DCompositionGetStatistics(frame, &mut stats, 8, Some(all.as_mut_ptr()), Some(&mut many)) }.is_err() {
                    continue;
                }
                for of in &all[..many as usize] {
                    let Ok(s) = (unsafe { DCompositionGetTargetStatistics(frame, of) }) else { continue };
                    if s.vblankDuration == 0 {
                        continue;
                    }
                    let own = s.vblankDuration as f64 / 1e4;
                    if own < period - 0.05 {
                        (period, target) = (own, Some(*of));
                        shown.clear();
                    }
                    if target.as_ref() == Some(of) && s.presentTime > 0 {
                        shown.push(s.presentTime as f64 / 1e4);
                    }
                }
            }
            last = done;
        }
        (shown, period)
    })
}

/// The frames there are of what is on no window.
struct Taken {
    times: Arc<Mutex<Vec<f64>>>,
    _pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
}

impl Taken {
    fn of(screen: &Screen, w: i32, h: i32) -> Result<Self> {
        let mut device = None;
        unsafe { D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut device), None, None)? };
        let device: IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&device.ok_or(E_FAIL)?.cast::<IDXGIDevice>()?)? }.cast()?;
        screen.root().SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&device, DirectXPixelFormat::B8G8R8A8UIntNormalized, 3, SizeInt32 { Width: w, Height: h })?;
        let times = Arc::new(Mutex::new(Vec::new()));
        let to = times.clone();
        pool.FrameArrived(&TypedEventHandler::new(move |pool: windows::core::Ref<Direct3D11CaptureFramePool>, _| {
            while let Ok(frame) = pool.ok()?.TryGetNextFrame() {
                to.lock().unwrap().push(frame.SystemRelativeTime()?.Duration as f64 / 1e4);
                frame.Close()?;
            }
            Ok(())
        }))?;
        let session = pool.CreateCaptureSession(&GraphicsCaptureItem::CreateFromVisual(screen.root())?)?;
        // (Else it is 60 of them a second.)
        _ = session.SetMinUpdateInterval(windows::Foundation::TimeSpan { Duration: 10_000 });
        session.StartCapture()?;
        Ok(Taken { times, _pool: pool, session })
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        _ = self.session.Close();
    }
}

/// The cycles the compositor's process has taken since it started.
fn cycles() -> u64 {
    windows::core::link!("ntdll.dll" "system" fn NtQuerySystemInformation(class: u32, to: *mut u8, room: u32, had: *mut u32) -> i32);
    let (mut all, mut had) = (vec![0u64; 1 << 18], 0);
    unsafe { NtQuerySystemInformation(5, all.as_mut_ptr().cast(), (all.len() * 8) as u32, &mut had) };
    let (mut at, start) = (0usize, all.as_ptr().cast::<u8>());
    loop {
        unsafe {
            let one = start.add(at);
            let (long, name) = (one.add(0x38).cast::<u16>().read_unaligned() as usize / 2, one.add(0x40).cast::<*const u16>().read_unaligned());
            if !name.is_null() && String::from_utf16_lossy(std::slice::from_raw_parts(name, long)).eq_ignore_ascii_case("dwm.exe") {
                return one.add(0x18).cast::<u64>().read_unaligned();
            }
            match one.cast::<u32>().read_unaligned() {
                0 => return 0,
                next => at += next as usize,
            }
        }
    }
}

/// For so long, doing `job` each `every` ms.
fn pump(ms: u64, every: u64, mut job: impl FnMut(usize) -> Result<()>) -> Result<()> {
    let (from, mut n, mut m) = (Instant::now(), 0, MSG::default());
    while from.elapsed() < Duration::from_millis(ms) {
        if from.elapsed().as_millis() as u64 >= n as u64 * every {
            job(n)?;
            n += 1;
        }
        unsafe {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    Ok(())
}

const TINT: Color = Color { A: 120, R: 22, G: 26, B: 34 };

/// Still, liquid glass has the compositor draw nothing: not one frame.
#[test]
fn at_rest_nothing_is_drawn() -> Result<()> {
    let engine = Engine::new()?;
    _ = crate::Painter::new(&engine)?;
    let screen = Screen::unseen(&engine, 640, 420, 1.0)?;
    let glass = Glass::new(&engine, &screen, Shape { x: 200.0, y: 370.0, w: 220.0, h: 40.0, r: 20.0 }, TINT)?;
    glass.look(&screen, Look::Liquid)?;
    screen.lens(&engine.cloth)?.only(&crate::lens::tests::stripes(&engine.comp)?)?;
    let taken = Taken::of(&screen, 640, 420)?;
    glass.go(Shape { x: 60.0, y: 60.0, w: 500.0, h: 350.0, r: 26.0 })?;
    pump(2500, 5000, |_| Ok(()))?;
    let moved = std::mem::take(&mut *taken.times.lock().unwrap()).len();
    pump(1500, 5000, |_| Ok(()))?;
    let still = taken.times.lock().unwrap().len();
    assert!(moved > 5 && still == 0, "{moved} frames on its way, {still} at rest");
    Ok(())
}

#[test]
#[ignore = "a measure, by hand"]
fn what_moving_costs() -> Result<()> {
    const PANE: (f32, f32) = (380.0, 230.0);
    let engine = Engine::new()?;
    _ = crate::Painter::new(&engine)?;
    let (w, h) = (960, 290);
    let said = |name: &str, or: &str| std::env::var(name).unwrap_or(or.into());
    let window = said("PACE", "") == "window";
    let rounds: usize = said("ROUNDS", "1").parse().unwrap_or(1);
    let stripes = || crate::lens::tests::stripes(&engine.comp);
    // Five pills in a row, the third of which is the one that changes.
    let widths = [120.0, 90.0, 220.0, 100.0, 150.0];
    let row = |wide: f32, high: f32| {
        let all: f32 = widths.iter().sum::<f32>() - widths[2] + wide + 32.0;
        let mut x = ((w as f32 - all) / 2.0).round();
        std::array::from_fn::<Shape, 5, _>(|n| {
            let (own, high) = if n == 2 { (wide, high) } else { (widths[n], 40.0) };
            let at = Shape { x, y: h as f32 - 8.0 - high, w: own, h: high, r: if high > 40.0 { 26.0 } else { 20.0 } };
            x += own + 8.0;
            at
        })
    };
    let cases = [("slides", 220, [(widths[2] + 60.0, 40.0), (widths[2], 40.0)]), ("grows", 330, [PANE, (widths[2], 40.0)])];
    // What there is to compare takes turns: the PC is not as busy at each moment.
    let which = said("WHICH", "glass,liquid");
    let which: Vec<&str> = which.split(',').collect();
    let mut all: Vec<Vec<[f64; 4]>> = vec![Vec::new(); which.len() * cases.len()];
    for _ in 0..rounds {
        for (n, what) in which.iter().enumerate() {
            let screen = if window { Screen::small(&engine, RECT { left: 480, top: 60, right: 480 + w, bottom: 60 + h })? } else { Screen::unseen(&engine, w, h, 1.0)? };
            screen.under(&stripes()?)?;
            let look = if *what == "glass" { Look::Glass } else { Look::Liquid };
            let glasses = row(widths[2], 40.0).into_iter().map(|at| Glass::new(&engine, &screen, at, TINT)).collect::<Result<Vec<_>>>()?;
            glasses.iter().try_for_each(|glass| glass.look(&screen, look))?;
            if look == Look::Liquid {
                screen.lens(&engine.cloth)?.only(&stripes()?)?;
            }
            let taken = (!window).then(|| Taken::of(&screen, w, h)).transpose()?;
            pump(250, 1000, |_| Ok(()))?;
            for (c, (_, every, ways)) in cases.iter().enumerate() {
                if let Some(taken) = &taken {
                    taken.times.lock().unwrap().clear();
                }
                let on = Arc::new(AtomicBool::new(true));
                let (from, had, watch) = (Instant::now(), cycles(), frames(on.clone()));
                pump(4 * every, *every, |n| {
                    let (wide, high) = ways[n % 2];
                    glasses.iter().zip(row(wide, high)).try_for_each(|(glass, to)| glass.go(to))
                })?;
                let (took, spent) = (from.elapsed().as_secs_f64(), cycles() - had);
                on.store(false, Relaxed);
                let (mut shown, period) = watch.join().unwrap_or_default();
                if let Some(taken) = &taken {
                    shown = taken.times.lock().unwrap().clone();
                }
                let mut apart: Vec<f64> = shown.windows(2).map(|two| two[1] - two[0]).filter(|ms| *ms > 0.0).collect();
                apart.sort_by(f64::total_cmp);
                let at = |part: f64| apart.get(((apart.len() as f64 * part) as usize).min(apart.len().saturating_sub(1))).copied().unwrap_or(0.0);
                all[n * cases.len() + c].push([100.0 * shown.len() as f64 * period / (took * 1e3), at(0.5), at(0.95), spent as f64 / took / 1e6]);
            }
        }
    }
    for (n, what) in which.iter().enumerate() {
        for (c, (name, ..)) in cases.iter().enumerate() {
            let mid = |i: usize| {
                let mut of: Vec<f64> = all[n * cases.len() + c].iter().map(|one| one[i]).collect();
                of.sort_by(f64::total_cmp);
                of[of.len() / 2]
            };
            println!("{what:6} {name:6}: {:4.0} % of the frames; apart: median {:5.2} ms, 95 % {:5.2}; {:5.0} Mcycles/s", mid(0), mid(1), mid(2), mid(3));
        }
    }
    Ok(())
}
