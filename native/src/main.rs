//! Phase-1 prototype: Slint software renderer drawing into a Win32 layered window
//! (per-pixel alpha, topmost, tool window, no-activate). Real app icons, cosine magnifier,
//! frames paced at the monitor's refresh by a high-resolution waitable timer; 0 work when idle.
//! Flags: --lift <px> (raise above the real dock), --sweep-after <s> --sweep-secs <s> (synthetic
//! hover for measuring), --quit-after <s> (safety exit).
#![windows_subsystem = "windows"]

use slint::platform::software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType, TargetPixel};
use slint::platform::{Platform, WindowAdapter, WindowEvent};
use slint::{Model, Rgba8Pixel, SharedPixelBuffer, VecModel};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, SetProcessDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PWSTR, w};

slint::slint! {
    export struct Tile { img: image, x: length, size: length, dot: bool }
    export component Dock inherits Window {
        background: transparent;
        in property <[Tile]> tiles;
        in property <length> bar-x; in property <length> bar-y;
        in property <length> bar-w; in property <length> bar-h;
        in property <length> grow-l; in property <length> grow-r; in property <length> grow-v;
        in property <bool> hover;
        // Alpha-1 hit area: layered windows are click-through where alpha is 0.
        Rectangle {
            x: bar-x - 40px; width: bar-w + 80px;
            y: hover ? 0 : bar-y - 10px; height: root.height - self.y;
            background: #00000001;
        }
        // Glass bubble: grows to hold magnified icons.
        Rectangle {
            x: bar-x - grow-l; y: bar-y - grow-v; width: bar-w + grow-l + grow-r; height: bar-h + grow-v;
            border-radius: 22px; clip: true;
            background: #20263a99;
            border-width: 1px; border-color: #ffffff38;
            Rectangle { height: 50%; y: 0; background: @linear-gradient(180deg, #ffffff26 0%, #ffffff00 100%); }
        }
        for t in tiles: Image {
            x: t.x; width: t.size; height: t.size; y: bar-y + bar-h - 12px - t.size;
            source: t.img; image-rendering: smooth;
        }
        for t in tiles: Rectangle {
            visible: t.dot; x: t.x + t.size / 2 - 2px; y: bar-y + bar-h - 7px; width: 4px; height: 4px;
            border-radius: 2px; background: #ffffffcc;
        }
    }
}

// Geometry, logical px, same numbers as +page.svelte.
const ICON: f32 = 40.0;
const TILE: f32 = 50.0;
const GAP: f32 = 4.0;
const PAD: f32 = 14.0;
const BAR_H: f32 = 64.0;
const WIN_H: f32 = 140.0;
const MAX_SCALE: f32 = 1.6;

#[repr(C)]
#[derive(Clone, Copy)]
struct Bgra { b: u8, g: u8, r: u8, a: u8 }
impl TargetPixel for Bgra {
    fn blend(&mut self, c: PremultipliedRgbaColor) {
        let ia = (255 - c.alpha) as u16;
        let f = |d: u8, s: u8| (d as u16 * ia / 255) as u8 + s;
        (self.r, self.g, self.b) = (f(self.r, c.red), f(self.g, c.green), f(self.b, c.blue));
        self.a = f(self.a, c.alpha);
    }
    fn from_rgb(r: u8, g: u8, b: u8) -> Self { Bgra { b, g, r, a: 255 } }
    fn background() -> Self { Bgra { b: 0, g: 0, r: 0, a: 0 } }
}

struct Plat(Rc<MinimalSoftwareWindow>);
impl Platform for Plat {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> { Ok(self.0.clone()) }
}

thread_local! {
    static MOUSE: Cell<Option<(i32, i32)>> = const { Cell::new(None) };
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEMOVE => {
            let (x, y) = ((lp.0 & 0xffff) as i16 as i32, ((lp.0 >> 16) & 0xffff) as i16 as i32);
            if MOUSE.get().is_none() {
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                unsafe { _ = TrackMouseEvent(&mut t) };
            }
            MOUSE.set(Some((x, y)));
            LRESULT(0)
        }
        0x02A3 => { MOUSE.set(None); LRESULT(0) } // WM_MOUSELEAVE
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_DESTROY => { unsafe { PostQuitMessage(0) }; LRESULT(0) }
        _ => unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
}

/// Exe paths of the apps with taskbar windows (copied/simplified from apps.rs).
fn running_apps() -> Vec<String> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        let out = unsafe { &mut *(out.0 as *mut Vec<HWND>) };
        unsafe {
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
            let mut cloaked = 0u32;
            _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
            if IsWindowVisible(h).as_bool() && !GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid())
                && (ex & WS_EX_TOOLWINDOW.0 == 0 || ex & WS_EX_APPWINDOW.0 != 0) && cloaked == 0 && GetWindowTextLengthW(h) > 0
            {
                out.push(h);
            }
        }
        true.into()
    }
    let mut hs: Vec<HWND> = Vec::new();
    unsafe { _ = EnumWindows(Some(each), LPARAM(&mut hs as *mut _ as isize)) };
    let mut apps: Vec<String> = vec![r"C:\Windows\explorer.exe".into()]; // "pinned"
    for h in hs {
        if let Some(p) = exe_path(h) && !apps.iter().any(|a| a.eq_ignore_ascii_case(&p)) {
            apps.push(p);
        }
    }
    apps.truncate(10);
    apps
}

