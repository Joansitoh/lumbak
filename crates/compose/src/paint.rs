//! Painting: text, glyphs, pictures and rounded boxes, drawn by Direct2D and DirectWrite into
//! composition surfaces. We paint when content changes and never otherwise; showing it, moving it
//! and blending it is the compositor's work.
//!
//! The device is WARP, Windows' software rasteriser: a hardware one loads the card's driver into the
//! process (tens of MB, a dozen threads) to draw pictures this small and this rare.
use crate::cloth::Cloth;
use crate::{Engine, Shape, Swing, tint};
use lumbak_core::mail::marks::Layer;
use lumbak_core::svg::{self, Step};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows::Foundation::{IReference, PropertyValue, Size, TimeSpan};
use windows::Graphics::DirectX::{DirectXAlphaMode, DirectXPixelFormat};
use windows::UI::Color;
use windows::UI::Composition::{AnimationDelayBehavior, AnimationIterationBehavior, CompositionDrawingSurface, CompositionGraphicsDevice, CompositionStretch, CompositionSurfaceBrush, Compositor, SpriteVisual};
use windows::Win32::Foundation::{E_FAIL, E_INVALIDARG, HMODULE, POINT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U, D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_FILL_MODE_ALTERNATE, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT};
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
use windows::Win32::Graphics::Direct3D11::{D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device};
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, IDXGIDevice3};
use windows::Win32::Graphics::Imaging::{CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory, WICBitmapCacheOnLoad};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::WinRT::Composition::{ICompositionDrawingSurfaceInterop, ICompositionGraphicsDeviceInterop, ICompositorInterop};
use windows::core::{BOOL, HSTRING, Interface, Result, h, w};
use windows_numerics::{Matrix3x2, Vector2, Vector3};

/// What a [`Surface`] is painted with. Its origin is the surface's top left corner, in physical px.
/// It gets there with a transform: multiply yours by it, don't replace it.
pub use windows::Win32::Graphics::Direct2D::ID2D1DeviceContext as Context;

/// The device everything is painted on, and the fonts. One per program: each device costs memory.
pub struct Painter {
    pub(crate) comp: Compositor,
    d3d: RefCell<(ID3D11Device, ID2D1Device)>,
    pub(crate) surfaces: CompositionGraphicsDevice,
    fonts: IDWriteFactory,
    look: IDWriteRenderingParams,
    /// Our own typeface. (None: this Windows can't read one out of a program.)
    inter: Option<IDWriteFontCollection>,
    /// Whether that is what is written with, or Windows' own.
    ours: Cell<bool>,
    /// The accent, and what has it: see `tint.rs`.
    pub(crate) live: tint::Live,
    pub(crate) cloth: Rc<Cloth>,
}

fn device() -> Result<(ID3D11Device, ID2D1Device)> {
    unsafe {
        let mut d3d = None;
        // No worker threads of its own: WARP makes one per core to draw pictures this small.
        let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS;
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, HMODULE::default(), flags, None, D3D11_SDK_VERSION, Some(&mut d3d), None, None)?;
        let d3d = d3d.ok_or(E_FAIL)?;
        let d2d = D2D1CreateDevice(&d3d.cast::<IDXGIDevice>()?, None)?;
        Ok((d3d, d2d))
    }
}

/// Inter's small letters are higher than Segoe UI's, and it is wider: at this much of the size they are as high, so that both
/// look as big and take about the same room.
const ALIKE: f32 = 0.92;

/// Inter, out of the program itself: nothing is installed, nor written anywhere. The file has all that can be
/// written with it, without its private signs, its other shapes of a letter and the names of its glyphs, which only tools read.
fn inter(fonts: &IDWriteFactory) -> Result<IDWriteFontCollection> {
    // (Unpacked once, in some 8 ms, and kept: DirectWrite reads it where it is.)
    static FILE: OnceLock<Vec<u8>> = OnceLock::new();
    let file = FILE.get_or_init(|| crate::unpack(include_bytes!(concat!(env!("OUT_DIR"), "/inter.lzms"))).unwrap_or_default());
    unsafe {
        let fonts: IDWriteFactory5 = fonts.cast()?;
        let loader = fonts.CreateInMemoryFontFileLoader()?;
        fonts.RegisterFontFileLoader(&loader)?;
        // (With somebody who owns it, it is read where it is: without, all of it is copied.)
        let file = loader.CreateInMemoryFontFileReference(&fonts, file.as_ptr().cast(), file.len() as u32, &fonts)?;
        let set = fonts.CreateFontSetBuilder()?;
        set.AddFontFile(&file)?;
        fonts.CreateFontCollectionFromFontSet(&set.CreateFontSet()?)?.cast()
    }
}

impl Painter {
    pub fn new(engine: &Engine) -> Result<Self> {
        unsafe {
            let (d3d, d2d) = device()?;
            let surfaces = engine.comp.cast::<ICompositorInterop>()?.CreateGraphicsDevice(&d2d)?;
            // Windows' own gamma and contrast for grey text, with the natural shapes and widths at
            // every size (left to itself, DirectWrite may choose hinted ones).
            let fonts: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let own: IDWriteRenderingParams1 = fonts.CreateRenderingParams()?.cast()?;
            let look = fonts.cast::<IDWriteFactory1>()?.CreateCustomRenderingParams(
                own.GetGamma(),
                own.GetEnhancedContrast(),
                own.GetGrayscaleEnhancedContrast(),
                own.GetClearTypeLevel(),
                own.GetPixelGeometry(),
                DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
            )?;
            let inter = inter(&fonts).ok();
            _ = engine.cloth.surfaces.set(surfaces.clone());
            Ok(Painter { comp: engine.comp.clone(), d3d: RefCell::new((d3d, d2d)), surfaces, fonts, look: look.cast()?, inter, ours: Cell::new(true), live: Default::default(), cloth: engine.cloth.clone() })
        }
    }

    /// Whether Windows took the device away. Ask when a paint fails and when the displays change.
    pub fn lost(&self) -> bool {
        unsafe { self.d3d.borrow().0.GetDeviceRemovedReason().is_err() }
    }

    /// A new device under the same surfaces. They stay where they are on screen, but what was painted
    /// is gone: the caller paints every [`Surface`] again. [`Text`]s remain good.
    pub fn renew(&self) -> Result<()> {
        let (d3d, d2d) = device()?;
        unsafe { self.surfaces.cast::<ICompositionGraphicsDeviceInterop>()?.SetRenderingDevice(&d2d)? };
        self.d3d.replace((d3d, d2d));
        Ok(())
    }

    /// Nothing will be painted for a while: what the device keeps at hand for the next picture goes, and is made again with it.
    pub fn rest(&self) {
        let (d3d, d2d) = &*self.d3d.borrow();
        unsafe {
            d2d.ClearResources(0);
            if let Ok(dxgi) = d3d.cast::<IDXGIDevice3>() {
                dxgi.Trim();
            }
        }
    }

    /// Write with our own typeface from now on, or with Windows'. Whether that is a change: the [`Text`]s there are stay as
    /// they were made.
    pub fn write_with(&self, ours: bool) -> bool {
        self.ours.replace(ours) != ours
    }

    fn has(&self, family: &HSTRING) -> bool {
        let (mut all, mut at, mut found) = (None, 0, BOOL(0));
        unsafe {
            _ = self.fonts.GetSystemFontCollection(&mut all, false);
            all.is_some_and(|c| c.FindFamilyName(family, &mut at, &mut found).is_ok()) && found.as_bool()
        }
    }
}

/// How many surfaces have been painted since the program started: what has to stay as it is while things
/// only move.
pub static PAINTS: AtomicU32 = AtomicU32::new(0);

/// How something travels: fast at first, with a long soft end; or slowing down all the way.
const FAST: [Vector2; 2] = [Vector2 { X: 0.16, Y: 1.0 }, Vector2 { X: 0.3, Y: 1.0 }];
const EVEN: [Vector2; 2] = [Vector2 { X: 0.33, Y: 1.0 }, Vector2 { X: 0.68, Y: 1.0 }];

/// A painted picture on screen, one px of it per px of the screen. Leaves the tree when dropped.
pub struct Surface {
    pub(crate) surface: CompositionDrawingSurface,
    visual: SpriteVisual,
    size: Cell<(u32, u32)>,
    leans: Cell<f32>,
    /// Where it was put, if nothing has moved it since.
    held: Cell<Option<(f32, f32)>>,
}

impl Surface {
    /// Of `w` x `h` physical px. It shows nothing until it is painted and put somewhere
    /// ([`Glass::hold`](crate::Glass::hold)).
    pub fn new(painter: &Painter, w: u32, h: u32) -> Result<Self> {
        Self::of(&painter.comp, &painter.surfaces, w, h)
    }

