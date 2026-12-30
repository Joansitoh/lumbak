//! Lumbi's own pointer: an arrow of the accent with the mascot's head beside it, in a window of its own over everything, that
//! nothing can hit and no picture of the screen has. It goes where it is told by the compositor, along a bent way
//! (`lumbak_core::route`), and nothing of ours runs meanwhile. Its middle is that tip.
use crate::puppet::{Foothold, Puppet};
use crate::{Accent, Context, Halo, Painter, Plate, Surface, Tint, moves, paint};
use lumbak_core::gesture::{Gesture, Key};
use lumbak_core::route;
use std::cell::Cell;
use std::time::{Duration, Instant};
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{Compositor, ContainerVisual, KeyFrameAnimation};
use windows::Win32::Foundation::{COLORREF, HANDLE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use windows::Win32::Graphics::Direct2D::{D2D1_LINE_JOIN_ROUND, D2D1_STROKE_STYLE_PROPERTIES};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Interface, Result, h, w};
use windows_numerics::{Vector2, Vector3};

/// The mascot's side, where its foot is from the tip, and its edge. px at 100 %.
const SIDE: f32 = 34.0;
const FOOT: (f32, f32) = (29.0, 36.0);
const RIM: f32 = 1.6;
/// The arrow from its tip, how round its corners are and its white edge, which make it so much bigger all around.
const ARROW: [(f32, f32); 4] = [(0.0, 0.0), (4.6, 17.0), (8.4, 8.4), (17.0, 4.6)];
const SOFT: f32 = 1.2;
const EDGE: f32 = 1.6;
const AROUND: f32 = 4.0;

/// Where it is going: from where, to where, how big, when it left and how long it takes.
#[derive(Clone, Copy)]
struct Way {
    from: (f32, f32),
    to: (f32, f32),
    left: Instant,
    lasts: Duration,
}

impl Way {
    fn now(&self) -> (f32, f32) {
        route::at(self.from, self.to, if self.lasts.is_zero() { 1.0 } else { self.left.elapsed().as_secs_f32() / self.lasts.as_secs_f32() })
    }
}

pub struct Pointer {
    hwnd: HWND,
    _target: DesktopWindowTarget,
    /// The desktop's corner, which all it is told counts from.
    corner: (f32, f32),
    /// What it is painted at, px for one at 100 %.
    scale: f32,
    /// Where it is, how big and how much it leans; and in it, what is squashed around the tip.
    hand: ContainerVisual,
    body: ContainerVisual,
    rim: Vec<Plate>,
    arrow: Surface,
    puppet: Puppet,
    ring: Halo,
    way: Cell<Way>,
    /// The edge of the head is to be seen.
    out: Cell<bool>,
}

