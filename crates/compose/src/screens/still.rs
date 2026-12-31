//! A piece of what a [`Screen`] would show, over a full-screen app, as a picture in a window of its own.
//!
//! A game hands its frames straight to the monitor, until a window of the compositor's is over it: then Windows has to put both
//! together, and changes from one way to the other, and back, with the game held up for 17 to 25 ms each time (measured at 240 Hz;
//! a smaller window of the same kind is half of that, and blurring or not is all the same). Over a layered window, whose picture
//! Windows already has, it goes on as it was.
//!
//! So nothing on it moves by itself, and it lets the pointer through. The picture is the compositor's own, taken from the tree of
//! visuals of the window that isn't shown. All of it is done on a thread that lasts as long as the picture does.
use crate::shot::{Eye, Shot};
use crate::{Holds, Screen, Shape};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::time::{Duration, Instant};
use windows::UI::Color;
use windows::UI::Composition::ContainerVisual;
use windows::Win32::Foundation::{COLORREF, E_FAIL, HWND, LPARAM, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Result, w};
use windows_numerics::Vector2;

/// Around it, for its shadow: px at 100 %.
const AROUND: f32 = 40.0;
/// How long what has just been put there takes to be as it stays.
const SETTLES: Duration = Duration::from_millis(260);
/// It comes and goes in this, from so far under its place (px).
const FADES: Duration = Duration::from_millis(170);
const RISE: f32 = 14.0;

/// It goes when this is dropped. (One by default is of nothing: for tests, which have one compositor after another, and it outlives them.)
#[derive(Default)]
pub struct Still(Arc<Word>);

#[derive(Default)]
struct Word {
    over: AtomicBool,
    /// What it was a picture of shows in its place: it goes with no fading.
    covered: AtomicBool,
    /// Its thread, once that hears.
    thread: AtomicU32,
}

impl Still {
    /// The same thing shows there now by itself, or is about to.
    pub fn covered(self) {
        self.0.covered.store(true, SeqCst);
    }
}

impl Drop for Still {
    fn drop(&mut self) {
        self.0.over.store(true, SeqCst);
        // (If it doesn't hear yet, it will look before it waits.)
        match self.0.thread.load(SeqCst) {
            0 => {}
            thread => unsafe { _ = PostThreadMessageW(thread, WM_NULL, WPARAM(0), LPARAM(0)) },
        }
    }
}

impl Screen {
    /// What there is at `at` of this screen, shown or not, on `ground` where it can be seen through. In the place of the one there
    /// was `before`, which goes as this comes.
    pub fn still(&self, at: Shape, ground: Color, before: Option<Still>) -> Result<Still> {
        let (around, (wide, high)) = ((AROUND * self.scale).round(), self.size());
        let (x, y) = ((at.x - around).max(0.0).floor(), (at.y - around).max(0.0).floor());
        let (w, h) = ((at.x + at.w + around).min(wide).ceil() - x, (at.y + at.h + around).min(high).ceil() - y);
        if w < 1.0 || h < 1.0 {
            return Err(E_FAIL.into());
        }
        let comp = self.root().Compositor()?;
        let live = comp.CreateVisualSurface()?;
        live.SetSourceVisual(self.root())?;
        live.SetSourceOffset(Vector2 { X: x, Y: y })?;
        live.SetSourceSize(Vector2 { X: w, Y: h })?;
        let (all, sprite) = (comp.CreateContainerVisual()?, comp.CreateSpriteVisual()?);
        for size in [all.SetSize(Vector2 { X: w, Y: h }), sprite.SetSize(Vector2 { X: w, Y: h })] {
            size?;
        }
        sprite.SetBrush(&comp.CreateSurfaceBrushWithSurface(&live)?)?;
        all.hold(&sprite)?;
        let word = Arc::new(Word::default());
        let (its, shape, place) = (word.clone(), Shape { x: at.x - x, y: at.y - y, ..at }, POINT { x: self.rect.left + x as i32, y: self.rect.top + y as i32 });
        let rise = (RISE * self.scale) as i32;
        lumbak_core::aside::spawn(move || {
            if let Err(e) = lasts(&its, all, (w as i32, h as i32), shape, ground, (place, rise), before) {
                eprintln!("lumbak: a card over a full-screen app: {e}");
            }
        });
        Ok(Still(word))
    }
}

