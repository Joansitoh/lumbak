//! The colour picker: the pointer is a cross, a glass beside it has the px around it, big, with the one it is on marked and its colour written
//! under them; and a click takes that colour. Esc or the right button gives up, and so does half a minute.
//!
//! What takes the click is a window over all the screens that has nothing in it, so what is under it is seen and read as it is; and nothing under the
//! pointer gets that click. It is all on a thread of its own that ends with it: nothing of it is there otherwise.
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, BitBlt, CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
    DeleteDC, DeleteObject, DrawTextW, GdiFlush, GetDC, GetMonitorInfoW, HBITMAP, HDC, HGDIOBJ, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, ReleaseDC, SRCCOPY, SelectObject, SetBkMode, SetTextColor,
    TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{SetFocus, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_UP};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics, IDC_CROSS, KillTimer, LoadCursorW, MSG, PostMessageW, RegisterClassW, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_SHOWNA, SetCursorPos, SetForegroundWindow, SetTimer, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WM_APP, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Result, w};

/// Left for the loop by the window: the colour there is taken, and it is over.
const TAKEN: u32 = WM_APP;
const OVER: u32 = WM_APP + 1;
const PATIENCE: Duration = Duration::from_secs(30);
/// How often what is around the pointer is looked at, ms, and how long the glass takes to come and to go.
const EACH: u32 = 15;
const FADE: Duration = Duration::from_millis(120);

/// How many px it shows from side to side; and, px at 100 %: how big each is, what is around them, the line with the colour, how round
/// the glass is, and how far from the pointer.
const SHOWN: usize = 11;
const CELL: f32 = 12.0;
const AROUND: f32 = 8.0;
const LINE: f32 = 30.0;
const ROUND: f32 = 14.0;
const AWAY: f32 = 22.0;

type Rgb = [u8; 3];
/// The px around the pointer, a row after another.
type Px = [Rgb; SHOWN * SHOWN];

const GROUND: Rgb = [24, 26, 33];
const WHITE: Rgb = [255; 3];

/// `done` gets the colour picked, red, green and blue, or none if the user gave up. It runs on the thread of this, which
/// ends after it. False: one is being picked already.
pub fn pick(done: impl FnOnce(Option<Rgb>) + Send + 'static) -> bool {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Relaxed) {
        return false;
    }
    lumbak_core::aside::spawn(move || {
        let colour = wait().ok().flatten();
        BUSY.store(false, Relaxed);
        done(colour);
    });
    true
}

/// As it is written: #RRGGBB.
pub fn code([r, g, b]: Rgb) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// A window, gone with this.
struct Window(HWND);

impl Drop for Window {
    fn drop(&mut self) {
        unsafe { _ = DestroyWindow(self.0) };
    }
}

fn wait() -> Result<Option<Rgb>> {
    unsafe {
        let (of, class) = (GetModuleHandleW(None)?, w!("lumbak eyedrop"));
        // (It is there already the second time.)
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(on_window), hInstance: of.into(), hCursor: LoadCursorW(None, IDC_CROSS)?, lpszClassName: class, ..Default::default() });
        let all = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|what| GetSystemMetrics(what));
        let window = |ex, [x, y, w, h]: [i32; 4]| CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | ex, class, None, WS_POPUP, x, y, w, h, None, None, Some(of.into()), None).map(Window);
        let cover = window(WS_EX_NOREDIRECTIONBITMAP, all)?;
        let glass = window(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE, [0; 4])?;
        _ = ShowWindow(cover.0, SW_SHOWNA);
        // (For its keys: the click on the tile was ours, so Windows lets it.)
        _ = SetForegroundWindow(cover.0);
        _ = SetFocus(Some(cover.0));

        let (timer, began) = (SetTimer(None, 0, EACH, None), Instant::now());
        let (mut msg, mut taken, mut ends) = (MSG::default(), None, None::<Instant>);
        let (mut was, mut shown) = (None, false);
        // (0 is the end, and -1 an error.)
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            match msg.message {
                TAKEN if ends.is_none() => taken = around().map(|(_, px)| px[SHOWN * SHOWN / 2]),
                OVER => _ = ends.get_or_insert_with(Instant::now),
                WM_TIMER if msg.hwnd.is_invalid() => {
                    if began.elapsed() > PATIENCE {
                        ends.get_or_insert_with(Instant::now);
                    }
                    let gone = ends.map_or(0.0, |ends| ends.elapsed().as_secs_f32() / FADE.as_secs_f32());
                    if gone >= 1.0 {
                        break;
                    }
                    let seen = (began.elapsed().as_secs_f32() / FADE.as_secs_f32()).min(1.0 - gone);
                    // (On its way out it stays as it was.)
                    let now = if ends.is_none() { around().map(|(at, px)| (at, px, seen)) } else { was.map(|(at, px, _)| (at, px, seen)) };
                    if let Some((at, px, seen)) = now.filter(|_| now != was) {
                        put(glass.0, at, &px, seen)?;
                        if !std::mem::replace(&mut shown, true) {
                            _ = ShowWindow(glass.0, SW_SHOWNA);
                        }
                        was = now;
                    }
                }
                _ => _ = DispatchMessageW(&msg),
            }
        }
        _ = KillTimer(None, timer);
        Ok(taken)
    }
}