    pub(crate) fn of(comp: &Compositor, surfaces: &CompositionGraphicsDevice, w: u32, h: u32) -> Result<Self> {
        let (w, h) = (w.max(1), h.max(1));
        let surface = surfaces.CreateDrawingSurface(Size { Width: w as f32, Height: h as f32 }, DirectXPixelFormat::B8G8R8A8UIntNormalized, DirectXAlphaMode::Premultiplied)?;
        let brush = comp.CreateSurfaceBrushWithSurface(&surface)?;
        brush.SetStretch(CompositionStretch::None)?;
        brush.SetHorizontalAlignmentRatio(0.0)?;
        brush.SetVerticalAlignmentRatio(0.0)?;
        let visual = comp.CreateSpriteVisual()?;
        visual.SetBrush(&brush)?;
        visual.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        Ok(Surface { surface, visual, size: Cell::new((w, h)), leans: Cell::new(0.0), held: Cell::new(None) })
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.visual
    }

    /// In physical px.
    pub fn size(&self) -> (u32, u32) {
        self.size.get()
    }

    /// Its top left corner within what holds it. Whole px: between two, everything in it blurs.
    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.held.set(None);
        self.visual.SetOffset(Vector3 { X: x.round(), Y: y.round(), Z: 0.0 })
    }

    /// Be at `x`, `y` now, whatever was taking it somewhere: for what follows the pointer.
    pub fn put(&self, x: f32, y: f32) -> Result<()> {
        // (By an animation of a moment: a place that is only set, over one that was moving it, may be skipped by the compositor, which
        // doesn't say where that left it.)
        let (x, y) = (x.round(), y.round());
        for (part, to) in [(h!("Offset.X"), x), (h!("Offset.Y"), y)] {
            let there = self.visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
            there.InsertKeyFrame(0.0, to)?;
            there.InsertKeyFrame(1.0, to)?;
            there.SetDuration(TimeSpan { Duration: 10_000 })?;
            self.visual.StartAnimation(part, &there)?;
        }
        self.held.set(Some((x, y)));
        Ok(())
    }

    /// Nothing of what it holds is seen past its sides.
    pub fn cut(&self) -> Result<()> {
        self.visual.SetClip(&self.visual.Compositor()?.CreateInsetClip()?)
    }

    /// Nothing of what it holds is seen left of `left` nor right of `right`, however high or low that is.
    pub fn cut_to(&self, left: f32, right: f32) -> Result<()> {
        const FAR: f32 = 100_000.0;
        let clip = self.visual.Compositor()?.CreateInsetClipWithInsets(left, -FAR, self.size.get().0 as f32 - right, -FAR)?;
        self.visual.SetClip(&clip)
    }

    /// Slide to `x` within what holds it, on a spring of the compositor's.
    // ponytail: `place` while this still runs may be skipped by the compositor (others found:
    // it does not know where an animation left a value). A 1 ms animation instead, if it shows.
    pub fn glide(&self, x: f32) -> Result<()> {
        let spring = crate::sprung(&self.visual.Compositor()?, None, x.round(), (0.9, 0.03))?;
        self.visual.StartAnimation(h!("Offset.X"), &spring)
    }

    /// Slide to `x`, `y` within what holds it, on a spring of the compositor's that doesn't swing past.
    pub fn slide(&self, x: f32, y: f32) -> Result<()> {
        self.slide_as(x, y, Swing::like((0.92, 0.038)))
    }

    /// The same as `swing` says: that of what it goes with.
    pub fn slide_as(&self, x: f32, y: f32, swing: Swing) -> Result<()> {
        let ((damping, period), held) = (swing.feel(), self.held.take());
        for (part, to, from) in [(h!("Offset.X"), x, held.map(|h| h.0)), (h!("Offset.Y"), y, held.map(|h| h.1))] {
            // (A spring that has no way to go would leave it where the compositor saw it last.)
            if from == Some(to.round()) {
                continue;
            }
            let spring = crate::sprung(&self.visual.Compositor()?, None, to.round(), (damping, period))?;
            self.visual.StartAnimation(part, &spring)?;
        }
        Ok(())
    }

    /// A short spring from below. The delay and all the motion belong to the compositor.
    pub fn rise_after(&self, wait: u32, by: f32) -> Result<()> {
        if crate::light() {
            return self.enter_after(0, 0.0, by);
        }
        self.appear(i64::from(wait) * 10_000)?;
        let comp = self.visual.Compositor()?;
        let way = comp.CreateScalarKeyFrameAnimation()?;
        // A natural spring has no delay. Sample its path once for the compositor's delayed key frames.
        let spring = lumbak_core::spring::Spring { from: by, to: 0.0, velocity: 0.0, damping: 0.68, period: 0.041 };
        let even = comp.CreateLinearEasingFunction()?;
        for i in 0..24 {
            let at = i as f32 / 24.0;
            way.InsertKeyFrameWithEasingFunction(at, spring.at(0.39 * at).0, &even)?;
        }
        way.InsertKeyFrameWithEasingFunction(1.0, 0.0, &even)?;
        way.SetDelayTime(TimeSpan { Duration: i64::from(wait) * 10_000 })?;
        way.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
        way.SetDuration(TimeSpan { Duration: 3_900_000 })?;
        self.visual.StartAnimation(h!("TransformMatrix._42"), &way)
    }

    /// Give a little, then spring back. Also works while the surface is still rising.
    pub fn bounce(&self, wait: u32) -> Result<()> {
        self.middle()?;
        let way = self.visual.Compositor()?.CreateVector3KeyFrameAnimation()?;
        for (at, v) in [(0.19, 0.955), (0.53, 1.025), (1.0, 1.0)] {
            way.InsertKeyFrame(at, Vector3 { X: v, Y: v, Z: 1.0 })?;
        }
        way.SetDelayTime(TimeSpan { Duration: i64::from(wait) * 10_000 })?;
        way.SetDuration(TimeSpan { Duration: 3_600_000 })?;
        self.visual.StartAnimation(h!("Scale"), &way)
    }

    /// Come in: it appears while it travels the last `dx`, `dy` px to its place. (The way is made
    /// with its anchor, so whatever decides its place, a spring or an expression, is left alone.)
    pub fn enter(&self, dx: f32, dy: f32) -> Result<()> {
        self.appear(300_000)?;
        self.travel(Some((dx, dy)), (0.0, 0.0), 0, 3_200_000, FAST)
    }

    /// Come in `wait` ms from now, to a place that others have to leave first. The way is seen: it
    /// starts with the fade, and more evenly than [`enter`](Self::enter)'s.
    pub fn enter_after(&self, wait: u32, dx: f32, dy: f32) -> Result<()> {
        let wait = wait as i64 * 10_000;
        self.appear(wait)?;
        self.travel(Some((dx, dy)), (0.0, 0.0), wait, 3_200_000, EVEN)
    }

    /// Travel the last `dx`, `dy` px to its place, seen all the way: what was just painted that much further
    /// on doesn't jump there.
    pub fn follow(&self, dx: f32, dy: f32) -> Result<()> {
        self.travel(Some((dx, dy)), (0.0, 0.0), 0, 3_200_000, EVEN)
    }

    fn appear(&self, wait: i64) -> Result<()> {
        let (wait, lasts) = if crate::light() { (wait / 3, 1_000_000) } else { (wait, 1_800_000) };
        let comp = self.visual.Compositor()?;
        let fade = comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(0.0, 0.0)?;
        fade.InsertKeyFrame(1.0, 1.0)?;
        fade.SetDelayTime(TimeSpan { Duration: wait })?;
        fade.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
        fade.SetDuration(TimeSpan { Duration: lasts })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }

    /// Go away: it fades fast while it starts towards `dx`, `dy`. Keep it until it has gone (a
    /// quarter of a second), then drop it.
    pub fn exit(&self, dx: f32, dy: f32) -> Result<()> {
        self.leave()?;
        self.travel(None, (dx, dy), 0, 2_000_000, FAST)
    }

    /// Go away into something smaller that holds it from now on, at `x`, `y` (this one's own corner there): it shrinks
    /// around its middle on its way, and fades at the end. Keep it until it has gone, as for [`exit`](Self::exit).
    pub fn sink(&self, x: f32, y: f32) -> Result<()> {
        self.slide(x, y)?;
        let (comp, (w, h)) = (self.visual.Compositor()?, self.size.get());
        let time = TimeSpan { Duration: 2_600_000 };
        self.visual.SetCenterPoint(Vector3 { X: w as f32 / 2.0, Y: h as f32 / 2.0, Z: 0.0 })?;
        let shrink = comp.CreateVector3KeyFrameAnimation()?;
        shrink.InsertKeyFrameWithEasingFunction(1.0, Vector3 { X: 0.35, Y: 0.35, Z: 1.0 }, &comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?)?;
        shrink.SetDuration(time)?;
        self.visual.StartAnimation(h!("Scale"), &shrink)?;
        let fade = comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(0.4, 1.0)?;
        fade.InsertKeyFrame(1.0, 0.0)?;
        fade.SetDuration(time)?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }

    /// Go in 240 ms from one place to another, each with how big it is there, of its own size: what is in two things, small in one of
    /// them, is seen to go from the one to the other. (`from`, none: from where it is.)
    pub fn fly(&self, from: Option<(f32, f32, f32)>, to: (f32, f32, f32)) -> Result<()> {
        self.fly_after(0, 240, from, to)
    }

    /// The same, `wait` ms from now and in `ms`. Until then it is where it comes from.
    pub fn fly_after(&self, wait: u32, ms: u32, from: Option<(f32, f32, f32)>, (x, y, scale): (f32, f32, f32)) -> Result<()> {
        self.held.set(None);
        self.visual.SetCenterPoint(Vector3::default())?;
        let comp = self.visual.Compositor()?;
        let ease = comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?;
        for (part, was, to) in [(h!("Offset.X"), from.map(|f| f.0), x.round()), (h!("Offset.Y"), from.map(|f| f.1), y.round()), (h!("Scale.X"), from.map(|f| f.2), scale), (h!("Scale.Y"), from.map(|f| f.2), scale)] {
            let way = comp.CreateScalarKeyFrameAnimation()?;
            if let Some(was) = was {
                way.InsertKeyFrame(0.0, was)?;
            }
            way.InsertKeyFrameWithEasingFunction(1.0, to, &ease)?;
            way.SetDuration(TimeSpan { Duration: i64::from(ms) * 10_000 })?;
            if wait > 0 {
                way.SetDelayTime(TimeSpan { Duration: i64::from(wait) * 10_000 })?;
                way.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
            }
            self.visual.StartAnimation(part, &way)?;
        }
        Ok(())
    }

    /// The same as `swing` says: with a glass that goes so, and what is in it.
    pub fn fly_as(&self, from: Option<(f32, f32, f32)>, (x, y, scale): (f32, f32, f32), swing: Swing) -> Result<()> {
        self.held.set(None);
        self.visual.SetCenterPoint(Vector3::default())?;
        let (damping, period) = swing.feel();
        for (part, was, to) in [(h!("Offset.X"), from.map(|f| f.0), x.round()), (h!("Offset.Y"), from.map(|f| f.1), y.round()), (h!("Scale.X"), from.map(|f| f.2), scale), (h!("Scale.Y"), from.map(|f| f.2), scale)] {
            let spring = crate::sprung(&self.visual.Compositor()?, was, to, (damping, period))?;
            self.visual.StartAnimation(part, &spring)?;
        }
        Ok(())
    }

    fn travel(&self, from: Option<(f32, f32)>, to: (f32, f32), wait: i64, ticks: i64, ease: [Vector2; 2]) -> Result<()> {
        let (wait, ticks) = if crate::light() { (wait / 3, ticks / 2) } else { (wait, ticks) };
        let comp = self.visual.Compositor()?;
        let (w, h) = self.size.get();
        let anchor = |(dx, dy): (f32, f32)| Vector2 { X: -dx / w as f32, Y: -dy / h as f32 };
        let ease = comp.CreateCubicBezierEasingFunction(ease[0], ease[1])?;
        let way = comp.CreateVector2KeyFrameAnimation()?;
        if let Some(from) = from {
            way.InsertKeyFrame(0.0, anchor(from))?;
        }
        way.InsertKeyFrameWithEasingFunction(1.0, anchor(to), &ease)?;
        way.SetDuration(TimeSpan { Duration: ticks })?;
        if wait > 0 {
            way.SetDelayTime(TimeSpan { Duration: wait })?;
            way.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
        }
        self.visual.StartAnimation(h!("AnchorPoint"), &way)
    }

    /// Fade to `opacity` (0 to 1), a short one.
    pub fn fade(&self, opacity: f32) -> Result<()> {
        self.fade_after(0, opacity)
    }

    /// The same, `wait` ms from now.
    pub fn fade_after(&self, wait: u32, opacity: f32) -> Result<()> {
        let fade = self.visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDelayTime(TimeSpan { Duration: wait as i64 * 10_000 })?;
        fade.SetDuration(TimeSpan { Duration: 1_200_000 })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }

    /// Take the place of `old`, which is under the same parent, one through the other in `ms`: over it, and
    /// only once it can't be seen through does the old one go (a picture with clear parts would keep it).
    pub fn cross(&self, old: &Surface, ms: u32) -> Result<()> {
        let comp = self.visual.Compositor()?;
        let all = self.visual.Parent()?.Children()?;
        all.Remove(&self.visual)?;
        all.InsertAtTop(&self.visual)?;
        let time = TimeSpan { Duration: ms.max(1) as i64 * 10_000 };
        let come = comp.CreateScalarKeyFrameAnimation()?;
        come.InsertKeyFrame(0.0, 0.0)?;
        come.InsertKeyFrameWithEasingFunction(0.6, 1.0, &comp.CreateLinearEasingFunction()?)?;
        come.SetDuration(time)?;
        self.visual.StartAnimation(h!("Opacity"), &come)?;
        // From however far the old one had come itself; it goes slowly at first.
        let late = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.7, Y: 0.0 }, Vector2 { X: 1.0, Y: 1.0 })?;
        let go = comp.CreateScalarKeyFrameAnimation()?;
        go.InsertKeyFrameWithEasingFunction(1.0, 0.0, &late)?;
        go.SetDuration(time)?;
        old.visual.StartAnimation(h!("Opacity"), &go)
    }

    /// Stand `by` px to the right of its place, wherever that is; it goes there in 200 ms.
    pub fn lean(&self, by: f32) -> Result<()> {
        if self.leans.replace(by) == by {
            return Ok(());
        }
        let comp = self.visual.Compositor()?;
        let way = comp.CreateScalarKeyFrameAnimation()?;
        way.InsertKeyFrameWithEasingFunction(1.0, by, &comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?)?;
        way.SetDuration(TimeSpan { Duration: 2_000_000 })?;
        self.visual.StartAnimation(h!("TransformMatrix._41"), &way)
    }

    /// Shake its head, `by` px to each side and less each time, and be where it was: what was written there isn't it.
    pub fn shake(&self, by: f32) -> Result<()> {
        let comp = self.visual.Compositor()?;
        let (way, ease) = (comp.CreateScalarKeyFrameAnimation()?, comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?);
        for (at, part) in [(0.15, -1.0), (0.38, 0.8), (0.6, -0.5), (0.8, 0.25), (1.0, 0.0)] {
            way.InsertKeyFrameWithEasingFunction(at, by * part, &ease)?;
        }
        way.SetDuration(TimeSpan { Duration: 4_200_000 })?;
        self.visual.StartAnimation(h!("TransformMatrix._41"), &way)
    }

    /// Turn around its middle to that many degrees, slowing down all the way.
    pub fn turn(&self, degrees: f32) -> Result<()> {
        let (comp, (w, h)) = (self.visual.Compositor()?, self.size.get());
        self.visual.SetCenterPoint(Vector3 { X: w as f32 / 2.0, Y: h as f32 / 2.0, Z: 0.0 })?;
        let turn = comp.CreateScalarKeyFrameAnimation()?;
        turn.InsertKeyFrameWithEasingFunction(1.0, degrees, &comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?)?;
        turn.SetDuration(TimeSpan { Duration: 2_600_000 })?;
        self.visual.StartAnimation(h!("RotationAngleInDegrees"), &turn)
    }

    /// Turn round and round, a turn each 0.9 s; or stop where it began, slowing down from wherever it is.
    pub fn spin(&self, goes: bool) -> Result<()> {
        let (comp, (w, h)) = (self.visual.Compositor()?, self.size.get());
        self.visual.SetCenterPoint(Vector3 { X: w as f32 / 2.0, Y: h as f32 / 2.0, Z: 0.0 })?;
        let turn = comp.CreateScalarKeyFrameAnimation()?;
        if goes {
            turn.InsertKeyFrame(0.0, 0.0)?;
            turn.InsertKeyFrameWithEasingFunction(1.0, 360.0, &comp.CreateLinearEasingFunction()?)?;
            turn.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        } else {
            turn.InsertKeyFrameWithEasingFunction(1.0, 360.0, &comp.CreateCubicBezierEasingFunction(EVEN[0], EVEN[1])?)?;
        }
        turn.SetDuration(TimeSpan { Duration: if goes { 9_000_000 } else { 6_000_000 } })?;
        self.visual.StartAnimation(h!("RotationAngleInDegrees"), &turn)
    }

    /// One turn, and no more.
    pub fn round(&self) -> Result<()> {
        self.visual.SetRotationAngleInDegrees(0.0)?;
        self.spin(false)
    }

    /// Come out of its middle, a little past its size and back.
    pub fn pop(&self) -> Result<()> {
        let comp = self.visual.Compositor()?;
        self.middle()?;
        let one = |v: f32| PropertyValue::CreateSingle(v)?.cast::<IReference<f32>>();
        for part in [h!("Scale.X"), h!("Scale.Y")] {
            let spring = comp.CreateSpringScalarAnimation()?;
            spring.SetInitialValue(&one(0.2)?)?;
            spring.SetFinalValue(&one(1.0)?)?;
            spring.SetDampingRatio(0.55)?;
            spring.SetPeriod(TimeSpan { Duration: 550_000 })?;
            self.visual.StartAnimation(part, &spring)?;
        }
        self.appear(0)
    }

    /// Go back into its middle. Keep it until it has gone, as for [`exit`](Self::exit).
    pub fn shrink(&self) -> Result<()> {
        let comp = self.visual.Compositor()?;
        self.middle()?;
        for part in [h!("Scale.X"), h!("Scale.Y")] {
            let small = comp.CreateScalarKeyFrameAnimation()?;
            small.InsertKeyFrame(1.0, 0.2)?;
            small.SetDuration(TimeSpan { Duration: 1_600_000 })?;
            self.visual.StartAnimation(part, &small)?;
        }
        self.fade(0.0)
    }

    fn middle(&self) -> Result<()> {
        let (w, h) = self.size.get();
        self.visual.SetCenterPoint(Vector3 { X: w as f32 / 2.0, Y: h as f32 / 2.0, Z: 0.0 })
    }

    /// Go away: a quick fade, so that what comes in its place is never read through it.
    pub fn leave(&self) -> Result<()> {
        leave(&self.visual)
    }

    /// Come in place of what left: a moment later, a soft fade while it grows the last bit from
    /// its foot.
    pub fn arrive(&self) -> Result<()> {
        arrive(&self.visual)
    }

    /// The same picture once more, on nothing yet: one goes while the other comes, somewhere else, and nothing is
    /// painted. (What is painted on one later is on both.)
    pub fn twin(&self) -> Result<Surface> {
        let visual = self.visual.Compositor()?.CreateSpriteVisual()?;
        visual.SetBrush(&self.visual.Brush()?)?;
        visual.SetSize(self.visual.Size()?)?;
        Ok(Surface { surface: self.surface.clone(), visual, size: self.size.clone(), leans: Cell::new(0.0), held: Cell::new(None) })
    }

    /// Be as big as what holds it from now on, whatever its own size: its picture covers it, cut from the middle, and nothing is painted.
    pub fn fills(&self) -> Result<()> {
        let brush = self.visual.Brush()?.cast::<CompositionSurfaceBrush>()?;
        brush.SetStretch(CompositionStretch::UniformToFill)?;
        brush.SetHorizontalAlignmentRatio(0.5)?;
        brush.SetVerticalAlignmentRatio(0.5)?;
        self.visual.SetSize(Vector2::default())?;
        self.visual.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })
    }

    /// Paint it again after this if the size changed.
    pub fn resize(&self, w: u32, h: u32) -> Result<()> {
        let (w, h) = (w.max(1), h.max(1));
        if self.size.get() == (w, h) {
            return Ok(());
        }
        unsafe { self.surface.cast::<ICompositionDrawingSurfaceInterop>()?.Resize(SIZE { cx: w as i32, cy: h as i32 })? };
        self.visual.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        self.size.set((w, h));
        Ok(())
    }

    /// Paints all of it anew, from transparent. One surface at a time: `draw` must not paint another.
    pub fn paint(&self, draw: impl FnOnce(&Context) -> Result<()>) -> Result<()> {
        let mut draw = Some(draw);
        self.paints(&mut |dc| draw.take().map_or(Ok(()), |draw| draw(dc)))
    }

    /// (Once in the program and not once for each that paints, which are hundreds.)
    #[inline(never)]
    fn paints(&self, draw: &mut dyn FnMut(&Context) -> Result<()>) -> Result<()> {
        PAINTS.fetch_add(1, Relaxed);
        unsafe {
            let surface: ICompositionDrawingSurfaceInterop = self.surface.cast()?;
            // Windows packs small surfaces into one big one; `at` is where in it this one is.
            let mut at = POINT::default();
            let dc: Context = surface.BeginDraw(None, &mut at)?;
            dc.SetDpi(96.0, 96.0); // a unit is a physical px
            dc.SetTransform(&Matrix3x2::translation(at.x as f32, at.y as f32));
            dc.Clear(None);
            let drawn = draw(&dc);
            // Always, or the device refuses every paint after this one.
            surface.EndDraw()?;
            drawn
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        crate::let_go(&self.visual);
    }
}

