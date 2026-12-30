//! The Windows key and what is typed right after it, so fast that the first letter goes down before the Windows key is up. For
//! Windows that is a shortcut (Win+S is its own search); for whoever types it is Start and an "s".
//!
//! So a letter that comes right after the Windows key waits a moment for it to go up. If it does, it is that letter in our Start.
//! If not (or the letter goes up first, or another key comes) it is the shortcut: typed again as it came, for `keys` to decide as
//! ever. It stands before `keys`, which hears of a letter only then. Only quick ones wait, and never more than [`OVERLAP`].
use crate::keys::{Event, REPEAT_MS};

/// Ms from the Windows key's press to the letter's: later than that nobody is typing.
const QUICK: u32 = 150;
/// Ms that both are down at once in somebody's typing; and what a letter waits.
pub const OVERLAP: u32 = 60;

const WINS: [u32; 2] = [0x5B, 0x5C];
const MODIFIERS: [u32; 3] = [0x10, 0x11, 0x12];

/// What to do with a key before `keys` hears of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer {
    /// It goes on.
    Pass,
    /// Nobody gets it.
    Swallow,
    /// The same, and [`Rolled::late`] is to be asked in [`OVERLAP`] ms.
    Wait,
    /// The press of this one, which waited, is typed again; and then the key goes on.
    After(u32),
    /// It goes on, and is a tap: this is to be typed in the Start that opens.
    Typed(u32),
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Rolled {
    /// When the Windows key went down, with nothing since.
    alone: Option<u32>,
    /// The letter that waits, and since when.
    waits: Option<(u32, u32)>,
    /// The one that was for our Start, still down: when it was last heard.
    ours: Option<(u32, u32)>,
}

impl Rolled {
    pub const fn new() -> Self {
        Rolled { alone: None, waits: None, ours: None }
    }

    /// `down`: whether Windows has a key down, not counting this event yet. Not for a key that lumbak types.
    pub fn key(&mut self, e: Event, down: impl Fn(u32) -> bool) -> Answer {
        let since = |then: u32| e.time.wrapping_sub(then);
        if let Some((vk, last)) = self.ours.filter(|(vk, _)| *vk == e.vk) {
            self.ours = (!e.up).then_some((vk, e.time));
            // (Its release goes where its press went. Older than a repeat can be, that never came and this is another press.)
            if e.up || since(last) < REPEAT_MS {
                return Answer::Swallow;
            }
            self.ours = None;
        }
        let win = WINS.contains(&e.vk);
        if let Some((vk, at)) = self.waits.take() {
            self.alone = None;
            if win && e.up && since(at) <= OVERLAP {
                self.ours = Some((vk, e.time));
                return Answer::Typed(vk);
            }
            return Answer::After(vk);
        }
        if win {
            if e.up {
                self.alone = None;
            } else if !WINS.into_iter().any(&down) {
                self.alone = Some(e.time);
            }
            return Answer::Pass;
        }
        if e.up {
            return Answer::Pass; // (of what was typed before it)
        }
        let quick = self.alone.take().is_some_and(|at| since(at) <= QUICK);
        if quick && waits(e.vk) && !down(e.vk) && !MODIFIERS.into_iter().any(&down) {
            self.waits = Some((e.vk, e.time));
            return Answer::Wait;
        }
        Answer::Pass
    }

    /// The moment is over: the letter that still waits, whose press is to be typed again.
    pub fn late(&mut self) -> Option<u32> {
        self.waits.take().map(|(vk, _)| vk)
    }
}

/// Letters and digits. (But L: Windows locks the PC only for a real one.)
fn waits(vk: u32) -> bool {
    matches!(vk, 0x30..=0x39 | 0x41..=0x5A) && vk != 0x4C
}

#[cfg(test)]
mod tests {
    use super::*;
    use Answer::*;

    const WIN: u32 = 0x5B;
    const S: u32 = 0x53;
    const P: u32 = 0x50;

    /// Each key with its ms, and which way; Windows has down what was let through.
    fn play(steps: &[(u32, bool, u32)]) -> Vec<Answer> {
        let (mut rolled, mut has) = (Rolled::default(), Vec::<u32>::new());
        let mut one = |&(vk, up, time): &(u32, bool, u32)| {
            let answer = rolled.key(Event { vk, up, ours: false, time: time.wrapping_add(u32::MAX - 100) }, |k| has.contains(&k));
            if let After(vk) = answer {
                has.push(vk);
            }
            if !matches!(answer, Swallow | Wait) {
                if up { has.retain(|k| *k != vk) } else { has.push(vk) }
            }
            answer
        };
        steps.iter().map(&mut one).collect()
    }

    #[test]
    fn a_letter_on_top_of_the_windows_key_is_typed() {
        let fast = [(WIN, false, 0), (S, false, 70), (WIN, true, 100), (P, false, 130), (S, true, 140), (P, true, 190), (S, false, 220), (S, true, 260)];
        assert_eq!(play(&fast), [Pass, Wait, Typed(S), Pass, Swallow, Pass, Pass, Pass]);
        // Its release lost, the next press of it is heard.
        let lost = [(WIN, false, 0), (S, false, 50), (WIN, true, 80), (S, false, 9_000), (S, true, 9_050)];
        assert_eq!(play(&lost), [Pass, Wait, Typed(S), Pass, Pass]);
    }

    #[test]
    fn a_shortcut_is_a_shortcut() {
        assert_eq!(play(&[(WIN, false, 0), (S, false, 90), (S, true, 140), (WIN, true, 170)]), [Pass, Wait, After(S), Pass], "let go first");
        assert_eq!(play(&[(WIN, false, 0), (S, false, 90), (WIN, true, 190)]), [Pass, Wait, After(S)], "both held");
        assert_eq!(play(&[(WIN, false, 0), (S, false, 300), (WIN, true, 320)]), [Pass; 3], "with time to think");
        assert_eq!(play(&[(WIN, false, 0), (S, false, 50), (P, false, 70), (WIN, true, 90)]), [Pass, Wait, After(S), Pass], "two at once");
        assert_eq!(play(&[(WIN, false, 0), (0x10, false, 30), (S, false, 60), (WIN, true, 90)]), [Pass; 4], "with Shift");
        assert_eq!(play(&[(WIN, false, 0), (0x4C, false, 60), (WIN, true, 90)]), [Pass; 3], "Win+L");
        let mut rolled = Rolled::default();
        let e = |vk, time| Event { vk, up: false, ours: false, time };
        rolled.key(e(WIN, 0), |_| false);
        assert_eq!((rolled.key(e(S, 50), |k| k == WIN), rolled.late(), rolled.late()), (Wait, Some(S), None));
    }

    #[test]
    fn what_is_typed_by_itself_is_not_looked_at() {
        assert_eq!(play(&[(S, false, 0), (WIN, false, 20), (S, true, 40), (WIN, true, 60), (P, false, 90), (P, true, 120)]), [Pass; 6]);
    }
}
