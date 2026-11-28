mod adapter;
mod menu;
mod preview;

use lumbak_core::{apps, audio, autostart, system, taskbar, tray};

use std::collections::BTreeMap;
use std::sync::Mutex;
use tauri::{
    AppHandle, Manager, Monitor, PhysicalPosition, RunEvent, Theme, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    STYLESTRUCT, SwitchToThisWindow, WM_NCACTIVATE, WM_NCPAINT, WM_STYLECHANGING, WS_EX_APPWINDOW,
};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, RGN_OR, SetWindowRgn};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetWindowLongPtrW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, WS_CAPTION, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_HSCROLL, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU,
    WS_THICKFRAME, WS_VSCROLL,
};

/// Gap between the dock and the screen edge, in logical px.
const EDGE_GAP: f64 = 10.0;
/// Approach zone left and right of the bar (logical px): magnification ramps up in it.
const SIDE_ZONE: f64 = 40.0;

/// Per dock window (one per monitor), by window label.
#[derive(Default)]
struct Dock {
    /// Where the window belongs. Anything that moves it elsewhere gets undone.
    home: Option<PhysicalPosition<i32>>,
    /// The bar's rect inside its (larger) window: the only part that takes clicks at rest.
    rect: Option<RECT>,
    /// Hovered (or a custom region is up): a late resize_dock must not clip it to the bar.
    hover: bool,
}
static DOCKS: Mutex<BTreeMap<String, Dock>> = Mutex::new(BTreeMap::new());

fn dock<R>(w: &WebviewWindow, f: impl FnOnce(&mut Dock) -> R) -> R {
    f(DOCKS.lock().unwrap().entry(w.label().to_string()).or_default())
}

/// "main" lives on the primary monitor; the others are labelled by their monitor's position.
fn monitor_of(w: &WebviewWindow) -> tauri::Result<Option<Monitor>> {
    if w.label() == "main" {
        return w.primary_monitor();
    }
    Ok(w.available_monitors()?.into_iter().find(|m| dock_label(m) == w.label()))
}

