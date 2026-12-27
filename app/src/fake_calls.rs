//! `--fake-calls`: what apps say on their buttons, all of it made up and in made-up apps, one thing after another: badges of
//! each kind that come, change and go, how far something is in each of its ways, and one that asks for the user until it is
//! looked at. Each step is told on stderr. It ends by itself, some 20 s after the start.
//!
//! No program is heard and nothing is asked of Explorer: this is a trial, which never has the taskbar (`calls`).
use super::*;
use lumbak_core::calls::{Change, Picture, WHOLE};
use lumbak_core::folders::Folder;

/// The window in front, while it plays: they are the made-up apps' places, from 1.
static FRONT: Mutex<Option<isize>> = Mutex::new(None);
/// Some of Windows' own, for their icons: nothing of them runs. The last two are in a folder, where there are folders.
const APPS: [&str; 8] = ["notepad", "mspaint", "charmap", "mstsc", "taskmgr", "perfmon", "cleanmgr", "msinfo32"];

fn app(n: usize) -> String {
    format!(r"C:\Windows\System32\{}.exe", APPS[n])
}

/// The apps are the made-up ones while it plays.
pub fn fill(apps: &mut Apps, flat: bool) {
    let Some(front) = *FRONT.lock().unwrap_or_else(PoisonError::into_inner) else { return };
    let window = |n: usize| wins::Win { hwnd: n as isize + 1, title: format!("Made-up window {}", n + 1), app: app(n), minimized: false };
    let mut all: Vec<wins::Button> = (0..APPS.len()).map(|n| wins::Button { app: app(n), windows: vec![window(n)], recent: n as isize + 1 }).collect();
    let folder = Folder { id: 1, name: String::new(), sign: None, apps: vec![app(6), app(7)] };
    if !flat {
        all.truncate(6);
        all.push(wins::Button { app: folder.key(), windows: vec![window(6), window(7)], recent: 7 });
    }
    bar::own_icons::seat(&all, &[folder]);
    (apps.list, apps.front) = (all, front);
    apps.each.clear();
}

/// The play, on a thread of its own.
pub fn begin() {
    let bring = |window: isize| {
        *FRONT.lock().unwrap_or_else(PoisonError::into_inner) = Some(window);
        wins_changed();
    };
    *FRONT.lock().unwrap_or_else(PoisonError::into_inner) = Some(1);
    calls::on_change(|| post(WM_CALLS));
    std::thread::spawn(move || {
        let from = Instant::now();
        let step = |what: &str, wait: u64| {
            eprintln!("calls at {:.1} s: {what}", from.elapsed().as_secs_f32());
            std::thread::sleep(Duration::from_millis(wait));
        };
        let state = |window, flag| calls::pretend(window, Change::State(flag));
        let value = |window, of_100: isize| calls::pretend(window, Change::Value(WHOLE * of_100 / 100));
        step("nothing yet", 2500);
        calls::pretend_number(2, "1");
        calls::pretend(3, Change::Overlay(Some(Some(drawn()))));
        calls::pretend(4, Change::Overlay(Some(None)));
        [(7, "4"), (8, "5")].into_iter().for_each(|(w, n)| calls::pretend_number(w, n));
        step("badges come: a number, an app's own picture, one with neither, and two in a folder", 1800);
        for n in ["2", "3", "12", "99+"] {
            calls::pretend_number(2, n);
            step("the number is another", 700);
        }
        [2, 7, 8].into_iter().for_each(|w| calls::pretend_number(w, ""));
        [3, 4].into_iter().for_each(|w| calls::pretend(w, Change::Overlay(None)));
        step("they go", 1000);
        state(3, 1);
        for (window, done, flag) in [(4, 45, 8), (5, 70, 4)] {
            value(window, done);
            state(window, flag);
        }
        for n in 0..=20 {
            value(2, 5 * n);
            if n == 0 {
                step("something is going on: one gets on, one nobody knows, one is paused at 45, one failed at 70", 0);
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        [4, 5].into_iter().for_each(|w| state(w, 2));
        step("the paused and the failed one go on", 1000);
        [2, 3, 4, 5].into_iter().for_each(|w| state(w, 0));
        step("all done: the marks are back", 1200);
        calls::pretend_asks(vec![3, 8]);
        step("one asks for the user, and one in the folder", 3600);
        calls::pretend_number(3, "2");
        value(3, 60);
        step("and has a badge and gets on, all at once", 1500);
        calls::pretend_asks(vec![]);
        bring(3);
        step("it is looked at: its light goes", 1200);
        calls::pretend_number(3, "");
        state(3, 0);
        step("done", 700);
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

/// A small green circle, as an app would draw it.
fn drawn() -> Arc<Picture> {
    let px = |i: i32| {
        let part = (16.0 - ((i % 32) as f32 - 15.5).hypot((i / 32) as f32 - 15.5)).clamp(0.0, 1.0);
        [60.0, 180.0, 70.0, 255.0].map(|v: f32| (v * part) as u8)
    };
    Arc::new(Picture { w: 32, h: 32, bgra: (0..32 * 32).flat_map(px).collect() })
}
