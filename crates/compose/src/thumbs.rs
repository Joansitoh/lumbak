//! Live pictures of other windows, as visuals of our own tree: they move with the glass that holds
//! them, are cut to its corners, and painted content can go over them. Windows keeps what is in
//! them up to date; nothing of ours runs for it.
//!
//! The documented picture (`DwmRegisterThumbnail`) is drawn by Windows over the whole window, square,
//! at a place given in px: it can't follow a spring. So this uses two undocumented doors, which a
//! Windows update may close: a function of dwmapi known only by its number, and a compositor that is
//! a DirectComposition device too. Where either is missing, [`Thumb::new`] fails and there is no
//! picture; the rest of the program works the same.
use crate::glass::{DAMPING, PERIOD};
use crate::{Engine, Screen, Shape};
use lumbak_core::spring::Motion;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::time::Instant;
use windows::Foundation::Metadata::ApiInformation;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::UI::Composition::{CompositionObject, CompositionPropertySet, Compositor, ContainerVisual, Visual};
use windows::Win32::Foundation::{E_FAIL, E_NOTIMPL, HWND, RECT};
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN};
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, Interface, PCSTR, Result, factory, h, w};

/// dwmapi's number 147: (our window, the pictured one, 2, how, the DirectComposition device, the
/// visual it makes, its thumbnail).
type Picture = unsafe extern "system" fn(HWND, HWND, u32, *const DWM_THUMBNAIL_PROPERTIES, *mut c_void, *mut *mut c_void, *mut isize) -> HRESULT;

/// A flag of the properties that is not in the documentation: without it a picture that is a visual
/// can't be changed (E_INVALIDARG).
const ENABLE3D: u32 = 0x400_0000;

/// `IDCompositionDesktopDevice`.
const DESKTOP_DEVICE: GUID = GUID::from_u128(0x5f4633fe_1e08_4cb8_8c75_ce24333f5602);

/// A compositor that is a DirectComposition device too, which is what a picture's visual is made on
/// (`IInteropCompositorFactoryPartner::CreateInteropCompositor`). It does all the usual one does.
pub(crate) fn compositor() -> Result<Compositor> {
    type Make = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
    const FACTORY: GUID = GUID::from_u128(0x22118adf_23f1_4801_bcfa_66cbf48cc51b);
    unsafe {
        let any: IUnknown = factory::<Compositor, IUnknown>()?;
        let (mut f, mut made) = (std::ptr::null_mut(), std::ptr::null_mut());
        any.query(&FACTORY, &mut f).ok()?;
        let _f = IUnknown::from_raw(f);
        // Its first method, after the six of IInspectable: (device, callback, iid, out).
        let table = *(f as *const *const Make);
        (*table.add(6))(f, std::ptr::null_mut(), std::ptr::null_mut(), &Compositor::IID, &mut made).ok()?;
        if made.is_null() { Err(E_FAIL.into()) } else { Ok(Compositor::from_raw(made)) }
    }
}

fn picture() -> Result<Picture> {
    // Only where the number is known to be that function: Windows 11 (contract 14 is its first).
    if !ApiInformation::IsApiContractPresentByMajor(h!("Windows.Foundation.UniversalApiContract"), 14)? {
        return Err(E_NOTIMPL.into());
    }
    unsafe {
        let f = GetProcAddress(LoadLibraryW(w!("dwmapi.dll"))?, PCSTR(147 as _)).ok_or(E_NOTIMPL)?;
        Ok(std::mem::transmute::<unsafe extern "system" fn() -> isize, Picture>(f))
    }
}

/// The box in `at` for a picture of `w` x `h`: whole, centred, in its own proportions, never bigger than
/// the window itself, and on whole px.
fn fit(at: Shape, (w, h): (f32, f32)) -> Shape {
    let k = (at.w / w).min(at.h / h).min(1.0);
    let (w, h) = ((w * k).round().max(1.0), (h * k).round().max(1.0));
    Shape { x: (at.x + (at.w - w) / 2.0).round(), y: (at.y + (at.h - h) / 2.0).round(), w, h, r: at.r }
}

/// One picture as Windows makes it.
pub(crate) struct Print {
    pub id: isize,
    /// Holds the visual, which is Windows' own: touching that one (hiding it) ends the process.
    pub holder: ContainerVisual,
}

/// A whole picture, `w` x `h` px.
pub(crate) fn how((w, h): (i32, i32), opacity: u8) -> DWM_THUMBNAIL_PROPERTIES {
    DWM_THUMBNAIL_PROPERTIES {
        dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY | DWM_TNP_VISIBLE | ENABLE3D,
        rcDestination: RECT { left: 0, top: 0, right: w, bottom: h },
        opacity,
        fVisible: true.into(),
        ..Default::default()
    }
}

