//! P2 — the dock's app icons: pinned apps (state.json) + running ones (lumbak-core's window list,
//! refreshed on `Event::Windows`, never polled), their icons, and the clicks on them.
//! P1 ships the minimum to see it work: list, cached icons, dots, click = activate / launch.
//! P2 owns this file: icon extraction on a worker thread (`slint::invoke_from_event_loop` back),
//! user order (`DockState::layout`), per-monitor lists, active-app mark, minimize on second click,
//! Start button, drag to reorder / pin.
use lumbak_core::apps;
use lumbak_core::settings::{DockState, load_state};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::collections::HashMap;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{DeleteObject, HGDIOBJ};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY};
use windows::core::HSTRING;

pub struct AppTile {
    /// `shell:AppsFolder\<AUMID>` or the exe path: groups windows and launches the app.
    pub app: String,
    pub img: Image,
    /// Its windows (HWNDs), front-most first as EnumWindows lists them.
    pub windows: Vec<isize>,
}

pub struct Apps {
    pub tiles: Vec<AppTile>,
    pub active: isize,
    state: DockState,
    icons: HashMap<String, Image>,
    /// Icon size to extract, physical px (the largest a magnified icon gets).
    icon_px: i32,
}

impl Apps {
    pub fn new(icon_px: i32) -> Self {
        let mut a = Apps { tiles: Vec::new(), active: 0, state: load_state(), icons: HashMap::new(), icon_px };
        a.refresh();
        a
    }

    /// New icon size (settings / DPI changed): drop the cache when it grows.
    pub fn set_icon_px(&mut self, px: i32) {
        if px > self.icon_px {
            self.icons.clear();
            self.icon_px = px;
            self.refresh();
        }
    }

    /// Re-read the window list (on `Event::Windows`). True if the tiles changed.
    pub fn refresh(&mut self) -> bool {
        let snap = apps::list_windows();
        self.active = snap.active;
        let mut order: Vec<(String, Vec<isize>)> = self.state.pins.iter().map(|p| (p.app.clone(), Vec::new())).collect();
        for w in snap.windows {
            match order.iter_mut().find(|(a, _)| a.eq_ignore_ascii_case(&w.app)) {
                Some((_, ws)) => ws.push(w.hwnd),
                None => order.push((w.app, vec![w.hwnd])),
            }
        }
        let same = order.len() == self.tiles.len() && order.iter().zip(&self.tiles).all(|((a, ws), t)| *a == t.app && *ws == t.windows);
        if same {
            return false;
        }
        let px = self.icon_px;
        // ponytail: icons are extracted here, on the UI thread, once per app; P2 moves it to a worker.
        self.tiles = order
            .into_iter()
            .map(|(app, windows)| {
                let img = self.icons.entry(app.clone()).or_insert_with(|| icon(&app, px).unwrap_or_default()).clone();
                AppTile { app, img, windows }
            })
            .collect();
        true
    }

    /// Left click on tile `i`: bring its window up, or start the app.
    pub fn click(&self, i: usize) {
        let Some(t) = self.tiles.get(i) else { return };
        match t.windows.first() {
            Some(&h) => apps::activate(h),
            None => apps::launch(t.app.clone()),
        }
    }
}

/// Icon as a Slint image (apps.rs::icon_png's extraction, minus the PNG round trip).
fn icon(app: &str, px: i32) -> Option<Image> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(app), None).ok()?;
        let bmp = f.GetImage(SIZE { cx: px, cy: px }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK).ok()?;
        let pixels = apps::bitmap_bgra(bmp);
        _ = DeleteObject(HGDIOBJ(bmp.0));
        let (w, h, mut px) = pixels?;
        // BGRA premultiplied -> RGBA straight. No alpha at all means an opaque bitmap.
        let opaque = px.chunks(4).all(|p| p[3] == 0);
        for p in px.chunks_mut(4) {
            p.swap(0, 2);
            let a = p[3] as u32;
            if opaque {
                p[3] = 255
            } else if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255) / a).min(255) as u8
                }
            }
        }
        Some(Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&px, w, h)))
    }
}