unsafe extern "system" fn on_window(window: HWND, what: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let say = |what| unsafe { _ = PostMessageW(None, what, WPARAM(0), LPARAM(0)) };
    match what {
        WM_LBUTTONDOWN => say(TAKEN),
        WM_LBUTTONUP | WM_RBUTTONUP => say(OVER),
        WM_KEYDOWN => {
            let by = |x: i32, y: i32| {
                let mut at = POINT::default();
                if unsafe { GetCursorPos(&mut at) }.is_ok() {
                    unsafe { _ = SetCursorPos(at.x + x, at.y + y) };
                }
            };
            match w.0 as u16 {
                key if key == VK_ESCAPE.0 => say(OVER),
                key if key == VK_RETURN.0 => {
                    say(TAKEN);
                    say(OVER);
                }
                key if key == VK_LEFT.0 => by(-1, 0),
                key if key == VK_RIGHT.0 => by(1, 0),
                key if key == VK_UP.0 => by(0, -1),
                key if key == VK_DOWN.0 => by(0, 1),
                _ => {}
            }
        }
        _ => return unsafe { DefWindowProcW(window, what, w, l) },
    }
    LRESULT(0)
}

/// A picture in memory with a pen on it.
struct Page {
    dc: HDC,
    picture: HBITMAP,
    was: HGDIOBJ,
    bits: *mut c_void,
    size: (usize, usize),
}

impl Page {
    fn new(w: usize, h: usize) -> Result<Page> {
        let about = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w as i32, biHeight: -(h as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        unsafe {
            let dc = CreateCompatibleDC(None);
            match CreateDIBSection(Some(dc), &about, DIB_RGB_COLORS, &mut bits, None, 0) {
                Ok(picture) => Ok(Page { dc, picture, was: SelectObject(dc, picture.into()), bits, size: (w, h) }),
                Err(e) => {
                    _ = DeleteDC(dc);
                    Err(e)
                }
            }
        }
    }

    /// Blue, green, red and how much, a row after another.
    fn px(&mut self) -> &mut [[u8; 4]] {
        // SAFETY: Windows made it that big, it lives as long as the picture does, and it has done with it.
        unsafe {
            _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits.cast(), self.size.0 * self.size.1)
        }
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.was);
            _ = DeleteObject(self.picture.into());
            _ = DeleteDC(self.dc);
        }
    }
}

/// Where the pointer is, and the px around it. (Past the edge of the screens there are none: black.)
fn around() -> Option<(POINT, Px)> {
    let mut at = POINT::default();
    let mut page = Page::new(SHOWN, SHOWN).ok()?;
    let half = (SHOWN / 2) as i32;
    unsafe {
        GetCursorPos(&mut at).ok()?;
        let screen = GetDC(None);
        let took = BitBlt(page.dc, 0, 0, SHOWN as i32, SHOWN as i32, Some(screen), at.x - half, at.y - half, SRCCOPY);
        ReleaseDC(None, screen);
        took.ok()?;
    }
    let mut all = [[0; 3]; SHOWN * SHOWN];
    all.iter_mut().zip(page.px()).for_each(|(px, [b, g, r, _])| *px = [*r, *g, *b]);
    Some((at, all))
}

/// How big the glass is.
fn size(scale: f32) -> (usize, usize) {
    let wide = SHOWN * (CELL * scale).round() as usize + 2 * (AROUND * scale).round() as usize;
    (wide, wide + (LINE * scale).round() as usize)
}

