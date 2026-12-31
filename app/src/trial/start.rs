//! `--fake-start` and `--fake-start-options`: the Start menu is typed in by itself, and its options change one after another.
use crate::*;

/// Things typed in the Start menu open on `bar` (each is said on stderr), by messages to its own window and
/// no key at all: one, more, less, something else, the arrows, a long word, and Esc; in the pill, all the apps
/// and back; then the buttons of the foot, the ways of leaving there and back, and the user's. All that after `first`.
pub fn pretend_start(bar: HWND, pill: bool, first: impl FnOnce() + Send + 'static) {
    let bar = bar.0 as isize;
    lumbak_core::aside::spawn(move || {
        first();
        const ESC: usize = 0x1B;
        const DOWN: usize = 0x28;
        const UP: usize = 0x26;
        const BACK: &str = "\u{8}";
        const TAB: usize = 0x09;
        const ENTER: usize = 0x0D;
        // What is typed, or the key; and ms to the next.
        let mut steps: Vec<(&str, usize, u64)> = vec![("", 0, 2500), ("c", 0, 1200), ("a", 0, 1200), ("l", 0, 1500), (BACK, 0, 250), (BACK, 0, 250), (BACK, 0, 1200)];
        steps.extend([("v", 0, 120), ("s", 0, 120), ("c", 0, 1500), (BACK, 0, 90), (BACK, 0, 1000), ("", DOWN, 350), ("", DOWN, 350), ("", DOWN, 700), ("", UP, 350), ("", UP, 1000), (BACK, 0, 1200)]);
        steps.extend(["c", "o", "n", "f", "i", "g", "u", "r", "a", "c", "i", "o", "n"].map(|c| (c, 0, 70)));
        steps.extend([("", 0, 1500), ("", ESC, 1500)]);
        if pill {
            steps.extend([("", TAB, 300), ("", TAB, 500), ("", ENTER, 1500), ("", DOWN, 300), ("", DOWN, 300), ("", DOWN, 900), ("", ESC, 1500)]);
        }
        // The user's, (all the apps,) locking, and leaving; that one twice, and on to the user's again.
        steps.extend((0..3 + pill as u8).map(|_| ("", TAB, 300)));
        steps.extend([("", ENTER, 1200), ("", ENTER, 1000), ("", TAB, 300), ("", TAB, 800), ("", ENTER, 0)]);
        for (text, key, wait) in steps {
            if !text.is_empty() || key != 0 {
                eprintln!("step {text:?} {key:#x}");
            }
            let post = |message, what: usize| unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), LPARAM(0)) };
            text.encode_utf16().for_each(|unit| post(WM_CHAR, unit as usize));
            if key != 0 {
                post(WM_KEYDOWN, key);
            }
            std::thread::sleep(Duration::from_millis(wait));
        }
    });
}

/// The options of the Start menu one after another, each told to the loop by its number and said on stderr.
pub fn pretend_start_options(kind: settings::StartMenu) {
    lumbak_core::aside::spawn(move || {
        std::thread::sleep(Duration::from_millis(2000));
        for (n, step) in bar::start_steps(kind).iter().enumerate() {
            eprintln!("start option {n}: {}", step.says);
            post_with(WM_START, n + 1, 0);
            std::thread::sleep(Duration::from_millis(1500));
        }
        eprintln!("start options: done");
    });
}
