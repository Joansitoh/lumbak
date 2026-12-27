//! The liquid look: Windows takes pictures of what is behind a monitor's glasses (behind.rs), each is
//! made small and blurred, and one shader (lens.hlsl) draws all the glasses from that, bent, into one
//! picture that every glass shows its part of.
//!
//! The compositor can't bend: it has no displacement effect, a backdrop brush can't be transformed,
//! and a visual with one shows the same px whatever its scale (docs/ARCHITECTURE.md, "The liquid look").
//! This takes a hardware Direct3D device, made with the first liquid glass and let go with the last.
//!
//! All of it is on a thread of its own, which sleeps while nothing moves behind or in front. The
//! glass's shape is still the compositor's: it cuts the picture, so an edge is never a frame late,
//! only the bend inside it may be. Whatever fails, the glass goes on showing the blur.
use crate::behind::{PACE, Scene, Watch, part};
use crate::cloth::FADE;
use crate::{Engine, Shape};
use lumbak_core::edge::Edge;
use lumbak_core::melt::Melt;
use lumbak_core::spring::Motion;
use lumbak_core::tint::Dye;
use std::ffi::c_void;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::{Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::UI::Composition::{CompositionNineGridBrush, CompositionPropertySet, CompositionStretch, CompositionSurfaceBrush, Compositor};
use windows::Win32::Foundation::{CloseHandle, E_FAIL, FreeLibrary, HANDLE, HMODULE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmFlush, DwmGetCompositionTimingInfo};
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::System::Threading::{CreateEventW, GetCurrentThreadId, INFINITE};
use windows::Win32::System::WinRT::Composition::ICompositorInterop;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HRESULT, Interface, PCSTR, Result, h, s, w};

/// The least time between two pictures of what is behind while nothing moves, and while what changes there is not seen
/// through any glass. (While something moves: `PACE`.) A picture is what costs, much more than drawing the glasses.
const CALM: Duration = Duration::from_micros(16_666);
const QUIET: Duration = Duration::from_millis(50);
/// So many pictures in a row with nothing new under a glass, and it is quiet.
const SAME: u32 = 30;
/// How far out of a glass something still colours it a little, px at 100 %.
const NEAR: f32 = 6.0;

/// Glasses a monitor can have (lens.hlsl's too).
const MOST: usize = 32;
const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;

/* ---------------- the glasses' side, on their thread ---------------- */

/// One monitor's lens, shared by its liquid glasses. It goes with the last of them.
pub struct Lens {
    showing: isize,
    /// What it draws: the bottom of the monitor, as far up as there is glass (or the top, as far down; or a side).
    pub brush: CompositionSurfaceBrush,
    /// The shadow of a glass of any size, stretched by its middle.
    pub shade: CompositionNineGridBrush,
    /// "on": 1 while there is something in the brush, 0 before and if it fails.
    pub state: CompositionPropertySet,
}

/// How far a shadow reaches out of its glass, and the corners it is drawn for, px at 100 % (lens.hlsl's too).
pub const REACH: f32 = 24.0;
const CORNER: f32 = 20.0;

/// A glass as the lens needs it: its tint, where it is at any time, and where it will stop.
#[derive(Clone, Copy)]
pub struct Pane {
    /// Which glass.
    pub id: usize,
    /// Its own, which the dye is laid on: red, green, blue and how much of it.
    pub tint: [u8; 4],
    pub moves: [Motion; 5],
    pub to: Shape,
    /// How far to the left the row it is in goes, and will be. (Up, if it stands.)
    pub slid: Option<(Motion, f32)>,
    /// It is no box, but two that run together within it.
    pub water: Option<Melt>,
}

/// Whether that number is still on its way there.
fn going(m: &Motion, end: f32, now: Instant) -> bool {
    (m.value(now) - end).abs() > 0.1 || m.velocity(now).abs() > 5.0
}

impl Lens {
    pub fn new(comp: &Compositor, showing: HWND, monitor: RECT, scale: f32, edge: Edge, dye: Dye) -> Result<Self> {
        let (brush, state) = (comp.CreateSurfaceBrush()?, comp.CreatePropertySet()?);
        brush.SetStretch(CompositionStretch::None)?;
        // It grows from its edge without anything having to move.
        brush.SetHorizontalAlignmentRatio(if edge == Edge::Right { 1.0 } else { 0.0 })?;
        brush.SetVerticalAlignmentRatio(if edge == Edge::Bottom { 1.0 } else { 0.0 })?;
        state.InsertScalar(h!("on"), 0.0)?;
        let (shade, under) = (comp.CreateNineGridBrush()?, comp.CreateSurfaceBrush()?);
        under.SetStretch(CompositionStretch::Fill)?; // (or its corners are not told apart)
        shade.SetInsets((REACH + CORNER) * scale)?;
        shade.SetSource(&under)?;
        let lens = Lens { showing: showing.0 as isize, brush: brush.clone(), shade, state: state.clone() };
        let on = unsafe { IsWindowVisible(showing) }.as_bool();
        let (showing, comp) = (lens.showing, comp.clone());
        let start = if starts(edge) { 0 } else { deep(edge, &monitor) };
        on_lens(move |b| b.views.push(View { showing: HWND(showing as _), monitor, scale, comp, brush, under, state, panes: Vec::new(), dyeing: Dyeing::done(dye), edge, rows: (start, start), on, dirty: false, swap: None, shaded: None, live: None }));
        Ok(lens)
    }

    fn tell(&self, job: impl FnOnce(&mut View) + Send + 'static) {
        let showing = self.showing;
        on_lens(move |b| _ = b.views.iter_mut().find(|v| v.showing.0 as isize == showing).map(job));
    }

    /// This glass moves like this from now on.
    pub fn lay(&self, pane: Pane) {
        self.tell(move |v| {
            v.dirty = true;
            match v.panes.iter_mut().find(|p| p.id == pane.id) {
                Some(p) => *p = pane,
                None => v.panes.push(pane),
            }
        });
    }

    /// This glass is over the others from now on.
    pub fn raise(&self, id: usize) {
        self.tell(move |v| {
            if let Some(n) = v.panes.iter().position(|p| p.id == id) {
                v.dirty = true;
                v.panes[n..].rotate_left(1);
            }
        });
    }

    pub fn forget(&self, id: usize) {
        self.tell(move |v| v.panes.retain(|p| p.id != id));
    }