/// All its life.
fn lasts(word: &Word, all: ContainerVisual, (w, h): (i32, i32), shape: Shape, ground: Color, (place, rise): (POINT, i32), before: Option<Still>) -> Result<()> {
    let mut m = MSG::default();
    unsafe { _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE) }; // (from here on it can be told)
    word.thread.store(unsafe { GetCurrentThreadId() }, SeqCst);
    let shot = take(word, &all, w, h);
    drop(all); // (the compositor's: not to be kept by whoever has no more use for it)
    let Some(mut shot) = shot? else { return Ok(()) };
    on_ground(&mut shot, shape, ground);
    let window = Layered::of(&shot, place)?;
    fades(|part| window.seen(part, place, ((1.0 - part) * rise as f32) as i32))?;
    drop(before);
    while !word.over.load(SeqCst) && unsafe { GetMessageW(&mut m, None, 0, 0) }.as_bool() {
        unsafe { DispatchMessageW(&m) };
    }
    if word.covered.load(SeqCst) {
        // (Until the other is on the screen for sure.)
        std::thread::sleep(Duration::from_millis(60));
        return Ok(());
    }
    fades(|part| window.seen(1.0 - part, place, (part * rise as f32) as i32))
}

/// From 0 to 1, soon and then slower, at each frame of the monitor's or thereabouts.
fn fades(mut at: impl FnMut(f32) -> Result<()>) -> Result<()> {
    let from = Instant::now();
    loop {
        let part = (from.elapsed().as_secs_f32() / FADES.as_secs_f32()).min(1.0);
        at(1.0 - (1.0 - part).powi(3))?;
        if part >= 1.0 {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(8));
    }
}

/// How it is once all on it is in its place. None: it is over before.
fn take(word: &Word, all: &ContainerVisual, w: i32, h: i32) -> Result<Option<Shot>> {
    let eye = Eye::on(all, w, h)?;
    let (from, mut last) = (Instant::now(), None);
    while from.elapsed() < SETTLES || last.is_none() && from.elapsed() < 4 * SETTLES {
        std::thread::sleep(Duration::from_millis(20));
        if word.over.load(SeqCst) {
            return Ok(None);
        }
        while let Ok(frame) = eye.pool.TryGetNextFrame() {
            last = Some(frame);
        }
    }
    eye.read(last.as_ref().ok_or(E_FAIL)?, w, h).map(Some)
}

/// Nothing is seen through `shape`: under it is `ground`.
fn on_ground(shot: &mut Shot, shape: Shape, ground: Color) {
    let r = shape.r.min(shape.w / 2.0).min(shape.h / 2.0);
    for (n, px) in shot.px.iter_mut().enumerate() {
        let (x, y) = ((n as i32 % shot.w) as f32 + 0.5 - shape.x, (n as i32 / shot.w) as f32 + 0.5 - shape.y);
        let (x, y) = (x.min(shape.w - x), y.min(shape.h - y));
        let inside = if x < r && y < r { r - (r - x).hypot(r - y) } else { x.min(y) };
        let much = (inside + 0.5).clamp(0.0, 1.0) * (1.0 - f32::from(px[3]) / 255.0);
        for (has, more) in px.iter_mut().zip([ground.B, ground.G, ground.R, 255]) {
            *has = (f32::from(*has) + f32::from(more) * much).round().min(255.0) as u8;
        }
    }
}

struct Layered(HWND);