/// What the desktop's window shows on that monitor: its wallpaper and its icons, as big as it is.
///
/// The part is told although its window is one over all the monitors: with none, Windows gives that of the first monitor, made as wide as
/// all of them together.
pub(crate) fn wall(monitor: &RECT) -> DWM_THUMBNAIL_PROPERTIES {
    let [x, y] = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN].map(|n| unsafe { GetSystemMetrics(n) });
    let part = RECT { left: monitor.left - x, top: monitor.top - y, right: monitor.right - x, bottom: monitor.bottom - y };
    let how = how((monitor.right - monitor.left, monitor.bottom - monitor.top), 255);
    DWM_THUMBNAIL_PROPERTIES { dwFlags: how.dwFlags | DWM_TNP_RECTSOURCE, rcSource: part, ..how }
}

/// A live picture of a window. It goes away when dropped.
pub struct Thumb {
    comp: Compositor,
    /// The showing window of its screen, and the pictured one.
    on: HWND,
    of: HWND,
    frame: ContainerVisual,
    /// x, y, w, h, r in the glass: the same five numbers a glass has, on the same springs.
    props: CompositionPropertySet,
    moves: RefCell<[Motion; 5]>,
    /// The box it was given, and in it where it is going.
    within: Cell<Shape>,
    to: Cell<Shape>,
    /// The one of the size it has, and under it the one before. That one is needed for the refresh
    /// the new one takes to have something in it.
    // ponytail: two changes of size within a refresh or two may blink; keep more if it ever shows.
    prints: RefCell<Vec<Print>>,
}

impl Print {
    /// Of `w` x `h` px, which is what it should measure on screen: Windows makes a small picture smooth,
    /// while a big one scaled down by our visual has jagged text. And a [`Thumb`] never gives it another
    /// size: Windows does that a refresh before what we change in our tree.
    pub fn new(comp: &Compositor, on: HWND, of: HWND, (w, h): (f32, f32)) -> Result<Self> {
        let how = how((w as i32, h as i32), 255);
        let holder = comp.CreateContainerVisual()?;
        let (mut device, mut made, mut id) = (std::ptr::null_mut(), std::ptr::null_mut(), 0);
        let make = picture()?;
        unsafe {
            comp.query(&DESKTOP_DEVICE, &mut device).ok()?;
            let device = IUnknown::from_raw(device);
            make(on, of, 2, &how, device.as_raw(), &mut made, &mut id).ok()?;
            let print = Print { id, holder }; // from here on, dropping it lets the picture go
            if made.is_null() {
                return Err(E_FAIL.into());
            }
            print.holder.Children()?.InsertAtTop(&IUnknown::from_raw(made).cast::<Visual>()?)?;
            Ok(print)
        }
    }
}

impl Drop for Print {
    fn drop(&mut self) {
        unsafe { _ = DwmUnregisterThumbnail(self.id) };
        if let Ok(p) = self.holder.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.holder));
        }
    }
}

/// How big the picture of a window is by itself.
pub(crate) fn size(on: HWND, of: HWND) -> Result<(f32, f32)> {
    let s = unsafe {
        let id = DwmRegisterThumbnail(on, of)?; // shows nothing until it is told where
        let s = DwmQueryThumbnailSourceSize(id);
        _ = DwmUnregisterThumbnail(id);
        s?
    };
    if s.cx > 0 && s.cy > 0 { Ok((s.cx as f32, s.cy as f32)) } else { Err(E_FAIL.into()) }
}

impl Thumb {
    /// Of the window `of`, for what is on `screen`, fitted in `at`: a box in px of whatever will hold
    /// it ([`Thumb::visual`] goes into a glass, or under a screen), and how round the picture's
    /// corners are. Fails if Windows has no picture of it: show the panel without.
    ///
    /// A minimised window gives the last it showed, at its full size. One that has never shown anything
    /// (started minimised) may give a stub or an error; a picture is never scaled up.
    pub fn new(engine: &Engine, screen: &Screen, of: isize, at: Shape) -> Result<Self> {
        let (comp, on, of) = (engine.comp.clone(), screen.showing(), HWND(of as _));
        let (within, at) = (Cell::new(at), fit(at, size(on, of)?));
        let props = comp.CreatePropertySet()?;
        for (name, v) in at.numbers() {
            props.InsertScalar(&HSTRING::from(name), v)?;
        }
        let (frame, outline) = (comp.CreateContainerVisual()?, comp.CreateRoundedRectangleGeometry()?);
        tie(&comp, &props, &frame.cast()?, h!("Offset"), "Vector3(p.x, p.y, 0)")?;
        tie(&comp, &props, &outline.cast()?, h!("Size"), "Vector2(p.w, p.h)")?;
        tie(&comp, &props, &outline.cast()?, h!("CornerRadius"), "Vector2(p.r, p.r)")?;
        frame.SetClip(&comp.CreateGeometricClipWithGeometry(&outline)?)?;
        let moves = RefCell::new(at.numbers().map(|(_, v)| Motion::rest(v)));
        let thumb = Thumb { comp, on, of, frame, props, moves, within, to: Cell::new(at), prints: RefCell::default() };
        thumb.print((at.w, at.h))?;
        Ok(thumb)
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.frame
    }

    /// The pictured window.
    pub fn of(&self) -> isize {
        self.of.0 as isize
    }