/// [`Surface::leave`], for any visual and all it holds.
pub fn leave(visual: &SpriteVisual) -> Result<()> {
    leave_in(visual, 80)
}

/// The same in so many ms: what goes with a big glass, which takes longer.
pub fn leave_in(visual: &SpriteVisual, ms: u32) -> Result<()> {
    let fade = visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
    fade.InsertKeyFrame(1.0, 0.0)?;
    fade.SetDuration(TimeSpan { Duration: ms as i64 * 10_000 })?;
    visual.StartAnimation(h!("Opacity"), &fade)
}

/// The same, and it doesn't grow: what has many glasses in it, which would each be made anew at every size.
pub fn arrive_still(visual: &SpriteVisual) -> Result<()> {
    let fade = visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
    fade.InsertKeyFrame(0.0, 0.0)?;
    fade.InsertKeyFrame(1.0, 1.0)?;
    fade.SetDuration(TimeSpan { Duration: 1_400_000 })?;
    visual.SetScale(Vector3 { X: 1.0, Y: 1.0, Z: 1.0 })?;
    visual.StartAnimation(h!("Opacity"), &fade)
}

/// [`Surface::arrive`], for any visual and all it holds.
pub fn arrive(visual: &SpriteVisual) -> Result<()> {
    let comp = visual.Compositor()?;
    let fade = comp.CreateScalarKeyFrameAnimation()?;
    fade.InsertKeyFrame(0.0, 0.0)?;
    fade.InsertKeyFrame(1.0, 1.0)?;
    if crate::light() {
        // (With its glass, which is there whole: `Glass::turn`. It may have been left smaller.)
        fade.SetDuration(TimeSpan { Duration: 800_000 })?;
        visual.SetScale(Vector3 { X: 1.0, Y: 1.0, Z: 1.0 })?;
        return visual.StartAnimation(h!("Opacity"), &fade);
    }
    fade.SetDelayTime(TimeSpan { Duration: 200_000 })?;
    fade.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    fade.SetDuration(TimeSpan { Duration: 1_100_000 })?;
    let ease = comp.CreateCubicBezierEasingFunction(FAST[0], FAST[1])?;
    let grow = comp.CreateVector3KeyFrameAnimation()?;
    grow.InsertKeyFrame(0.0, Vector3 { X: 0.95, Y: 0.95, Z: 1.0 })?;
    grow.InsertKeyFrameWithEasingFunction(1.0, Vector3 { X: 1.0, Y: 1.0, Z: 1.0 }, &ease)?;
    grow.SetDuration(TimeSpan { Duration: 3_000_000 })?;
    let size = visual.Size()?;
    visual.SetCenterPoint(Vector3 { X: size.X / 2.0, Y: size.Y, Z: 0.0 })?;
    visual.StartAnimation(h!("Opacity"), &fade)?;
    visual.StartAnimation(h!("Scale"), &grow)
}

