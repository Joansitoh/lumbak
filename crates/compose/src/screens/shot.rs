//! What the compositor makes of a tree of visuals, on no window, as a picture: for [`Still`](crate::Still), and for tests.
use crate::Holds;
use crate::Screen;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::UI::Composition::{CompositionBorderMode, Visual};
use windows::Win32::Foundation::{E_FAIL, HMODULE};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW};
use windows::core::{Interface, Result};
use windows_numerics::Vector2;

/// Rows from the top, each px blue, green, red and how much of it there is.
#[derive(Clone)]
#[doc(hidden)]
pub struct Shot {
    pub w: i32,
    pub h: i32,
    pub px: Vec<[u8; 4]>,
}

impl Shot {
    pub fn at(&self, x: i32, y: i32) -> [u8; 4] {
        self.px[(y * self.w + x) as usize]
    }

    /// Written as `name`.bmp in the folder `LUMBAK_SHOTS` names, for somebody to look at; or nowhere.
    pub fn keep(&self, name: &str) -> std::io::Result<()> {
        let Some(folder) = std::env::var_os("LUMBAK_SHOTS") else { return Ok(()) };
        let mut file = b"BM".to_vec();
        // (Two headers, of 14 and 40 bytes; a height under 0 is rows from the top.)
        for n in [54 + 4 * self.px.len() as i32, 0, 54, 40, self.w, -self.h, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            file.extend(n.to_le_bytes());
        }
        file.extend(self.px.as_flattened());
        std::fs::write(std::path::Path::new(&folder).join(name).with_extension("bmp"), file)
    }
}

/// All there is on that screen, `ms` from now.
#[doc(hidden)]
pub fn shot(screen: &Screen, ms: u64) -> Result<Shot> {
    let (w, h) = (screen.rect.right - screen.rect.left, screen.rect.bottom - screen.rect.top);
    screen.root().SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
    seen(screen.root(), w, h, ms)
}

/// What those screens have at each of `times`, ms from now: the last over the others.
/// (One picture of them all.)
#[doc(hidden)]
pub fn shots(painter: &crate::Painter, screens: &[&Screen], times: &[u64]) -> Result<Vec<Shot>> {
    let (comp, first) = (&painter.comp, screens[0]);
    let (w, h) = (first.rect.right - first.rect.left, first.rect.bottom - first.rect.top);
    screens.iter().for_each(|screen| assert_eq!((screen.rect.right - screen.rect.left, screen.rect.bottom - screen.rect.top), (w, h)));
    let size = Vector2 { X: w as f32, Y: h as f32 };
    // (A tree has one place: each is seen in another through a surface of it, live.)
    let all = comp.CreateContainerVisual()?;
    all.SetSize(size)?;
    for screen in screens {
        screen.root().SetSize(size)?;
        let live = comp.CreateVisualSurface()?;
        live.SetSourceVisual(screen.root())?;
        live.SetSourceSize(size)?;
        let sprite = comp.CreateSpriteVisual()?;
        sprite.SetSize(size)?;
        sprite.SetBrush(&comp.CreateSurfaceBrushWithSurface(&live)?)?;
        all.hold(&sprite)?;
    }
    strip(&all, w, h, times, |_| Ok(()))
}

/// That screen at each of `times`, ms from now; and after the picture of each, `then` with which it was.
#[cfg(test)]
pub(crate) fn film(screen: &Screen, times: &[u64], then: impl FnMut(usize) -> Result<()>) -> Result<Vec<Shot>> {
    let (w, h) = (screen.rect.right - screen.rect.left, screen.rect.bottom - screen.rect.top);
    screen.root().SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
    strip(screen.root(), w, h, times, then)
}

/// All there is in that window, which need not be on screen, `ms` from now. (What is behind it is black.)
#[doc(hidden)]
pub fn shot_of(window: &crate::Window, ms: u64) -> Result<Shot> {
    let at = window.at();
    let (w, h) = (at.right - at.left, at.bottom - at.top);
    window.root.SetRelativeSizeAdjustment(Vector2::default())?;
    window.root.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
    seen(&window.root, w, h, ms)
}

