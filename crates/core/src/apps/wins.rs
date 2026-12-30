//! What the bar does with an app's windows: the marks under it, what a click on it means, and where a
//! window goes when its picture is dropped somewhere. All with windows as numbers and boxes in px.

use crate::lumbi::Spot;

/// The most marks an app has, however many windows.
pub const MARKS: usize = 3;

/// The marks under an app: how many, and which is the window in front's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub count: usize,
    pub front: Option<usize>,
    /// One of its windows asks for the user.
    pub asks: bool,
    /// The window it is the button of, on a bar where each has its own.
    pub window: isize,
}

/// The marks of an app with these windows, in the order that doesn't move: `each` has one, or all have
/// one together. Past the last mark, that one stands for the rest.
pub fn marks(windows: &[isize], front: isize, each: bool) -> Marks {
    let count = windows.len().min(if each { MARKS } else { 1 });
    Marks { count, front: windows.iter().position(|w| *w == front).map(|n| n.min(count - 1)), asks: false, window: 0 }
}

/// Of the windows that asked for the user, those that still do: one that came to the front has been seen, and one that is
/// no longer `listed` asks for nothing.
pub fn still_asking(asked: &mut Vec<isize>, listed: &[isize], front: isize) {
    asked.retain(|w| *w != front && listed.contains(w));
}

/// What a click on an app does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Start,
    Bring(isize),
    /// Out of the way: minimised.
    Away(isize),
}

/// A click on an app with these windows, the last used of which is `recent`; `front` is the one in
/// front, if it is one of them. An app in front goes to its next window, and only one with no other goes out of the way.
pub fn click(windows: &[isize], recent: isize, front: Option<isize>) -> Click {
    match front {
        _ if windows.is_empty() => Click::Start,
        None => Click::Bring(recent),
        Some(front) if windows.len() > 1 => Click::Bring(next(windows, front)),
        Some(front) => Click::Away(front),
    }
}

/// The window after `front`, by their numbers, and after the last the first. Not by when they were used:
/// that order shuffles as one goes round, and two windows would take turns with a third never seen.
fn next(windows: &[isize], front: isize) -> isize {
    let after = windows.iter().filter(|w| **w > front).min();
    after.or_else(|| windows.iter().min()).copied().unwrap_or(front)
}

/// What the bar of `monitor` shows of an app when each bar has only the windows of its own monitor: those of `windows`
/// that are there, in their order, and the last used of them. None: the app isn't on that bar, which has none of its
/// windows and doesn't keep it (`kept`: it is pinned).
///
/// `places` has the open windows with the monitor each is on, the last used first. One that isn't there is on every bar:
/// with none (the option is off) all have all of them, and `recent` is the last used, as it came.
pub fn there(windows: &[isize], recent: isize, kept: bool, places: &[(isize, isize)], monitor: isize) -> Option<(Vec<isize>, isize)> {
    let on = |window: isize| places.iter().find(|p| p.0 == window).is_none_or(|p| p.1 == monitor);
    let here: Vec<isize> = windows.iter().copied().filter(|w| on(*w)).collect();
    let recent = places.iter().map(|p| p.0).find(|w| here.contains(w)).unwrap_or(recent);
    (kept || !here.is_empty()).then_some((here, recent))
}

/// A box on the desktop, in px of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Area {
    pub fn size(&self) -> (i32, i32) {
        (self.right - self.left, self.bottom - self.top)
    }

    /// How far a point is from it, squared: 0 in it.
    pub(crate) fn far(&self, (x, y): (i32, i32)) -> i64 {
        let (dx, dy) = (x as i64 - x.clamp(self.left, self.right - 1) as i64, y as i64 - y.clamp(self.top, self.bottom - 1) as i64);
        dx * dx + dy * dy
    }

    pub(crate) fn has(&self, at: (i32, i32)) -> bool {
        self.far(at) == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub all: Area,
    /// What the taskbars leave free.
    pub work: Area,
    /// Px to an inch: 96 at 100 %.
    pub dpi: u32,
}

