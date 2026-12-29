//! A monitor in small: a box with its wallpaper and, on it, live pictures of windows in their places. Windows keeps them up to
//! date; nothing of ours runs for it.
//!
//! Those of another virtual desktop have a picture too: Windows cloaks them, and what is cloaked "is still composed"
//! (`DWMWA_CLOAK`).
use crate::flight::show;
use crate::thumbs::{Print, size, wall};
use crate::{Engine, Screen, Shape};
use std::cell::RefCell;
use windows::UI::Composition::{Compositor, ContainerVisual, Visual};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWM_THUMBNAIL_PROPERTIES, DwmUpdateThumbnailProperties};
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
use windows::core::{Interface, Param, Result, w};
use windows_numerics::{Vector2, Vector3};

pub struct Mini {
    comp: Compositor,
    /// The showing window of its screen.
    on: HWND,
    visual: ContainerVisual,
    size: (f32, f32),
    /// Each with its window.
    prints: RefCell<Vec<(HWND, Print)>>,
}

/// ms a picture takes to come.
const COMES: i64 = 180;

impl Mini {
    /// Empty, at `at` of what will hold it. What is in it counts from its corner, and nothing is seen past its edges.
    pub fn new(engine: &Engine, screen: &Screen, at: Shape) -> Result<Self> {
        let comp = engine.comp.clone();
        let visual = comp.CreateContainerVisual()?;
        visual.SetOffset(Vector3 { X: at.x, Y: at.y, Z: 0.0 })?;
        visual.SetSize(Vector2 { X: at.w, Y: at.h })?;
        let r = Vector2 { X: at.r, Y: at.r };
        visual.SetClip(&comp.CreateRectangleClipWithSidesAndRadius(0.0, 0.0, at.w, at.h, r, r, r, r)?)?;
        Ok(Mini { comp, on: screen.showing(), visual, size: (at.w, at.h), prints: RefCell::default() })
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.visual
    }

    /// `what` over all there is in it.
    pub fn hold(&self, what: impl Param<Visual>) -> Result<()> {
        self.visual.Children()?.InsertAtTop(what)
    }

    /// `what` under all there is in it.
    pub fn ground(&self, what: impl Param<Visual>) -> Result<()> {
        self.visual.Children()?.InsertAtBottom(what)
    }

    /// The desktop as it is on that monitor, under all there is in it. Fails where there is none to picture.
    pub fn wall(&self, screen: &Screen) -> Result<()> {
        let desktop = unsafe { FindWindowW(w!("Progman"), None) }?;
        let print = Print::new(&self.comp, self.on, desktop, self.size)?;
        let whole = RECT { left: 0, top: 0, right: self.size.0 as i32, bottom: self.size.1 as i32 };
        unsafe { DwmUpdateThumbnailProperties(print.id, &DWM_THUMBNAIL_PROPERTIES { rcDestination: whole, ..wall(&screen.rect) })? };
        self.visual.Children()?.InsertAtBottom(&print.holder)?;
        self.keep(desktop, print)
    }

    /// The window `of`, over all there is in it. Fails where Windows has no picture of it.
    pub fn window(&self, of: isize, at: Shape) -> Result<()> {
        let of = HWND(of as _);
        size(self.on, of)?;
        let print = Print::new(&self.comp, self.on, of, (at.w.max(1.0), at.h.max(1.0)))?;
        print.holder.SetOffset(Vector3 { X: at.x, Y: at.y, Z: 0.0 })?;
        if at.r > 0.0 {
            let r = Vector2 { X: at.r, Y: at.r };
            print.holder.SetClip(&self.comp.CreateRectangleClipWithSidesAndRadius(0.0, 0.0, at.w, at.h, r, r, r, r)?)?;
        }
        self.visual.Children()?.InsertAtTop(&print.holder)?;
        self.keep(of, print)
    }

    /// The window `of` is not there any more: its picture goes out, and nothing else changes.
    pub fn without(&self, of: isize) -> Result<()> {
        self.prints.borrow().iter().filter(|(window, _)| window.0 as isize == of).try_for_each(|(_, print)| show(&self.comp, &print.holder.cast()?, None, 0.0, 0, COMES))
    }

    fn keep(&self, of: HWND, print: Print) -> Result<()> {
        show(&self.comp, &print.holder.cast()?, Some(0.0), 1.0, 0, COMES)?;
        self.prints.borrow_mut().push((of, print));
        Ok(())
    }
}

impl Drop for Mini {
    fn drop(&mut self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAK, DWMWA_CLOAKED, DwmFlush, DwmGetWindowAttribute, DwmSetWindowAttribute};
    use windows::Win32::Graphics::Gdi::{COLOR_HIGHLIGHT, GetSysColorBrush};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::BOOL;

    /// A window of our own that Windows cloaks, as it does those of other desktops: it gives a picture of it all the same. (What is
    /// in it can't be looked at here: a picture of our tree has none of Windows' own in it, of a cloaked window or of any.)
    #[test]
    fn a_cloaked_window_still_gives_its_picture() -> Result<()> {
        unsafe extern "system" fn does(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            unsafe { DefWindowProcW(h, m, w, l) }
        }
        unsafe {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(does), hbrBackground: GetSysColorBrush(COLOR_HIGHLIGHT), lpszClassName: w!("lumbak2-cloaked"), ..Default::default() });
            // (Far off the desktop besides, in no list, and never in front.)
            let window = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("lumbak2-cloaked"), None, WS_POPUP, -30_000, -30_000, 400, 200, None, None, None, None)?;
            let on = BOOL::from(true);
            DwmSetWindowAttribute(window, DWMWA_CLOAK, (&raw const on).cast(), 4)?;
            _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            DwmFlush()?;
            let mut by = 0u32;
            DwmGetWindowAttribute(window, DWMWA_CLOAKED, (&raw mut by).cast(), 4)?;
            assert_ne!(by, 0, "it is cloaked");
            let engine = Engine::new()?;
            let screen = Screen::unseen(&engine, 400, 300, 1.0)?;
            let mini = Mini::new(&engine, &screen, Shape { x: 100.0, y: 100.0, w: 160.0, h: 90.0, r: 8.0 })?;
            mini.window(window.0 as isize, Shape { x: 20.0, y: 10.0, w: 100.0, h: 50.0, r: 0.0 })?;
            assert!(mini.window(1, Shape::default()).is_err(), "no window at all");
            DestroyWindow(window)
        }
    }
}