impl Pointer {
    /// On all the monitors, painted for the one of most px. Not to be seen until it [comes out](Pointer::rise). An error, too, if
    /// Windows can't leave it out of pictures of the screen: then there is none.
    pub fn new(painter: &Painter, scale: f32, ground: Color, sleep: &Gesture) -> Result<Self> {
        unsafe extern "system" fn nothing(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            unsafe { DefWindowProcW(h, msg, w, l) }
        }
        let comp = &painter.comp;
        let (hwnd, corner) = unsafe {
            let (module, name) = (GetModuleHandleW(None)?, w!("lumbak2-pointer"));
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(nothing), hInstance: module.into(), lpszClassName: name, ..Default::default() });
            let at = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|what| GetSystemMetrics(what));
            // Every click goes to what is below, it is never the window in front, and it isn't in Alt+Tab.
            let ex = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT;
            (CreateWindowExW(ex, name, w!("lumbak"), WS_POPUP | WS_DISABLED, at[0], at[1], at[2], at[3], None, None, Some(module.into()), None)?, (at[0] as f32, at[1] as f32))
        };
        // (From here on, whatever fails, the window goes with it.)
        let owned = Owned(hwnd);
        unsafe {
            SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA)?;
            SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)?;
            // (Nor a full-screen app, however big it is.)
            _ = SetPropW(hwnd, w!("NonRudeHWND"), Some(HANDLE(1 as _)));
        }
        let target = unsafe { comp.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd, false)? };
        let (root, hand, body) = (comp.CreateContainerVisual()?, comp.CreateContainerVisual()?, comp.CreateContainerVisual()?);
        target.SetRoot(&root)?;
        root.Children()?.InsertAtTop(&hand)?;
        hand.Children()?.InsertAtTop(&body)?;
        let ring = Halo::new(painter, (0.0, 0.0), (44.0 * scale, 44.0 * scale, 22.0 * scale), 2.5 * scale, Tint::Live(Accent::Own, 255))?;
        hand.Children()?.InsertAtBottom(ring.visual())?;

        let on = body.Children()?;
        let puppet = Puppet::tended(painter, SIDE * scale, ground, Foothold { mid: FOOT.0 * scale, foot: FOOT.1 * scale, side: SIDE * scale }, sleep)?;
        on.InsertAtTop(puppet.visual())?;
        let long = ((17.0 + 2.0 * AROUND) * scale).ceil() as u32;
        let arrow = Surface::new(painter, long, long)?;
        let tint = painter.live.now.get()[Accent::Own as usize];
        arrow.paint(|dc| draw(dc, scale, tint))?;
        arrow.place(-AROUND * scale, -AROUND * scale)?;
        arrow.visual().SetOpacity(0.0)?;
        on.InsertAtBottom(arrow.visual())?;
        let rim = puppet.rim(painter, RIM * scale, ground)?;
        let way = Way { from: (0.0, 0.0), to: (0.0, 0.0), left: Instant::now(), lasts: Duration::ZERO };
        std::mem::forget(owned);
        Ok(Pointer { hwnd, _target: target, corner, scale, hand, body, rim, arrow, puppet, ring, way: Cell::new(way), out: Cell::new(false) })
    }

    /// Where its tip and how big it is, for its mascot to be there (px of the desktop).
    fn over(&self, home: Foothold) -> ((f32, f32), f32) {
        let k = home.side / (SIDE * self.scale);
        ((home.mid - self.corner.0 - FOOT.0 * self.scale * k, home.foot - self.corner.1 - FOOT.1 * self.scale * k), k)
    }

    /// The mascot alone is there, as big as that, over the one that is there already.
    pub fn rise(&self, home: Foothold) -> Result<()> {
        let (at, k) = self.over(home);
        self.way.set(Way { from: at, to: at, left: Instant::now(), lasts: Duration::ZERO });
        self.hand.SetOffset(Vector3 { X: at.0, Y: at.1, Z: 0.0 })?;
        self.hand.SetScale(Vector3 { X: k, Y: k, Z: 1.0 })?;
        unsafe { SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW) }
    }

    /// Its tip goes to that point of the desktop, on a monitor of that scale, `wait` ms from now. When it is there.
    pub fn go(&self, to: (f32, f32), scale: f32, wait: u32) -> Result<Duration> {
        let lasts = self.goes((to.0 - self.corner.0, to.1 - self.corner.1), scale / self.scale, wait)?;
        if !self.out.replace(true) {
            self.shows(wait + 40, 1.0)?;
        }
        Ok(lasts)
    }

    /// The mascot goes back there, and what it had with it fades on the way. When it is there.
    pub fn home(&self, home: Foothold) -> Result<Duration> {
        let (to, k) = self.over(home);
        self.puppet.play(None)?;
        let lasts = self.goes(to, k, 0)?;
        let fades = (lasts.as_millis() as u32).saturating_sub(190);
        self.out.set(false);
        self.shows(fades, 0.0)?;
        Ok(lasts)
    }

    /// What the bar's mascot doesn't have.
    fn shows(&self, wait: u32, opacity: f32) -> Result<()> {
        self.arrow.fade_after(wait, opacity)?;
        self.rim.iter().try_for_each(|rim| rim.fade_after(wait, opacity))
    }

    fn goes(&self, to: (f32, f32), k: f32, wait: u32) -> Result<Duration> {
        let (from, comp) = (self.way.get().now(), self.hand.Compositor()?);
        let point = |(x, y): (f32, f32)| Vector3 { X: x, Y: y, Z: 0.0 };
        let size = Vector3 { X: k, Y: k, Z: 1.0 };
        if !moves() {
            // It is there, and only comes into sight.
            let lasts = Duration::from_millis(160);
            self.way.set(Way { from: to, to, left: Instant::now(), lasts: Duration::ZERO });
            self.hand.SetOffset(point(to))?;
            self.hand.SetScale(size)?;
            let seen = comp.CreateScalarKeyFrameAnimation()?;
            seen.InsertKeyFrame(0.0, 0.0)?;
            seen.InsertKeyFrame(1.0, 1.0)?;
            seen.SetDuration(lasts.into())?;
            self.hand.StartAnimation(h!("Opacity"), &seen)?;
            return Ok(lasts);
        }
        let (lasts, wait) = (route::lasts(from, to), Duration::from_millis(wait.into()));
        self.way.set(Way { from, to, left: Instant::now() + wait, lasts });
        let timed = |way: KeyFrameAnimation| -> Result<()> {
            way.SetDelayTime(wait.into())?;
            way.SetDuration(lasts.into())
        };
        let (even, soft) = (comp.CreateLinearEasingFunction()?, soft(&comp)?);
        let (offset, scale, lean) = (comp.CreateVector3KeyFrameAnimation()?, comp.CreateVector3KeyFrameAnimation()?, comp.CreateScalarKeyFrameAnimation()?);
        // (With no first one: it leaves from wherever it is seen to be.)
        for n in 1..=24 {
            let part = n as f32 / 24.0;
            offset.InsertKeyFrameWithEasingFunction(part, point(route::at(from, to, part)), &even)?;
        }
        scale.InsertKeyFrameWithEasingFunction(1.0, size, &soft)?;
        lean.InsertKeyFrameWithEasingFunction(0.35, route::leans(from, to), &soft)?;
        lean.InsertKeyFrameWithEasingFunction(1.0, 0.0, &soft)?;
        timed(offset.cast()?)?;
        timed(scale.cast()?)?;
        timed(lean.cast()?)?;
        self.hand.StartAnimation(h!("Offset"), &offset)?;
        self.hand.StartAnimation(h!("Scale"), &scale)?;
        self.hand.StartAnimation(h!("RotationAngleInDegrees"), &lean)?;
        // Its eyes are on where it goes.
        let far = (to.0 - from.0).hypot(to.1 - from.1);
        if far > 1.0 {
            self.puppet.look(Some(((to.0 - from.0) / far, (to.1 - from.1) / far)))?;
        }
        Ok(lasts + wait)
    }

    /// What it plays while it is there.
    pub fn play(&self, gesture: Option<&Gesture>) -> Result<()> {
        if moves() { self.puppet.play(gesture) } else { Ok(()) }
    }

    /// It clicks: it is squashed around its tip, where a soft ring goes out.
    pub fn press(&self) -> Result<()> {
        self.ring.ripple((0.15, 1.0), 460)?;
        if !moves() {
            return Ok(());
        }
        self.puppet.look(Some((-0.8, -1.0)))?;
        let comp = self.body.Compositor()?;
        let (way, soft) = (comp.CreateVector3KeyFrameAnimation()?, soft(&comp)?);
        for (at, x, y) in [(0.28, 0.84, 0.8), (0.62, 1.05, 1.08), (1.0, 1.0, 1.0)] {
            way.InsertKeyFrameWithEasingFunction(at, Vector3 { X: x, Y: y, Z: 1.0 }, &soft)?;
        }
        way.SetDuration(TimeSpan { Duration: 3_000_000 })?;
        self.body.StartAnimation(h!("Scale"), &way)
    }

    /// It types: a few small hops of the head, each with its squash.
    pub fn types(&self) -> Result<()> {
        if !moves() {
            return Ok(());
        }
        self.puppet.look(Some((-0.7, -1.0)))?;
        const DOWN: Key = Key::new(0.0, (0.0, 0.5), 0.0, (1.05, 0.88));
        const UP: Key = Key::new(0.0, (0.0, -2.6), 0.0, (0.98, 1.06));
        const N: Key = Key::new(0.0, (0.0, 0.0), 0.0, (1.0, 1.0));
        let face: Vec<Key> = [N, UP, DOWN, UP, DOWN, UP, DOWN, UP, N].into_iter().enumerate().map(|(n, key)| Key { at: n as f32 / 8.0, ..key }).collect();
        let line: Vec<Key> = (0..=8).map(|n| Key::new(n as f32 / 8.0, (0.0, 0.0), 0.0, (if n % 8 == 0 { 1.0 } else if n % 2 == 1 { 0.55 } else { 1.6 }, 1.0))).collect();
        self.puppet.play(Some(&Gesture::made(1000, false, &[("face", &face), ("line", &line)])))
    }
}

