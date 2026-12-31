//! An icon in the hand, from group to group.
use super::*;

/// What the button went down on, until it comes up.
pub(super) struct Held {
    pub(super) key: String,
    pub(super) start: (f32, f32),
    /// From the icon's middle to the pointer: it is held by where it was taken.
    grab: (f32, f32),
    /// The pointer is on the drawer, not on the bar.
    pub(super) inside: bool,
    pub(super) hold: Hold,
}

pub(super) enum Hold {
    /// It may still be a click.
    Down,
    /// In the hand: where it was, where it would land now, and what goes with the pointer.
    Drag { from: Place, to: Place, hand: Surface },
    /// The drag ended before the button came up (Esc, its program gone): that is no click either.
    Spent,
}

/// What a move with the button down came to.
#[derive(PartialEq)]
pub enum Moved {
    /// No icon is dragged.
    Not,
    /// One has just been taken.
    Taken,
    Goes,
}

impl Bar {
    /// The button went down there. True if it was on one of the tray's icons, which may be the start of a
    /// drag: then the pointer has to be ours until the button comes up.
    pub fn tray_down(&mut self, x: f32, y: f32) -> bool {
        self.tray.held = None;
        let (place, inside) = match (self.sign_there(x, y), self.hit(x, y)) {
            (Some(at), _) => (Place { group: Group::Bar, at }, false),
            (_, Some(Hit::Tray(n))) => (self.place_of(n), self.in_drawer(n)),
            (_, Some(Hit::Choice(n))) => (self.place_of(n), true),
            _ => return false,
        };
        let middle = if inside { self.drawer_middle(place) } else { self.tray_middle(place) };
        let (Some(sign), Some((mx, my))) = (self.tray.of(place.group).get(place.at), middle) else { return false };
        self.tray.held = Some(Held { key: sign.key.clone(), start: (x, y), grab: (x - mx, y - my), inside, hold: Hold::Down });
        true
    }

    /// The pointer moved. An icon pressed is taken once it has gone some way, and from there on goes along at
    /// once (a spring would lag behind the hand); the others make room where it would land.
    // ponytail: it stays on its monitor: each monitor's windows are its own.
    pub fn tray_move(&mut self, painter: &Painter, x: f32, y: f32) -> Result<Moved> {
        let (far, half) = (self.px(FAR), self.px(HAND) / 2.0);
        let Some(held) = &self.tray.held else { return Ok(Moved::Not) };
        let (hx, hy) = (x - held.grab.0 - half, y - held.grab.1 - half);
        match &held.hold {
            Hold::Spent => Ok(Moved::Goes),
            Hold::Down if (x - held.start.0).hypot(y - held.start.1) < far => Ok(Moved::Not),
            Hold::Down => {
                let Some(from) = self.tray.find(&held.key) else { return Ok(Moved::Not) };
                let icon = &self.tray.of(from.group)[from.at].icon;
                let (side, pens) = (2.0 * half, self.tray_pens(painter));
                let hand = Surface::new(painter, side as u32, side as u32)?;
                hand.paint(|dc| {
                    fill(dc, Shape::of(side, side, self.round(ROUND)), HELD)?;
                    pens.draw(dc, icon, Shape::of(side, side, 0.0))
                })?;
                hand.place(hx, hy)?;
                self.screen.over(hand.visual())?;
                hand.enter(0.0, 0.0)?;
                if let Some(held) = &mut self.tray.held {
                    held.hold = Hold::Drag { from, to: from, hand };
                }
                self.press(None)?;
                self.seat(painter)?;
                Ok(Moved::Taken)
            }
            // (One of the system's signs taken out of the pill has it come along: that is how the pill is taken by them.)
            Hold::Drag { .. } if self.drags_sign() && self.tray_over(x, y).is_none() && self.can_take(Part::Status) => {
                let press = held.start;
                self.tray_lost();
                self.grasp_part(Part::Status, press);
                Ok(Moved::Goes)
            }
            Hold::Drag { from, to, hand } => {
                hand.place(hx, hy)?;
                let was = (*to, held.inside);
                let now = self.tray_over(x, y).unwrap_or((*from, from.group != Group::Bar));
                self.pointer = Some((x, y));
                if now != was {
                    if let Some(Held { hold: Hold::Drag { to, .. }, inside, .. }) = &mut self.tray.held {
                        (*to, *inside) = now;
                    }
                    self.seat(painter)?;
                }
                Ok(Moved::Goes)
            }
        }
    }