/// Seen, all of it, now: whatever was bringing it or taking it away.
pub fn stay(visual: &SpriteVisual) -> Result<()> {
    let comp = visual.Compositor()?;
    let (seen, whole) = (comp.CreateScalarKeyFrameAnimation()?, comp.CreateVector3KeyFrameAnimation()?);
    for at in [0.0, 1.0] {
        seen.InsertKeyFrame(at, 1.0)?;
        whole.InsertKeyFrame(at, Vector3 { X: 1.0, Y: 1.0, Z: 1.0 })?;
    }
    seen.SetDuration(TimeSpan { Duration: 10_000 })?;
    whole.SetDuration(TimeSpan { Duration: 10_000 })?;
    visual.StartAnimation(h!("Opacity"), &seen)?;
    visual.StartAnimation(h!("Scale"), &whole)
}

/// A way of writing: typeface, size, weight and colour. Make it once and keep it.
#[derive(Clone)]
pub struct Text {
    fonts: IDWriteFactory,
    look: IDWriteRenderingParams,
    format: IDWriteTextFormat,
    /// Every figure as wide as the others: a number that counts doesn't change the width of what it is in.
    figures: IDWriteTypography,
    colour: Color,
}

impl Text {
    /// The typeface chosen: ours, or Windows' own. `size` in physical px, `weight` from 100 to 900 (400 is regular).
    pub fn new(painter: &Painter, size: f32, weight: u16, colour: Color) -> Result<Self> {
        if let (true, Some(inter)) = (painter.ours.get(), &painter.inter) {
            let text = Self::made(painter, h!("Inter"), Some(inter), size * ALIKE, weight, DWRITE_FONT_STYLE_NORMAL, colour)?;
            unsafe {
                // Its lines are as high as Segoe UI's, and stand where they do: what is laid out for one is for the other.
                text.format.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, size * 1.33, size * 1.079)?;
                // Its titles have a cut of their own, by the size. (Windows 10 before 2004 has no way to ask for it.)
                if let Ok(format) = text.format.cast::<IDWriteTextFormat3>() {
                    format.SetAutomaticFontAxes(DWRITE_AUTOMATIC_FONT_AXES_OPTICAL_SIZE)?;
                }
            }
            return Ok(text);
        }
        // The typeface has a cut for reading and one for titles.
        // ponytail: chosen by physical px, so between 100 and 200 % titles of 20 to 28 px keep the
        // reading cut. Pass the screen's scale if that ever shows.
        let cut = if size > 28.0 { w!("Segoe UI Variable Display") } else { w!("Segoe UI Variable Text") };
        Self::of(painter, unsafe { cut.to_hstring() }, "Segoe UI", size, weight, colour)
    }

    /// Windows' icon font: what it draws are glyphs such as `"\u{E700}"`.
    pub fn glyphs(painter: &Painter, size: f32, colour: Color) -> Result<Self> {
        Self::of(painter, "Segoe Fluent Icons".into(), "Segoe MDL2 Assets", size, 400, colour)
    }

    /// Windows 10's own typeface, by its name.
    pub fn plain(painter: &Painter, size: f32, weight: u16, colour: Color) -> Result<Self> {
        Self::of(painter, "Segoe UI".into(), "Segoe UI", size, weight, colour)
    }

    /// The same, leaning.
    pub fn leaning(painter: &Painter, size: f32, colour: Color) -> Result<Self> {
        Self::cut(painter, "Segoe UI".into(), "Segoe UI", size, 400, DWRITE_FONT_STYLE_ITALIC, colour)
    }

    /// And its icon font.
    pub fn plain_glyphs(painter: &Painter, size: f32, colour: Color) -> Result<Self> {
        Self::of(painter, "Segoe MDL2 Assets".into(), "Segoe Fluent Icons", size, 400, colour)
    }

    /// The typeface of that name, which every Windows has (or Segoe UI where it doesn't).
    pub fn named(painter: &Painter, family: &str, size: f32, weight: u16, colour: Color) -> Result<Self> {
        Self::of(painter, family.into(), "Segoe UI", size, weight, colour)
    }

    /// The same, or that other one where there is no such typeface.
    pub fn either(painter: &Painter, family: &str, or: &str, size: f32, weight: u16, colour: Color) -> Result<Self> {
        Self::of(painter, family.into(), or, size, weight, colour)
    }

    fn of(painter: &Painter, family: HSTRING, or: &str, size: f32, weight: u16, colour: Color) -> Result<Self> {
        Self::cut(painter, family, or, size, weight, DWRITE_FONT_STYLE_NORMAL, colour)
    }

    fn cut(painter: &Painter, family: HSTRING, or: &str, size: f32, weight: u16, style: DWRITE_FONT_STYLE, colour: Color) -> Result<Self> {
        let family = if painter.has(&family) { family } else { or.into() };
        Self::made(painter, &family, None, size, weight, style, colour)
    }

    fn made(painter: &Painter, family: &HSTRING, of: Option<&IDWriteFontCollection>, size: f32, weight: u16, style: DWRITE_FONT_STYLE, colour: Color) -> Result<Self> {
        unsafe {
            let format = painter.fonts.CreateTextFormat(family, of, DWRITE_FONT_WEIGHT(weight as i32), style, DWRITE_FONT_STRETCH_NORMAL, size, w!(""))?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            let dots = painter.fonts.CreateEllipsisTrimmingSign(&format)?;
            format.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &dots)?;
            let figures = painter.fonts.CreateTypography()?;
            figures.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, parameter: 1 })?;
            Ok(Text { fonts: painter.fonts.clone(), look: painter.look.clone(), format, figures, colour })
        }
    }

    fn layout(&self, text: &str, room: f32) -> Result<(IDWriteTextLayout, DWRITE_TEXT_METRICS)> {
        let text: Vec<u16> = text.encode_utf16().collect();
        let mut m = DWRITE_TEXT_METRICS::default();
        unsafe {
            let l = self.fonts.CreateTextLayout(&text, &self.format, room.clamp(0.0, 1e5), 1e5)?;
            // Only the figures: Inter makes a hyphen as wide as one too, and "Wi-Fi" would come apart.
            let figure = |c: &u16| (48..58).contains(c);
            let mut at = 0;
            for run in text.chunk_by(|a, b| figure(a) == figure(b)) {
                if figure(&run[0]) {
                    l.SetTypography(&self.figures, DWRITE_TEXT_RANGE { startPosition: at, length: run.len() as u32 })?;
                }
                at += run.len() as u32;
            }
            l.GetMetrics(&mut m)?;
            Ok((l, m))
        }
    }

    /// The same way of writing in another colour. (It looks for no fonts: cheap, no need to keep it.)
    pub fn tinted(&self, colour: Color) -> Self {
        Text { fonts: self.fonts.clone(), look: self.look.clone(), format: self.format.clone(), figures: self.figures.clone(), colour }
    }

    pub fn colour(&self) -> Color {
        self.colour
    }

    /// The whole px one line of `text` takes: width and height.
    pub fn measure(&self, text: &str) -> Result<(f32, f32)> {
        let (_, m) = self.layout(text, f32::MAX)?;
        Ok((m.widthIncludingTrailingWhitespace.ceil(), m.height.ceil()))
    }

    /// One line with its top left corner at `x`, `y`, ending in an ellipsis if it is wider than `room`
    /// (`f32::MAX`: all of it).
    pub fn draw(&self, dc: &Context, text: &str, x: f32, y: f32, room: f32) -> Result<()> {
        self.ink(dc, &self.layout(text, room)?.0, x, y)
    }

    /// `text` in as many lines of `room` px as it takes, `lines` at most: past them it ends in an ellipsis.
    fn block(&self, text: &str, room: f32, lines: usize) -> Result<(IDWriteTextLayout, f32)> {
        let (most, (layout, mut m)) = (self.measure("0")?.1 * lines as f32, self.layout(text, room)?);
        unsafe {
            layout.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
            layout.SetMaxHeight(most)?;
            layout.GetMetrics(&mut m)?;
        }
        Ok((layout, m.height.ceil().min(most)))
    }

    /// How high that is, px.
    pub fn high(&self, text: &str, room: f32, lines: usize) -> Result<f32> {
        Ok(self.block(text, room, lines)?.1)
    }

    /// Where on that its words are, each from where it begins in `text` (`from`, in order) to the next: one that goes over to
    /// another line has a place on each.
    pub fn places(&self, text: &str, room: f32, lines: usize, from: &[usize]) -> Result<Vec<(usize, Shape)>> {
        let (layout, high) = self.block(text, room, lines)?;
        // (DirectWrite counts as Windows does. A place that is in the middle of a letter is none.)
        let count = |to: usize| text.get(..to).map(|t| t.encode_utf16().count() as u32);
        let mut places = Vec::new();
        for (n, start) in from.iter().enumerate() {
            let (Some(start), Some(end)) = (count(*start), count(from.get(n + 1).copied().unwrap_or(text.len()))) else { continue };
            let (mut found, mut many) = ([DWRITE_HIT_TEST_METRICS::default(); 8], 0);
            if unsafe { layout.HitTestTextRange(start, end.saturating_sub(start), 0.0, 0.0, Some(&mut found), &mut many) }.is_err() {
                continue; // (in more parts than any word is)
            }
            let seen = found.iter().take(many as usize).filter(|m| m.width > 0.0 && m.top < high);
            places.extend(seen.map(|m| (n, Shape { x: m.left, y: m.top, w: m.width, h: m.height, r: 0.0 })));
        }
        Ok(places)
    }

    /// And drawn, with its top left corner at `x`, `y`.
    pub fn write(&self, dc: &Context, text: &str, (x, y): (f32, f32), room: f32, lines: usize) -> Result<()> {
        self.ink(dc, &self.block(text, room, lines)?.0, x, y)
    }

    fn ink(&self, dc: &Context, layout: &IDWriteTextLayout, x: f32, y: f32) -> Result<()> {
        unsafe {
            // ClearType needs to know the colour behind, and behind us there is glass.
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            dc.SetTextRenderingParams(&self.look);
            let brush = dc.CreateSolidColorBrush(&colour(self.colour), None)?;
            dc.DrawTextLayout(Vector2 { X: x.round(), Y: y.round() }, layout, &brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
        }
        Ok(())
    }
}