/// The arrow, its tip `AROUND` from the corner: white and then the accent, each with round corners.
fn draw(dc: &Context, scale: f32, tint: Color) -> Result<()> {
    let to = |(x, y): (f32, f32)| Vector2 { X: (x + AROUND) * scale, Y: (y + AROUND) * scale };
    unsafe {
        let factory = dc.GetFactory()?;
        let path = factory.CreatePathGeometry()?;
        let pen = path.Open()?;
        pen.BeginFigure(to(ARROW[0]), D2D1_FIGURE_BEGIN_FILLED);
        ARROW[1..].iter().for_each(|p| pen.AddLine(to(*p)));
        pen.EndFigure(D2D1_FIGURE_END_CLOSED);
        pen.Close()?;
        let round = factory.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { lineJoin: D2D1_LINE_JOIN_ROUND, ..Default::default() }, None)?;
        for (tint, more) in [(Color { A: 255, R: 255, G: 255, B: 255 }, SOFT + EDGE), (Color { A: 255, ..tint }, SOFT)] {
            let brush = dc.CreateSolidColorBrush(&paint::colour(tint), None)?;
            dc.DrawGeometry(&path, &brush, 2.0 * more * scale, &round);
            dc.FillGeometry(&path, &brush, None);
        }
    }
    Ok(())
}