fn dock_label(m: &Monitor) -> String {
    format!("dock:{}:{}", m.position().x, m.position().y)
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

/// Lay out the dock. All sizes are logical px.
/// `width` x `height` is the glass bar. The window spans the whole monitor width (so the bar can
/// grow or shrink, animated, without resizing the window) and adds `pad_y` on the inner side so
/// magnified icons and the tray panel have room.
#[tauri::command]
fn resize_dock(window: WebviewWindow, width: f64, height: f64, pad_y: f64, top: bool) -> tauri::Result<()> {
    let Some(mon) = monitor_of(&window)? else { return Ok(()) };
    let (m, s, k) = (mon.position(), mon.size(), mon.scale_factor());
    let px = |v: f64| (v * k).round() as i32;
    // The window reaches the screen edge: the gap between bar and edge is an approach zone too.
    let (win_w, win_h) = (s.width as i32, px(height + pad_y + EDGE_GAP));
    let gap = px(EDGE_GAP);
    let (x, y) = (m.x, if top { m.y } else { m.y + s.height as i32 - win_h });

    let screen = RECT { left: m.x, top: m.y, right: m.x + s.width as i32, bottom: m.y + s.height as i32 };
    let hwnd = HWND(window.hwnd()?.0 as _);
    taskbar::reserve(hwnd, screen, top, px(height) + 2 * gap);

    let dy = if top { gap } else { px(pad_y) };
    let (left, side) = ((win_w - px(width)) / 2, px(SIDE_ZONE));
    // The bar plus an approach zone all around it, so the magnification starts as the pointer
    // comes near instead of jumping once it's on the bar. All of it lies inside the reserved
    // strip, so it never covers other windows.
    let rect = RECT { left: left - side, top: dy - gap, right: left + px(width) + side, bottom: dy + px(height) + gap };
    let hover = dock(&window, |d| {
        d.rect = Some(rect);
        d.home = Some(PhysicalPosition::new(x, y));
        d.hover
    });
    window.set_size(tauri::PhysicalSize::new(win_w as u32, win_h as u32))?;
    window.set_position(PhysicalPosition::new(x, y))?;
    if !hover {
        clip(hwnd, Some(rect));
    }
    Ok(())
}

/// Cheap per-frame update while the bar's width animates: move the clickable region only.
#[tauri::command]
fn clip_dock(window: WebviewWindow, width: f64) -> tauri::Result<()> {
    let win_w = window.outer_size()?.width as i32;
    let k = window.scale_factor()?;
    let (w, side) = ((width * k).round() as i32, (SIDE_ZONE * k).round() as i32);
    let rect = dock(&window, |d| {
        let r = d.rect.as_mut()?;
        r.left = (win_w - w) / 2 - side;
        r.right = r.left + w + 2 * side;
        (!d.hover).then_some(*r)
    });
    if let Some(rect) = rect {
        clip(HWND(window.hwnd()?.0 as _), Some(rect));
    }
    Ok(())
}

/// While hovered the whole window takes input (magnified icons stick out of the bar);
/// at rest only the bar does, so the transparent margin never blocks clicks.
#[tauri::command]
fn set_hover(window: WebviewWindow, on: bool) -> tauri::Result<()> {
    let rect = dock(&window, |d| {
        d.hover = on;
        if on { None } else { d.rect }
    });
    clip(HWND(window.hwnd()?.0 as _), rect);
    Ok(())
}

/// While the pointer is off the bar but something must stay usable (the tray panel during its
/// grace period or while an app's menu is open): take input only on these rects, logical px
/// relative to the window, so the rest of the (full-width) window doesn't swallow clicks.
#[tauri::command]
fn set_region(window: WebviewWindow, rects: Vec<[f64; 4]>) -> tauri::Result<()> {
    dock(&window, |d| d.hover = true); // keep resize_dock from re-clipping to the bar alone
    let k = window.scale_factor()?;
    let px = |v: f64| (v * k).round() as i32;
    unsafe {
        let rgn = CreateRectRgn(0, 0, 0, 0);
        for [x, y, w, h] in rects {
            let r = CreateRectRgn(px(x), px(y), px(x + w), px(y + h));
            CombineRgn(Some(rgn), Some(rgn), Some(r), RGN_OR);
            _ = DeleteObject(r.into());
        }
        SetWindowRgn(HWND(window.hwnd()?.0 as _), Some(rgn), true);
    }
    Ok(())
}

/// Frame styles Tauri keeps (hidden) on undecorated windows. With a window region set,
/// Windows paints them as a classic title bar/frame, so the dock must never have them.
const FRAME: u32 = WS_CAPTION.0 | WS_THICKFRAME.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0 | WS_MAXIMIZEBOX.0 | WS_VSCROLL.0 | WS_HSCROLL.0;

/// The dock never steals focus (so "click again to minimize" works) and is a tool window
/// (no minimize/Win+D, no Alt+Tab entry, not listed as an app).
const EX_ON: u32 = WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0;
const EX_OFF: u32 = WS_EX_APPWINDOW.0;

/// Force the dock's styles now and veto anyone changing them back. Tauri re-applies its own
/// styles on show and on some clicks; with a window region set, a frame style gets painted
/// as a classic title bar, and losing NOACTIVATE makes clicks activate the dock.
fn lock_styles(hwnd: HWND) {
    unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _: usize, _: usize) -> LRESULT {
        if msg == WM_STYLECHANGING {
            let s = unsafe { &mut *(lp.0 as *mut STYLESTRUCT) };
            if wp.0 as i32 == GWL_STYLE.0 {
                s.styleNew = (s.styleNew & !FRAME) | WS_POPUP.0;
            } else if wp.0 as i32 == GWL_EXSTYLE.0 {
                s.styleNew = (s.styleNew & !EX_OFF) | EX_ON;
            }
        }
        // A window with a region gets classic non-client painting: whenever another window
        // takes the focus, DefWindowProc paints an (inactive, light blue) title bar over the
        // dock. It has no non-client area, so paint nothing. lParam -1 = "don't repaint".
        if msg == WM_NCPAINT {
            return LRESULT(0);
        }
        if msg == WM_NCACTIVATE {
            return unsafe { DefSubclassProc(h, msg, wp, LPARAM(-1)) };
        }
        unsafe { DefSubclassProc(h, msg, wp, lp) }
    }
    unsafe {
        _ = SetWindowSubclass(hwnd, Some(proc), 1, 0);
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        SetWindowLongPtrW(hwnd, GWL_STYLE, ((style & !FRAME) | WS_POPUP.0) as isize);
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ((ex & !EX_OFF) | EX_ON) as isize);
        let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, flags);
    }
}