/// A few characters that change often (a number that counts), shown without painting: every
/// character they can show is painted once, side by side, and each place on the screen is a window
/// onto that strip, moved to the character it shows. A change is a few numbers given to Windows.
pub struct Digits {
    holder: SpriteVisual,
    places: Vec<(SpriteVisual, CompositionSurfaceBrush)>,
    /// Each character of the strip: where it starts in it, and how wide it is.
    cells: Vec<(char, f32, f32)>,
    high: f32,
    /// What each place shows, and where it stands.
    shown: RefCell<Vec<(Option<char>, f32)>>,
    _strip: Surface,
}

impl Digits {
    /// `places` characters at most, out of those in `of`, written as `text` writes.
    pub fn new(painter: &Painter, text: &Text, of: &str, places: usize) -> Result<Self> {
        let (mut cells, mut wide, mut high) = (Vec::new(), 0.0, 0.0f32);
        for c in of.chars() {
            let (w, h) = text.measure(c.encode_utf8(&mut [0; 4]))?;
            cells.push((c, wide, w));
            (wide, high) = (wide + w, high.max(h));
        }
        let strip = Surface::new(painter, wide as u32, high as u32)?;
        strip.paint(|dc| cells.iter().try_for_each(|(c, x, _)| text.draw(dc, c.encode_utf8(&mut [0; 4]), *x, 0.0, f32::MAX)))?;
        let holder = painter.comp.CreateSpriteVisual()?;
        let mut all = Vec::new();
        for _ in 0..places {
            let brush = painter.comp.CreateSurfaceBrushWithSurface(&strip.surface)?;
            brush.SetStretch(CompositionStretch::None)?;
            brush.SetHorizontalAlignmentRatio(0.0)?;
            brush.SetVerticalAlignmentRatio(0.0)?;
            let place = painter.comp.CreateSpriteVisual()?;
            place.SetBrush(&brush)?;
            holder.Children()?.InsertAtTop(&place)?;
            all.push((place, brush));
        }
        Ok(Digits { holder, shown: RefCell::new(vec![(None, 0.0); places]), places: all, cells, high, _strip: strip })
    }

