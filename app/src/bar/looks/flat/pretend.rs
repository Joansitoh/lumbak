//! The trial of the flat bar: the pointer goes over it by itself.
use super::*;

impl Bar {
    /// What it is made of, for `pretend`: each thing that can be pointed at, and its middle.
    pub(in crate::bar) fn flat_places(&self) -> Vec<(Hit, f32, f32)> {
        let Some(f) = &self.flat else { return Vec::new() };
        let bar = self.ground();
        let apps = (0..self.shown.len()).filter(|n| self.sighted(*n)).map(Hit::App);
        let tray = (0..self.tray.wide()).filter_map(|n| {
            let (abreast, across) = (self.abreast(), self.px(self.high()) / self.abreast() as f32);
            self.hit_tray((((n / abreast) as f32 + 0.5) * self.px(self.cell()), ((n % abreast) as f32 + 0.5) * across))
        });
        let signs = (0..self.system.chars().count()).map(Hit::Sign);
        let widgets = Widget::ALL.into_iter().map(|w| w.0).filter(|w| self.widget_wide(*w) > 0.0).map(Hit::Widget);
        let rest = [Some(Hit::Clock), f.main.then_some(Hit::Notes), Some(Hit::Desktop), self.titled().then_some(Hit::Switch)];
        [Hit::Start].into_iter().chain(apps).chain(tray).chain(signs).chain(widgets).chain(rest.into_iter().flatten()).filter_map(|on| self.on_ground(on).map(|s| (on, bar.x + s.x + s.w / 2.0, bar.y + s.y + s.h / 2.0))).collect()
    }
}

/// Where things are on the first bar, for `pretend`.
pub(in crate::bar) static PLACES: std::sync::Mutex<Vec<(Hit, f32, f32)>> = std::sync::Mutex::new(Vec::new());

/// `pretend` asked for them.
pub fn tell(bar: &Bar) {
    *PLACES.lock().unwrap() = bar.flat_places();
    flyout::tell(bar);
}

/// The pointer passes over everything a flat bar has, goes along an app from side to side, presses the first one and lets go outside of it, has its name
/// and its menu shown, and opens and closes the panels: by messages to the bar's own window, nothing of the real
/// pointer's. Each step is said on stderr with its time, how much was painted in it and where the thing is. `ask` has the loop call [`tell`].
pub fn pretend(bar: windows::Win32::Foundation::HWND, edge: Edge, ask: fn()) {
    use std::time::Duration;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use crate::WM_MOUSELEAVE;
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP};
    let named = |on| match on {
        Hit::Start => "Start",
        Hit::App(_) => "an app",
        Hit::Widget(Widget::Load) => "the load",
        Hit::Widget(Widget::Ai) => "the plans",
        Hit::Widget(Widget::Devices) => "the peripherals",
        Hit::Widget(Widget::Talk) => "the call",
        Hit::Arrow => "the arrow",
        Hit::Tray(_) => "an icon of the tray",
        Hit::Sign(_) | Hit::System => "the signs",
        Hit::Clock => "the clock",
        Hit::Notes => "the notifications",
        Hit::Switch => "all the windows",
        _ => "the desktop",
    };
    let bar = bar.0 as isize;
    lumbak_core::aside::spawn(move || {
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let send = |message, what: usize, (x, y): (f32, f32)| {
            let at = LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF));
            unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), at) };
        };
        let painted = || lumbak_compose::PAINTS.load(std::sync::atomic::Ordering::Relaxed);
        let from = std::time::Instant::now();
        let step = |what: String| eprintln!("{:5.1} s: {what}", from.elapsed().as_secs_f32());
        wait(3000); // the load has come
        ask();
        wait(60);
        let places = PLACES.lock().unwrap().clone();
        let at = |on: Hit| places.iter().find(|p| p.0 == on).map(|p| (p.1, p.2));
        for (on, x, y) in &places {
            let before = painted();
            send(WM_MOUSEMOVE, 0, (*x, *y));
            wait(250);
            step(format!("over {} at {x},{y}: painted {}", named(*on), painted() - before));
        }
        // From side to side of an app: Windows 7's light goes with the pointer.
        if let Some((x, y)) = at(Hit::App(1)) {
            let before = painted();
            for by in [-20.0, -10.0, 0.0, 10.0, 20.0, 10.0, 0.0, -10.0, -20.0] {
                send(WM_MOUSEMOVE, 0, (x + by, y));
                wait(120);
            }
            step(format!("along an app: painted {}", painted() - before));
        }
        if let Some(app) = at(Hit::App(0)) {
            let before = painted();
            send(WM_MOUSEMOVE, 0, app);
            wait(200);
            send(WM_LBUTTONDOWN, 1, app);
            wait(300);
            step(format!("pressed: painted {}", painted() - before));
            let off = edge.towards(-200.0);
            send(WM_MOUSEMOVE, 1, (app.0 + off.0, app.1 + off.1));
            send(WM_LBUTTONUP, 0, (app.0 + off.0, app.1 + off.1));
            wait(200);
            send(WM_MOUSEMOVE, 0, app);
            wait(1200);
            step("its name".into());
            send(WM_RBUTTONUP, 0, app);
            wait(1200);
            step("its menu".into());
            // Another comes in its place: a widget's, and the bar's own.
            for on in [Hit::Widget(Widget::Load), Hit::Clock] {
                let Some(to) = at(on) else { continue };
                send(WM_RBUTTONUP, 0, to);
                wait(1200);
                step(format!("the menu over {}", named(on)));
            }
            send(WM_RBUTTONUP, 0, app);
            wait(400);
        }
        for on in [Hit::Clock, Hit::System, Hit::Widget(Widget::Load), Hit::Arrow, Hit::Start, Hit::Notes, Hit::Desktop] {
            let Some(to) = at(if on == Hit::System { Hit::Sign(0) } else { on }) else { continue };
            for what in ["opened", "closed"] {
                send(WM_MOUSEMOVE, 0, to);
                send(WM_LBUTTONDOWN, 1, to);
                send(WM_LBUTTONUP, 0, to);
                wait(1500);
                step(format!("{} {what}", named(on)));
            }
        }
        send(WM_MOUSELEAVE, 0, (0.0, 0.0));
    });
}
