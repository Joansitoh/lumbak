//! Hearing that the windows changed, said once they calm down.

use super::*;

/// Bursts become one notification per this long: opening a window fires a dozen events, some apps
/// retitle constantly (a game's title with its fps).
pub(super) const CALM_MS: u32 = 200;

thread_local! {
    static CHANGED: Cell<Option<fn()>> = const { Cell::new(None) };
    static BURST: RefCell<Burst> = const { RefCell::new(Burst { waiting: false, dirty: false }) };
}

/// Call `changed` when a window opens, closes, retitles, minimizes or comes back, or another comes
/// to the front: time to `list_windows` again. False if Windows refused a hook.
///
/// Call it once, from the thread with the message loop: `changed` runs on it. It runs inside
/// `GetMessageW` or `DispatchMessageW`, and `GetMessageW` does not return because of it, so it must
/// post a message (or the loop sleeps on) and do nothing else. The first change of a burst and a
/// change of the window in front are told at once, the rest together 200 ms later; at rest there is
/// no timer.
// ponytail: the hooks stay for the life of the process; an `unwatch` when something needs one.
pub fn watch(changed: fn()) -> bool {
    CHANGED.set(Some(changed));
    [
        (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
        (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
        (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE), // and EVENT_OBJECT_SHOW, between them
        (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
        (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
    ]
    .into_iter()
    // Not WINEVENT_SKIPOWNPROCESS: Settings has a button too.
    .all(|(lo, hi)| !unsafe { SetWinEventHook(lo, hi, None, Some(on_event), 0, 0, WINEVENT_OUTOFCONTEXT) }.is_invalid())
}

pub(super) unsafe extern "system" fn on_event(_: HWINEVENTHOOK, event: u32, h: HWND, object: i32, child: i32, _: u32, _: u32) {
    let front = event == EVENT_SYSTEM_FOREGROUND;
    if front && matches!(class(h).as_str(), "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "TaskSwitcherWnd") {
        crate::keys::theirs_came();
    }
    // Every control, tooltip and menu fires these too: only a window with a button counts, or one
    // that had it (closed, hidden or cloaked, it no longer passes for one).
    let ours = || object == OBJID_WINDOW.0 && child == CHILDID_SELF as i32 && (LISTED.lock().unwrap().contains(&(h.0 as isize)) || is_app_window(h));
    if !(front || ours()) {
        return;
    }
    let was_calm = BURST.with_borrow(|b| !b.waiting);
    if BURST.with_borrow_mut(|b| b.event(front)) {
        tell();
    }
    if was_calm {
        // It repeats until `on_calm` ends it. With no window its id is Windows' to choose.
        unsafe { SetTimer(None, 0, CALM_MS, Some(on_calm)) };
    }
}

pub(super) unsafe extern "system" fn on_calm(_: HWND, _: u32, id: usize, _: u32) {
    if BURST.with_borrow_mut(Burst::pause_over) {
        tell();
    } else {
        unsafe { _ = KillTimer(None, id) };
    }
}

pub(super) fn tell() {
    if let Some(f) = CHANGED.get() {
        f();
    }
}

// ---- pure: nothing below needs Windows (bound for `core`)