/// Windows' window, until somebody has it.
struct Owned(HWND);

impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { _ = DestroyWindow(self.0) };
    }
}

impl Drop for Pointer {
    fn drop(&mut self) {
        drop(Owned(self.hwnd));
    }
}

/// How many px one at 100 % is on the monitor of that point of the desktop.
pub fn scale_at((x, y): (i32, i32)) -> f32 {
    let (mut dpi, mut other) = (96, 0);
    unsafe { _ = GetDpiForMonitor(MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut dpi, &mut other) };
    dpi as f32 / 96.0
}

fn soft(comp: &Compositor) -> Result<windows::UI::Composition::CubicBezierEasingFunction> {
    comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.4, Y: 0.0 }, Vector2 { X: 0.3, Y: 1.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Shot, shot::seen};

    fn root(of: &Pointer) -> Result<ContainerVisual> {
        of.hand.Parent()
    }

    fn made(scale: f32) -> Result<(Engine, Pointer)> {
        let engine = Engine::new()?;
        let sleep = lumbak_core::gesture::read(include_str!("../../../../assets/brand/transparent/sleep.svg")).unwrap();
        let painter = Painter::new(&engine)?;
        painter.recolour([Color { A: 255, R: 0, G: 110, B: 230 }; 3])?;
        let pointer = Pointer::new(&painter, scale, Color { A: 255, R: 31, G: 35, B: 43 }, &sleep)?;
        root(&pointer)?.SetSize(Vector2 { X: 500.0, Y: 300.0 })?;
        // (What it is over, for whoever looks at the pictures. The window itself is never shown.)
        let wall = engine.comp.CreateSpriteVisual()?;
        wall.SetSize(Vector2 { X: 500.0, Y: 300.0 })?;
        wall.SetBrush(&engine.comp.CreateColorBrushWithColor(Color { A: 255, R: 236, G: 240, B: 244 })?)?;
        root(&pointer)?.Children()?.InsertAtBottom(&wall)?;
        let dark = engine.comp.CreateSpriteVisual()?;
        dark.SetSize(Vector2 { X: 250.0, Y: 100.0 })?;
        dark.SetOffset(Vector3 { X: 250.0, Y: 0.0, Z: 0.0 })?;
        dark.SetBrush(&engine.comp.CreateColorBrushWithColor(Color { A: 255, R: 24, G: 26, B: 30 })?)?;
        root(&pointer)?.Children()?.InsertAbove(&dark, &wall)?;
        Ok((engine, pointer))
    }

    /// No click finds it, it is never in front, and Windows leaves it out of pictures of the screen.
    #[test]
    fn nothing_can_hit_it_nor_take_a_picture_of_it() -> Result<()> {
        let (_engine, pointer) = made(1.0)?;
        unsafe {
            let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(pointer.hwnd, GWL_EXSTYLE) as u32);
            assert!(ex.contains(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW));
            assert!(WINDOW_STYLE(GetWindowLongPtrW(pointer.hwnd, GWL_STYLE) as u32).contains(WS_DISABLED));
            let mut affinity = 0;
            GetWindowDisplayAffinity(pointer.hwnd, &mut affinity)?;
            assert_eq!(affinity, WDA_EXCLUDEFROMCAPTURE.0);
            assert!(!IsWindowVisible(pointer.hwnd).as_bool());
        }
        Ok(())
    }

    /// Out of the bar's mascot, to a place, a click there, and back: as big and where the bar's is.
    #[test]
    fn it_comes_out_goes_there_and_comes_back() -> Result<()> {
        let (_engine, pointer) = made(1.5)?;
        let at = |x: f32, y: f32| (x + pointer.corner.0, y + pointer.corner.1);
        let home = Foothold { mid: at(420.0, 0.0).0, foot: at(0.0, 270.0).1, side: 48.0 };
        let shot = |name: &str, ms| -> Result<Shot> {
            let frame = seen(&root(&pointer)?, 500, 300, ms)?;
            frame.keep(name).map_err(windows::core::Error::from)?;
            Ok(frame)
        };
        // (`rise` shows the window: here only what it puts in its place is done.)
        let ((x, y), k) = pointer.over(home);
        pointer.hand.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
        pointer.hand.SetScale(Vector3 { X: k, Y: k, Z: 1.0 })?;
        pointer.way.set(Way { from: (x, y), to: (x, y), left: Instant::now(), lasts: Duration::ZERO });
        let first = shot("pointer-home", 300)?;
        assert!(first.at(408, 258)[2] > 250, "only the mascot, where the bar's is");
        if !moves() {
            return Ok(());
        }
        let lasts = pointer.go(at(100.0, 80.0), 1.5, 0)?;
        assert!((250..=450).contains(&lasts.as_millis()));
        shot("pointer-goes", 130)?;
        let there = shot("pointer-there", 700)?;
        assert!(there.at(107, 87)[..3] == [230, 110, 0] && there.at(94, 74) == first.at(94, 74), "its tip is there: {:?}", there.at(107, 87));
        let face = there.at(154, 119);
        assert!(face[2] > 250 && face[0] > 250, "and the mascot by it: {face:?}");
        pointer.press()?;
        shot("pointer-press", 110)?;
        pointer.types()?;
        shot("pointer-types", 200)?;
        pointer.go(at(300.0, 40.0), 1.0, 0)?;
        shot("pointer-small", 700)?;
        pointer.home(home)?;
        let back = shot("pointer-back", 900)?;
        let differ = first.px.iter().zip(&back.px).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 60)).count();
        // (But for where its eyes look.)
        assert!(differ < 160, "{differ}");
        Ok(())
    }
}