    /// Put it in something (its children) and give it its place there.
    pub fn visual(&self) -> &SpriteVisual {
        &self.holder
    }

    /// Its top left corner within what holds it, in whole px.
    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.holder.SetOffset(Vector3 { X: x.round(), Y: y.round(), Z: 0.0 })
    }

    /// Fade to `opacity` (0 to 1), a short one.
    pub fn fade(&self, opacity: f32) -> Result<()> {
        let fade = self.holder.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: 1_600_000 })?;
        self.holder.StartAnimation(h!("Opacity"), &fade)
    }

    /// How high a character is, px.
    pub fn high(&self) -> f32 {
        self.high
    }

    /// How wide `text` is as shown here, px: for what has to end at a place.
    pub fn wide(&self, text: &str) -> f32 {
        text.chars().filter_map(|c| self.cells.iter().find(|cell| cell.0 == c)).map(|cell| cell.2).sum()
    }

    /// Show `text`, from the left. A character that isn't in the strip, and a place past the text's
    /// end, show nothing. Only the places that change are touched.
    pub fn show(&self, text: &str) -> Result<()> {
        let (mut shown, mut chars, mut x) = (self.shown.borrow_mut(), text.chars(), 0.0);
        for ((place, brush), was) in self.places.iter().zip(shown.iter_mut()) {
            let c = chars.next();
            let (left, w) = c.and_then(|c| self.cells.iter().find(|cell| cell.0 == c)).map_or((0.0, 0.0), |cell| (cell.1, cell.2));
            if *was != (c, x) {
                brush.SetOffset(Vector2 { X: -left, Y: 0.0 })?;
                place.SetSize(Vector2 { X: w, Y: self.high })?;
                place.SetOffset(Vector3 { X: x, Y: 0.0, Z: 0.0 })?;
                *was = (c, x);
            }
            x += w;
        }
        Ok(())
    }
}

pub(crate) fn colour(c: Color) -> D2D1_COLOR_F {
    let f = |v: u8| v as f32 / 255.0;
    D2D1_COLOR_F { r: f(c.R), g: f(c.G), b: f(c.B), a: f(c.A) }
}

/// A box with round corners, filled: a highlight, an indicator.
pub fn fill(dc: &Context, at: Shape, tint: Color) -> Result<()> {
    let r = at.r.min(at.w / 2.0).min(at.h / 2.0);
    let rect = D2D_RECT_F { left: at.x, top: at.y, right: at.x + at.w, bottom: at.y + at.h };
    unsafe {
        let brush = dc.CreateSolidColorBrush(&colour(tint), None)?;
        dc.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &brush);
    }
    Ok(())
}

/// The outline of that box in dashes, `thick` px, all of it within the box: a place where something can be put.
pub fn dashed(dc: &Context, at: Shape, tint: Color, thick: f32) -> Result<()> {
    let half = thick / 2.0;
    let r = (at.r.min(at.w / 2.0).min(at.h / 2.0) - half).max(0.0);
    let rect = D2D_RECT_F { left: at.x + half, top: at.y + half, right: at.x + at.w - half, bottom: at.y + at.h - half };
    unsafe {
        let style = D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, dashStyle: D2D1_DASH_STYLE_CUSTOM, ..Default::default() };
        // (In times the line is thick.)
        let style = dc.GetFactory()?.CreateStrokeStyle(&style, Some(&[3.0, 4.0]))?;
        let brush = dc.CreateSolidColorBrush(&colour(tint), None)?;
        dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &brush, thick, &style);
    }
    Ok(())
}

/// The outline of that box, `thick` px, all of it within the box.
pub fn ring(dc: &Context, at: Shape, tint: Color, thick: f32) -> Result<()> {
    let half = thick / 2.0;
    let r = (at.r.min(at.w / 2.0).min(at.h / 2.0) - half).max(0.0);
    let rect = D2D_RECT_F { left: at.x + half, top: at.y + half, right: at.x + at.w - half, bottom: at.y + at.h - half };
    unsafe {
        let brush = dc.CreateSolidColorBrush(&colour(tint), None)?;
        dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &brush, thick, None);
    }
    Ok(())
}

/// The colours of a gradient, for a brush of Direct2D's.
fn stops(dc: &Context, colours: &[(f32, Color)]) -> Result<ID2D1GradientStopCollection> {
    let stops: Vec<D2D1_GRADIENT_STOP> = colours.iter().map(|(at, c)| D2D1_GRADIENT_STOP { position: *at, color: colour(*c) }).collect();
    unsafe { dc.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) }
}

/// A box with round corners filled with a gradient from its top to its foot.
pub fn shaded(dc: &Context, at: Shape, colours: &[(f32, Color)]) -> Result<()> {
    graded(dc, at, Vector2 { X: at.x, Y: at.y + at.h }, colours)
}

/// The same from its left to its right.
pub fn washed(dc: &Context, at: Shape, colours: &[(f32, Color)]) -> Result<()> {
    graded(dc, at, Vector2 { X: at.x + at.w, Y: at.y }, colours)
}

/// From its top left corner to there.
fn graded(dc: &Context, at: Shape, to: Vector2, colours: &[(f32, Color)]) -> Result<()> {
    let r = at.r.min(at.w / 2.0).min(at.h / 2.0);
    let rect = D2D_RECT_F { left: at.x, top: at.y, right: at.x + at.w, bottom: at.y + at.h };
    unsafe {
        let way = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: at.x, Y: at.y }, endPoint: to };
        let brush = dc.CreateLinearGradientBrush(&way, None, &stops(dc, colours)?)?;
        dc.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &brush);
    }
    Ok(())
}

/// The ellipse that fits in `at`, its colours from `light` (where in it, 0 to 1 across and down) to its edge.
pub fn ball(dc: &Context, at: Shape, light: (f32, f32), colours: &[(f32, Color)]) -> Result<()> {
    let (centre, radii) = (Vector2 { X: at.x + at.w / 2.0, Y: at.y + at.h / 2.0 }, (at.w / 2.0, at.h / 2.0));
    unsafe {
        let from = Vector2 { X: at.w * (light.0 - 0.5), Y: at.h * (light.1 - 0.5) };
        let way = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: centre, gradientOriginOffset: from, radiusX: radii.0, radiusY: radii.1 };
        let brush = dc.CreateRadialGradientBrush(&way, None, &stops(dc, colours)?)?;
        dc.FillEllipse(&D2D1_ELLIPSE { point: centre, radiusX: radii.0, radiusY: radii.1 }, &brush);
    }
    Ok(())
}