fn exe_path(h: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        _ = CloseHandle(p);
        r.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// Icon as a Slint image (same extraction as apps.rs::icon_png, minus the PNG round trip).
fn icon(app: &str, px: i32) -> Option<slint::Image> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(app), None).ok()?;
        let bmp = f.GetImage(SIZE { cx: px, cy: px }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK).ok()?;
        let mut info = BITMAP::default();
        GetObjectW(HGDIOBJ(bmp.0), size_of::<BITMAP>() as i32, Some(&mut info as *mut _ as _));
        let (w, h) = (info.bmWidth, info.bmHeight.abs());
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
            ..Default::default()
        };
        let mut px = vec![0u8; (w * h * 4) as usize];
        let dc = CreateCompatibleDC(None);
        GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut bmi, DIB_RGB_COLORS);
        _ = DeleteDC(dc);
        _ = DeleteObject(HGDIOBJ(bmp.0));
        let opaque = px.chunks(4).all(|p| p[3] == 0);
        for p in px.chunks_mut(4) {
            p.swap(0, 2);
            let a = p[3] as u32;
            if opaque { p[3] = 255 } else if a > 0 && a < 255 {
                for c in &mut p[..3] { *c = ((*c as u32 * 255) / a).min(255) as u8 }
            }
        }
        Some(slint::Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&px, w as u32, h as u32)))
    }
}

/// Port of +page.svelte step(): target scales by cosine falloff, eased; tiles slide so the point
/// under the pointer stays put. Returns (scales, offsets, still moving).
fn magnify(scales: &mut [f32], centers: &[f32], x: Option<f32>, last_x: &mut Option<f32>, dt: f32) -> (Vec<f32>, bool) {
    let range = TILE * 2.6;
    let k = 1.0 - 0.6f32.powf(dt * 60.0); // EASE 0.4 per 60 Hz frame, frame-rate independent
    let mut moving = false;
    for (s, c) in scales.iter_mut().zip(centers) {
        let t = x.map_or(1.0, |x| 1.0 + (MAX_SCALE - 1.0) * ((std::f32::consts::PI * ((x - c).abs() / range).min(1.0)).cos() + 1.0) / 2.0);
        *s += (t - *s) * k;
        if (t - *s).abs() < 0.002 { *s = t } else { moving = true }
    }
    if x.is_some() { *last_x = x }
    let Some(lx) = *last_x else { return (vec![0.0; scales.len()], moving) };
    let before: f32 = centers.iter().zip(scales.iter()).map(|(c, s)| TILE * (s - 1.0) * ((lx - (c - TILE / 2.0)) / TILE).clamp(0.0, 1.0)).sum();
    let mut left = 0.0;
    let offs = scales.iter().map(|s| { let g = TILE * (s - 1.0); let o = left + g / 2.0 - before; left += g; o }).collect();
    if !moving && x.is_none() { *last_x = None }
    (offs, moving)
}