fn clip(hwnd: HWND, rect: Option<RECT>) {
    unsafe {
        // The window owns the region after this call; None removes clipping.
        let rgn = rect.map(|r| CreateRectRgn(r.left, r.top, r.right, r.bottom));
        SetWindowRgn(hwnd, rgn, true);
    }
}

/// Must be async: creating a webview from a sync command deadlocks WebView2 on Windows
/// (the window appears but never renders).
#[tauri::command]
async fn open_settings(app: AppHandle, section: Option<String>, widget: Option<String>) -> tauri::Result<()> {
    menu::settings_go(&app, section, widget);
    // The dock never takes focus, so it can't hand focus over with set_focus() either:
    // the new window would open behind everything. Switch to it like a dock click does.
    let front = |w: &WebviewWindow| -> tauri::Result<()> {
        unsafe { SwitchToThisWindow(HWND(w.hwnd()?.0 as _), true) };
        Ok(())
    };
    if let Some(w) = app.get_webview_window("settings") {
        w.unminimize()?;
        return front(&w);
    }
    let w = WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App("settings".into()))
        .title("Ajustes de lumbak")
        .inner_size(760.0, 540.0)
        .min_inner_size(640.0, 420.0)
        .center()
        .theme(Some(Theme::Dark))
        // ponytail: opaque dark page instead of Mica; transparent+Mica rendered a blank white window.
        .background_color(tauri::window::Color(28, 29, 34, 255))
        .build()?;
    front(&w)
}

/// lumbak's own notification-area icon: click opens the settings, right-click for the menu.
fn app_tray(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    let settings = |a: &AppHandle| {
        let a = a.clone();
        tauri::async_runtime::spawn(async move {
            let _ = open_settings(a, None, None).await;
        });
    };
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "settings", "Ajustes", true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", "Salir de lumbak", true, None::<&str>)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::with_id("lumbak").tooltip("lumbak").menu(&menu).show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.on_menu_event(move |a, e| match e.id.as_ref() {
        "settings" => settings(a),
        "quit" => a.exit(0),
        _ => {}
    })
    .on_tray_icon_event(move |t, e| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
            settings(t.app_handle());
        }
    })
    .build(app)?;
    Ok(())
}

fn init_dock(win: &WebviewWindow) -> tauri::Result<()> {
    let hwnd = HWND(win.hwnd()?.0 as _);
    win.show()?;
    lock_styles(hwnd);
    // Placeholder until the UI reports its real size.
    resize_dock(win.clone(), 560.0, 64.0, 0.0, false)?;
    apps::watch_fullscreen(hwnd.0 as isize, Some(std::time::Duration::from_secs(1)));

    // Windows shoves windows out of the reserved strip whenever the work area changes
    // (including right after we reserve it): snap back.
    let w = win.clone();
    win.on_window_event(move |e| {
        if let WindowEvent::Moved(p) = e
            && let Some(home) = dock(&w, |d| d.home)
            && *p != home
            && p.x > -32000 // minimized windows park at -32000; don't fight that
        {
            _ = w.set_position(home);
        }
    });
    Ok(())
}

