//! The look of macOS (`docs/MACOS.md`), which is no bar but two on each monitor: the Dock, with the apps and Start, and the menu bar at the
//! top, with all the rest. Each is a bar as any other with some of the parts. Here is what the options of each are, out of the user's, and
//! how the Dock's icons grow under the pointer.
use crate::edge::Edge;
use crate::order::{self, Cuts};
use crate::settings::{Look, News, Order, Overflow, Part, Settings, StartMenu, StartPlace, StartSide};

/// Which of the two a bar is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strip {
    Menu,
    Dock,
}

/// In that order in the list of bars: the menu bars first, whose are nearly all the panels.
pub const STRIPS: [Strip; 2] = [Strip::Menu, Strip::Dock];

/// The least the icons grow, in hundredths: less isn't seen.
pub const LEAST: u8 = 20;

/// What is at the left of the menu bar: our mark with the name of the app in front, where the apps are on another bar.
const LEFT: usize = 1;

/// The options of that strip. The Dock is as the islands are, and the menu bar as the look Base: what isn't said here of either is
/// what those have.
pub fn dress(chosen: &Settings, strip: Strip) -> Settings {
    let own = Settings { strip: Some(strip), clock_in_status: false, app_names: false, ..chosen.clone() };
    match strip {
        Strip::Dock => Settings {
            look: Look::Islands,
            position: Settings { look: Look::Macos, ..chosen.clone() }.edge(),
            widgets: Vec::new(),
            hooks: Vec::new(),
            order: Part::FIRST,
            order_cuts: Some((0, 0)),
            // (There is no pill in the Dock for it to be in.)
            start_menu: if chosen.start_menu == StartMenu::Pill { StartMenu::Tile } else { chosen.start_menu },
            start_place: StartPlace::Middle,
            start_side: StartSide::Start,
            ..own
        },
        Strip::Menu => {
            let order = in_menu(&chosen.order);
            Settings { look: Look::Base, position: Edge::Top, order, order_cuts: Some(cuts(&order)), overflow: Overflow::Compress, start_menu: StartMenu::Tile, notifications: if chosen.notifications == News::Pill { News::Clock } else { chosen.notifications }, calendar_on_clock: true, ..own }
        }
    }
}

/// The parts as the menu bar has them: the mark alone at the left, the rest in the user's order, and what the pill says before them.
fn in_menu(order: &Order) -> Order {
    let mut all = *order;
    let rest = order.iter().copied().filter(|part| !matches!(part, Part::Apps | Part::Pill));
    for (place, part) in all.iter_mut().zip([Part::Apps, Part::Pill].into_iter().chain(rest)) {
        *place = part;
    }
    all
}

fn cuts(order: &Order) -> Cuts {
    (LEFT, order.len() - LEFT)
}

/// The user's order once the menu bar's parts are in that one: those that can't be moved there keep the place they have in the other looks.
fn ordered(was: &Order, now: &Order) -> Order {
    let (mut all, rest) = (*was, now.iter().copied().filter(|part| !matches!(part, Part::Apps | Part::Pill)).collect::<Vec<_>>());
    order::among(&mut all, &rest);
    all
}

/// The options of each bar there is to be on a monitor, whatever the look.
pub fn worn(chosen: &Settings) -> Vec<Settings> {
    if chosen.look == Look::Macos { STRIPS.map(|strip| dress(chosen, strip)).to_vec() } else { vec![chosen.clone()] }
}

/// What the user's order and cuts are after a bar was left with those: these, but in the menu bar, whose cuts are its own.
pub fn dropped(chosen: &Settings, order: Order, cuts: Cuts) -> (Order, Cuts) {
    if chosen.look == Look::Macos { (ordered(&chosen.order, &order), chosen.cuts()) } else { (order, cuts) }
}

/// How the Dock's icons grow under the pointer. The row is told by where things are at rest, and there is one curve that says where each
/// point of it is then: `f(u) = u + push(u - p)`, with the pointer at `p`. It never turns back, and `f(p) = p`: what is under the pointer
/// is what was there at rest, so nobody has to ask again where things are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Growth {
    /// How far from the pointer they grow, px.
    pub reach: f32,
    /// How many times as big as they are is the one under it.
    pub most: f32,
}

/// So many apps to each side of the pointer grow.
const REACH: f32 = 2.6;