impl Layered {
    /// With that on it, and nothing seen yet.
    fn of(shot: &Shot, at: POINT) -> Result<Self> {
        unsafe {
            let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let window = Layered(CreateWindowExW(ex, w!("STATIC"), w!("lumbak"), WS_POPUP, at.x, at.y, shot.w, shot.h, None, None, None, None)?);
            let header = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: shot.w, biHeight: -shot.h, biPlanes: 1, biBitCount: 32, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let picture = CreateDIBSection(None, &BITMAPINFO { bmiHeader: header, ..Default::default() }, DIB_RGB_COLORS, &mut bits, None, 0)?;
            std::slice::from_raw_parts_mut(bits.cast::<[u8; 4]>(), shot.px.len()).copy_from_slice(&shot.px);
            let dc = CreateCompatibleDC(None);
            let was = SelectObject(dc, picture.into());
            let done = UpdateLayeredWindow(window.0, None, Some(&at), Some(&SIZE { cx: shot.w, cy: shot.h }), Some(dc), Some(&POINT::default()), COLORREF(0), Some(&blend(0.0)), ULW_ALPHA);
            SelectObject(dc, was);
            _ = DeleteDC(dc);
            _ = DeleteObject(picture.into());
            done?;
            _ = ShowWindow(window.0, SW_SHOWNOACTIVATE);
            Ok(window)
        }
    }

    fn seen(&self, part: f32, at: POINT, under: i32) -> Result<()> {
        let at = POINT { y: at.y + under, ..at };
        unsafe { UpdateLayeredWindow(self.0, None, Some(&at), None, None, None, COLORREF(0), Some(&blend(part)), ULW_ALPHA) }
    }
}

impl Drop for Layered {
    fn drop(&mut self) {
        unsafe { _ = DestroyWindow(self.0) };
    }
}

fn blend(part: f32) -> BLENDFUNCTION {
    BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (part * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_seen_through_the_card_and_its_shadow_stays() {
        let mut shot = Shot { w: 40, h: 40, px: vec![[0, 0, 0, 50]; 1600] };
        on_ground(&mut shot, Shape { x: 10.0, y: 10.0, w: 20.0, h: 20.0, r: 8.0 }, Color { A: 255, R: 30, G: 20, B: 10 });
        assert_eq!([shot.at(20, 20)[3], shot.at(2, 2)[3], shot.at(10, 10)[3]], [255, 50, 50], "in it, off it, and past its round corner");
        assert_eq!(shot.at(20, 20)[..3], [8, 16, 24]);
    }

    /// It is there, as big as what it is of, until it is let go.
    #[test]
    fn it_lasts_as_long_as_it_is_held() -> Result<()> {
        let engine = crate::Engine::new()?;
        _ = crate::Painter::new(&engine)?;
        let screen = Screen::unseen(&engine, 640, 420, 1.0)?;
        let at = Shape { x: 100.0, y: 200.0, w: 220.0, h: 80.0, r: 20.0 };
        let _glass = crate::Glass::flat(&engine, &screen, at, Color { A: 255, R: 200, G: 10, B: 10 }, None)?;
        let still = screen.still(at, Color { A: 255, ..Default::default() }, None)?;
        let word = still.0.clone();
        let there = |word: &Word| {
            let mut any = false;
            unsafe extern "system" fn each(h: HWND, to: LPARAM) -> windows::core::BOOL {
                unsafe { *(to.0 as *mut bool) |= IsWindowVisible(h).as_bool() };
                true.into()
            }
            unsafe { _ = EnumThreadWindows(word.thread.load(SeqCst), Some(each), LPARAM(&raw mut any as isize)) };
            any
        };
        let until = |on: bool| {
            let (from, mut m) = (Instant::now(), MSG::default());
            while there(&word) != on && from.elapsed() < Duration::from_secs(5) {
                unsafe {
                    while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&m);
                    }
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            there(&word) == on
        };
        assert!(until(true));
        drop(still);
        assert!(until(false));
        Ok(())
    }
}
