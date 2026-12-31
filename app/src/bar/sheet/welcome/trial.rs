//! The tour gone through by itself, in a trial.
use super::*;

/// What the made-up hand clicks: the lit button, or the choice that makes the settings so (it is told those there are too).
pub(super) enum Hand {
    Move(f32, f32),
    Pat,
    On,
    Pick(fn(&Settings, &Settings) -> bool),
}

/// How long it waits before each, ms.
pub(super) const PLAY: &[(u64, &str, Hand)] = &[
    (1100, "look left", Hand::Move(68.0, 130.0)),
    (400, "then up", Hand::Move(320.0, 24.0)),
    (400, "then right", Hand::Move(630.0, 194.0)),
    (400, "a pat", Hand::Pat),
    (1300, "and another", Hand::Pat),
    (1200, "Start", Hand::On),
    (1500, "Base", Hand::Pick(|to, _| to.look == Look::Base)),
    (1600, "Windows 10", Hand::Pick(|to, _| to.look == Look::Windows10)),
    (1600, "Islands", Hand::Pick(|to, _| to.look == Look::Islands)),
    (1500, "Next: the color", Hand::On),
    (1100, "coral", Hand::Pick(|to, _| to.accent == Accent::Fixed(PRESETS[4]))),
    (1100, "liquid", Hand::Pick(|to, _| to.islands_glass == Glass::Liquid)),
    (1300, "blurred", Hand::Pick(|to, _| to.islands_glass == Glass::Blur)),
    (1000, "Next: what to know", Hand::On),
    // (The character goes by the three of them.)
    (6000, "Next: ready", Hand::On),
    (1100, "start with Windows, the other way", Hand::Pick(|to, is| to.start_with_windows != is.start_with_windows)),
    (900, "and back", Hand::Pick(|to, is| to.start_with_windows != is.start_with_windows)),
    (11_600, "left alone it dozed off: the pointer moves, and it wakes", Hand::Move(560.0, 470.0)),
    (1400, "Done: it leaps to the real bar", Hand::On),
];

/// `--fake-welcome`: it goes through the steps by itself, once open.
pub fn pretend() {
    lumbak_core::aside::spawn(|| {
        let from = Instant::now();
        eprintln!("welcome at 0.0 s: hello");
        for (n, (wait, said, _)) in PLAY.iter().enumerate() {
            let painted = PAINTS.load(Relaxed);
            std::thread::sleep(Duration::from_millis(*wait));
            eprintln!("  painted {} since", PAINTS.load(Relaxed) - painted);
            eprintln!("welcome at {:.1} s: {said}", from.elapsed().as_secs_f32());
            crate::play_welcome(n);
        }
        std::thread::sleep(Duration::from_millis(1800));
        crate::play_welcome(usize::MAX);
    });
}