pub fn run() {
    if std::env::args().any(|a| a == "--restore-taskbar") {
        taskbar::restore();
        return;
    }

    // Give the taskbar back even if we crash.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        taskbar::restore();
        default_hook(info);
    }));

    tauri::Builder::default()
        // A (re)loading page drops its old subscriptions to the shared producers.
        .on_page_load(|w, p| {
            if matches!(p.event(), tauri::webview::PageLoadEvent::Started) {
                system::forget(w.label());
                audio::forget(w.label());
            }
        })
        .invoke_handler(tauri::generate_handler![
            quit,
            resize_dock,
            clip_dock,
            set_hover,
            set_region,
            open_settings,
            adapter::list_windows,
            adapter::activate,
            adapter::minimize,
            preview::preview_place,
            preview::preview_cursor_inside,
            preview::preview_thumbs,
            preview::peek,
            preview::window_aspects,
            adapter::ai_usage,
            adapter::secret_set,
            adapter::secret_has,
            adapter::media_now,
            adapter::media_control,
            adapter::media_levels_watch,
            adapter::media_levels_unwatch,
            adapter::sound_state,
            adapter::sound_set,
            adapter::sound_output,
            menu::menu_anchor,
            menu::menu_place,
            menu::menu_hide,
            menu::settings_go_take,
            adapter::system_stats,
            adapter::system_watch,
            adapter::system_unwatch,
            adapter::geocode,
            adapter::weather,
            adapter::close_window,
            adapter::launch,
            adapter::start_menu,
            adapter::calendar,
            adapter::tray_icons,
            adapter::tray_click,
            adapter::menu_open,
            adapter::dismiss_menu,
            adapter::app_icon,
            adapter::wallpaper,
            adapter::autostart_get,
            adapter::autostart_set,
        ])
        .setup(|app| {
            lumbak_core::bus::set_sink(adapter::TauriSink(app.handle().clone()));
            let main = app.get_webview_window("main").unwrap();
            // Taskbar first: auto-hide frees its strip, then the docks claim their own.
            if std::env::args().any(|a| a == "--autostart") {
                autostart::wait_for_shell();
            }
            taskbar::hide();
            taskbar::poll_restarts();
            // One dock per monitor: "main" on the primary (from tauri.conf.json), a copy of it
            // on every other one.
            // ponytail: monitors are read once at startup; restart lumbak after plugging one in.
            let primary = main.primary_monitor()?.map(|m| *m.position());
            let mut docks = vec![main.clone()];
            for m in main.available_monitors()? {
                if Some(*m.position()) == primary {
                    continue;
                }
                docks.push(
                    WebviewWindowBuilder::new(app, dock_label(&m), WebviewUrl::default())
                        .title("lumbak")
                        .inner_size(560.0, 64.0)
                        .position(m.position().x as f64, m.position().y as f64)
                        .transparent(true)
                        .decorations(false)
                        .shadow(false)
                        .resizable(false)
                        .always_on_top(true)
                        .skip_taskbar(true)
                        .focused(false)
                        .visible(false)
                        .build()?,
                );
            }
            for win in docks {
                init_dock(&win)?;
            }
            // Window previews: one shared popup, moved over whichever dock icon is hovered.
            let preview = WebviewWindowBuilder::new(app, "preview", WebviewUrl::App("preview".into()))
                .title("lumbak preview")
                .inner_size(240.0, 180.0)
                .transparent(true)
                .decorations(false)
                .shadow(false)
                .resizable(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .focused(false)
                .visible(false)
                .build()?;
            lock_styles(HWND(preview.hwnd()?.0 as _));
            // Peek: dims the monitor under the previews, click-through.
            let peek = WebviewWindowBuilder::new(app, "peek", WebviewUrl::App("peek".into()))
                .title("lumbak peek")
                .transparent(true)
                .decorations(false)
                .shadow(false)
                .resizable(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .focused(false)
                .visible(false)
                .build()?;
            peek.set_ignore_cursor_events(true)?;
            lock_styles(HWND(peek.hwnd()?.0 as _));
            apps::watch_start();
            tray::start();
            app_tray(app)?;
            menu::create(app)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building lumbak")
        .run(|_, event| {
            if let RunEvent::Exit = event {
                tray::stop();
                taskbar::restore();
            }
        });
}