impl Growth {
    /// Of a Dock with an app every `step` px, by the option.
    pub fn new(step: f32, growth: u8) -> Growth {
        Growth { reach: step * REACH, most: 1.0 + f32::from(growth.clamp(LEAST, 100)) / 100.0 }
    }

    /// How far what is `d` px after the pointer goes from its place, grown `much` (0 to 1).
    pub fn push(&self, d: f32, much: f32) -> f32 {
        use std::f32::consts::PI;
        let near = d.clamp(-self.reach, self.reach);
        much * (self.most - 1.0) / 2.0 * (near + self.reach / PI * (PI * near / self.reach).sin())
    }

    /// How many times as big what takes from `d - half` to `d + half` is.
    pub fn size(&self, d: f32, half: f32, much: f32) -> f32 {
        1.0 + (self.push(d + half, much) - self.push(d - half, much)) / (2.0 * half)
    }

    /// The same two for the compositor: the first with what `d` and `much` are called there.
    pub fn push_said(&self, d: &str, much: &str) -> String {
        use std::f32::consts::PI;
        let (reach, by) = (self.reach, (self.most - 1.0) / 2.0);
        let near = format!("Clamp({d}, -{reach}, {reach})");
        format!("({much} * {by} * ({near} + {} * Sin({} * {near})))", reach / PI, PI / reach)
    }

    pub fn size_said(&self, d: &str, half: f32, much: &str) -> String {
        let at = |by: f32| self.push_said(&format!("({d} + ({by}))"), much);
        format!("(1 + ({} - {}) / {})", at(half), at(-half), 2.0 * half)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Widget;

    #[test]
    fn between_the_two_there_is_all_a_bar_has_and_nothing_twice() {
        let chosen = Settings { look: Look::Macos, widgets: vec![Widget::Load], position: Edge::Top, ..Settings::default() };
        let [menu, dock] = STRIPS.map(|strip| dress(&chosen, strip));
        assert_eq!((menu.position, dock.position, menu.strip, dock.strip), (Edge::Top, Edge::Bottom, Some(Strip::Menu), Some(Strip::Dock)));
        assert!(menu.has(Widget::Load) && dock.widgets.is_empty());
        assert_eq!(menu.cuts(), (1, 9));
        assert_eq!(menu.order[..2], [Part::Apps, Part::Pill]);
        assert_eq!(menu.order[2..], [Part::Load, Part::Ai, Part::Devices, Part::Talk, Part::Lumbi, Part::Notes, Part::Status, Part::Clock]);
        assert_eq!(dress(&Settings { position: Edge::Left, ..chosen }, Strip::Dock).position, Edge::Left);
    }

    #[test]
    fn what_is_moved_in_the_menu_bar_leaves_the_other_looks_their_middle() {
        let mut now = dress(&Settings::default(), Strip::Menu).order;
        now[2..].rotate_right(1); // the clock, before all the rest
        let order = ordered(&Part::FIRST, &now);
        assert_eq!(order, [Part::Clock, Part::Load, Part::Ai, Part::Devices, Part::Talk, Part::Pill, Part::Apps, Part::Lumbi, Part::Notes, Part::Status]);
        assert_eq!(in_menu(&order), now);
    }

    #[test]
    fn what_is_under_the_pointer_stays_there_and_nothing_passes_over_another() {
        for most in [LEAST, 50, 100] {
            let (grows, step) = (Growth::new(62.0, most), 62.0);
            assert_eq!(grows.push(0.0, 1.0), 0.0);
            let at: Vec<f32> = (-400..=400).map(|d| d as f32 + grows.push(d as f32, 1.0)).collect();
            assert!(at.windows(2).all(|two| two[0] < two[1]), "{most}");
            // The one under it is nearly as big as it can be, the next less, and those far as they were.
            let sizes: Vec<f32> = (0..5).map(|n| grows.size(step * n as f32, step / 2.0, 1.0)).collect();
            assert!(sizes[0] > 1.0 + (grows.most - 1.0) * 0.9 && sizes[0] <= grows.most, "{most} {sizes:?}");
            assert!(sizes.windows(2).all(|two| two[0] >= two[1]) && sizes[4] == 1.0, "{most} {sizes:?}");
            assert_eq!(grows.size(0.0, step / 2.0, 0.0), 1.0);
        }
    }
}
