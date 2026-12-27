//! What painting looks like: a glass pill with a clock, a label that doesn't fit, a glyph and a picture on a
//! highlight, over the main monitor's bottom edge. It takes nothing over.
//!
//!   cargo run -p lumbak-compose --example paint -- [--quit-after <seconds>]
use lumbak_compose::{Engine, Glass, Painter, Result, Screen, Shape, Surface, Text, fill, picture};
use windows::UI::Color;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::WindowsAndMessaging::*;

unsafe extern "system" fn input(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, msg, w, l) }
}

/// A gradient of `n` x `n` px with round, transparent corners: premultiplied BGRA, as icons come.
fn test_picture(n: u32) -> Vec<u8> {
    let (half, r) = (n as f32 / 2.0, n as f32 / 4.0);
    let mut px = Vec::new();
    for y in 0..n {
        for x in 0..n {
            let out = |v: u32| ((v as f32 + 0.5 - half).abs() - (half - r)).max(0.0);
            let a = (r - out(x).hypot(out(y)) + 0.5).clamp(0.0, 1.0);
            let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
            px.extend([255.0 - 90.0 * v, 80.0 + 120.0 * v, 40.0 + 215.0 * u, 255.0].map(|c| (c * a) as u8));
        }
    }
    px
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let quit_after = args.iter().position(|a| a == "--quit-after").and_then(|i| args.get(i + 1)?.parse::<f32>().ok());
    unsafe { _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

    let engine = Engine::new()?;
    let screen = Screen::all(&engine, Some(input))?.remove(0);
    let painter = Painter::new(&engine)?;
    let s = screen.scale;
    let px = |v: f32| (v * s).round();
    let (width, height) = ((screen.rect.right - screen.rect.left) as f32, (screen.rect.bottom - screen.rect.top) as f32);
    let pill = Shape { x: ((width - px(360.0)) / 2.0).round(), y: height - px(200.0) - px(48.0), w: px(360.0), h: px(48.0), r: px(24.0) };
    let glass = Glass::new(&engine, &screen, pill, Color { A: 120, R: 22, G: 26, B: 34 })?;

    let white = Color { A: 255, R: 255, G: 255, B: 255 };
    // Each its own surface: a clock that changes repaints only the clock.
    let clock = Text::new(&painter, px(14.0), 600, white)?;
    let (w, h) = clock.measure("21:08")?;
    let time = Surface::new(&painter, w as u32, h as u32)?;
    time.paint(|dc| clock.draw(dc, "21:08", 0.0, 0.0, f32::MAX))?;
    time.place(px(20.0), (pill.h - h) / 2.0)?;
    glass.hold(time.visual())?;

    let label = Text::new(&painter, px(12.0), 400, white)?;
    let title = "Quarterly figures, the good version (2).xlsx";
    let (_, h) = label.measure(title)?;
    let room = px(150.0);
    let name = Surface::new(&painter, room as u32, h as u32)?;
    name.paint(|dc| label.draw(dc, title, 0.0, 0.0, room))?;
    name.place(px(76.0), (pill.h - h) / 2.0)?;
    glass.hold(name.visual())?;

    let glyph = Text::glyphs(&painter, px(16.0), white)?;
    let (w, h) = glyph.measure("\u{E767}")?;
    let sound = Surface::new(&painter, w as u32, h as u32)?;
    sound.paint(|dc| glyph.draw(dc, "\u{E767}", 0.0, 0.0, f32::MAX))?;
    sound.place(px(244.0), (pill.h - h) / 2.0)?;
    glass.hold(sound.visual())?;

    // The picture is made at 64 px and shown at 32, as an icon would be.
    let (cell, icon) = (px(40.0), px(32.0));
    let app = Surface::new(&painter, cell as u32, cell as u32)?;
    app.paint(|dc| {
        fill(dc, Shape { x: 0.0, y: 0.0, w: cell, h: cell, r: px(8.0) }, Color { A: 40, ..white })?;
        picture(dc, &test_picture(64), (64, 64), ((cell - icon) / 2.0, (cell - icon) / 2.0), (icon, icon))
    })?;
    app.place(px(296.0), (pill.h - cell) / 2.0)?;
    glass.hold(app.visual())?;

    unsafe {
        if let Some(s) = quit_after {
            SetTimer(None, 0, (s * 1000.0) as u32, None);
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_TIMER && m.hwnd.is_invalid() {
                break;
            }
            DispatchMessageW(&m);
        }
    }
    Ok(())
}
