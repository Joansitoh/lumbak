//! The two looks side by side over whatever is on a monitor (the main one): glass on the left, liquid on the
//! right. After 2 seconds one of each grows into a panel, and 2 seconds later is a pill again.
//! It takes no clicks and leaves by itself.
//!
//!   cargo run -p lumbak-compose --example looks -- [--quit-after <seconds>] [--only glass|liquid]
//!                                                  [--still] [--flip] [--screen <n>]
//!                                                  [--up <px over the bottom edge>] [--text]
//!
//!   ... --backdrop [--moves] [--quit-after <seconds>]
//!
//! `--backdrop`: instead, a window of stripes and text to put behind (start it first), which `--moves`
//! or not. It never takes the keyboard.
//! `--still`: nothing grows, to measure at rest. `--flip`: each second every glass changes its look.
//! `--light <x>,<y>`: as if the pointer were there, from the middle and up from their foot.
//! `--sweeps`: as if it went over them from side to side.
//! `--text`: with something written on each, to see if it can be read.
use lumbak_compose::{Engine, Glass, Look, Painter, Result, Screen, Shape, Surface, Text};
use windows::UI::Color;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

unsafe extern "system" fn input(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, msg, w, l) }
}

/// Slanted stripes of many colours with text over them, `shift` px along.
unsafe fn stripes(h: HWND, shift: i32) {
    unsafe {
        let mut r = RECT::default();
        _ = GetClientRect(h, &mut r);
        let screen = GetDC(Some(h));
        let dc = CreateCompatibleDC(Some(screen));
        let picture = CreateCompatibleBitmap(screen, r.right, r.bottom);
        let old = SelectObject(dc, picture.into());
        for i in -20..60 {
            let x = i * 48 + shift % 384;
            let colour = [0x3c5ae6, 0xf0f0f0, 0x50b43c, 0x28231e, 0xe6963c, 0x28c8f0, 0xb450a0, 0xfafafa][i.rem_euclid(8) as usize];
            let brush = CreateSolidBrush(COLORREF(colour));
            let was = SelectObject(dc, brush.into());
            let p = |x, y| windows::Win32::Foundation::POINT { x, y };
            _ = Polygon(dc, &[p(x, 0), p(x + 48, 0), p(x + 48 - r.bottom / 2, r.bottom), p(x - r.bottom / 2, r.bottom)]);
            SelectObject(dc, was);
            _ = DeleteObject(brush.into());
        }
        SetBkMode(dc, TRANSPARENT);
        for y in (0..r.bottom).step_by(24) {
            let text: Vec<u16> = "The quick brown fox jumps over the lazy dog 0123456789  ".repeat(6).encode_utf16().collect();
            _ = TextOutW(dc, 8, y, &text);
        }
        _ = BitBlt(screen, 0, 0, r.right, r.bottom, Some(dc), 0, 0, SRCCOPY);
        SelectObject(dc, old);
        _ = DeleteObject(picture.into());
        _ = DeleteDC(dc);
        ReleaseDC(Some(h), screen);
    }
}