/// Where the window seen at `seen` goes when its picture is let go at `pointer`. `grip` is the point of it that was
/// taken, 0 to 1 from its left and its top: it ends under the pointer. The window measures the same to the eye on a
/// monitor of another scale, and no more than what is free there if it can be resized (`resizes`).
///
/// Its top is never above what is free, wherever it was taken by: the title is what the user moves it with next.
/// The other sides may go past the monitor's, as with a window dragged by its title. None with no monitors.
pub fn dropped(monitors: &[Monitor], seen: Area, grip: (f32, f32), pointer: (i32, i32), resizes: bool) -> Option<Area> {
    let on = |at| monitors.iter().min_by_key(|m| m.all.far(at));
    let (from, to) = (on(((seen.left + seen.right) / 2, (seen.top + seen.bottom) / 2))?, on(pointer)?);
    let scaled = |v: i32| (v as f32 * to.dpi as f32 / from.dpi as f32).round() as i32;
    let ((w, h), room) = (seen.size(), to.work.size());
    let (w, h) = (scaled(w), scaled(h));
    let (w, h) = if resizes { (w.min(room.0), h.min(room.1)) } else { (w, h) };
    let left = pointer.0 - (w as f32 * grip.0).round() as i32;
    let top = (pointer.1 - (h as f32 * grip.1).round() as i32).max(to.work.top);
    Some(Area { left, top, right: left + w, bottom: top + h })
}

/// Where a window seen at `seen` on the monitor `from` goes on `to`: into that half of it, or as it is, as big to the eye and in the same
/// part of what is free there. One that can't be resized keeps its size, in the middle of its half.
pub fn placed(from: &Monitor, to: &Monitor, seen: Area, spot: Spot, resizes: bool) -> Area {
    let (work, (w, h)) = (to.work, seen.size());
    let room = work.size();
    let half = match spot {
        Spot::Left => Area { right: work.left + room.0 / 2, ..work },
        Spot::Right => Area { left: work.left + room.0 / 2, ..work },
        Spot::Top => Area { bottom: work.top + room.1 / 2, ..work },
        Spot::Bottom => Area { top: work.top + room.1 / 2, ..work },
        _ => work,
    };
    if half != work && resizes { return half }
    let scaled = |v: i32| (v as f32 * to.dpi as f32 / from.dpi.max(1) as f32).round() as i32;
    let (w, h) = (scaled(w), scaled(h));
    let (w, h) = if resizes { (w.min(room.0), h.min(room.1)) } else { (w, h) };
    // (What is free beside it is shared as it was.)
    let along = |at: i32, long: i32, a: i32, z: i32, to_a: i32, to_z: i32, to_long: i32| {
        let free = z - a - long;
        let part = if half != work || free <= 0 { 0.5 } else { ((at - a) as f32 / free as f32).clamp(0.0, 1.0) };
        to_a + (((to_z - to_a - to_long) as f32 * part).round() as i32).max(0)
    };
    let left = along(seen.left, seen.size().0, from.work.left, from.work.right, half.left, half.right, w);
    let top = along(seen.top, seen.size().1, from.work.top, from.work.bottom, half.top, half.bottom, h);
    Area { left, top, right: left + w, bottom: top + h }
}

/// Where a monitor is from the main one, in a word.
pub fn beside(main: Area, other: Area) -> &'static str {
    let (dx, dy) = ((other.left + other.right) - (main.left + main.right), (other.top + other.bottom) - (main.top + main.bottom));
    if other.right <= main.left { "left of the main one" } else if other.left >= main.right { "right of the main one" }
    else if dy.abs() >= dx.abs() { if dy < 0 { "above the main one" } else { "under the main one" } } else if dx < 0 { "left of the main one" } else { "right of the main one" }
}

#[cfg(test)]
mod tests;
