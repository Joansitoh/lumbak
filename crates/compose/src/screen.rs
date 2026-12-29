//! One monitor: a pair of windows covering all of it, whatever is on it.
//! - The showing window has no surface of its own, holds the tree of visuals and lets every click through.
//! - The input window shows nothing and is cut to what can be clicked; clicks elsewhere reach what is below.
//!
//! Neither is ever resized: a pill grows into a panel inside them, in one commit.
use crate::{Engine, Shape};
use crate::cloth::Cloth;
use crate::lens::Lens;
use lumbak_core::edge::Edge;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use windows::UI::Composition::{ContainerVisual, Visual};
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::Win32::Foundation::{COLORREF, HANDLE, HWND, RECT};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, EnumDisplayMonitors, RGN_OR, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, SetWindowRgn};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::core::BOOL;
use windows::core::{Interface, Param, Result, w};

unsafe extern "system" fn showing(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // (Windows would destroy it, and the bar be gone with the program still running.)
    if msg == WM_CLOSE {
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(h, msg, w, l) }
}

pub struct Screen {
    showing: HWND,
    input: HWND,
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    /// What its liquid glasses share, while there is one.
    lens: RefCell<Weak<Lens>>,
    /// The monitor, in screen px.
    pub rect: RECT,
    /// Physical px per logical one.
    pub scale: f32,
    /// The edge what is on it comes from: said before anything is made on it. Boxes are laid out as for the bottom and
    /// [turned](Screen::turn) (`lumbak_core::edge`); what they hold is not.
    pub edge: Edge,
    /// What the monitor is known by: whoever makes the bars says it.
    pub id: String,
    /// The common window that stayed over ours though they were raised (0: none): in one of the layers Windows keeps for itself.
    beyond: Cell<isize>,
}

