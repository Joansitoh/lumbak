//! A window like any app's: it has its button and its place in Alt+Tab, it can be minimised, and Windows
//! gives it its shadow, its round corners and its way of coming and going. What it shows is a tree of
//! visuals over what is behind, blurred. (The bars' windows are [`Screen`](crate::Screen)s.)
use crate::Holds;
use crate::{Engine, effect};
use windows::UI::Color;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::ContainerVisual;
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_TRANSITIONS_FORCEDISABLED, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmFlush, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, Result, w};
use windows_numerics::{Vector2, Vector3};

pub struct Window {
    hwnd: HWND,
    _target: DesktopWindowTarget,
    pub(crate) root: ContainerVisual,
}

/// The blur's standard deviation, px at 100 %: a glass's.
const BLUR: f32 = 30.0;

impl Window {
    /// In the middle of `monitor`, not shown yet and with no size ([`Window::fit`]). `proc` must say that all
    /// of it is its inside (`WM_NCCALCSIZE`): Windows then draws no frame of its own.
    pub fn new(engine: &Engine, proc: WNDPROC, title: &str, monitor: RECT, tint: Color) -> Result<Self> {
        unsafe {
            let (module, name) = (GetModuleHandleW(None)?, w!("lumbak2-window"));
            // (The program's own icon, resource 1: with none, the bar that shows this window has only a letter for it.)
            let icon = LoadIconW(Some(module.into()), windows::core::PCWSTR(1 as _)).unwrap_or_default();
            RegisterClassW(&WNDCLASSW { lpfnWndProc: proc, hInstance: module.into(), lpszClassName: name, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), hIcon: icon, ..Default::default() });
            // A title it doesn't draw: without one Windows opens, minimises and closes it in a cut.
            let style = WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            let (x, y) = ((monitor.left + monitor.right) / 2, (monitor.top + monitor.bottom) / 2);
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP | WS_EX_APPWINDOW, name, &HSTRING::from(title), style, x, y, 0, 0, None, None, Some(module.into()), None)?;
            // (Neither is there in Windows 10, which has square windows.)
            let (dark, round) = (1i32, DWMWCP_ROUND);
            _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, (&raw const dark).cast(), 4);
            _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const round).cast(), 4);

            let comp = &engine.comp;
            let target = comp.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd, false)?;
            let root = comp.CreateContainerVisual()?;
            let window = Window { hwnd, _target: target, root };
            window._target.SetRoot(&window.root)?;
            let whole = Vector2 { X: 1.0, Y: 1.0 };
            window.root.SetRelativeSizeAdjustment(whole)?;
            // What is behind, past the edges for the blur to have something to read there; and the tint.
            let (scale, pad) = (window.scale(), (3.0 * BLUR * window.scale()).ceil());
            let behind = comp.CreateSpriteVisual()?;
            behind.SetBrush(&effect::behind(comp, BLUR * scale, 1.5)?)?;
            behind.SetRelativeSizeAdjustment(whole)?;
            behind.SetSize(Vector2 { X: 2.0 * pad, Y: 2.0 * pad })?;
            behind.SetOffset(Vector3 { X: -pad, Y: -pad, Z: 0.0 })?;
            window.hold(&behind)?;
            let colour = comp.CreateSpriteVisual()?;
            colour.SetBrush(&comp.CreateColorBrushWithColor(tint)?)?;
            colour.SetRelativeSizeAdjustment(whole)?;
            window.hold(&colour)?;
            Ok(window)
        }
    }

    /// The window that takes its pointer and its keys.
    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    fn monitor(&self) -> (MONITORINFO, f32) {
        let (mut m, mut dpi, mut _y) = (MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }, 96, 96);
        unsafe {
            let on = MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST);
            _ = GetMonitorInfoW(on, &mut m);
            _ = GetDpiForMonitor(on, MDT_EFFECTIVE_DPI, &mut dpi, &mut _y);
        }
        (m, dpi as f32 / 96.0)
    }

    /// Physical px per logical one, on the monitor it is on now.
    pub fn scale(&self) -> f32 {
        self.monitor().1
    }

    /// As big as `w` x `h` logical px are on its monitor, or as there is room for, around where its middle
    /// is and whole within what the taskbar leaves. How big that is, in px.
    pub fn fit(&self, w: f32, h: f32) -> (f32, f32) {
        let ((m, scale), at) = (self.monitor(), self.at());
        let (room, air) = (m.rcWork, (12.0 * scale) as i32);
        let along = |from: i32, to: i32, low: i32, high: i32, want: f32| {
            let size = ((want * scale).round() as i32).min(high - low - 2 * air).max(1);
            (((from + to - size) / 2).clamp(low + air, (high - air - size).max(low + air)), size)
        };
        let ((x, w), (y, h)) = (along(at.left, at.right, room.left, room.right, w), along(at.top, at.bottom, room.top, room.bottom, h));
        unsafe { _ = SetWindowPos(self.hwnd, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
        (w as f32, h as f32)
    }

    /// Where it is on the desktop.
    pub fn at(&self) -> RECT {
        let mut at = RECT::default();
        unsafe { _ = GetWindowRect(self.hwnd, &mut at) };
        at
    }

    /// Its top left corner goes there at once: for what follows the pointer.
    pub fn put(&self, x: i32, y: i32) {
        unsafe { _ = SetWindowPos(self.hwnd, None, x, y, 0, 0, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSIZE) };
    }

    /// It goes with the hand that has it: so much from where it is, at once. (A spring would lag behind.)
    pub fn drag(&self, x: f32, y: f32) {
        let at = self.at();
        self.put(at.left + x as i32, at.top + y as i32);
    }

    /// It fades away whole, its shadow too, and is hidden. Not as Windows has windows go: that shows a picture of it, which on a
    /// monitor with HDR is far brighter than it was, and still has what was taken out of it a moment before. (Keep it until it
    /// has gone, [`Window::GOES`].)
    pub fn leave(&self) {
        let (hwnd, cut) = (self.hwnd.0 as usize, 1i32);
        unsafe {
            _ = DwmSetWindowAttribute(self.hwnd, DWMWA_TRANSITIONS_FORCEDISABLED, (&raw const cut).cast(), 4);
            // (What is under it can be clicked already.)
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) | (WS_EX_LAYERED | WS_EX_TRANSPARENT).0 as isize);
            _ = SetLayeredWindowAttributes(self.hwnd, COLORREF(0), 255, LWA_ALPHA);
            if !moves() {
                _ = ShowWindow(self.hwnd, SW_HIDE);
                return;
            }
        }
        lumbak_core::aside::spawn(move || {
            let (hwnd, from) = (HWND(hwnd as _), std::time::Instant::now());
            loop {
                let left = 1.0 - from.elapsed().as_secs_f32() / Self::GOES.as_secs_f32();
                unsafe {
                    if left <= 0.0 || SetLayeredWindowAttributes(hwnd, COLORREF(0), (left * left * 255.0) as u8, LWA_ALPHA).is_err() || DwmFlush().is_err() {
                        _ = ShowWindowAsync(hwnd, SW_HIDE);
                        break;
                    }
                }
            }
        });
    }

    /// How long it takes to leave.
    pub const GOES: std::time::Duration = std::time::Duration::from_millis(160);

    /// Puts `content` over all it holds; its offset counts from the window's corner.
    pub fn hold(&self, content: &impl Interface) -> Result<()> {
        self.root.hold(content)
    }
}

#[cfg(debug_assertions)]
thread_local! {
    /// As if Windows' animations were off, on this thread: for tests.
    pub static STILL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// (The loop's, which is the one that has things move.)
    static LIGHT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether things move the short way from now on: a glass that opens is there whole and fades in, and nothing swings.
pub fn move_lightly(on: bool) {
    LIGHT.set(on);
}

pub fn light() -> bool {
    LIGHT.get()
}

/// What moves by itself, with nobody touching it, may.
pub fn idles() -> bool {
    moves() && !light()
}

/// The user has Windows move things.
pub fn moves() -> bool {
    #[cfg(debug_assertions)]
    if STILL.get() {
        return false;
    }
    let mut on = windows::core::BOOL(1);
    _ = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    on.as_bool()
}

impl Drop for Window {
    fn drop(&mut self) {
        crate::empty(&self.root);
        unsafe { _ = DestroyWindow(self.hwnd) };
    }
}
