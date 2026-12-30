//! Painting: text, glyphs, pictures and rounded boxes, drawn by Direct2D and DirectWrite into
//! composition surfaces. We paint when content changes and never otherwise; showing it, moving it
//! and blending it is the compositor's work.
//!
//! The device is WARP, Windows' software rasteriser: a hardware one loads the card's driver into the
//! process (tens of MB, a dozen threads) to draw pictures this small and this rare.
pub mod chart;
pub mod flag;
pub mod unpack;
pub mod waves;
pub mod words;
mod surface;
pub use surface::*;
mod text;
pub use text::*;
mod shapes;
pub use shapes::*;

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
