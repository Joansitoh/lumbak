//! Where the parts go on the look Base's one bar: the apps in the middle of the screen, what is before them at the start
//! of the bar and what is after them at its end.

/// Where each of `widths` starts, in their order, on a bar `wide` px long, `air` from its ends and `gap` from one to the
/// next (one of no width takes none). The one in place `middle` is in the middle of the bar, or as near to it as those
/// at its sides leave it. With no room for all they go one after another from the start, and past the end.
pub fn places<const N: usize>(widths: [f32; N], middle: usize, wide: f32, gap: f32, air: f32) -> [f32; N] {
    // How long a run of them is, with the gap that parts it from what comes next.
    let run = |some: &[f32]| some.iter().filter(|w| **w > 0.0).map(|w| w + gap).sum::<f32>();
    let (first, own) = (air + run(&widths[..middle]), widths[middle]);
    let last = wide - air - run(&widths[middle + 1..]) - own;
    let at = ((wide - own) / 2.0).round().min(last).max(first);
    let mut x = air;
    std::array::from_fn(|n| {
        if n == middle {
            x = at;
        } else if n == middle + 1 {
            x = x.max(last + own + gap);
        }
        let here = x;
        if widths[n] > 0.0 {
            x += widths[n] + gap;
        }
        here
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a bar of 1000, 8 between two and 10 at its ends.
    fn on<const N: usize>(widths: [f32; N], middle: usize) -> [f32; N] {
        places(widths, middle, 1000.0, 8.0, 10.0)
    }

    #[test]
    fn the_middle_one_is_in_the_middle_and_the_rest_at_the_two_ends() {
        assert_eq!(on([100.0, 50.0, 300.0, 80.0, 60.0], 2), [10.0, 118.0, 350.0, 842.0, 930.0]);
    }

    #[test]
    fn the_order_says_which_end() {
        assert_eq!(on([300.0, 100.0, 50.0], 0), [350.0, 832.0, 940.0]);
        assert_eq!(on([100.0, 50.0, 300.0], 2), [10.0, 118.0, 350.0]);
        assert_eq!(on([300.0], 0), [350.0]);
    }

    /// It is pushed off the middle by whichever side needs the room, and no further.
    #[test]
    fn the_middle_gives_way_before_anything_overlaps() {
        assert_eq!(on([400.0, 300.0, 60.0], 1), [10.0, 418.0, 930.0]);
        assert_eq!(on([60.0, 300.0, 400.0], 1), [10.0, 282.0, 590.0]);
        // All the room there is: 980 less two gaps.
        assert_eq!(on([400.0, 300.0, 264.0], 1), [10.0, 418.0, 726.0]);
    }

    #[test]
    fn with_no_room_they_follow_one_another_from_the_start() {
        assert_eq!(on([400.0, 500.0, 264.0], 1), [10.0, 418.0, 926.0]);
    }

    #[test]
    fn what_does_not_show_takes_no_place() {
        let [load, ai, _, clock] = on([0.0, 100.0, 300.0, 60.0], 2);
        assert_eq!((load, ai, clock), (10.0, 10.0, 930.0));
        assert_eq!(on([100.0, 300.0, 0.0, 60.0], 1)[3], 930.0);
    }
}