impl Screen {
    /// One per monitor, the main one first. `input` is the procedure of their input windows: it
    /// must only write down what happened.
    pub fn all(engine: &Engine, input: WNDPROC) -> Result<Vec<Self>> {
        unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, to: LPARAM) -> BOOL {
            unsafe { (*(to.0 as *mut Vec<HMONITOR>)).push(m) };
            true.into()
        }
        unsafe {
            let module = GetModuleHandleW(None)?;
            let class = |name, proc| WNDCLASSW { lpfnWndProc: proc, hInstance: module.into(), lpszClassName: name, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), ..Default::default() };
            RegisterClassW(&class(w!("lumbak2-showing"), Some(showing)));
            RegisterClassW(&class(w!("lumbak2-input"), input));
            let mut monitors: Vec<HMONITOR> = Vec::new();
            _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut monitors as isize));
            let mut screens = monitors.into_iter().map(|m| Self::on(engine, m)).collect::<Result<Vec<_>>>()?;
            lumbak_core::order::few(&mut screens, |s| (s.rect.left, s.rect.top) != (0, 0)); // the main one is at 0, 0
            Ok(screens)
        }
    }

    /// For tests: a monitor that isn't there, that many px big. Its windows are never shown, and far off the desktop.
    #[doc(hidden)]
    pub fn unseen(engine: &Engine, wide: i32, high: i32, scale: f32) -> Result<Self> {
        const FAR: i32 = -30_000;
        unsafe {
            let module = GetModuleHandleW(None)?;
            for name in [w!("lumbak2-showing"), w!("lumbak2-input")] {
                RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(showing), hInstance: module.into(), lpszClassName: name, ..Default::default() });
            }
            Self::made(engine, RECT { left: FAR, top: FAR, right: FAR + wide, bottom: FAR + high }, scale)
        }
    }

    /// For measuring: a small one that is there, on the main monitor. Only the window that shows is seen.
    #[cfg(test)]
    pub(crate) fn small(engine: &Engine, at: RECT) -> Result<Self> {
        let screen = Self::unseen(engine, at.right - at.left, at.bottom - at.top, 1.0)?;
        unsafe { SetWindowPos(screen.showing, Some(HWND_TOPMOST), at.left, at.top, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW)? };
        Ok(screen)
    }

    /// Another pair on this one's monitor, over it and out of sight until told to [show](Screen::show).
    pub fn another(&self, engine: &Engine) -> Result<Self> {
        unsafe { Self::made(engine, self.rect, self.scale) }
    }

    unsafe fn on(engine: &Engine, monitor: HMONITOR) -> Result<Self> {
        unsafe {
            let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            _ = GetMonitorInfoW(monitor, &mut m);
            let (mut dpi, mut _y) = (96, 96);
            _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut _y);
            let screen = Self::made(engine, m.rcMonitor, dpi as f32 / 96.0)?;
            _ = ShowWindow(screen.showing, SW_SHOWNOACTIVATE);
            _ = ShowWindow(screen.input, SW_SHOWNOACTIVATE);
            Ok(screen)
        }
    }

    /// With its windows there, not shown yet.
    unsafe fn made(engine: &Engine, rect: RECT, scale: f32) -> Result<Self> {
        unsafe {
            let module = GetModuleHandleW(None)?;
            // Out of Alt+Tab, never the window in front, over everything; and no surface of its own.
            let ex = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let make = |name| CreateWindowExW(ex, name, w!("lumbak"), WS_POPUP, rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top, None, None, Some(module.into()), None);
            let (showing, input) = (make(w!("lumbak2-showing"))?, make(w!("lumbak2-input"))?);
            for h in [showing, input] {
                // A window as big as the monitor looks like a full-screen app to Windows, which then
                // turns Do not disturb on and tells the bars to hide. This says it is not one.
                _ = SetPropW(h, w!("NonRudeHWND"), Some(HANDLE(1 as _)));
            }
            // Click-through: every click goes to what is below.
            SetWindowLongPtrW(showing, GWL_EXSTYLE, (ex | WS_EX_LAYERED | WS_EX_TRANSPARENT).0 as isize);
            _ = SetLayeredWindowAttributes(showing, COLORREF(0), 255, LWA_ALPHA);

            let root = engine.comp.CreateContainerVisual()?;
            let target = engine.comp.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(showing, false)?;
            target.SetRoot(&root)?;
            let screen = Screen { showing, input, _target: target, root, lens: RefCell::default(), rect, scale, edge: Edge::Bottom, id: String::new(), beyond: Cell::default() };
            screen.reach(&[]);
            Ok(screen)
        }
    }

    /// Where a box laid out for a bar at the bottom goes: there, or as far from the edge there is.
    pub fn turn(&self, at: Shape) -> Shape {
        let [x, y, w, h] = self.edge.turn([at.x, at.y, at.w, at.h], self.deep());
        Shape { x, y, w, h, r: at.r }
    }

    /// And a box of the screen as it would be laid out for the bottom.
    pub fn lay(&self, at: Shape) -> Shape {
        let [x, y, w, h] = self.edge.lay([at.x, at.y, at.w, at.h], self.deep());
        Shape { x, y, w, h, r: at.r }
    }

    /// A point of the screen, as along the bar and how deep.
    pub fn point(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let at = self.lay(Shape { x, y, w: 0.0, h: 0.0, r: 0.0 });
        (at.x, at.y)
    }

    /// How long a bar at its edge can be, px; and how far that edge is from the other one.
    pub fn long(&self) -> f32 {
        self.edge.pair(self.size()).0
    }

    pub fn deep(&self) -> f32 {
        self.edge.pair(self.size()).1
    }

    /// How wide and how high it is, px.
    pub fn size(&self) -> (f32, f32) {
        ((self.rect.right - self.rect.left) as f32, (self.rect.bottom - self.rect.top) as f32)
    }

    /// What is on it counts from its top, for that is what stays: it grows down from the top edge, or beside a bar at a
    /// side.
    pub fn hangs(&self) -> bool {
        self.edge != Edge::Bottom
    }

    /// The window that takes its pointer: what tells one screen's events from another's.
    pub fn input(&self) -> HWND {
        self.input
    }

    /// The window that shows: Windows ties live pictures to it.
    pub(crate) fn showing(&self) -> HWND {
        self.showing
    }

    pub(crate) fn root(&self) -> &ContainerVisual {
        &self.root
    }

    /// The lens of this monitor, made with its first liquid glass.
    pub(crate) fn lens(&self, cloth: &Cloth) -> Result<Rc<Lens>> {
        if let Some(l) = self.lens.borrow().upgrade() {
            return Ok(l);
        }
        let l = Lens::new(cloth, self.showing, self.rect, self.scale, self.edge)?;
        self.lens.replace(Rc::downgrade(&l));
        Ok(l)
    }

    /// Something of ours is over all the windows of the monitor, and under the glass: it is not to show them.
    pub fn hides(&self, on: bool) {
        if let Some(l) = self.lens.borrow().upgrade() {
            l.hide(on);
        }
    }

    /// The pointer is there, or on nothing of ours: for the edges of liquid glass.
    pub fn light(&self, at: Option<(f32, f32)>) {
        if let Some(l) = self.lens.borrow().upgrade() {
            _ = l.light(at);
        }
    }

    /// The window that shows, there or not. Without it Windows can hand the screen straight to a
    /// full-screen app.
    pub fn show(&self, on: bool) {
        Self::raise(self.showing, on);
        if let Some(l) = self.lens.borrow().upgrade() {
            l.show(on);
        }
    }

    /// What it shows is in no capture, recording nor shared screen of anybody's, or in all again: there is something secret on it.
    pub fn veil(&self, on: bool) {
        unsafe { _ = SetWindowDisplayAffinity(self.showing, if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE }) };
    }

    /// The window that takes the pointer, there or not.
    pub fn listen(&self, on: bool) {
        Self::raise(self.input, on);
    }

    /// Coming back, over everything again: a full-screen app that leaves may leave a window there.
    fn raise(h: HWND, on: bool) {
        let still = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        unsafe { _ = SetWindowPos(h, on.then_some(HWND_TOPMOST), 0, 0, 0, 0, if on { still | SWP_SHOWWINDOW } else { still | SWP_NOZORDER | SWP_HIDEWINDOW }) };
    }

    /// Over everything again, if a common window got above: Windows puts what is always on top behind a full-screen app,
    /// and leaves it there when that one goes.
    pub fn keep_over(&self) {
        self.beyond.set(0);
        self.still_over();
    }

    /// The same, for each time the windows change their order. Raising ours changes it too: with one over them that they
    /// can't pass, that would go round for ever, so that one is tried once.
    pub fn still_over(&self) {
        let over = |h: HWND| unsafe {
            if !IsWindowVisible(h).as_bool() {
                return 0;
            }
            let above = std::iter::successors(GetWindow(h, GW_HWNDPREV).ok(), |&h| GetWindow(h, GW_HWNDPREV).ok());
            // (They change as they are read. No desktop has that many.)
            let common = |h: &HWND| IsWindowVisible(*h).as_bool() && GetWindowLongPtrW(*h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0;
            above.take(2000).find(common).map_or(0, |h| h.0 as isize)
        };
        for h in [self.showing, self.input] {
            climb(&self.beyond, || over(h), || Self::raise(h, true));
        }
    }

    /// Both windows where the monitor is: a display change may have pushed them off it.
    pub fn place(&self) {
        let r = self.rect;
        for h in [self.showing, self.input] {
            unsafe { _ = SetWindowPos(h, Some(HWND_TOPMOST), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE) };
        }
    }

    /// Put `visual` under all there is on this screen: what the whole monitor is covered with.
    pub fn under(&self, visual: impl Param<Visual>) -> Result<()> {
        self.root.Children()?.InsertAtBottom(visual)
    }

    /// Put `visual` over all there is on this screen: what is in the user's hand.
    pub fn over(&self, visual: impl Param<Visual>) -> Result<()> {
        self.root.Children()?.InsertAtTop(visual)
    }

    /// What takes the pointer: these boxes, in px of the window. The rest of the screen is not ours.
    pub fn reach(&self, boxes: &[RECT]) {
        unsafe {
            let all = CreateRectRgn(0, 0, 0, 0);
            for r in boxes {
                let one = CreateRectRgn(r.left, r.top, r.right, r.bottom);
                CombineRgn(Some(all), Some(all), Some(one), RGN_OR);
                _ = DeleteObject(one.into());
            }
            SetWindowRgn(self.input, Some(all), false); // Windows keeps it from here on
        }
    }
}


