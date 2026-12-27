//! Live pictures of the front-most app windows in a glass, over the main monitor's bottom edge. After
//! 3 seconds the glass grows on its springs and the pictures with it. It only reads other windows.
//!
//!   cargo run -p lumbak-compose --example thumbs -- [--quit-after <seconds>] [--still] [--minimised]
//!
//! `--still`: it doesn't grow. `--minimised`: of minimised windows, to see what Windows has of them.
use lumbak_compose::{Engine, Glass, Painter, Result, Screen, Shape, Surface, Text, Thumb, fill};
use windows::UI::Color;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::BOOL;

unsafe extern "system" fn input(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, msg, w, l) }
}

/// Windows with a title that Alt+Tab would show, more or less, from the front.
fn windows(minimised: bool) -> Vec<isize> {
    unsafe extern "system" fn each(h: HWND, to: LPARAM) -> BOOL {
        unsafe {
            let mut cloaked = 0u32;
            _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
            let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
            let owned = GetWindow(h, GW_OWNER).is_ok();
            if IsWindowVisible(h).as_bool() && cloaked == 0 && !owned && !ex.contains(WS_EX_TOOLWINDOW) && !ex.contains(WS_EX_NOACTIVATE) && GetWindowTextLengthW(h) > 0 {
                (*(to.0 as *mut Vec<isize>)).push(h.0 as isize);
            }
        }
        true.into()
    }
    let mut all: Vec<isize> = Vec::new();
    unsafe { _ = EnumWindows(Some(each), LPARAM(&raw mut all as isize)) };
    all.retain(|h| unsafe { IsIconic(HWND(*h as _)) }.as_bool() == minimised);
    all
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let has = |a: &str| args.iter().any(|b| b == a);
    let quit_after = args.iter().position(|a| a == "--quit-after").and_then(|i| args.get(i + 1)?.parse::<f32>().ok());
    unsafe { _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

    let of = windows(has("--minimised"));
    let engine = Engine::new()?;
    let screen = Screen::all(&engine, Some(input))?.remove(0);
    let painter = Painter::new(&engine)?;
    let px = |v: f32| (v * screen.scale).round();
    let (width, height) = ((screen.rect.right - screen.rect.left) as f32, (screen.rect.bottom - screen.rect.top) as f32);

    // Up to three boxes of `w` x `h` side by side, and the glass around them.
    let n = of.len().clamp(1, 3) as f32;
    let pad = px(12.0);
    let panel = |w: f32, h: f32| {
        let (w, h) = (n * (px(w) + pad) + pad, px(h) + 2.0 * pad);
        Shape { x: ((width - w) / 2.0).round(), y: height - px(250.0) - h, w, h, r: px(16.0) }
    };
    let place = |i: usize, w: f32, h: f32| Shape { x: pad + i as f32 * (px(w) + pad), y: pad, w: px(w), h: px(h), r: px(8.0) };
    let (small, big) = ((220.0, 138.0), (400.0, 250.0));

    let glass = Glass::new(&engine, &screen, panel(small.0, small.1), Color { A: 120, R: 22, G: 26, B: 34 })?;
    let mut thumbs = Vec::new();
    for h in &of {
        if thumbs.len() == 3 {
            break;
        }
        match Thumb::new(&engine, &screen, *h, place(thumbs.len(), small.0, small.1)).and_then(|t| glass.hold(t.visual()).map(|_| t)) {
            Ok(t) => thumbs.push(t),
            Err(e) => eprintln!("no picture of {h:#x}: {e}"),
        }
    }
    eprintln!("{} pictures", thumbs.len());

    // Painted content over a live picture: a close button on the first.
    let white = Color { A: 255, R: 255, G: 255, B: 255 };
    let cross = Text::glyphs(&painter, px(10.0), white)?;
    let (w, h) = cross.measure("\u{E8BB}")?;
    let side = px(24.0);
    let close = Surface::new(&painter, side as u32, side as u32)?;
    close.paint(|dc| {
        fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 }, Color { A: 255, R: 196, G: 43, B: 28 })?;
        cross.draw(dc, "\u{E8BB}", (side - w) / 2.0, (side - h) / 2.0, f32::MAX)
    })?;
    close.place(pad + px(6.0), pad + px(6.0))?;
    glass.hold(close.visual())?;

    unsafe {
        let grow = if has("--still") { 0 } else { SetTimer(None, 0, 3000, None) };
        let quit = quit_after.map_or(0, |s| SetTimer(None, 0, (s * 1000.0) as u32, None));
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_TIMER && m.hwnd.is_invalid() && m.wParam.0 == quit {
                break;
            }
            if m.message == WM_TIMER && m.hwnd.is_invalid() && m.wParam.0 == grow {
                _ = KillTimer(None, grow);
                glass.go(panel(big.0, big.1))?;
                for (i, t) in thumbs.iter().enumerate() {
                    t.go(place(i, big.0, big.1))?;
                }
            }
            DispatchMessageW(&m);
        }
    }
    Ok(())
}