    /// The monitor is somebody else's (a full-screen app), or ours again.
    pub fn show(&self, on: bool) {
        self.tell(move |v| {
            v.on = on;
            if !on {
                v.rest(); // what it saw is old by the time it is back
            }
        });
    }
}

impl Drop for Lens {
    fn drop(&mut self) {
        let showing = self.showing;
        on_lens(move |b| b.views.retain(|v| v.showing.0 as isize != showing));
    }
}

/* ---------------- the lens' thread ---------------- */

type Job = Box<dyn FnOnce(&mut Bench) + Send>;

static THREAD: OnceLock<(u32, Mutex<Sender<Job>>)> = OnceLock::new();

/// The liquid glass there is goes to that dye. (Without any there may be no thread, and none starts for this.)
pub fn dye(to: Dye) {
    if THREAD.get().is_some() {
        on_lens(move |b| {
            b.views.iter_mut().for_each(|v| {
                v.dirty = true;
                v.dyeing = Dyeing { was: v.dyeing.to, to, since: Instant::now() };
            });
        });
    }
}

/// Do it on the lens' thread, which starts with the first job and stays, asleep.
fn on_lens(job: impl FnOnce(&mut Bench) + Send + 'static) {
    let (id, jobs) = THREAD.get_or_init(|| {
        let ((to, jobs), (ready, started)) = (channel(), channel());
        _ = std::thread::Builder::new().name("lens".into()).spawn(move || {
            let mut m = MSG::default();
            unsafe { _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE) }; // from here on it takes messages
            _ = ready.send(unsafe { GetCurrentThreadId() });
            if let Ok(engine) = Engine::new() {
                run(&engine, jobs);
            }
        });
        (started.recv().unwrap_or(0), Mutex::new(to))
    });
    _ = jobs.lock().unwrap_or_else(|e| e.into_inner()).send(Box::new(job));
    unsafe { _ = PostThreadMessageW(*id, WM_NULL, WPARAM(0), LPARAM(0)) };
}