fn backdrop(up: f32, moves: bool, quit_after: f32) -> Result<()> {
    unsafe {
        let module = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(input), hInstance: module, lpszClassName: w!("looks-backdrop"), ..Default::default() });
        let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let back = CreateWindowExW(ex, w!("looks-backdrop"), w!("looks"), WS_POPUP, w / 2 - 660, h - up as i32 - 480, 1320, 520, None, None, Some(module), None)?;
        _ = ShowWindow(back, SW_SHOWNOACTIVATE);
        let step = SetTimer(None, 0, 16, None);
        let quit = SetTimer(None, 0, (quit_after * 1000.0) as u32, None);
        let (mut m, mut n) = (MSG::default(), 0);
        while GetMessageW(&mut m, None, 0, 0).as_bool() && !(m.message == WM_TIMER && m.wParam.0 == quit) {
            if m.message == WM_TIMER && m.wParam.0 == step {
                stripes(back, n);
                n += 2;
                if !moves && n > 10 {
                    _ = KillTimer(None, step);
                }
            }
            DispatchMessageW(&m);
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let has = |a: &str| args.iter().any(|b| b == a);
    let after = |a: &str| args.iter().position(|b| b == a).and_then(|i| args.get(i + 1));
    let quit_after = after("--quit-after").and_then(|s| s.parse().ok()).unwrap_or(6.0f32);
    let up = after("--up").and_then(|s| s.parse().ok()).unwrap_or(200.0f32);
    unsafe { _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    if has("--backdrop") {
        return backdrop(up, has("--moves"), quit_after);
    }

    let engine = Engine::new()?;
    let mut screens = Screen::all(&engine, Some(input))?;
    let screen = screens.remove(after("--screen").and_then(|s| s.parse().ok()).unwrap_or(0).min(screens.len() - 1));
    let px = |v: f32| (v * screen.scale).round();
    let (middle, foot) = ((screen.rect.right - screen.rect.left) as f32 / 2.0, (screen.rect.bottom - screen.rect.top) as f32 - px(up));
    let at = |x: f32, w: f32, h: f32, r: f32| Shape { x: (middle + px(x)).round(), y: foot - px(h), w: px(w), h: px(h), r: px(r) };

    // (The liquid look's edge is painted, too.)
    let painter = Painter::new(&engine)?;
    let (mut glasses, mut written) = (Vec::new(), Vec::new());
    for (look, side) in [(Look::Glass, -620.0), (Look::Liquid, 40.0)] {
        if after("--only").is_some_and(|o| (o == "liquid") != (look == Look::Liquid)) {
            continue;
        }
        for (x, w) in [(0.0, 360.0), (372.0, 120.0), (504.0, 76.0)] {
            let small = at(side + x, w, 40.0, 20.0);
            let glass = Glass::new(&engine, &screen, small, Color { A: 120, R: 22, G: 26, B: 34 })?;
            glass.look(&screen, look)?;
            if has("--text") {
                let page = Surface::new(&painter, px(w) as u32, px(420.0) as u32)?;
                page.paint(|dc| {
                    for (i, (size, weight, a)) in [(13.0, 600, 255), (13.0, 400, 255), (12.0, 400, 190)].into_iter().cycle().take(13).enumerate() {
                        let text = Text::new(&painter, px(size), weight, Color { A: a, R: 255, G: 255, B: 255 })?;
                        text.draw(dc, "21:08  Settings, sound and network", px(18.0), px(11.0 + 31.0 * i as f32), px(w - 36.0))?;
                    }
                    Ok(())
                })?;
                glass.hold(page.visual())?;
                written.push(page);
            }
            glasses.push((glass, look, small, (x == 0.0).then(|| at(side + x, w, 420.0, 26.0))));
        }
    }

    // (As if the pointer were there: from the middle, and up from the foot of the glasses.)
    if let Some((x, y)) = after("--light").and_then(|s| s.split_once(',')).and_then(|(x, y)| Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?))) {
        screen.light(Some((middle + px(x), foot - px(y))));
    }

    unsafe {
        let step = SetTimer(None, 0, if has("--flip") { 1000 } else { 2000 }, None);
        let quit = SetTimer(None, 0, (quit_after * 1000.0) as u32, None);
        let sweep = if has("--sweeps") { SetTimer(None, 0, 10, None) } else { usize::MAX };
        let (mut steps, mut swept) = (0, 0.0f32);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let timer = if m.message == WM_TIMER && m.hwnd.is_invalid() { m.wParam.0 } else { 0 };
            if timer == quit {
                break;
            }
            if timer == sweep {
                swept += 0.03;
                screen.light(Some((middle + px(330.0 + 290.0 * swept.sin()), foot - px(20.0))));
            }
            if timer == step {
                steps += 1;
                for (glass, look, small, big) in &mut glasses {
                    if has("--flip") {
                        *look = if *look == Look::Glass { Look::Liquid } else { Look::Glass };
                        glass.look(&screen, *look)?;
                    } else if let (false, Some(big)) = (has("--still"), &big) {
                        glass.go(if steps % 2 == 1 { *big } else { *small })?;
                    }
                }
                if has("--still") {
                    _ = KillTimer(None, step);
                }
            }
            DispatchMessageW(&m);
        }
    }
    Ok(())
}