/// The glass on a monitor's `scale`, with those px in it.
fn paint(px: &Px, scale: f32) -> Result<Page> {
    let ((w, h), cell, edge) = (size(scale), (CELL * scale).round() as usize, (AROUND * scale).round() as usize);
    let mut page = Page::new(w, h)?;
    let own = px[SHOWN * SHOWN / 2];
    let (foot, line) = (w, (LINE * scale).round() as usize - edge);
    let all = page.px();
    let mut fill = |x: usize, y: usize, w_: usize, h_: usize, [r, g, b]: Rgb| (y..y + h_).for_each(|y| all[y * w + x..y * w + x + w_].fill([b, g, r, 0]));
    fill(0, 0, w, h, GROUND);
    for (n, px) in px.iter().enumerate() {
        fill(edge + n % SHOWN * cell, edge + n / SHOWN * cell, cell, cell, *px);
    }
    // The one it is on: a white line around it, with a dark one around that, for either to be seen over anything.
    let (thin, at) = (scale.round().max(1.0) as usize, edge + SHOWN / 2 * cell);
    for (out, ink) in [(2 * thin, GROUND), (thin, WHITE)] {
        fill(at - out, at - out, cell + 2 * out, cell + 2 * out, ink);
    }
    fill(at, at, cell, cell, own);
    // Its colour, and how it is written.
    let side = (16.0 * scale).round() as usize;
    let side = side.min(line);
    fill(edge, foot + (line - side) / 2, side, side, WHITE);
    fill(edge + thin, foot + (line - side) / 2 + thin, side - 2 * thin, side - 2 * thin, own);
    unsafe {
        let font = CreateFontW(-(14.0 * scale).round() as i32, 0, 0, 0, 600, 0, 0, 0, Default::default(), Default::default(), Default::default(), ANTIALIASED_QUALITY, 0, w!("Segoe UI"));
        let was = SelectObject(page.dc, font.into());
        SetBkMode(page.dc, TRANSPARENT);
        SetTextColor(page.dc, COLORREF(0xff_ffff));
        let mut at = RECT { left: (edge + side) as i32 + (8.0 * scale).round() as i32, top: foot as i32, right: w as i32, bottom: (foot + line) as i32 };
        DrawTextW(page.dc, &mut code(own).encode_utf16().collect::<Vec<u16>>(), &mut at, DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
        SelectObject(page.dc, was);
        _ = DeleteObject(font.into());
    }
    // Round, with a line of light around it all; and only now is there as much of each px as there is of the glass.
    let round = ROUND * scale;
    for (n, px) in page.px().iter_mut().enumerate() {
        let (x, y) = ((n % w) as f32 + 0.5, (n / w) as f32 + 0.5);
        let (x, y) = (x.min(w as f32 - x), y.min(h as f32 - y));
        let inside = if x < round && y < round { round - (round - x).hypot(round - y) } else { x.min(y) };
        let (much, lit) = ((inside + 0.5).clamp(0.0, 1.0), if inside < thin as f32 { 0.24 } else { 0.0 });
        let [b, g, r, _] = px.map(|v| ((f32::from(v) + (255.0 - f32::from(v)) * lit) * much).round() as u8);
        *px = [b, g, r, (much * 255.0).round() as u8];
    }
    Ok(page)
}

/// Where a glass so big goes for a pointer there: under it and to its right, or at the other side where the monitor ends.
fn place(at: POINT, (w, h): (i32, i32), away: i32, on: RECT) -> POINT {
    let side = |at: i32, long: i32, end: i32| if at + away + long <= end { at + away } else { at - away - long };
    POINT { x: side(at.x, w, on.right), y: side(at.y, h, on.bottom) }
}

fn put(glass: HWND, at: POINT, px: &Px, seen: f32) -> Result<()> {
    unsafe {
        let monitor = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
        let mut on = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        _ = GetMonitorInfoW(monitor, &mut on);
        let (mut dpi, mut other) = (96, 96);
        _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut other);
        let scale = dpi as f32 / 96.0;
        let page = paint(px, scale)?;
        let size = SIZE { cx: page.size.0 as i32, cy: page.size.1 as i32 };
        let to = place(at, (size.cx, size.cy), (AWAY * scale) as i32, on.rcMonitor);
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (seen.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(glass, None, Some(&to), Some(&size), Some(page.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glass_never_covers_what_it_looks_at_nor_leaves_the_monitor() {
        let on = RECT { left: -1920, top: 0, right: 0, bottom: 1080 };
        for at in [(-1920, 0), (-1, 0), (-1920, 1079), (-1, 1079), (-900, 500)].map(|(x, y)| POINT { x, y }) {
            let to = place(at, (148, 178), 22, on);
            assert!(to.x >= on.left && to.x + 148 <= on.right && to.y >= on.top && to.y + 178 <= on.bottom, "{to:?}");
            let half = SHOWN as i32 / 2;
            assert!(to.x > at.x + half || to.x + 148 <= at.x - half, "{to:?}");
        }
    }

    /// The px it is on is in the middle, as it is, and outside of the round corners there is nothing.
    #[test]
    fn the_one_the_pointer_is_on_is_in_the_middle() -> Result<()> {
        let mut px: Px = std::array::from_fn(|n| [(n * 2) as u8, 90, 200]);
        px[SHOWN * SHOWN / 2] = [250, 128, 3];
        for scale in [1.0, 1.5, 2.0] {
            let (mut page, (w, h)) = (paint(&px, scale)?, size(scale));
            let middle = (AROUND * scale).round() as usize + SHOWN * (CELL * scale).round() as usize / 2;
            let all = page.px();
            assert_eq!((all[middle * w + middle], all[0], all[w * h - 1]), ([3, 128, 250, 255], [0; 4], [0; 4]));
            if let Ok(to) = std::env::var("LUMBAK_SHOTS") {
                let head = [&b"BM"[..], &((54 + w * h * 4) as u32).to_le_bytes(), &[0; 4], &54u32.to_le_bytes(), &40u32.to_le_bytes(), &(w as i32).to_le_bytes(), &(-(h as i32)).to_le_bytes(), &[1, 0, 32, 0], &[0; 24]].concat();
                _ = std::fs::write(format!("{to}/eyedrop-{scale}.bmp"), [head, all.as_flattened().to_vec()].concat());
            }
        }
        assert_eq!(code([250, 128, 3]), "#FA8003");
        Ok(())
    }
}
