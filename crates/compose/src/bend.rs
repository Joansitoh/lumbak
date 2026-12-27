//! An experiment: liquid glass by the compositor alone. Live pictures of the windows behind, blurred once, and seen
//! through rings one inside the other, each of them shrinking what is behind a bit differently.
use crate::effect;
use crate::thumbs::Print;
use crate::{Engine, Screen, Shape};
use windows::UI::Composition::*;
use windows::Win32::Foundation::HWND;
use windows::core::{Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

pub const RINGS: usize = 16;

/// How far in is looked, `e` px in from the rim.
fn reach(e: f32, wide: f32, most: f32) -> f32 {
    let t = (1.0 - e / wide).clamp(0.0, 1.0);
    most * (1.0 - (1.0 - t * t).sqrt())
}

/// `source` (w x h px, of no window) through glasses in `at`, all in px of it. What it gives goes on the screen.
pub fn bend(comp: &Compositor, source: &ContainerVisual, size: Vector2, at: &[Shape], blur: f32) -> Result<ContainerVisual> {
    _ = size;
    let surface = |v: &Visual, at: Vector2, size: Vector2| -> Result<CompositionVisualSurface> {
        let s = comp.CreateVisualSurface()?;
        s.SetSourceVisual(v)?;
        s.SetSourceOffset(at)?;
        s.SetSourceSize(size)?;
        Ok(s)
    };
    let plain = |s: &CompositionVisualSurface| -> Result<CompositionSurfaceBrush> {
        let b = comp.CreateSurfaceBrushWithSurface(s)?;
        b.SetStretch(CompositionStretch::None)?;
        b.SetHorizontalAlignmentRatio(0.0)?;
        b.SetVerticalAlignmentRatio(0.0)?;
        Ok(b)
    };
    let all = comp.CreateContainerVisual()?;
    for a in at {
        // (Only what is behind this one and what its blur reaches: Windows draws it again for each ring.)
        let more = (blur * 3.0).ceil();
        let own = Vector2 { X: a.w + 2.0 * more, Y: a.h + 2.0 * more };
        let soft = comp.CreateSpriteVisual()?;
        soft.SetSize(own)?;
        soft.SetBrush(&effect::of(comp, &plain(&surface(&source.cast()?, Vector2 { X: a.x - more, Y: a.y - more }, own)?)?.cast()?, blur, 1.3)?)?;
        let blurred = surface(&soft.cast()?, Vector2 { X: more, Y: more }, Vector2 { X: a.w, Y: a.h })?;
        let var = |n: &str, d: f32| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let step = var("BEND_STEP", 1.0);
        let rings = (RINGS as f32 / step) as usize;
        let shown = plain(&blurred)?.cast()?;
        for k in 0..=rings {
            let e = k as f32 * step;
            let d = if k == rings { 0.0 } else { reach(e + step / 2.0, RINGS as f32, 24.0) };
            let half = Vector2 { X: a.w / 2.0, Y: a.h / 2.0 };
            let s = |half: f32| { let s = (half - e - d) / (half - e).max(1.0); if s.abs() < 0.05 { 0.05 } else { s } };
            let (sx, sy) = (s(half.X), s(half.Y));
            // (From a px of the source to one of the glass: the middle stays, the rest goes away from it.)
            let brush = effect::bent(comp, &shown, [1.0 / sx, 0.0, 0.0, 1.0 / sy, half.X - half.X / sx, half.Y - half.Y / sy])?;
            let ring = comp.CreateSpriteVisual()?;
            ring.SetSize(Vector2 { X: a.w, Y: a.h })?;
            ring.SetOffset(Vector3 { X: a.x, Y: a.y, Z: 0.0 })?;
            ring.SetBrush(&brush)?;
            let g = comp.CreateRoundedRectangleGeometry()?;
            g.SetOffset(Vector2 { X: e, Y: e })?;
            g.SetSize(Vector2 { X: a.w - 2.0 * e, Y: a.h - 2.0 * e })?;
            let r = (a.r - e).max(1.0);
            g.SetCornerRadius(Vector2 { X: r, Y: r })?;
            if var("BEND_RECT", 0.0) > 0.0 {
                let c = comp.CreateRectangleClipWithSides(e, e, a.w - e, a.h - e)?;
                let r = Vector2 { X: r, Y: r };
                c.SetTopLeftRadius(r)?;
                c.SetTopRightRadius(r)?;
                c.SetBottomLeftRadius(r)?;
                c.SetBottomRightRadius(r)?;
                ring.SetClip(&c)?;
            } else {
                ring.SetClip(&comp.CreateGeometricClipWithGeometry(&g)?)?;
            }
            all.Children()?.InsertAtTop(&ring)?;
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::*;
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    unsafe extern "system" fn nothing(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        unsafe { DefWindowProcW(h, m, w, l) }
    }

    fn paint(h: HWND, shift: i32) {
        unsafe {
            let dc = GetDC(Some(h));
            for i in 0..60 {
                let c = [0x3c5ae6, 0xf0f0f0, 0x50b43c, 0x28231e, 0xe6963c, 0x28c8f0, 0xb450a0, 0xfafafa][(i + shift).rem_euclid(8) as usize];
                let b = CreateSolidBrush(COLORREF(c));
                FillRect(dc, &RECT { left: i * 40, top: 0, right: i * 40 + 40, bottom: 400 }, b);
                _ = DeleteObject(b.into());
            }
            let b = CreateSolidBrush(COLORREF(0));
            for y in (0..400).step_by(30) { FillRect(dc, &RECT { left: 0, top: y, right: 2000, bottom: y + 4 }, b); }
            _ = DeleteObject(b.into());
            for y in (4..400).step_by(30) { let t: Vec<u16> = "The quick brown fox jumps over the lazy dog ".repeat(5).encode_utf16().collect(); _ = TextOutW(dc, 8, y + 4, &t); }
            ReleaseDC(Some(h), dc);
            _ = GdiFlush();
        }
    }

    /// `BEND_AT`=x,y: there on the desktop for 20 s, moving; else on no screen, as a picture.
    #[test]
    fn bends() -> Result<()> {
        let live = std::env::var("BEND_AT").ok().map(|s| { let (x, y) = s.split_once(',').unwrap(); (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()) });
        let engine = Engine::new()?;
        let (w, h) = (900, 400);
        let screen = Screen::unseen(&engine, w, h, 1.0)?;
        let (x, y) = live.unwrap_or((-30_000, -20_000));
        unsafe {
            let module = GetModuleHandleW(None)?;
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(nothing), hInstance: module.into(), lpszClassName: w!("bend-back"), ..Default::default() });
            let back = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("bend-back"), w!("bend"), WS_POPUP, x, y, w, h, None, None, Some(module.into()), None)?;
            _ = ShowWindow(back, SW_SHOWNOACTIVATE);
            paint(back, 0);
            let source = engine.comp.CreateContainerVisual()?;
            let size = Vector2 { X: w as f32, Y: h as f32 };
            source.SetSize(size)?;
            let print = Print::new(&engine.comp, screen.showing(), back, (w as f32, h as f32))?;
            source.Children()?.InsertAtTop(&print.holder)?;
            let blur = std::env::var("BEND_BLUR").ok().and_then(|b| b.parse().ok()).unwrap_or(4.0);
            let glasses = &[Shape { x: 40.0, y: 330.0, w: 360.0, h: 40.0, r: 20.0 }, Shape { x: 420.0, y: 330.0, w: 120.0, h: 40.0, r: 20.0 }, Shape { x: 560.0, y: 60.0, w: 300.0, h: 310.0, r: 26.0 }][..std::env::var("BEND_N").ok().and_then(|n| n.parse().ok()).unwrap_or(3)];
            let all = bend(&engine.comp, &source, size, glasses, blur)?;
            if live.is_none() {
                let under = Print::new(&engine.comp, screen.showing(), back, (w as f32, h as f32))?;
                screen.root().Children()?.InsertAtBottom(&under.holder)?;
                screen.root().Children()?.InsertAtTop(&all)?;
                let s = crate::shot(&screen, 700)?;
                s.keep("bend").unwrap();
                println!("{:?} {:?}", s.at(60, 350), s.at(500, 100));
                return Ok(());
            }
            drop(screen);
            let screen = Screen::at(&engine, RECT { left: x, top: y, right: x + w, bottom: y + h })?;
            let mode = std::env::var("BEND_MODE").unwrap_or_default();
            let mut kept = Vec::new();
            if mode == "blur" || mode == "liquid" {
                for &a in glasses {
                    let g = crate::Glass::new(&engine, &screen, a, windows::UI::Color { A: 40, R: 22, G: 26, B: 34 })?;
                    g.look(&screen, if mode == "blur" { crate::Look::Glass } else { crate::Look::Liquid })?;
                    kept.push(g);
                }
            } else if mode != "none" {
                let print = Print::new(&engine.comp, screen.showing(), back, (w as f32, h as f32))?;
                source.Children()?.RemoveAll()?;
                source.Children()?.InsertAtTop(&print.holder)?;
                std::mem::forget(print);
                screen.root().Children()?.InsertAtTop(&all)?;
            }
            _ = SetWindowPos(screen.showing(), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let (from, mut m, mut n) = (std::time::Instant::now(), MSG::default(), 0);
            let moves = std::env::var_os("BEND_STILL").is_none();
            while from.elapsed().as_secs() < std::env::var("BEND_FOR").ok().and_then(|s| s.parse().ok()).unwrap_or(8) {
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); }
                if moves { n += 1; paint(back, n / 10); }
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
        }
        Ok(())
    }
}