impl Drop for Screen {
    fn drop(&mut self) {
        crate::empty(&self.root);
        unsafe {
            _ = DestroyWindow(self.input);
            _ = DestroyWindow(self.showing);
        }
    }
}


/// Raise what has a common window `over` it (0: none), unless that one is known to be `beyond` it: it was raised, and it stayed.
fn climb(beyond: &Cell<isize>, over: impl Fn() -> isize, raise: impl FnOnce()) {
    let one = over();
    if one != 0 && one != beyond.get() {
        raise();
        if over() == one {
            beyond.set(one);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many times ours is raised in ten changes of order, with one over it that it passes or not.
    fn raised(passes: bool) -> usize {
        let (beyond, over, times) = (Cell::default(), Cell::new(7), Cell::new(0));
        for _ in 0..10 {
            climb(&beyond, || over.get(), || {
                times.set(times.get() + 1);
                if passes { over.set(0) }
            });
        }
        times.get()
    }

    #[test]
    fn what_it_cannot_pass_is_tried_once() {
        assert_eq!((raised(true), raised(false)), (1, 1));
    }

    #[test]
    fn another_one_over_it_is_tried_too() {
        let (beyond, over, times) = (Cell::new(7), Cell::new(8), Cell::new(0));
        climb(&beyond, || over.get(), || { times.set(1); over.set(7) });
        climb(&beyond, || over.get(), || times.set(2));
        assert_eq!(times.get(), 1);
    }
}