fn run(engine: &Engine, jobs: Receiver<Job>) {
    let mut bench = Bench::default();
    let mut m = MSG::default();
    loop {
        unsafe {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
        jobs.try_iter().for_each(|job| job(&mut bench));
        if bench.step(engine) {
            tick();
        } else {
            let gone = bench.card.as_ref().map(|c| c.gone.0);
            // (What is left of it: a window's message halfway doesn't start it again.)
            let most = gone.and(bench.unseen).map_or(INFINITE, |since| UNSEEN.saturating_sub(since.elapsed()).as_millis() as u32 + 1);
            unsafe { MsgWaitForMultipleObjectsEx(gone.as_ref().map(std::slice::from_ref), most, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
        }
    }
}

/// Wait for the compositor's next frame. With the screen off Windows doesn't wait at all.
fn tick() {
    type Wait = unsafe extern "system" fn(u32, *const HANDLE, u32) -> u32;
    static WAIT: OnceLock<Option<Wait>> = OnceLock::new();
    // Asked for by name: linked, the program would not start on Windows 10.
    let wait = WAIT.get_or_init(|| unsafe {
        let dll = LoadLibraryExW(w!("dcomp.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        GetProcAddress(dll, s!("DCompositionWaitForCompositorClock")).map(|f| std::mem::transmute::<unsafe extern "system" fn() -> isize, Wait>(f))
    });
    let from = Instant::now();
    match wait {
        Some(wait) => _ = unsafe { wait(0, std::ptr::null(), 100) },
        None => _ = unsafe { DwmFlush() },
    }
    if from.elapsed() < Duration::from_micros(500) {
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// How far behind the model of its spring a glass is on the screen, next to a picture drawn now: the
/// spring starts when the compositor hears of it. Measured by filming a pill that grows and shrinks: 8 ms
/// at 240 Hz, the same all along its way (5 is early, 10 late).
// ponytail: taken as 2 refreshes; not tried at other rates. Wrong, the bend at the edge that moves
// is a few px off until it stops; the edge itself is the compositor's.
fn late() -> Duration {
    let mut t = DWM_TIMING_INFO { cbSize: size_of::<DWM_TIMING_INFO>() as u32, ..Default::default() };
    _ = unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut t) };
    let r = t.rateRefresh;
    let hz = if r.uiNumerator > 0 && r.uiDenominator > 0 { r.uiNumerator as f32 / r.uiDenominator as f32 } else { 60.0 };
    Duration::from_secs_f32(2.0 / hz.clamp(30.0, 1000.0))
}

/// With no glass to be seen for this long (a game has the screen) the card goes: its driver is tens of MB in our process.
const UNSEEN: Duration = Duration::from_secs(30);

/// All there is on the lens' thread.
#[derive(Default)]
struct Bench {
    /// One for all the monitors, while any has a lens.
    card: Option<Card>,
    /// Since when none of them is seen.
    unseen: Option<Instant>,
    views: Vec<View>,
    watch: Watch,
}

impl Bench {
    /// Whether something is on its way: call again at the next frame.
    fn step(&mut self, engine: &Engine) -> bool {
        self.unseen = if self.views.iter().any(|v| v.on) { None } else { self.unseen.or_else(|| Some(Instant::now())) };
        let long = self.unseen.is_some_and(|since| since.elapsed() >= UNSEEN);
        if self.card.as_ref().is_some_and(|card| long || card.lost()) {
            // Or a new driver, or a laptop's other card. The blur is back until there is a picture again.
            self.views.iter_mut().for_each(View::let_go);
            self.card = None;
        }
        if self.views.is_empty() {
            self.card = None;
        } else if self.card.is_none() && !long {
            // ponytail: a card that can't be had is asked for again at the next event, not by a timer.
            self.card = Card::new().ok();
        }
        let mut busy = false;
        if let Some(card) = &self.card {
            let dragged = self.watch.moving();
            for v in &mut self.views {
                busy |= v.step(engine, card, dragged).unwrap_or(false);
            }
        }
        self.watch.listen(self.views.iter().any(|v| v.live.is_some()));
        self.watch.step(self.views.iter_mut().filter_map(|v| v.live.as_mut()).map(|l| &mut l.scene)) || busy
    }
}

/// From one dye to another, in the time the blur's brushes take (cloth.rs).
// ponytail: another in the middle of it starts from the one it was going to. Under a hand that drags they are too near each other
// for that to be seen; from one ready colour to another and at once to a third it is a small jump.
struct Dyeing {
    was: Dye,
    to: Dye,
    since: Instant,
}

impl Dyeing {
    fn done(to: Dye) -> Self {
        Dyeing { was: to, to, since: Instant::now() }
    }

    fn part(&self, now: Instant) -> f32 {
        if self.was == self.to { 1.0 } else { (now.saturating_duration_since(self.since).as_secs_f32() * 1000.0 / FADE as f32).min(1.0) }
    }

    /// What `own` is of then: red, green, blue and how much, 0 to 1.
    fn on(&self, own: [u8; 4], now: Instant) -> [f32; 4] {
        let ([was, to], part) = ([self.was, self.to].map(|dye| dye.on(own).map(|v| f32::from(v) / 255.0)), self.part(now));
        std::array::from_fn(|i| was[i] + (to[i] - was[i]) * part)
    }
}

/// One monitor.
struct View {
    showing: HWND,
    monitor: RECT,
    scale: f32,
    comp: Compositor,
    brush: CompositionSurfaceBrush,
    /// What the shadow is stretched from, and what it is drawn on: once.
    under: CompositionSurfaceBrush,
    shaded: Option<IDXGISwapChain1>,
    state: CompositionPropertySet,
    panes: Vec<Pane>,
    dyeing: Dyeing,
    /// Where the glasses come from.
    edge: Edge,
    /// From which row to which there is glass, the bar's edge included: only of those is a picture taken and drawn.
    /// (Columns, at a side.)
    rows: (i32, i32),
    on: bool,
    dirty: bool,
    swap: Option<(IDXGISwapChain1, Option<ID3D11RenderTargetView>)>,
    live: Option<Live>,
}

/// The pictures of what is behind.
struct Live {
    scene: Scene,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    size: SizeInt32,
    scale: f32,
    /// The least time between two, as Windows was told; and how many came with nothing new under a glass.
    pace: Duration,
    same: u32,
    /// The last one, blurred. After the part shown changes it is still the old one until the next comes.
    last: Option<Blurred>,
}

impl Drop for Live {
    fn drop(&mut self) {
        _ = self.session.Close();
        _ = self.pool.Close();
    }
}

impl Drop for View {
    fn drop(&mut self) {
        self.let_go();
    }
}

/// Its rows (or columns) are counted from there.
fn starts(edge: Edge) -> bool {
    matches!(edge, Edge::Top | Edge::Left)
}

/// How far a monitor goes from that edge.
fn deep(edge: Edge, monitor: &RECT) -> i32 {
    edge.pair((monitor.right - monitor.left, monitor.bottom - monitor.top)).1
}

/// The rows needed for these glasses to be drawn all along their way, from the edge they are at (the top one if they
/// hang): in steps, so that a small move doesn't change them, and no more than there is glass while none goes up or down.
/// For a bar at a side, the columns.
fn rows_of(panes: &[Pane], now: Instant, height: i32, edge: Edge) -> (i32, i32) {
    let axis = if edge.stands() { 0 } else { 1 };
    let to = |p: &Pane| if edge.stands() { (p.to.x, p.to.w) } else { (p.to.y, p.to.h) };
    let still = !panes.iter().any(|p| going(&p.moves[axis], to(p).0, now) || going(&p.moves[axis + 2], to(p).1, now));
    if starts(edge) {
        let last = panes.iter().map(|p| (p.moves[axis].value(now) + p.moves[axis + 2].value(now)).max(to(p).0 + to(p).1)).fold(0.0, f32::max);
        return (0, if still { (last.ceil() as i32).clamp(1, height) } else { ((last as i32).saturating_add(32 + 63).div_euclid(64) * 64).min(height) });
    }
    let first = panes.iter().map(|p| p.moves[axis].value(now).min(to(p).0)).fold(f32::MAX, f32::min);
    if still {
        return ((first as i32).clamp(0, (height - 1).max(0)), height);
    }
    // (32: what a spring may go past its end.)
    (((first as i32).saturating_sub(32).div_euclid(64) * 64).clamp(0, (height - 64).max(0)), height)
}

impl View {
    /// Show the blur, and look at nothing.
    fn rest(&mut self) {
        _ = self.state.InsertScalar(h!("on"), 0.0);
        self.live = None;
    }

    /// Nothing of the card's is kept.
    fn let_go(&mut self) {
        self.rest();
        _ = self.brush.SetSurface(None);
        _ = self.under.SetSurface(None);
        (self.swap, self.shaded) = (None, None);
    }

    /// What is seen through the glasses, in px of the screens, once they are still.
    fn through(&self) -> Vec<RECT> {
        let (left, top, near) = (self.monitor.left as f32, self.monitor.top as f32, NEAR * self.scale);
        let one = |p: &Pane| {
            let (back, up) = self.edge.pair((p.slid.map_or(0.0, |(_, end)| end), 0.0));
            let (x, y) = (left + p.to.x - back, top + p.to.y - up);
            RECT { left: (x - near) as i32, top: (y - near) as i32, right: (x + p.to.w + near).ceil() as i32, bottom: (y + p.to.h + near).ceil() as i32 }
        };
        self.panes.iter().map(one).collect()
    }

    /// `dragged`: a window is being moved.
    fn step(&mut self, engine: &Engine, card: &Card, dragged: bool) -> Result<bool> {
        if !self.on || self.panes.is_empty() {
            return Ok(false);
        }
        let now = Instant::now();
        let moving = self.panes.iter().any(|p| p.moves.iter().zip(p.to.numbers()).any(|(m, (_, end))| going(m, end, now)) || p.slid.is_some_and(|(m, end)| going(&m, end, now)) || p.water.is_some_and(|melt| melt.moving(now)));
        let need = rows_of(&self.panes, now, deep(self.edge, &self.monitor), self.edge);
        // More at once; fewer only when all is still.
        let rows = if moving { (need.0.min(self.rows.0), need.1.max(self.rows.1)) } else { need };
        let fits = rows == self.rows && self.swap.is_some();
        if !fits {
            self.rows = rows;
            self.fit(card)?;
        }
        if self.live.is_none() {
            self.live = Some(Live::new(engine, card, self.showing, self.monitor, self.scale, self.edge, rows)?);
        }
        // (Through solid glass nothing is: what passes behind it has nothing drawn, and fewer pictures taken.)
        let dyes = self.dyeing.part(now) < 1.0;
        let through = (!moving).then(|| if self.dyeing.to.is_solid() && !dyes { Vec::new() } else { self.through() });
        let Some(live) = &mut self.live else { return Ok(false) };
        live.fit(card, rows)?;
        live.scene.through(through.clone());
        let new = live.take(card, through.as_deref())?;
        live.hurry(if moving || dragged { PACE } else if live.same < SAME { CALM } else { QUIET });
        if new || moving || dyes || self.dirty || !fits {
            self.dirty = moving || dyes; // (once more when it has stopped)
            self.draw(card, if moving { now - late() } else { now })?;
        }
        Ok(moving || dyes)
    }

    /// What is drawn on, for those rows.
    fn fit(&mut self, card: &Card) -> Result<()> {
        let p = part(self.edge, &self.monitor, self.rows);
        let (w, h) = ((p.right - p.left) as u32, (p.bottom - p.top) as u32);
        if let Some((swap, target)) = &mut self.swap {
            *target = None;
            unsafe {
                card.ctx.ClearState();
                return swap.ResizeBuffers(0, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0));
            }
        }
        self.swap = Some((card.sheet(w, h)?, None));
        Ok(())
    }

    /// The shadow. A few px, drawn once.
    fn shade(&mut self, card: &Card) -> Result<()> {
        let side = ((2.0 * (REACH + CORNER) + 1.0) * self.scale).ceil() as u32;
        let sheet = card.sheet(side, side)?;
        unsafe {
            let mut to = None;
            card.device.CreateRenderTargetView(&sheet.GetBuffer::<ID3D11Texture2D>(0)?, None, Some(&mut to))?;
            card.fill(&made(to)?, side, side, &card.shade, None);
            sheet.Present(0, DXGI_PRESENT(0)).ok()?;
            self.under.SetSurface(&self.comp.cast::<ICompositorInterop>()?.CreateCompositionSurfaceForSwapChain(&sheet)?)?;
        }
        self.shaded = Some(sheet);
        Ok(())
    }

    fn draw(&mut self, card: &Card, at: Instant) -> Result<()> {
        if self.shaded.is_none() {
            self.shade(card)?;
        }
        let (Some((swap, target)), Some(Live { last: Some(blurred), .. })) = (&mut self.swap, &self.live) else { return Ok(()) };
        let p = part(self.edge, &self.monitor, self.rows);
        let (w, h) = ((p.right - p.left) as f32, (p.bottom - p.top) as f32);
        let panes = self.panes.len().min(MOST);
        let from = [blurred.corner.0, blurred.corner.1, p.left, p.top].map(|v| v as f32);
        let mut scene = Look { copy: [blurred.of.Width as f32, blurred.of.Height as f32, 0.0, panes as f32], target: [w, h, 0.0, self.scale], from, panes: [[0.0; 12]; MOST] };
        for (to, p) in scene.panes.iter_mut().zip(&self.panes) {
            let [x, y, w, h, r] = p.moves.each_ref().map(|m| m.value(at));
            let [red, green, blue, much] = self.dyeing.on(p.tint, Instant::now());
            let (left, up) = self.edge.pair((p.slid.map_or(0.0, |(m, _)| m.value(at)), 0.0));
            *to = [x - left, y - up, w.max(1.0), h.max(1.0), r, 0.0, 0.0, 0.0, red, green, blue, much];
            if let Some(water) = p.water.map(|melt| melt.at(at)) {
                let (from, long) = (water.ends[0], water.ends[1] - water.ends[0]);
                let (axis, back) = if self.edge.stands() { (1, up) } else { (0, left) };
                (to[axis], to[axis + 2]) = (from - back, long.max(1.0));
                (to[5], to[6], to[7]) = (water.mid - back, water.gap, water.soft);
            }
        }
        unsafe {
            if target.is_none() {
                card.device.CreateRenderTargetView(&swap.GetBuffer::<ID3D11Texture2D>(0)?, None, Some(target))?;
            }
            if let Some(to) = target {
                card.draw(to, &scene, panes, blurred);
            }
            swap.Present(0, DXGI_PRESENT(0)).ok()?;
            if self.brush.Surface().is_err() {
                self.brush.SetSurface(&self.comp.cast::<ICompositorInterop>()?.CreateCompositionSurfaceForSwapChain(&*swap)?)?;
            }
        }
        self.state.InsertScalar(h!("on"), 1.0)
    }
}

impl Live {
    fn new(engine: &Engine, card: &Card, showing: HWND, monitor: RECT, scale: f32, edge: Edge, rows: (i32, i32)) -> Result<Self> {
        let scene = Scene::new(&engine.comp, showing, monitor, edge, rows)?;
        let p = part(edge, &monitor, rows);
        let size = SizeInt32 { Width: p.right - p.left, Height: p.bottom - p.top };
        // On this thread's queue.
        let pool = Direct3D11CaptureFramePool::Create(&card.winrt, FORMAT, 2, size)?;
        pool.FrameArrived(&TypedEventHandler::new(|_, _| Ok(())))?; // it wakes the thread, which looks by itself
        let session = pool.CreateCaptureSession(&GraphicsCaptureItem::CreateFromVisual(&scene.holder)?)?;
        _ = session.SetMinUpdateInterval(TimeSpan { Duration: PACE.as_nanos() as i64 / 100 }); // (60 a second where it can't be said)
        session.StartCapture()?;
        Ok(Live { scene, pool, session, size, scale, pace: PACE, same: 0, last: None })
    }

    fn fit(&mut self, card: &Card, rows: (i32, i32)) -> Result<()> {
        if rows != self.scene.rows() {
            self.scene.fit(rows)?;
            let p = self.scene.part();
            self.size = SizeInt32 { Width: p.right - p.left, Height: p.bottom - p.top };
            self.pool.Recreate(&card.winrt, FORMAT, 2, self.size)?;
        }
        Ok(())
    }

    /// Take them no closer together than this.
    fn hurry(&mut self, pace: Duration) {
        if pace != self.pace {
            self.pace = pace;
            _ = self.session.SetMinUpdateInterval(TimeSpan { Duration: pace.as_nanos() as i64 / 100 });
        }
    }

    /// The newest picture, if one came, blurred. Windows has its own back at once. Whether anything is new in it:
    /// `through` these parts of the screens, or anywhere.
    fn take(&mut self, card: &Card, through: Option<&[RECT]>) -> Result<bool> {
        let mut newest: Option<Direct3D11CaptureFrame> = None;
        while let Ok(f) = self.pool.TryGetNextFrame() {
            if let Some(old) = newest.replace(f) {
                _ = old.Close();
            }
        }
        let Some(f) = newest else { return Ok(false) };
        let mut new = f.ContentSize()? == self.size; // (or of the part shown before)
        if new {
            if self.last.as_ref().is_none_or(|b| b.of != self.size) {
                self.last = Some(card.blurred(self.size, self.scale)?);
            }
            let (p, mut view) = (self.scene.part(), None);
            unsafe {
                let t: ID3D11Texture2D = f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
                card.device.CreateShaderResourceView(&t, None, Some(&mut view))?;
                if let Some(b) = &mut self.last {
                    card.blur(&made(view)?, b);
                    b.corner = (p.left, p.top);
                    match through {
                        Some(parts) => new = card.other(b, self.scene.monitor(), parts)?,
                        None => b.was.clear(),
                    }
                    self.same = if new { 0 } else { self.same + 1 };
                }
            }
        }
        _ = f.Close();
        Ok(new)
    }
}

/* ---------------- the graphics card ---------------- */

/// lens.hlsl's.
#[repr(C)]
struct Look {
    copy: [f32; 4],
    target: [f32; 4],
    from: [f32; 4],
    panes: [[f32; 12]; MOST],
}

/// What is behind, a third of the size and lightly blurred, and that again: a twelfth, a lot.
/// Blurring few px once for each picture instead of many at each px of glass; and nothing of what is
/// lost by making it smaller would be seen after the blur.
struct Blurred {
    light: Small,
    deep: Small,
    /// The size of what it was made from, and the monitor's px that starts at.
    of: SizeInt32,
    corner: (i32, i32),
    /// The light one where the processor can read it, and what was there the time before (nothing: not known).
    read: ID3D11Texture2D,
    was: Vec<u8>,
}

/// The px of a small picture that show that part of the big one, from here to there: x, then y.
fn within(part: &RECT, corner: (i32, i32), of: SizeInt32, (w, h): (u32, u32)) -> [std::ops::Range<usize>; 2] {
    let axis = |from: i32, to: i32, of: i32, n: u32| {
        let px = |v: i32| v as f32 * n as f32 / of.max(1) as f32;
        let end = (px(to).ceil().max(0.0) as usize).min(n as usize);
        (px(from).max(0.0) as usize).min(end)..end
    };
    [axis(part.left - corner.0, part.right - corner.0, of.Width, w), axis(part.top - corner.1, part.bottom - corner.1, of.Height, h)]
}

struct Small {
    size: (u32, u32),
    to: ID3D11RenderTargetView,
    from: ID3D11ShaderResourceView,
}

/// The device and what is on it whatever is drawn.
struct Card {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    winrt: IDirect3DDevice,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    /// Of the passes that fill all they draw on.
    all: ID3D11VertexShader,
    shrink: ID3D11PixelShader,
    shade: ID3D11PixelShader,
    look: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    gone: Gone,
}

/// Windows says here that the card went away.
struct Gone(HANDLE);

impl Drop for Gone {
    fn drop(&mut self) {
        unsafe { _ = CloseHandle(self.0) };
    }
}

fn made<T>(v: Option<T>) -> Result<T> {
    v.ok_or_else(|| E_FAIL.into())
}

/// lens.hlsl's programs: the ones that place, and the ones that colour.
const PLACE: [PCSTR; 2] = [s!("vs"), s!("all")];
const COLOUR: [PCSTR; 3] = [s!("ps"), s!("shrink"), s!("shade")];

/// These of lens.hlsl's.
fn compile<const N: usize>(entries: [PCSTR; N], model: PCSTR) -> Result<[Vec<u8>; N]> {
    const TEXT: &str = include_str!("lens.hlsl");
    const BEST: u32 = 1 << 15; // D3DCOMPILE_OPTIMIZATION_LEVEL3
    type Compile = unsafe extern "system" fn(*const c_void, usize, PCSTR, *const c_void, *const c_void, PCSTR, PCSTR, u32, u32, *mut *mut c_void, *mut *mut c_void) -> HRESULT;
    unsafe {
        // Loaded for this and let go: linked, the program would hold its 2 MB all day.
        let dll = LoadLibraryExW(w!("d3dcompiler_47.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let code = GetProcAddress(dll, s!("D3DCompile")).ok_or_else(|| E_FAIL.into()).and_then(|f| {
            let f = std::mem::transmute::<unsafe extern "system" fn() -> isize, Compile>(f);
            let mut all = [const { Vec::new() }; N];
            for (code, entry) in all.iter_mut().zip(entries) {
                let (mut out, mut said) = (std::ptr::null_mut(), std::ptr::null_mut());
                let r = f(TEXT.as_ptr().cast(), TEXT.len(), PCSTR::null(), std::ptr::null(), std::ptr::null(), entry, model, BEST, 0, &mut out, &mut said);
                let (out, _said) = ((!out.is_null()).then(|| ID3DBlob::from_raw(out)), (!said.is_null()).then(|| ID3DBlob::from_raw(said)));
                r.ok()?;
                let b = made(out)?;
                *code = std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize()).to_vec();
            }
            Ok(all)
        });
        _ = FreeLibrary(dll);
        code
    }
}

impl Card {
    fn new() -> Result<Self> {
        let (place, colour) = (compile(PLACE, s!("vs_4_0"))?, compile(COLOUR, s!("ps_4_0"))?);
        unsafe {
            let (mut device, mut ctx) = (None, None);
            // (The driver's own thread out of it: passing one small drawing to another thread costs more than doing it.)
            D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS, Some(&[D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_0]), D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut ctx))?;
            let (device, ctx): (ID3D11Device, ID3D11DeviceContext) = (made(device)?, made(ctx)?);
            _ = device.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true); // Windows draws its pictures with it too
            let dxgi: IDXGIDevice1 = device.cast()?;
            dxgi.SetMaximumFrameLatency(1)?;
            let winrt = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?;
            let gone = Gone(CreateEventW(None, false, false, None)?);
            device.cast::<ID3D11Device4>()?.RegisterDeviceRemovedEvent(gone.0)?;
            let (mut look, mut sampler) = (None, None);
            let placer = |i: usize| {
                let mut v = None;
                device.CreateVertexShader(&place[i], None, Some(&mut v)).and_then(|_| made(v))
            };
            let colourer = |i: usize| {
                let mut p = None;
                device.CreatePixelShader(&colour[i], None, Some(&mut p)).and_then(|_| made(p))
            };
            let (vs, all, ps, shrink, shade) = (placer(0)?, placer(1)?, colourer(0)?, colourer(1)?, colourer(2)?);
            device.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: size_of::<Look>() as u32, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(&mut look))?;
            let edge = D3D11_TEXTURE_ADDRESS_CLAMP;
            device.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: edge, AddressV: edge, AddressW: edge, ..Default::default() }, Some(&mut sampler))?;
            Ok(Card { device, ctx, winrt, vs, ps, all, shrink, shade, look: made(look)?, sampler: made(sampler)?, gone })
        }
    }

    fn lost(&self) -> bool {
        unsafe { self.device.GetDeviceRemovedReason() }.is_err()
    }

    /// Something the compositor can show.
    fn sheet(&self, w: u32, h: u32) -> Result<IDXGISwapChain1> {
        let how = DXGI_SWAP_CHAIN_DESC1 {
            Width: w,
            Height: h,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..Default::default()
        };
        unsafe {
            let factory: IDXGIFactory2 = self.device.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
            factory.CreateSwapChainForComposition(&self.device, &how, None)
        }
    }

    /// Room for a picture of this size, blurred.
    fn blurred(&self, size: SizeInt32, scale: f32) -> Result<Blurred> {
        let small = |by: f32| -> Result<Small> {
            let size = [size.Width, size.Height].map(|n| (n as f32 / by).ceil().max(1.0) as u32);
            let d = D3D11_TEXTURE2D_DESC { Width: size[0], Height: size[1], MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32, ..Default::default() };
            let (mut t, mut to, mut from) = (None, None, None);
            unsafe {
                self.device.CreateTexture2D(&d, None, Some(&mut t))?;
                let t = made(t)?;
                self.device.CreateRenderTargetView(&t, None, Some(&mut to))?;
                self.device.CreateShaderResourceView(&t, None, Some(&mut from))?;
            }
            Ok(Small { size: (size[0], size[1]), to: made(to)?, from: made(from)? })
        };
        // (As wide a blur at any scale. The smaller the picture, the more is blurred: they were 4 and 16, too much for the owner.)
        let (light, mut read) = (small(3.0 * scale)?, None);
        let d = D3D11_TEXTURE2D_DESC { Width: light.size.0, Height: light.size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default() };
        unsafe { self.device.CreateTexture2D(&d, None, Some(&mut read))? };
        Ok(Blurred { light, deep: small(12.0 * scale)?, of: size, corner: (0, 0), read: made(read)?, was: Vec::new() })
    }

    /// Whether what is seen through those parts of the screens is other than in the picture before. A few px to read:
    /// much less than drawing all the glasses and having the desktop put together again.
    unsafe fn other(&self, b: &mut Blurred, monitor: &RECT, parts: &[RECT]) -> Result<bool> {
        let (w, h) = (b.light.size.0 as usize * 4, b.light.size.1 as usize);
        let mut other = b.was.len() != w * h;
        b.was.resize(w * h, 0);
        unsafe {
            self.ctx.CopyResource(&b.read, &b.light.to.GetResource()?);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&b.read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let row = |y: usize| std::slice::from_raw_parts(m.pData.cast::<u8>().add(y * m.RowPitch as usize), w);
            let corner = (monitor.left + b.corner.0, monitor.top + b.corner.1);
            other = other || parts.iter().any(|p| {
                let [x, mut y] = within(p, corner, b.of, b.light.size);
                y.any(|y| row(y)[x.start * 4..x.end * 4] != b.was[y * w..][x.start * 4..x.end * 4])
            });
            for (y, was) in b.was.chunks_exact_mut(w).enumerate() {
                was.copy_from_slice(row(y));
            }
            self.ctx.Unmap(&b.read, 0);
        }
        Ok(other)
    }

    unsafe fn blur(&self, behind: &ID3D11ShaderResourceView, Blurred { light, deep, .. }: &Blurred) {
        unsafe {
            self.fill(&light.to, light.size.0, light.size.1, &self.shrink, Some(behind));
            self.fill(&deep.to, deep.size.0, deep.size.1, &self.shrink, Some(&light.from));
        }
    }

    /// Colours all of `to`.
    unsafe fn fill(&self, to: &ID3D11RenderTargetView, w: u32, h: u32, with: &ID3D11PixelShader, from: Option<&ID3D11ShaderResourceView>) {
        let c = &self.ctx;
        unsafe {
            c.OMSetRenderTargets(Some(&[Some(to.clone())]), None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w as f32, Height: h as f32, MaxDepth: 1.0, ..Default::default() }]));
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            c.VSSetShader(&self.all, None);
            c.PSSetShader(with, None);
            c.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            c.PSSetShaderResources(0, Some(&[from.cloned()]));
            c.Draw(4, 0);
            c.PSSetShaderResources(0, Some(&[None])); // the next one is drawn there
        }
    }

    unsafe fn draw(&self, to: &ID3D11RenderTargetView, look: &Look, panes: usize, Blurred { light, deep, .. }: &Blurred) {
        let c = &self.ctx;
        unsafe {
            c.UpdateSubresource(&self.look, 0, None, (&raw const *look).cast(), 0, 0);
            c.OMSetRenderTargets(Some(&[Some(to.clone())]), None);
            c.ClearRenderTargetView(to, &[0.0; 4]);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: look.target[0], Height: look.target[1], MaxDepth: 1.0, ..Default::default() }]));
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            c.VSSetShader(&self.vs, None);
            c.PSSetShader(&self.ps, None);
            let look = [Some(self.look.clone())];
            c.VSSetConstantBuffers(0, Some(&look));
            c.PSSetConstantBuffers(0, Some(&look));
            c.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            c.PSSetShaderResources(0, Some(&[Some(light.from.clone()), Some(deep.from.clone())]));
            // ponytail: where two glasses overlap the later one's bend is seen through both. (`raise`: the one on top.)
            c.DrawInstanced(4, 2 * panes as u32, 0, 0); // what is around each, then each
            c.PSSetShaderResources(0, Some(&[None, None])); // the next ones are drawn there
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Windows compiles it when the first liquid glass is made: a mistake in it would only be seen there.
    #[test]
    fn the_shader_compiles() {
        assert!(compile(PLACE, s!("vs_4_0")).unwrap().iter().chain(&compile(COLOUR, s!("ps_4_0")).unwrap()).all(|code| !code.is_empty()));
        assert_eq!(size_of::<Look>() % 16, 0); // what a constant buffer takes
        let text = include_str!("lens.hlsl");
        assert!(text.contains(&format!("panes[{}]", MOST * 3)));
        assert!(text.contains(&format!("SOFT = {:?}, ROUNDS = {:?};", lumbak_core::melt::SOFT, lumbak_core::melt::ROUNDS)));
    }

    #[test]
    fn the_picture_starts_above_all_glass_and_its_way() {
        let now = Instant::now();
        let pane = |y: f32, to: f32| {
            let mut m = Motion::rest(y);
            m.go(now, to, 0.78, 1.0 / 15.0);
            let at = Shape { x: 0.0, y: to, w: 100.0, h: 40.0, r: 20.0 };
            Pane { id: 0, tint: [0; 4], moves: [Motion::rest(0.0), m, Motion::rest(100.0), Motion::rest(40.0), Motion::rest(20.0)], to: at, slid: None, water: None }
        };
        let top_of = |panes: &[Pane]| rows_of(panes, now, 1440, Edge::Bottom);
        assert_eq!(top_of(&[pane(1390.0, 1390.0)]), (1390, 1440)); // still: not a row more
        assert_eq!(top_of(&[pane(1390.0, 1388.0)]), (1344, 1440));
        assert_eq!(top_of(&[pane(1390.0, 1390.0), pane(1390.0, 900.0)]), (832, 1440)); // grows: room at once
        assert_eq!(top_of(&[pane(900.0, 1390.0)]), (832, 1440)); // shrinks: still there
        assert_eq!(top_of(&[pane(10.0, 10.0)]), (10, 1440));
        assert_eq!(top_of(&[pane(1448.0, 1448.0)]), (1439, 1440)); // under the edge, waiting to come in
    }

    #[test]
    fn and_ends_below_it_where_it_hangs() {
        let now = Instant::now();
        let pane = |h: f32, to: f32, y: f32| {
            let mut m = Motion::rest(h);
            m.go(now, to, 0.78, 1.0 / 15.0);
            let at = Shape { x: 0.0, y, w: 100.0, h: to, r: 20.0 };
            Pane { id: 0, tint: [0; 4], moves: [Motion::rest(0.0), Motion::rest(y), Motion::rest(100.0), m, Motion::rest(20.0)], to: at, slid: None, water: None }
        };
        let rows = |panes: &[Pane]| rows_of(panes, now, 1440, Edge::Top);
        assert_eq!(rows(&[pane(40.0, 40.0, 6.0)]), (0, 46));
        assert_eq!(rows(&[pane(40.0, 42.0, 6.0)]), (0, 128)); // and what a spring may go past
        assert_eq!(rows(&[pane(40.0, 40.0, 6.0), pane(40.0, 508.0, 6.0)]), (0, 576)); // grows: room at once
        assert_eq!(rows(&[pane(508.0, 40.0, 6.0)]), (0, 576)); // shrinks: still there
        assert_eq!(rows(&[pane(40.0, 40.0, -48.0)]), (0, 1)); // over the edge, waiting to come in
        assert_eq!(rows(&[pane(1430.0, 1430.0, 6.0)]), (0, 1436));
    }

    #[test]
    fn only_the_px_under_a_glass_are_looked_at() {
        let of = SizeInt32 { Width: 1920, Height: 48 };
        let part = |left, top, right, bottom| within(&RECT { left, top, right, bottom }, (1920, 1032), of, (640, 16));
        assert_eq!(part(2220, 1035, 2520, 1080), [100..200, 1..16]);
        assert_eq!(part(1900, 1000, 1930, 1200), [0..4, 0..16]); // what sticks out is not there
        assert_eq!(part(0, 0, 100, 100), [0..0, 0..0]);
        assert_eq!(part(5000, 2000, 5100, 2100), [640..640, 16..16]);
    }

    /// At a side only the columns with glass are pictured, however long the row is.
    #[test]
    fn a_bar_at_a_side_is_pictured_as_far_as_it_is_wide() {
        let now = Instant::now();
        let pane = |x: f32, w: f32| {
            let at = Shape { x, y: 200.0, w, h: 900.0, r: 20.0 };
            Pane { id: 0, tint: [0; 4], moves: at.numbers().map(|(_, v)| Motion::rest(v)), to: at, slid: None, water: None }
        };
        assert_eq!(rows_of(&[pane(6.0, 44.0)], now, 2560, Edge::Left), (0, 50));
        assert_eq!(rows_of(&[pane(2510.0, 44.0)], now, 2560, Edge::Right), (2510, 2560));
        let monitor = RECT { left: 100, top: 50, right: 2660, bottom: 1490 };
        assert_eq!(part(Edge::Right, &monitor, (2432, 2560)), RECT { left: 2432, top: 0, right: 2560, bottom: 1440 });
        assert_eq!(part(Edge::Bottom, &monitor, (1344, 1440)), RECT { left: 0, top: 1344, right: 2560, bottom: 1440 });
    }

    fn sheet(card: &Card, (w, h): (i32, i32), usage: D3D11_USAGE, bind: i32, access: i32, px: Option<&[[u8; 4]]>) -> Result<ID3D11Texture2D> {
        let d = D3D11_TEXTURE2D_DESC { Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind as u32, CPUAccessFlags: access as u32, ..Default::default() };
        let from = px.map(|px| D3D11_SUBRESOURCE_DATA { pSysMem: px.as_ptr().cast(), SysMemPitch: 4 * w as u32, ..Default::default() });
        let mut t = None;
        unsafe { card.device.CreateTexture2D(&d, from.as_ref().map(std::ptr::from_ref), Some(&mut t))? };
        made(t)
    }

    /// What the card draws of those glasses, on no window.
    fn drawn(card: &Card, size: (i32, i32), look: &Look, panes: usize, blurred: &Blurred) -> Result<crate::Shot> {
        let (drawn, read, mut to) = (sheet(card, size, D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0, 0, None)?, sheet(card, size, D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0, None)?, None);
        unsafe {
            card.device.CreateRenderTargetView(&drawn, None, Some(&mut to))?;
            card.draw(&made(to)?, look, panes, blurred);
            card.ctx.CopyResource(&read, &drawn);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            card.ctx.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let row = |y: usize| std::slice::from_raw_parts(m.pData.cast::<u8>().add(y * m.RowPitch as usize).cast::<[u8; 4]>(), size.0 as usize);
            let px = (0..size.1 as usize).flat_map(row).copied().collect();
            card.ctx.Unmap(&read, 0);
            Ok(crate::Shot { w: size.0, h: size.1, px })
        }
    }

    /// Undyed it has the tint it is told, as before there were dyes; and it goes from one dye to another in a moment.
    #[test]
    fn a_dye_goes_to_another_and_undyed_the_tint_is_its_own() {
        let (own, now) = ([22, 26, 34, 120], Instant::now());
        let whole = |v: [f32; 4]| v.map(|v| (v * 255.0).round() as u8);
        assert_eq!(Dyeing::done(Dye::default()).on(own, now), own.map(|v| f32::from(v) / 255.0));
        let to = Dye::new(Some([80, 20, 40]), 100);
        let dyeing = Dyeing { was: Dye::default(), to, since: now };
        let after = |ms| whole(dyeing.on(own, now + Duration::from_millis(ms)));
        assert_eq!([after(0), after(FADE as u64), after(5000)], [own, to.on(own), to.on(own)]);
        assert!((own[3] + 1..255).contains(&after(FADE as u64 / 2)[3]));
    }

    /// Solid, liquid glass is of its dye and lets nothing through but the light on its edge. Kept with `LUMBAK_SHOTS`, over stripes,
    /// with others beside it: undyed, clear, and dyed by half and by most of it.
    #[test]
    fn solid_liquid_glass_shows_nothing_of_what_is_behind() -> Result<()> {
        const SIZE: (i32, i32) = (640, 420);
        let Ok(card) = Card::new() else { return Ok(()) };
        let behind: Vec<[u8; 4]> = (0..SIZE.0 * SIZE.1).map(|n| [[255, 255, 255, 255], [40, 120, 230, 255], [30, 30, 30, 255], [200, 150, 70, 255]][(n % SIZE.0 / 34 % 4) as usize]).collect();
        let mut from = None;
        unsafe { card.device.CreateShaderResourceView(&sheet(&card, SIZE, D3D11_USAGE_DEFAULT, D3D11_BIND_SHADER_RESOURCE.0, 0, Some(&behind))?, None, Some(&mut from))? };
        let blurred = card.blurred(SizeInt32 { Width: SIZE.0, Height: SIZE.1 }, 1.0)?;
        unsafe { card.blur(&made(from)?, &blurred) };
        let (w, h) = (SIZE.0 as f32, SIZE.1 as f32);
        let wine = [88, 22, 40];
        let dyes = [Dye::default(), Dye::new(None, 0), Dye::new(Some(wine), 50), Dye::new(Some(wine), 80), Dye::new(Some(wine), 100)];
        let mut look = Look { copy: [w, h, 0.0, 10.0], target: [w, h, 0.0, 1.0], from: [0.0; 4], panes: [[0.0; 12]; MOST] };
        for (n, dye) in dyes.into_iter().enumerate() {
            let y = 10.0 + 82.0 * n as f32;
            for (k, (x, w, h, r, own)) in [(10.0, 300.0, 40.0, 20.0, [22, 26, 34, 120]), (330.0, 300.0, 72.0, 16.0, [18, 20, 28, 176])].into_iter().enumerate() {
                let [red, green, blue, much] = dye.on(own).map(|v| f32::from(v) / 255.0);
                look.panes[2 * n + k] = [x, y, w, h, r, 0.0, 0.0, 0.0, red, green, blue, much];
            }
        }
        let shot = drawn(&card, SIZE, &look, 10, &blurred)?;
        shot.keep("lens-dyes")?;
        // (Along the middle of each, from stripe to stripe.)
        let unlike = |y: i32| (60..260).flat_map(|x| shot.at(x, y)[..3].iter().zip(&shot.at(60, y)[..3]).map(|(a, b)| a.abs_diff(*b)).collect::<Vec<_>>()).max();
        assert_eq!((shot.at(160, 358)[..3].iter().rev().zip(wine).map(|(a, b)| a.abs_diff(b)).max() <= Some(4), unlike(358) <= Some(1)), (true, true), "{:?} {:?}", shot.at(160, 358), unlike(358));
        assert!(unlike(30) > Some(30) && unlike(112) > unlike(30));
        Ok(())
    }

    /// Two pills that run together are drawn as one glass: there is glass all along their neck, light on its sides and none across
    /// it, and nothing of it where their outline isn't. (On no window.)
    #[test]
    fn two_that_run_together_are_one_glass() -> Result<()> {
        use lumbak_core::melt::Rest;
        const SIZE: (i32, i32) = (320, 48);
        // (A PC with no card has no liquid look.)
        let Ok(card) = Card::new() else { return Ok(()) };
        let now = Instant::now();
        for (n, ms) in [0, 40, 60, 90, 130, 400].into_iter().enumerate() {
            let mut melt = Melt::new(Rest::two((10.0, 150.0), (158.0, 300.0)), (36.0, 18.0), 1.0);
            melt.go(now, Rest::one((14.0, 296.0), 150.0, 36.0));
            let water = melt.at(now + Duration::from_millis(ms));
            let size = SizeInt32 { Width: SIZE.0, Height: SIZE.1 };
            let mut blurred = card.blurred(size, 1.0)?;
            // Behind, all is one blue.
            unsafe {
                [&blurred.light, &blurred.deep].iter().for_each(|small| card.ctx.ClearRenderTargetView(&small.to, &[0.1, 0.3, 0.6, 1.0]));
            }
            blurred.corner = (0, 0);
            let (w, h) = (SIZE.0 as f32, SIZE.1 as f32);
            let mut look = Look { copy: [w, h, 0.0, 1.0], target: [w, h, 0.0, 1.0], from: [0.0; 4], panes: [[0.0; 12]; MOST] };
            look.panes[0] = [water.ends[0], 6.0, water.ends[1] - water.ends[0], 36.0, 18.0, water.mid, water.gap, water.soft, 0.08, 0.1, 0.13, 0.47];
            let shot = drawn(&card, SIZE, &look, 1, &blurred)?;
            shot.keep(&format!("lens-water-{n}"))?;
            let (waist, mid) = (water.waist(), water.mid as i32);
            let light = |x: i32, y: i32| i32::from(shot.at(x, y)[1]);
            if waist > 8.0 {
                // From one pill to the other along the middle there is no line, nor any px much brighter than the one before.
                assert!((mid - 20..mid + 20).all(|x| (light(x, 24) - light(x + 1, 24)).abs() < 4), "{ms} ms");
                assert!((0..4).any(|by| light(mid, 24 - waist as i32 + by) > light(80, 24) + 20), "its side, at {ms} ms");
            }
        }
        Ok(())
    }
}
