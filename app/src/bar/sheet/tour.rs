//! Both tours keep the hit map in window coordinates. Only the small pictures under it travel.
use super::*;
use lumbak_compose::{Foothold, Puppet};
use lumbak_core::gesture;
use windows::Win32::Foundation::POINT;

const IDLE: &str = include_str!("../../../../assets/brand/transparent/idle.svg");
const SLEEP: &str = include_str!("../../../../assets/brand/transparent/sleep.svg");
const WAKE: &str = include_str!("../../../../assets/brand/transparent/wake.svg");
const HOPS: &str = include_str!("../../../../assets/brand/transparent/notify.svg");
const SMILE: &str = include_str!("../../../../assets/brand/transparent/success.svg");
const CLICK: &str = include_str!("../../../../assets/brand/transparent/click.svg");

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Mood {
    Wake,
    Nod,
    Delight,
    Play,
}

impl Mood {
    /// What it answers to the `n`th click on it: never twice the same.
    pub fn patted(n: usize) -> Mood {
        [Mood::Delight, Mood::Play][n % 2]
    }

    pub fn say(self, puppet: &Puppet, wait: u32) -> Result<()> {
        let svg = match self {
            Self::Wake => WAKE,
            Self::Nod => CLICK,
            Self::Delight => SMILE,
            Self::Play => HOPS,
        };
        if let Some(action) = gesture::read(svg) {
            puppet.react(&action, wait)?;
        }
        Ok(())
    }
}

pub(super) fn character(painter: &Painter, side: f32, at: Foothold, moves: bool) -> Result<Puppet> {
    let life = moves.then(|| gesture::read(IDLE).zip(gesture::read(SLEEP))).flatten();
    Puppet::new(painter, side, Color { A: 255, ..PANE }, at, life.as_ref().map(|(idle, sleep)| (idle, sleep)))
}

/// The pointer while it is out of the window: Windows says nothing of it, so it is asked for some 60 times a second while it
/// moves, and ten while it doesn't. Only while a tour is open, seen, and the pointer is somewhere else.
#[derive(Default)]
pub(super) struct Lookout {
    timer: usize,
    last: POINT,
    /// How many times it was where it had been.
    still: u32,
}

impl Lookout {
    /// So many times still, it is asked for less often.
    const ENOUGH: u32 = 40;

    /// The timer only turns the loop once: whoever has the tour asks [`Lookout::sees`] there. (A trial has a pointer of its own.)
    pub fn keep(&mut self, on: bool) {
        let on = on && !cfg!(test) && !TRIAL.load(Relaxed);
        if on && self.timer == 0 {
            (self.timer, self.still) = (unsafe { SetTimer(None, 0, 15, None) }, 0);
        } else if !on && self.timer != 0 {
            unsafe { _ = KillTimer(None, std::mem::take(&mut self.timer)) };
        }
    }

    /// Where it has moved to, in px of `window`.
    pub fn sees(&mut self, window: &Window) -> Option<(f32, f32)> {
        let mut at = POINT::default();
        if self.timer == 0 || unsafe { GetCursorPos(&mut at) }.is_err() {
            return None;
        }
        let moved = std::mem::replace(&mut self.last, at) != at;
        // (The same timer, another wait.)
        if moved && self.still >= Self::ENOUGH || !moved && self.still + 1 == Self::ENOUGH {
            self.timer = unsafe { SetTimer(None, self.timer, if moved { 15 } else { 100 }, None) };
        }
        self.still = if moved { 0 } else { (self.still + 1).min(Self::ENOUGH) };
        if !moved {
            return None;
        }
        let corner = window.at();
        Some(((at.x - corner.left) as f32, (at.y - corner.top) as f32))
    }
}

impl Drop for Lookout {
    fn drop(&mut self) {
        self.keep(false);
    }
}

/// The header has no controls. Allow a little room for a nod or a jump.
pub(super) fn near(at: Foothold, x: f32, y: f32) -> bool {
    (x - at.mid).abs() <= at.side * 0.44 && (at.foot - at.side * 0.6..=at.foot + at.side * 0.05).contains(&y)
}

/// Each area has its own small leaf. A card, for instance, comes with its picture and its caption together.
pub(super) struct Frame {
    pub spots: Vec<(Shape, Act)>,
    pub back: Surface,
    pub pieces: Vec<(Shape, Leaf)>,
    light: Light,
}