    /// Where it is going, in what holds it.
    pub fn to(&self) -> Shape {
        self.to.get()
    }

    /// Fade to `opacity` (0 to 1), from `from` if given: a short one.
    pub fn fade(&self, from: Option<f32>, opacity: f32) -> Result<()> {
        let fade = self.comp.CreateScalarKeyFrameAnimation()?;
        if let Some(from) = from {
            fade.InsertKeyFrame(0.0, from)?;
        }
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: 1_600_000 })?;
        self.frame.StartAnimation(h!("Opacity"), &fade)
    }

    /// A picture of that size over the one there is. It always fills the frame, whatever its size.
    fn print(&self, (w, h): (f32, f32)) -> Result<()> {
        let new = Print::new(&self.comp, self.on, self.of, (w, h))?;
        tie(&self.comp, &self.props, &new.holder.cast()?, h!("Scale"), &format!("Vector3(p.w / {w}, p.h / {h}, 1)"))?;
        self.frame.Children()?.InsertAtTop(&new.holder)?;
        let mut prints = self.prints.borrow_mut();
        prints.push(new);
        let before = prints.len().saturating_sub(2);
        prints.drain(..before);
        Ok(())
    }

    /// Another picture, over the one there is, now that the window has settled. Windows makes one to the scale the window has at that
    /// moment, and keeps it: made while it comes back from being minimised, when it is still a strip, it is a corner of the window blown up.
    pub fn again(&self) -> Result<()> {
        let was = self.to.get();
        self.go(self.within.get())?;
        if (self.to.get().w, self.to.get().h) == (was.w, was.h) {
            self.print((was.w, was.h))?;
        }
        // (The same picture coming in over itself isn't seen; over a wrong one it isn't a cut.)
        let prints = self.prints.borrow();
        let Some(new) = prints.last() else { return Ok(()) };
        let fade = self.comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(0.0, 0.0)?;
        fade.InsertKeyFrame(1.0, 1.0)?;
        fade.SetDuration(TimeSpan { Duration: 1_200_000 })?;
        new.holder.StartAnimation(h!("Opacity"), &fade)
    }

    /// Go to this box on the springs a glass moves with: told in the same turn as [`Glass::go`], both
    /// arrive as one, without a blink. When the pictured window changes size, say it again with
    /// the box it has: until then the picture is stretched to the proportions it had.
    // ponytail: the same few lines as `Glass::go`; one function for both when a third thing moves.
    pub fn go(&self, at: Shape) -> Result<()> {
        self.within.set(at);
        let to = fit(at, size(self.on, self.of)?);
        let was = self.to.get();
        if (to.w, to.h) != (was.w, was.h) {
            self.print((to.w, to.h))?;
        }
        self.to.set(to);
        let now = Instant::now();
        let number = |v: f32| PropertyValue::CreateSingle(v)?.cast::<IReference<f32>>();
        for (i, ((name, end), (_, before))) in to.numbers().into_iter().zip(was.numbers()).enumerate() {
            if end == before {
                continue; // it goes there already
            }
            let from = self.moves.borrow_mut()[i].go(now, end, DAMPING, PERIOD);
            let spring = self.comp.CreateSpringScalarAnimation()?;
            spring.SetInitialValue(&number(from.from)?)?;
            spring.SetInitialVelocity(from.velocity)?;
            spring.SetFinalValue(&number(end)?)?;
            spring.SetDampingRatio(DAMPING)?;
            spring.SetPeriod(TimeSpan { Duration: (PERIOD * 1e7) as i64 })?;
            self.props.StartAnimation(&HSTRING::from(name), &spring)?;
        }
        Ok(())
    }
}

/// `what`'s `property` follows `to`, written with the numbers in `props` as p.x, p.y...
fn tie(comp: &Compositor, props: &CompositionPropertySet, what: &CompositionObject, property: &HSTRING, to: &str) -> Result<()> {
    let e = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
    e.SetReferenceParameter(h!("p"), props)?;
    what.StartAnimation(property, &e)
}

impl Drop for Thumb {
    fn drop(&mut self) {
        if let Ok(p) = self.frame.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.frame));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_whole_centred_and_never_bigger() {
        let at = Shape { x: 10.0, y: 20.0, w: 200.0, h: 100.0, r: 0.0 };
        let fits = |w, h| {
            let f = fit(at, (w, h));
            (f.x, f.y, f.w, f.h)
        };
        assert_eq!(fits(2000.0, 1000.0), (10.0, 20.0, 200.0, 100.0)); // its shape: fills it
        assert_eq!(fits(1000.0, 1000.0), (60.0, 20.0, 100.0, 100.0)); // tall: room at the sides
        assert_eq!(fits(4000.0, 1000.0), (10.0, 45.0, 200.0, 50.0)); // wide: above and below
        assert_eq!(fits(100.0, 40.0), (60.0, 50.0, 100.0, 40.0)); // small: as it is
        assert_eq!(fits(9000.0, 1.0), (10.0, 70.0, 200.0, 1.0)); // a sliver is still there
    }
}