    /// The button came up. None: it was no drag, so it is a click. Else what was let go and where, or nothing
    /// if it goes back to where it was (as anywhere that is neither the drawer nor the pill). The next
    /// [`Bar::sign`] takes it there.
    pub fn tray_up(&mut self) -> Option<(String, Option<Stowed>)> {
        let held = self.tray.held.take()?;
        let (from, to, hand) = match held.hold {
            Hold::Down => return None,
            Hold::Spent => return Some((held.key, None)),
            Hold::Drag { from, to, hand } => (from, to, hand),
        };
        let before = self.tray.of(to.group).iter().filter(|s| s.key != held.key).nth(to.at).map(|s| s.key.clone());
        self.tray.landing = Some((held.key.clone(), hand, held.inside));
        let dropped = (to != from).then(|| Stowed { key: held.key.clone(), group: to.group, before });
        Some((held.key, dropped))
    }

    /// What is in the hand is one of the system's signs: it goes along the bar, and in no drawer.
    pub fn drags_sign(&self) -> bool {
        self.tray.dragging() && self.tray.held.as_ref().is_some_and(|held| held.key.starts_with(drawer::SIGN))
    }

    /// The button was found up, or the pointer went: what is in the hand goes back.
    pub fn tray_lost(&mut self) {
        if self.tray.let_go() {
            crate::tray_changed();
        }
        self.tray.held = None;
    }

    /// Where the icon in the hand would land with the pointer there, on the pill or in the drawer; and whether it is over that.
    fn tray_over(&self, x: f32, y: f32) -> Option<(Place, bool)> {
        let (near, status) = (self.px(NEAR), self.shapes()[3]);
        let ((from, long), (along, deep)) = (self.run(status), self.screen.point((x, y)));
        if deep >= self.screen.lay(status).y - near && along >= from && along < from + long {
            // (The first cell is the arrow's.)
            let n = self.tray_slot(along - from - self.before_tray(), self.pair((x - status.x, y - status.y)).1);
            let before = self.tray.before();
            if n < before {
                return Some((Place { group: Group::Drawer, at: n.min(self.tray.others(Group::Drawer)) }, false));
            }
            let n = n - before;
            return Some((Place { group: Group::Bar, at: n.saturating_sub(self.tray.out as usize).min(self.tray.others(Group::Bar)) }, false));
        }
        if self.drags_sign() {
            return None;
        }
        let d = self.tray.drawer.as_ref().filter(|Drawer { at, .. }| x >= at.x - near && x < at.x + at.w + near && y >= at.y - near && y < at.y + at.h + near)?;
        let (x, y) = (x - d.at.x, y - d.at.y);
        let group = d.plan.group_at(y);
        let at = drawer::landing(x - d.plan.edge, y - d.plan.tops[group as usize]?, d.plan.side, d.plan.columns, self.tray.others(group));
        Some((Place { group, at }, true))
    }

    /// Where the arrow, each icon that can be seen, the system's signs and the drawer are: for trials.
    pub(in crate::bar) fn tray_places(&self) -> Vec<(String, (f32, f32))> {
        let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
        let mut all = vec![("arrow".to_string(), middle(self.arrow_box()))];
        all.extend(self.tray.at().map(|d| ("drawer".to_string(), middle(d))));
        all.extend(self.drawer_box(Hit::Choose(true)).map(|at| ("pencil".to_string(), middle(at))));
        for (group, signs) in Group::ALL.into_iter().zip(&self.tray.signs) {
            all.extend(signs.iter().enumerate().filter_map(|(at, s)| Some((s.key.clone(), self.tray_middle(Place { group, at })?))));
        }
        all
    }
}
