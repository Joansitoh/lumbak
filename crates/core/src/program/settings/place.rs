//! Where each part is: in what order on the bar, hooked to another edge of the screen, and at which edge the bar itself is.
use super::*;

impl Settings {
    /// How many of the parts are at each end of the bar: those the user took there, or as the look has them.
    pub fn cuts(&self) -> Cuts {
        self.order_cuts.unwrap_or_else(|| self.own_cuts(&self.order))
    }

    /// As the look has them, in that order: on one bar the apps are in the middle and the rest at the ends; islands are together.
    fn own_cuts(&self, order: &Order) -> Cuts {
        let apps = order.iter().position(|part| *part == Part::Apps).unwrap_or(0);
        if self.look == Look::Base { (apps, order.len() - 1 - apps) } else { (0, 0) }
    }

    /// The parts go in that order from now on, so many at each end. (As the look would have them: it still says.)
    pub fn set_order(&mut self, order: Order, cuts: Cuts) {
        self.order_cuts = Some(cuts).filter(|cuts| *cuts != self.own_cuts(&order));
        self.order = order;
    }

    /// Where that part is hooked, if it is off the bar. (Not on the edge that the bar itself is at now: there it is on the bar, until that changes.)
    pub fn hooked(&self, part: Part) -> Option<Hook> {
        self.hooks.iter().copied().find(|hook| hook.part == part && hook.edge != self.row_edge()).map(|hook| Hook { place: hook::settled(hook.place, self.hook_sections), ..hook })
    }

    /// The edge that the widgets are at.
    fn row_edge(&self) -> Edge {
        if self.look == Look::Macos { Edge::Top } else { self.edge() }
    }

    /// Whether there may be a bar at that edge too: the one that faces ours, if ours lies. (macOS' look has one at each.)
    pub fn may_have_bar(&self, edge: Edge) -> bool {
        self.look != Look::Macos && !edge.stands() && edge == self.edge().across()
    }

    /// And whether there is, once something is hooked there.
    pub fn far_bar_at(&self, edge: Edge) -> bool {
        self.far_bar && self.may_have_bar(edge)
    }

    /// It is hooked there from now on, before that other one if it is in the same section, else after all of them; or back on the bar.
    pub fn hook(&mut self, part: Part, to: Option<Hook>, before: Option<Part>) {
        self.hooks.retain(|hook| hook.part != part);
        let Some(to) = to else { return };
        let at = self.hooks.iter().position(|hook| Some(hook.part) == before).unwrap_or(self.hooks.len());
        self.hooks.insert(at, to);
    }

    /// The edge the bar is at: `position`. (Of the two of macOS', the Dock. At a side, one of a flat look lies at the bottom, for now.)
    pub fn edge(&self) -> Edge {
        match self.look {
            look if look.flat() && self.position.stands() => Edge::Bottom,
            // (The top is the menu bar's.)
            Look::Macos if self.position == Edge::Top => Edge::Bottom,
            _ => self.position,
        }
    }
}