/// The same with nothing from one place across it to another: what goes there is told apart from it.
pub fn fill_but(dc: &Context, at: Shape, (from, to): (f32, f32), tint: Color) -> Result<()> {
    for (left, right) in [(at.x, from), (to, at.x + at.w)].into_iter().filter(|(left, right)| right > left) {
        unsafe { dc.PushAxisAlignedClip(&D2D_RECT_F { left, top: at.y, right, bottom: at.y + at.h }, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
        let filled = fill(dc, at, tint);
        unsafe { dc.PopAxisAlignedClip() };
        filled?;
    }
    Ok(())
}

/// A picture of `w` x `h` px, premultiplied BGRA in rows from the top, scaled to `size` at `at`.
pub fn picture(dc: &Context, bgra: &[u8], (w, h): (u32, u32), at: (f32, f32), size: (f32, f32)) -> Result<()> {
    // Direct2D reads as many bytes as the size says.
    if w == 0 || h == 0 || bgra.len() as u64 != w as u64 * h as u64 * 4 {
        return Err(E_INVALIDARG.into());
    }
    let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
    let to = D2D_RECT_F { left: at.0, top: at.1, right: at.0 + size.0, bottom: at.1 + size.1 };
    unsafe {
        let p = D2D1_BITMAP_PROPERTIES1 { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        let bitmap = dc.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(bgra.as_ptr().cast()), w * 4, &p)?;
        dc.DrawBitmap(&bitmap, Some(&to), 1.0, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, None, None);
    }
    Ok(())
}

/// The same picture filling `at`: cut to its shape from the middle, whatever its own, with round corners.
pub fn cover(dc: &Context, bgra: &[u8], (w, h): (u32, u32), at: Shape) -> Result<()> {
    if w == 0 || h == 0 || bgra.len() as u64 != w as u64 * h as u64 * 4 {
        return Err(E_INVALIDARG.into());
    }
    let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
    let scale = (at.w / w as f32).max(at.h / h as f32);
    let (x, y) = (at.x + (at.w - w as f32 * scale) / 2.0, at.y + (at.h - h as f32 * scale) / 2.0);
    let rect = D2D_RECT_F { left: at.x, top: at.y, right: at.x + at.w, bottom: at.y + at.h };
    unsafe {
        let p = D2D1_BITMAP_PROPERTIES1 { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        let bitmap = dc.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(bgra.as_ptr().cast()), w * 4, &p)?;
        let how = D2D1_BITMAP_BRUSH_PROPERTIES1 { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC };
        let place = D2D1_BRUSH_PROPERTIES { opacity: 1.0, transform: Matrix3x2 { M11: scale, M12: 0.0, M21: 0.0, M22: scale, M31: x, M32: y } };
        let brush = dc.CreateBitmapBrush(&bitmap, Some(&how), Some(&place))?;
        dc.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: at.r, radiusY: at.r }, &brush);
    }
    Ok(())
}

/// What `draw` paints on a clear ground of that size, on no window: its px, BGRA.
#[cfg(test)]
pub(crate) fn offscreen(w: u32, h: u32, draw: impl FnOnce(&Context) -> Result<()>) -> Result<impl Fn(usize, usize) -> [u8; 4]> {
    let (_d3d, d2d) = device()?;
    unsafe {
        let dc: Context = d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
        let make = |options| dc.CreateBitmap(D2D_SIZE_U { width: w, height: h }, None, 0, &D2D1_BITMAP_PROPERTIES1 { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, bitmapOptions: options, ..Default::default() });
        let (to, read) = (make(D2D1_BITMAP_OPTIONS_TARGET)?, make(D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW)?);
        dc.SetTarget(&to);
        dc.BeginDraw();
        dc.Clear(None);
        draw(&dc)?;
        dc.EndDraw(None, None)?;
        read.CopyFromBitmap(None, &to, None)?;
        let map = read.Map(D2D1_MAP_OPTIONS_READ)?;
        let bytes = std::slice::from_raw_parts(map.bits, (map.pitch * h) as usize).to_vec();
        Ok(move |x: usize, y: usize| {
            let i = y * map.pitch as usize + x * 4;
            [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]
        })
    }
}

/// Those px in a file, to be looked at.
#[cfg(test)]
pub(crate) fn keep(file: &std::path::Path, w: u32, h: u32, px: impl Fn(usize, usize) -> [u8; 4]) {
    let mut bmp = b"BM".to_vec();
    // (Its height goes negative: the rows are from the top.)
    for word in [54 + w * h * 4, 0, 54, 40, w, (h as i32).wrapping_neg() as u32, 1 | 32 << 16, 0, w * h * 4, 0, 0, 0, 0] {
        bmp.extend(word.to_le_bytes());
    }
    bmp.extend((0..h as usize).flat_map(|y| (0..w as usize).map(move |x| (x, y))).flat_map(|(x, y)| px(x, y)));
    std::fs::write(file, bmp).unwrap();
}

/// Several of those fills, one over another (`lumbak_core::mail::marks`), in a square of `side`.
pub fn mark(dc: &Context, layers: &[Layer], (x, y): (f32, f32), side: f32) -> Result<()> {
    layers.iter().try_for_each(|(rgb, inside, path)| {
        let (air, [_, r, g, b]) = (inside * side / 24.0, rgb.to_be_bytes());
        logo(dc, path, (x + air, y + air), side - 2.0 * air, Color { A: 255, R: r, G: g, B: b })
    })
}

/// The same as a picture: its px, BGRA, premultiplied. For any thread with COM, for it uses no device: Direct2D paints it by itself in the
/// memory of a bitmap, and nothing is kept.
pub fn marked(layers: &[Layer], side: u32) -> Result<Vec<u8>> {
    let mut bgra = vec![0; (side * side * 4) as usize];
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let on = wic.CreateBitmap(side, side, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)?;
        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let how = D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        let dc: Context = factory.CreateWicBitmapRenderTarget(&on, &how)?.cast()?;
        dc.BeginDraw();
        dc.Clear(None);
        let drawn = mark(&dc, layers, (0.0, 0.0), side as f32);
        dc.EndDraw(None, None)?;
        drawn?;
        on.CopyPixels(std::ptr::null(), side * 4, &mut bgra)?;
    }
    Ok(bgra)
}

/// A whole drawing of SVG as a picture of `side` by `side`, BGRA, premultiplied: it keeps its shape and is in the middle. As [`marked`], for any
/// thread with COM. The file is somebody else's: what Direct2D doesn't draw of it (words, filters, scripts, what is elsewhere) isn't there.
pub fn drawing(svg: &[u8], side: u32) -> Result<Vec<u8>> {
    let mut bgra = vec![0; (side * side * 4) as usize];
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let on = wic.CreateBitmap(side, side, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)?;
        let file = wic.CreateStream()?;
        file.InitializeFromMemory(svg)?;
        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let how = D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        let dc: ID2D1DeviceContext5 = factory.CreateWicBitmapRenderTarget(&on, &how)?.cast()?;
        let whole = side as f32;
        let drawing = dc.CreateSvgDocument(&file, D2D_SIZE_F { width: whole, height: whole })?;
        let root = drawing.GetRoot()?;
        // (With a size of its own and no box of its drawing, that size is the box. Without the size it fills what it is given.)
        let boxed = root.IsAttributeSpecified(w!("viewBox"), None).as_bool();
        let own = |name| {
            let mut long = D2D1_SVG_LENGTH::default();
            root.GetAttributeValue2(name, D2D1_SVG_ATTRIBUTE_POD_TYPE_LENGTH, (&raw mut long).cast(), size_of_val(&long) as u32).ok().map(|_| long.value)
        };
        if let (false, Some(width), Some(height)) = (boxed, own(w!("width")), own(w!("height"))) {
            let own = D2D1_SVG_VIEWBOX { x: 0.0, y: 0.0, width, height };
            root.SetAttributeValue2(w!("viewBox"), D2D1_SVG_ATTRIBUTE_POD_TYPE_VIEWBOX, (&raw const own).cast(), size_of_val(&own) as u32)?;
        }
        for name in [w!("width"), w!("height")] {
            _ = root.RemoveAttribute(name);
        }
        dc.BeginDraw();
        dc.Clear(None);
        dc.DrawSvgDocument(&drawing);
        dc.EndDraw(None, None)?;
        on.CopyPixels(std::ptr::null(), side * 4, &mut bgra)?;
    }
    Ok(bgra)
}