impl<'a> Plan<'a> {
    /// Lift one rectangle out of the plan. Hit testing stays on the original plan, even during a spring.
    fn take_area(&mut self, area: Shape) -> Plan<'a> {
        let mut part = Plan::new(self.texts, self.scale);
        let here = |at: Shape| inside(&area, at.x, at.y);
        let local = |at: Shape| Shape { x: at.x - area.x, y: at.y - area.y, ..at };
        part.fills.extend(self.fills.extract_if(.., |(at, _)| here(*at)).map(|(at, tint)| (local(at), tint)));
        part.desks.extend(self.desks.extract_if(.., |desk| here(desk.at)).map(|desk| desks::Laid { at: local(desk.at), ..desk }));
        part.over.extend(self.over.extract_if(.., |(at, _)| here(*at)).map(|(at, tint)| (local(at), tint)));
        part.words.extend(self.words.extract_if(.., |word| inside(&area, word.2, word.3)).map(|(pen, what, x, y, room)| (pen, what, x - area.x, y - area.y, room)));
        part.moving.extend(self.moving.extract_if(.., |m| here(m.at)).map(|m| Moving { at: local(m.at), ..m }));
        part.logos.extend(self.logos.extract_if(.., |logo| inside(&area, logo.1.0, logo.1.1)).map(|(what, (x, y), wide, seen)| (what, (x - area.x, y - area.y), wide, seen)));
        part.dots.extend(self.dots.extract_if(.., |d| here(d.at)).map(|d| Dot { at: local(d.at), ..d }));
        part
    }
}

impl Frame {
    pub fn new(painter: &Painter, mut plan: Plan, at: Shape, areas: &[Shape]) -> Result<Self> {
        let back = Surface::new(painter, 1, 1)?;
        back.place(at.x, at.y)?;
        let mut pieces = Vec::new();
        for &area in areas {
            let leaf = Leaf::new(painter, plan.take_area(area), area.w, area.h)?;
            leaf.back.place(area.x, area.y)?;
            back.visual().Children()?.InsertAtTop(leaf.back.visual())?;
            pieces.push((area, leaf));
        }
        debug_assert!(plan.fills.is_empty() && plan.desks.is_empty() && plan.words.is_empty() && plan.over.is_empty() && plan.moving.is_empty() && plan.dots.is_empty());
        let light = Light::new(painter, &back)?;
        Ok(Self { spots: plan.spots, back, pieces, light })
    }

    pub fn tell(&mut self, painter: &Painter, mut plan: Plan, moves: bool) -> Result<Vec<Box<dyn Any>>> {
        let mut gone = Vec::new();
        for (area, leaf) in &mut self.pieces {
            let part = plan.take_area(*area);
            if moves {
                gone.extend(leaf.tell(painter, part, area.h, false)?);
            } else {
                // In still mode even the switch and its ink must change at once.
                let mut part = part;
                part.ink();
                if leaf.words != part.words || !leaf.desks.iter().zip(&part.desks).all(|(desk, laid)| desk.shows(laid)) || leaf.fills != part.fills || leaf.inked != part.inked || leaf.over != part.over ||
                    leaf.plates.len() != part.moving.len() || leaf.dots.len() != part.dots.len() ||
                    leaf.dots.iter().zip(&part.dots).any(|((_, tint, _), dot)| *tint != dot.tint) {
                    let new = Leaf::made(painter, part, area.w, area.h)?;
                    new.back.place(area.x, area.y)?;
                    self.back.visual().Children()?.InsertBelow(new.back.visual(), self.light.plate.visual())?;
                    *leaf = new;
                } else {
                    for ((plate, seen, _), change) in leaf.plates.iter_mut().zip(part.moving) {
                        if plate.to() != change.at {
                            plate.put(change.at)?;
                        }
                        if *seen != change.opacity {
                            *seen = change.opacity;
                            plate.visual().SetOpacity(*seen)?;
                        }
                    }
                }
            }
        }
        self.spots = plan.spots;
        Ok(gone)
    }

    pub fn enter(&self, scale: f32, wait: u32) -> Result<()> {
        for (i, (_, leaf)) in self.pieces.iter().enumerate() {
            leaf.back.rise_after(wait + i as u32 * 28, (22.0 * scale).round())?;
        }
        Ok(())
    }

    pub fn light(&mut self, on: Option<(Shape, bool)>, scale: f32, moves: bool) -> Result<()> {
        if moves {
            return self.light.go(on, scale, false);
        }
        if self.light.on != on {
            self.light.on = on;
            if let Some((at, _)) = on {
                self.light.plate.put(at)?;
            }
            self.light.plate.visual().SetOpacity(on.map_or(0.0, |(_, pressed)| if pressed { 1.0 } else { 0.5 }))?;
        }
        Ok(())
    }
}