/// `visual`, `w` x `h` px, `ms` from now. (It must have a size.)
pub(crate) fn seen(visual: &impl Interface, w: i32, h: i32, ms: u64) -> Result<Shot> {
    strip(visual, w, h, &[ms], |_| Ok(()))?.pop().ok_or_else(|| E_FAIL.into())
}

/// What takes the pictures, as they change, until it is dropped.
pub(crate) struct Eye {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    pub pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
}

impl Eye {
    /// On `visual`, `w` x `h` px. (It must have a size.)
    pub fn on(visual: &impl Interface, w: i32, h: i32) -> Result<Self> {
        let (mut device, mut ctx) = (None, None);
        unsafe { D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut ctx))? };
        let (device, ctx) = (device.ok_or(E_FAIL)?, ctx.ok_or(E_FAIL)?);
        let winrt: windows::Graphics::DirectX::Direct3D11::IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&device.cast::<IDXGIDevice>()?)? }.cast()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, SizeInt32 { Width: w, Height: h })?;
        pool.FrameArrived(&TypedEventHandler::new(|_, _| Ok(())))?;
        // (On a window every curve is smooth; with none over it, only if it is said to be.)
        let visual: Visual = visual.cast()?;
        visual.SetBorderMode(CompositionBorderMode::Soft)?;
        let session = pool.CreateCaptureSession(&GraphicsCaptureItem::CreateFromVisual(&visual)?)?;
        session.StartCapture()?;
        Ok(Eye { device, ctx, pool, session })
    }

    pub fn read(&self, frame: &Direct3D11CaptureFrame, w: i32, h: i32) -> Result<Shot> {
        unsafe {
            let t: ID3D11Texture2D = frame.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
            let mut d = D3D11_TEXTURE2D_DESC::default();
            t.GetDesc(&mut d);
            (d.Usage, d.BindFlags, d.CPUAccessFlags, d.MiscFlags) = (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32, 0);
            let mut copy = None;
            self.device.CreateTexture2D(&d, None, Some(&mut copy))?;
            let copy = copy.ok_or(E_FAIL)?;
            self.ctx.CopyResource(&copy, &t);
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            let bytes = std::slice::from_raw_parts(map.pData.cast::<u8>(), (map.RowPitch * d.Height) as usize);
            let px = (0..h as usize).flat_map(|y| bytes[y * map.RowPitch as usize..][..w as usize * 4].as_chunks::<4>().0).copied().collect();
            self.ctx.Unmap(&copy, 0);
            Ok(Shot { w, h, px })
        }
    }
}

impl Drop for Eye {
    fn drop(&mut self) {
        _ = self.session.Close();
        _ = self.pool.Close();
    }
}

/// The same at each of `times`, one after the other, with something to do after each.
fn strip(visual: &impl Interface, w: i32, h: i32, times: &[u64], mut then: impl FnMut(usize) -> Result<()>) -> Result<Vec<Shot>> {
    unsafe {
        let eye = Eye::on(visual, w, h)?;
        let (mut from, mut last, mut m) = (std::time::Instant::now(), None, MSG::default());
        // (One that comes is a change. Whoever waits this long wants all of them over, and with the PC busy the last may come
        // late: then it is waited for, but not for ever, as something may never be still.)
        let mut came = from;
        let ms = times.last().copied().unwrap_or(0);
        let late = |from: std::time::Instant, came: std::time::Instant| ms >= 600 && from.elapsed().as_millis() < ms as u128 + 2500 && came.elapsed().as_millis() < 300;
        let mut shots = Vec::new();
        for (n, &ms) in times.iter().enumerate() {
            // (Once at least: what was told is only the compositor's when its messages have been seen to.)
            loop {
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&m);
                }
                while let Ok(f) = eye.pool.TryGetNextFrame() {
                    came = std::time::Instant::now();
                    // (Counted from the first one: on a PC that is busy it takes its time.)
                    if last.replace(f).is_none() {
                        from = std::time::Instant::now();
                    }
                }
                if !(from.elapsed().as_millis() < ms as u128 || last.is_none() && from.elapsed().as_secs() < 5 || n + 1 == times.len() && late(from, came)) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(if times.len() > 1 { 1 } else { 5 }));
            }
            shots.push(eye.read(last.as_ref().ok_or(E_FAIL)?, w, h)?);
            then(n)?;
        }
        Ok(shots)
    }
}
