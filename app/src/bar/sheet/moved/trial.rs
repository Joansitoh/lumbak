//! The film gone through by itself, in a trial.
use super::*;

/// What the made-up hand does: a key, a click on the lit button, away with the tour, the film again as from the settings,
/// and it all ends.
#[derive(Clone, Copy)]
pub enum Hand {
    Move(f32, f32),
    Pat,
    Key(usize),
    Click,
    Shut,
    See,
    End,
}

/// How long it waits before each, ms.
pub(super) const PLAY: &[(u64, &str, Hand)] = &[
    (1360, "look left", Hand::Move(90.0, 180.0)),
    (420, "look right", Hand::Move(850.0, 120.0)),
    (1900, "look up", Hand::Move(70.0, 25.0)),
    (420, "look down", Hand::Move(420.0, 480.0)),
    (420, "a pat", Hand::Pat),
    (1180, "Tab: the light is on Bring my settings", Hand::Key(0x09)),
    (700, "Tab: and on Start fresh", Hand::Key(0x09)),
    (700, "up: back on Bring my settings", Hand::Key(0x26)),
    (900, "a click on Bring my settings: the film's window goes, the made-up settings are the bar's, and the welcome tour comes", Hand::Click),
    (2500, "the tour is closed", Hand::Shut),
    (800, "the film again, as from the settings: it begins anew, and asks nothing at its end", Hand::See),
    (3700, "the eyes follow", Hand::Move(40.0, 140.0)),
    (450, "and back", Hand::Move(850.0, 380.0)),
    (600, "Enter: Done, and its window goes", Hand::Key(0x0D)),
    (700, "the end", Hand::End),
];

/// What was found of a made-up old lumbak.
pub fn made_up() -> Vec<String> {
    ["The bar at the bottom, floating", "Its accent color and its corners", "7 pinned apps, in their order", "2 icons of your own", "The clock with its seconds", "3 keys of the keyboard", "It starts with Windows"].map(String::from).to_vec()
}

/// `--fake-moved`: what it does by itself, once open.
pub fn pretend() {
    lumbak_core::aside::spawn(|| {
        let from = Instant::now();
        for (n, (wait, said, _)) in PLAY.iter().enumerate() {
            std::thread::sleep(std::time::Duration::from_millis(*wait));
            eprintln!("moved, by hand, {} ms since it all began: {said}", from.elapsed().as_millis());
            crate::play_moved(n);
        }
    });
}

pub fn hand(n: usize) -> Hand {
    PLAY.get(n).map_or(Hand::End, |step| step.2)
}

impl Scene {
    /// What the made-up hand does in this window, by the way of the real one.
    pub fn play(&self, hand: Hand) {
        let h = self.window.hwnd();
        let (at, spot) = (part_at(OFFER, self.stage.scale, self.stage.size), self.stage.leaves[OFFER].spots[0].0);
        let (x, y) = (at.x + spot.x + spot.w / 2.0, at.y + spot.y + spot.h / 2.0);
        crate::EVENTS.with_borrow_mut(|q| match hand {
            Hand::Move(x, y) => q.push(Event::Move(h, self.stage.px(x), self.stage.px(y))),
            Hand::Pat => {
                let at = self.stage.stands();
                let (x, y) = (at.mid, at.foot - at.side * 0.25);
                q.extend([Event::Press(h, x, y), Event::Click(h, x, y)]);
            }
            Hand::Key(key) => q.push(Event::Key(h, key)),
            Hand::Click => q.extend([Event::Press(h, x, y), Event::Click(h, x, y)]),
            _ => {}
        });
    }
}