/// A logo filled with `tint`, its drawing of 24 by 24 as wide as `wide` with its top left corner at `x`, `y`: `path` is an
/// outline of SVG (`lumbak_core::svg`), where what is inside twice is out. It is paint like any other: drawn once where it
/// goes, sharp at every size, and read again only if that is painted again.
pub fn logo(dc: &Context, path: &str, (x, y): (f32, f32), wide: f32, tint: Color) -> Result<()> {
    let steps = svg::path(path).ok_or(E_INVALIDARG)?;
    let k = wide / 24.0;
    let to = |p: svg::Point| Vector2 { X: x + p.0 * k, Y: y + p.1 * k };
    unsafe {
        let shape = dc.GetFactory()?.CreatePathGeometry()?;
        let pen = shape.Open()?;
        pen.SetFillMode(D2D1_FILL_MODE_ALTERNATE);
        let mut open = false;
        let mut start = Vector2::default();
        for step in steps {
            // (After an end with no move the pen goes on from where that outline began.)
            if !open && !matches!(step, Step::Move(_)) {
                pen.BeginFigure(start, D2D1_FIGURE_BEGIN_FILLED);
                open = true;
            }
            match step {
                Step::Move(p) => {
                    if open {
                        pen.EndFigure(D2D1_FIGURE_END_OPEN);
                    }
                    start = to(p);
                    open = false;
                }
                Step::Line(p) => pen.AddLine(to(p)),
                Step::Curve(a, b, p) => pen.AddBezier(&D2D1_BEZIER_SEGMENT { point1: to(a), point2: to(b), point3: to(p) }),
                Step::Arc { to: p, radii, turned, large, clockwise } => pen.AddArc(&D2D1_ARC_SEGMENT {
                    point: to(p),
                    size: D2D_SIZE_F { width: radii.0 * k, height: radii.1 * k },
                    rotationAngle: turned,
                    sweepDirection: if clockwise { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                    arcSize: if large { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                }),
                Step::Close => {
                    pen.EndFigure(D2D1_FIGURE_END_CLOSED);
                    open = false;
                }
            }
        }
        if open {
            pen.EndFigure(D2D1_FIGURE_END_OPEN);
        }
        pen.Close()?;
        dc.FillGeometry(&shape, &dc.CreateSolidColorBrush(&colour(tint), None)?, None);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Taken out of a slide, put where it goes, and let go there: it is there, not where the slide had it.
    #[test]
    fn what_is_let_go_where_it_goes_is_there() -> Result<()> {
        let engine = crate::Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, crate::Screen::unseen(&engine, 200, 40, 1.0)?);
        let one = Surface::new(&painter, 10, 40)?;
        one.paint(|dc| fill(dc, Shape { x: 0.0, y: 0.0, w: 10.0, h: 40.0, r: 0.0 }, Color { A: 255, R: 255, G: 255, B: 255 }))?;
        one.place(0.0, 0.0)?;
        screen.over(one.visual())?;
        let seen = |ms| crate::shot(&screen, ms).map(|shot| (0..200).find(|x| shot.at(*x, 20)[0] > 200));
        assert_eq!(seen(100)?, Some(0));
        one.slide(100.0, 0.0)?;
        seen(60)?;
        for x in [70.0, 85.0, 100.0] {
            one.put(x, 0.0)?;
        }
        assert_eq!(seen(200)?, Some(100), "in the hand");
        one.slide(20.0, 0.0)?;
        seen(60)?;
        one.put(20.0, 0.0)?;
        one.slide(20.0, 0.0)?;
        assert_eq!(seen(200)?, Some(20));
        one.slide(100.0, 0.0)?;
        assert_eq!(seen(700)?, Some(100));
        Ok(())
    }

    #[test]
    fn a_logo_is_filled_but_where_it_is_inside_twice() -> Result<()> {
        // A square with a hole, whose arcs' answers are written with nothing between: twice as big, 4 px to the right.
        let path = "M2 2h20v20H2zM8 12a4 4 0 118 0 4 4 0 01-8 0z";
        let at = offscreen(60, 48, |dc| logo(dc, path, (4.0, 0.0), 48.0, Color { A: 255, R: 255, G: 0, B: 0 }))?;
        assert_eq!([at(9, 5), at(46, 42), at(14, 24)], [[0, 0, 255, 255]; 3]);
        assert_eq!([at(28, 24), at(5, 24), at(52, 24)], [[0; 4]; 3]);
        assert!(offscreen(1, 1, |dc| logo(dc, "no", (0.0, 0.0), 1.0, Color::default())).is_err());
        Ok(())
    }

    #[test]
    fn paints_measures_and_survives_a_new_device() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let white = Color { A: 255, R: 255, G: 255, B: 255 };
        let text = Text::new(&painter, 14.0, 400, white)?;
        let (short, long) = (text.measure("a")?, text.measure("a much longer label")?);
        assert!(short.0 > 0.0 && short.0 < long.0 && short.1 == long.1);
        assert!(text.layout("a much longer label", 40.0)?.1.width <= 40.0);

        let surface = Surface::new(&painter, 64, 32)?;
        let paint = || surface.paint(|dc| text.draw(dc, "a much longer label", 0.0, 0.0, 64.0));
        paint()?;
        // Pixels that are not there are refused, and the refusal leaves the surface usable.
        assert!(surface.paint(|dc| picture(dc, &[0; 4], (2, 2), (0.0, 0.0), (8.0, 8.0))).is_err());
        // One takes the other's place: the compositor accepts the fades.
        let (other, both) = (Surface::new(&painter, 64, 32)?, painter.comp.CreateSpriteVisual()?);
        both.Children()?.InsertAtTop(surface.visual())?;
        both.Children()?.InsertAtTop(other.visual())?;
        surface.cross(&other, 260)?;
        surface.resize(128, 32)?;
        assert!(!painter.lost());
        painter.renew()?;
        paint()
    }

    #[test]
    fn our_own_typeface_takes_the_place_windows_does() -> Result<()> {
        let painter = Painter::new(&Engine::new()?)?;
        assert!(painter.inter.is_some());
        let of = |size, weight| -> Result<_> {
            let text = Text::new(&painter, size, weight, Color::default())?;
            Ok(["iiii", "0000", "1111", "Reunión 日本 🙂"].map(|says| text.measure(says).unwrap()))
        };
        let (small, heavy, big) = (of(13.0, 400)?, of(13.0, 700)?, of(52.0, 400)?);
        assert!(!painter.write_with(true) && painter.write_with(false));
        let windows = of(13.0, 400)?;
        // Another one, as high, whose figures are all as wide; it has its weights, and its cut for titles (tighter).
        assert!(small[3].0 != windows[3].0 && small[0].1 == windows[0].1, "{small:?} {windows:?}");
        assert!(small[1].0 == small[2].0 && heavy[3].0 > small[3].0);
        assert!(big[3].0 < small[3].0 * 4.0 - 8.0, "{big:?} {small:?}");
        // (A hyphen is no figure.)
        painter.write_with(true);
        let text = Text::new(&painter, 130.0, 400, Color::default())?;
        assert!(text.measure("-")?.0 < text.measure("0")?.0 * 0.85);
        Ok(())
    }

    #[test]
    fn a_gradient_goes_from_its_top_to_its_foot() -> Result<()> {
        let (red, blue) = (Color { A: 255, R: 255, G: 0, B: 0 }, Color { A: 255, R: 0, G: 0, B: 255 });
        let px = offscreen(8, 64, |dc| shaded(dc, Shape { x: 0.0, y: 0.0, w: 8.0, h: 64.0, r: 0.0 }, &[(0.0, red), (1.0, blue)]))?;
        let at = |y| px(4, y);
        assert!(at(1)[2] > 245 && at(62)[0] > 245 && at(32)[0].abs_diff(at(32)[2]) < 12, "{:?} {:?} {:?}", at(1), at(32), at(62));
        Ok(())
    }

    #[test]
    fn a_ball_is_lit_where_it_is_told_and_clear_at_its_corners() -> Result<()> {
        let (white, black) = (Color { A: 255, R: 255, G: 255, B: 255 }, Color { A: 255, R: 0, G: 0, B: 0 });
        let at = offscreen(40, 40, |dc| ball(dc, Shape { x: 0.0, y: 0.0, w: 40.0, h: 40.0, r: 0.0 }, (0.5, 0.25), &[(0.0, white), (1.0, black)]))?;
        assert!(at(20, 10)[0] > 240 && at(20, 38)[0] < 30, "{:?} {:?}", at(20, 10), at(20, 38));
        assert_eq!(at(1, 1), [0; 4]);
        Ok(())
    }

    /// A picture that isn't square fills its place, cut from the middle, and its corners are clear.
    #[test]
    fn a_cover_fills_its_shape() -> Result<()> {
        // 40 x 20: a red band at each end that must not be seen, and green between them.
        let row = |_| (0..40).flat_map(|x| if (10..30).contains(&x) { [0, 255, 0, 255] } else { [0, 0, 255, 255] });
        let bgra: Vec<u8> = (0..20).flat_map(row).collect();
        let px = offscreen(26, 26, |dc| cover(dc, &bgra, (40, 20), Shape { x: 0.0, y: 0.0, w: 26.0, h: 26.0, r: 7.0 }))?;
        assert_eq!([px(0, 0), px(25, 0), px(0, 25), px(25, 25)], [[0; 4]; 4], "the corners");
        for (x, y) in [(13, 13), (3, 13), (22, 13), (13, 1), (13, 24)] {
            let [b, g, r, a] = px(x, y);
            assert!(b < 8 && g > 247 && r < 8 && a == 255, "at {x}, {y}: {:?}", px(x, y));
        }
        Ok(())
    }
}
