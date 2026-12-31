//! Taking the place of Windows' taskbar and giving it back: Explorer is asked on a thread of its own, and there is a guard for when we fall.
use crate::*;

/// Where what must be put back is written down, while we are the taskbar.
pub static TAKEN: OnceLock<PathBuf> = OnceLock::new();
/// Windows' taskbar is hidden and its place is ours.
pub static HIDDEN: AtomicBool = AtomicBool::new(false);
/// The window of a bar, for who sees whether the loop still answers (0: none yet).
pub static BAR: AtomicIsize = AtomicIsize::new(0);
/// `--not-main`: a trial has no bar on the main monitor.
pub static NOT_MAIN: AtomicBool = AtomicBool::new(false);
/// The message Explorer broadcasts when it has made its taskbar.
pub static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

/// The `taskbar` thread. Whoever asks Explorer something waits for its answer, and Explorer may
/// never give it: the loop only leaves the request here and goes on.
pub struct Asker(Sender<Box<dyn FnOnce() + Send>>);

impl Asker {
    pub fn new() -> Self {
        let (to, jobs) = channel::<Box<dyn FnOnce() + Send>>();
        _ = lumbak_core::aside::begin("taskbar", move || jobs.into_iter().for_each(|job| job()));
        Asker(to)
    }

    pub fn ask(&self, job: impl FnOnce() + Send + 'static) {
        _ = self.0.send(Box::new(job));
    }
}

/// Something failed `now`, besides what `failed` in the last minute: the ms to wait before making it all again. None:
/// it has failed for too long.
pub fn patience(failed: &mut Vec<Instant>, now: Instant) -> Option<u32> {
    failed.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
    failed.push(now);
    (failed.len() <= 10).then(|| 250 << (failed.len() - 1).min(4))
}

/// Windows' banners, tray and taskbar back, if we took them. Two seconds each at most: past that the guard
/// puts the banners and the taskbar back.
pub fn give_back() {
    lumbak_core::store::settle();
    // (Nor does a password of ours stay in the clipboard.)
    taskbar::within(Duration::from_secs(1), lumbak_platform::clipboard::forget_all);
    if let Some(dir) = TAKEN.get() {
        taskbar::within(Duration::from_secs(2), || _ = banners::restore(dir));
        taskbar::within(Duration::from_secs(2), || tray::stop(dir));
        taskbar::within(Duration::from_secs(2), || _ = taskbar::restore(dir));
    }
}

/// A loop that no longer answers is a taskbar that nobody has, and nobody else would say so: it ends as if it had fallen, and the
/// guard starts another. (From the thread of its own, which is all that still runs then.)
pub fn watchdog() {
    _ = lumbak_core::aside::begin("watchdog", || {
        let mut missed = 0;
        while missed < 4 {
            std::thread::sleep(Duration::from_secs(20));
            let bar = HWND(BAR.load(Relaxed) as _);
            let answers = || unsafe { SendMessageTimeoutW(bar, WM_NULL, WPARAM(0), LPARAM(0), SMTO_NORMAL, 10_000, None) }.0 != 0;
            missed = if !unsafe { IsWindow(Some(bar)) }.as_bool() || answers() { 0 } else { missed + 1 };
        }
        eprintln!("lumbak: the loop has not answered for two minutes");
        give_back();
        std::process::exit(taskbar::FELL as i32);
    });
}

/// A bar's strip, for the `taskbar` thread: its window, its monitor, the edge it is at, and how deep.
pub type Strip = (isize, RECT, Edge, i32);

pub fn strips(bars: &[Bar]) -> Vec<Strip> {
    // (What is hooked is over the windows, and keeps nothing from them, unless it is on a bar.)
    bars.iter().filter(|b| b.tab_edge().is_none_or(|(_, whole)| whole)).map(|b| (b.screen.input().0 as isize, b.screen.rect, b.screen.edge, b.thickness())).collect()
}

pub fn reserve(strips: Vec<Strip>) {
    for (bar, monitor, edge, deep) in strips {
        taskbar::reserve(HWND(bar as _), monitor, edge, deep);
    }
}

/// Starting with Windows follows its option: the task at log on is made (for this file, wherever it is now) or
/// taken away. Off this thread: it talks to a service.
pub fn with_windows(on: bool) {
    lumbak_core::aside::spawn(move || {
        if let Err(e) = std::env::current_exe().map_err(|e| e.to_string()).and_then(|exe| autostart::set(&exe, on).map_err(|e| e.to_string())) {
            eprintln!("lumbak: starting with Windows stays as it was: {e}");
        }
    });
}

/// Hide Windows' taskbar and take its place, or what isn't ours of it yet: the strips and the tray. On the `taskbar` thread. With
/// no Explorer yet (at sign-in) nothing is taken, and it is tried again when Explorer says it is there, and each minute.
pub fn take_over(dir: &std::path::Path, strips: Vec<Strip>) {
    // No guard, no hiding: nothing is taken that might not be given back.
    if TAKEN.get().is_none() {
        if let Err(e) = taskbar::spawn_guard(dir) {
            return eprintln!("lumbak: no guard, Windows' taskbar stays: {e}");
        }
        guarded(dir);
    }
    if !HIDDEN.load(Relaxed) {
        if let Err(e) = taskbar::hide(dir) {
            return eprintln!("lumbak: Windows' taskbar stays for now: {e}");
        }
        HIDDEN.store(true, Relaxed);
        reserve(strips);
        calls::on_change(|| post(WM_CALLS));
    }
    if !tray::start(dir, tray_changed) {
        eprintln!("lumbak: the tray stays with Windows");
    }
}

/// There is a guard: only now is there something to give back on the way out.
pub fn guarded(dir: &std::path::Path) {
    _ = TAKEN.set(dir.into());
    // Whoever looks for Explorer's taskbar must not find our tray's window instead.
    taskbar::set_bypass(tray::bypass);
}

impl App {
    /// Explorer made its taskbar again: ours stays the one there is.
    pub fn explorer_again(&mut self) {
        let now = taskbar::explorer_tray().map(|h| h.0 as isize);
        let (recreated, strips) = (now != self.tray, strips(&self.bars));
        self.tray = now;
        self.explorer.ask(move || {
            // The first taskbar Explorer makes, if it had none when we started.
            if let (false, Some(dir)) = (HIDDEN.load(Relaxed), TAKEN.get()) {
                return take_over(dir, strips);
            }
            taskbar::sync_explorer(recreated);
            if recreated {
                reserve(strips);
            }
            tray::raise();
        });
    }

    /// The second bar has come, or is gone: windows stop at it, or reach the edge again.
    pub fn far_strips(&mut self) {
        let far: Vec<Strip> = strips(&self.bars[hooks::whole(&self.bars)..]);
        if far != self.far_was {
            let old = std::mem::replace(&mut self.far_was, far.clone());
            if self.args.take {
                self.explorer.ask(move || {
                    old.iter().filter(|old| far.iter().all(|new| new.0 != old.0)).for_each(|old| taskbar::unreserve(HWND(old.0 as _)));
                    reserve(far);
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_fails_is_tried_later_each_time_and_not_for_ever() {
        let (mut failed, now) = (Vec::new(), Instant::now());
        let waits: Vec<_> = (0..11).map(|_| patience(&mut failed, now)).collect();
        assert_eq!(waits[..6], [250, 500, 1000, 2000, 4000, 4000].map(Some));
        assert_eq!(waits[10], None);
        assert_eq!(patience(&mut failed, now + Duration::from_secs(61)), Some(250));
    }
}