fn arg(name: &str) -> Option<f32> {
    let a: Vec<String> = std::env::args().collect();
    a.iter().position(|x| x == name).and_then(|i| a.get(i + 1)?.parse().ok())
}

fn main() {
    unsafe {
        _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let start = Instant::now();
    let (lift, sweep_after, sweep_secs, quit_after) =
        (arg("--lift").unwrap_or(0.0), arg("--sweep-after"), arg("--sweep-secs").unwrap_or(5.0), arg("--quit-after"));

    // Primary monitor, bottom strip (lifted above the real dock while prototyping).
    let (mw, mh) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let hwnd = unsafe {
        let inst = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap();
        let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst.into(), lpszClassName: w!("lumbak-native-dock"), hCursor: LoadCursorW(None, IDC_ARROW).unwrap(), ..Default::default() };
        RegisterClassW(&wc);
        CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("lumbak-native-dock"), w!("lumbak native"), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst.into()), None).unwrap()
    };
    let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0;
    let (ww, wh) = (mw, (WIN_H * scale).round() as i32);
    let (wx, wy) = (0, mh - wh - (lift * scale) as i32);

    // 32-bit top-down DIB the renderer draws straight into.
    let bmi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: ww, biHeight: -wh, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
    let mut bits = std::ptr::null_mut();
    let memdc = unsafe { CreateCompatibleDC(None) };
    let dib = unsafe { CreateDIBSection(Some(memdc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0).unwrap() };
    unsafe { SelectObject(memdc, HGDIOBJ(dib.0)) };
    let buf: &mut [Bgra] = unsafe { std::slice::from_raw_parts_mut(bits as *mut Bgra, (ww * wh) as usize) };

    let win = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
    slint::platform::set_platform(Box::new(Plat(win.clone()))).unwrap();
    win.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
    win.set_size(slint::PhysicalSize::new(ww as u32, wh as u32));
    let ui = Dock::new().unwrap();
    ui.show().unwrap();

    let apps = running_apps();
    let imgs: Vec<slint::Image> = apps.iter().map(|a| icon(a, 128).unwrap_or_default()).collect();
    let n = imgs.len();
    let bar_w = 2.0 * PAD + n as f32 * TILE + (n.saturating_sub(1)) as f32 * GAP;
    let (lw, lh) = (ww as f32 / scale, wh as f32 / scale);
    let bar_x = (lw - bar_w) / 2.0;
    let bar_y = lh - BAR_H - 10.0;
    // Rest centres relative to the bar centre.
    let centers: Vec<f32> = (0..n).map(|i| PAD + i as f32 * (TILE + GAP) + TILE / 2.0 - bar_w / 2.0).collect();
    let tiles = Rc::new(VecModel::from(
        imgs.into_iter().enumerate().map(|(i, img)| Tile { img, x: bar_x + PAD + i as f32 * (TILE + GAP) + 5.0, size: ICON, dot: i > 0 }).collect::<Vec<_>>(),
    ));
    ui.set_tiles(tiles.clone().into());
    ui.set_bar_x(bar_x); ui.set_bar_y(bar_y); ui.set_bar_w(bar_w); ui.set_bar_h(BAR_H);

    // Frame pacing: high-res waitable timer at the monitor refresh, only while something moves.
    let hz = unsafe {
        let mut dm = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
        _ = EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut dm);
        dm.dmDisplayFrequency.max(60)
    };
    let period = Duration::from_secs_f64(1.0 / hz as f64);
    let timer = unsafe { CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0).unwrap() };
    unsafe { _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE) };

    let mut scales = vec![1.0f32; n];
    let mut last_x = None;
    let mut last = Instant::now();
    let mut moving = true;
    loop {
        let mut msg = MSG::default();
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == WM_QUIT { return }
            unsafe { _ = TranslateMessage(&msg); DispatchMessageW(&msg) };
        }
        let t = start.elapsed().as_secs_f32();
        if quit_after.is_some_and(|q| t > q) { return }
        // Pointer in logical window coords; synthetic sweep for measurements.
        let sweep = sweep_after.filter(|&s| t >= s && t < s + sweep_secs)
            .map(|s| (lw / 2.0 + (bar_w / 2.0) * ((t - s) * 2.0).sin(), bar_y + BAR_H / 2.0));
        let ptr = sweep.or(MOUSE.get().map(|(x, y)| (x as f32 / scale, y as f32 / scale)));
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = Instant::now();
        let x = ptr.map(|(x, _)| x - lw / 2.0);
        if moving || x.is_some() || last_x.is_some() {
            let (offs, mv) = magnify(&mut scales, &centers, x, &mut last_x, dt);
            moving = mv || sweep.is_some();
            let (mut gl, mut gr, mut gv) = (0f32, 0f32, 0f32);
            for i in 0..n {
                let size = ICON * scales[i];
                let c = PAD + i as f32 * (TILE + GAP) + TILE / 2.0 + offs[i]; // centre in the bubble
                let mut row = tiles.row_data(i).unwrap();
                row.x = bar_x + c - size / 2.0;
                row.size = size;
                tiles.set_row_data(i, row);
                if scales[i] > 1.0 {
                    gl = gl.max(PAD + 5.0 - c + size / 2.0);
                    gr = gr.max(c + size / 2.0 + PAD + 5.0 - bar_w);
                    gv = gv.max(ICON * (scales[i] - 1.0));
                }
            }
            ui.set_grow_l(gl.max(0.0)); ui.set_grow_r(gr.max(0.0)); ui.set_grow_v(gv);
            ui.set_hover(ptr.is_some());
        }
        slint::platform::update_timers_and_animations();
        win.draw_if_needed(|r| {
            let region = r.render(buf, ww as usize);
            let (o, s) = (region.bounding_box_origin(), region.bounding_box_size());
            if s.width == 0 { return }
            let dirty = RECT { left: o.x, top: o.y, right: o.x + s.width as i32, bottom: o.y + s.height as i32 };
            let (pos, size, src) = (POINT { x: wx, y: wy }, SIZE { cx: ww, cy: wh }, POINT::default());
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
            let info = UPDATELAYEREDWINDOWINFO { cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32, pptDst: &pos, psize: &size, hdcSrc: memdc, pptSrc: &src, pblend: &blend, dwFlags: ULW_ALPHA, prcDirty: &dirty, ..Default::default() };
            unsafe { _ = UpdateLayeredWindowIndirect(hwnd, &info) };
        });
        let wait = if moving || win.has_active_animations() {
            Some(period)
        } else {
            slint::platform::duration_until_next_timer_update()
        };
        // Idle with a pending sweep/quit: wake for it.
        let deadline = [sweep_after, quit_after].into_iter().flatten().filter(|&d| d > t).map(|d| Duration::from_secs_f32(d - t)).min();
        let wait = match (wait, deadline) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) };
        unsafe {
            if let Some(d) = wait {
                let due = -(d.as_nanos() as i64 / 100).max(1);
                _ = SetWaitableTimer(timer, &due, 0, None, None, false);
                MsgWaitForMultipleObjectsEx(Some(&[timer]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            } else {
                MsgWaitForMultipleObjectsEx(None, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
        }
    }
}
