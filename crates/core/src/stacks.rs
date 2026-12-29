//! The notifications of our own looks, one app's together: which go in a stack, which of them is on top, and how many more an
//! unfolded one shows. Only decides: `app/src/bar/stacks.rs` paints and moves them. Windows 10's list groups them by [`of`] too.

use std::time::Duration;

/// How far the pointer may go up or down on a card and be still, px at 100 %; and how long it can be on one card without being still.
pub const STILL: f32 = 8.0;
const LONGEST: Duration = Duration::from_millis(160);

/// The places of those with the same sender together, in the order they come: the newest first, and the stacks by their newest.
pub fn of<T: PartialEq>(senders: &[T]) -> Vec<Vec<usize>> {
    let mut stacks: Vec<Vec<usize>> = Vec::new();
    for (n, sender) in senders.iter().enumerate() {
        match stacks.iter_mut().find(|stack| senders[stack[0]] == *sender) {
            Some(stack) => stack.push(n),
            None => stacks.push(vec![n]),
        }
    }
    stacks
}

/// What is being answered is on top of its stack until that is over: another that comes doesn't take the box from under the hand.
pub fn on_top(stack: &mut [usize], answered: Option<usize>) {
    if let Some(at) = answered.and_then(|n| stack.iter().position(|s| *s == n)) {
        stack[..=at].rotate_right(1);
    }
}

/// How many show under the one on top of each, in `room` px of what is left with all of them folded: `under` says how high each of
/// those is, and `unfolded` which stacks are, the one unfolded first having the room first. Nothing else gives way for them.
pub fn shown(under: &[Vec<f32>], unfolded: &[usize], mut room: f32) -> (Vec<usize>, f32) {
    let mut shown = vec![0; under.len()];
    for stack in unfolded {
        let Some(all) = under.get(*stack) else { continue };
        for high in all {
            if *high > room {
                break;
            }
            room -= high;
            shown[*stack] += 1;
        }
    }
    (shown, room)
}

/// Whether the pointer goes on resting on a card, `moved` times [`STILL`] from where that began and so long since it came to it: one on its
/// way to another opens none of those between, and one that is slow opens what it is on.
pub fn rests(moved: f32, since: Duration) -> bool {
    moved.abs() <= 1.0 || since >= LONGEST
}

/// The pointer has gone to another card, which is not to go from under it. `open`: how much higher than a line each one is that is open
/// between that card and the end of the list that is still, the nearest first: those that go on so, with `room` px left for them, and how
/// much is kept free at that end for the ones there is no room for. (`held`: what already was; `grows`: how much higher the card itself is
/// from now on, which goes that way first. All that was of that card on the screen is still of it.)
pub fn stay(open: &[f32], held: f32, grows: f32, room: f32) -> (usize, f32) {
    let mut left = room;
    let stay = open.iter().take_while(|high| { let fits = **high <= left; if fits { left -= **high; } fits }).count();
    (stay, (held + open[stay..].iter().sum::<f32>() - grows).min(left).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_app_has_its_own_and_they_go_by_their_newest() {
        assert_eq!(of(&["mail", "chat", "mail", "news", "chat", "mail"]), [vec![0, 2, 5], vec![1, 4], vec![3]]);
        assert!(of::<&str>(&[]).is_empty());
    }

    #[test]
    fn one_that_comes_takes_its_stack_to_the_front() {
        assert_eq!(of(&["chat", "mail", "chat"])[0], [0, 2]);
        assert_eq!(of(&["mail", "chat", "mail", "chat"])[0], [0, 2]);
    }

    #[test]
    fn the_one_being_answered_stays_on_top_and_the_rest_in_their_order() {
        let with = |answered| {
            let mut stack = vec![0, 2, 5];
            on_top(&mut stack, answered);
            stack
        };
        assert_eq!([with(Some(5)), with(Some(0)), with(Some(3)), with(None)], [vec![5, 0, 2], vec![0, 2, 5], vec![0, 2, 5], vec![0, 2, 5]]);
    }

    #[test]
    fn the_pointer_rests_once_it_is_still_or_slow() {
        let ms = Duration::from_millis;
        assert!(rests(0.0, ms(0)) && rests(-1.0, ms(20)) && !rests(1.1, ms(20)) && !rests(-9.0, ms(159)) && rests(-9.0, ms(160)));
    }

    #[test]
    fn those_before_the_one_under_the_pointer_stay_open() {
        assert_eq!(stay(&[], 0.0, 90.0, 500.0), (0, 0.0));
        assert_eq!(stay(&[90.0, 40.0], 0.0, 60.0, 130.0), (2, 0.0));
        // With no room for all, the furthest gives its own to the card, and the rest of it is kept free.
        assert_eq!(stay(&[90.0, 40.0], 0.0, 30.0, 100.0), (1, 10.0));
        assert_eq!(stay(&[90.0], 0.0, 100.0, 50.0), (0, 0.0));
        assert_eq!(stay(&[90.0], 0.0, 0.0, 85.0), (0, 85.0));
        assert_eq!(stay(&[], 25.0, 10.0, 500.0), (0, 15.0));
    }

    #[test]
    fn folded_none_shows_under_the_one_on_top() {
        assert_eq!(shown(&[vec![48.0; 3], vec![]], &[], 500.0), (vec![0, 0], 500.0));
    }

    #[test]
    fn unfolded_it_shows_what_there_is_room_for() {
        assert_eq!(shown(&[vec![48.0; 3]], &[0], 144.0), (vec![3], 0.0));
        assert_eq!(shown(&[vec![48.0; 3]], &[0], 143.0), (vec![2], 47.0));
        assert_eq!(shown(&[vec![48.0; 3]], &[0], 40.0), (vec![0], 40.0));
    }

    /// (One that is too high ends it: what is told as missing are the oldest.)
    #[test]
    fn none_is_skipped_for_a_lower_one() {
        assert_eq!(shown(&[vec![48.0, 128.0, 48.0]], &[0], 120.0), (vec![1], 72.0));
    }

    #[test]
    fn the_one_unfolded_first_has_the_room_first() {
        let under = [vec![48.0; 2], vec![48.0; 2]];
        assert_eq!(shown(&under, &[1, 0], 150.0).0, [1, 2]);
        assert_eq!(shown(&under, &[0, 1], 150.0).0, [2, 1]);
        assert_eq!(shown(&under, &[7], 150.0).0, [0, 0]);
    }
}
