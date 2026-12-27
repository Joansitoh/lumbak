//! A deck: things stacked in depth, one in front in the middle and the rest behind it at both sides. One number says which is
//! in front, and each [`Leaf`] has its own; how far apart the two are is all it takes to place a leaf, to size it, to
//! darken it and to fade it, by the curves of `lumbak_core::deck`. So going on to the next is one spring, whatever there is
//! in it, and nothing of ours runs meanwhile.
use crate::coat::tie;
use crate::{Painter, Plate, Shade, Shape, Swing};
use lumbak_core::deck::{DARK, DEPTH, SEEN, WAY, out};
use lumbak_core::spring::Motion;
use std::cell::RefCell;
use std::time::Instant;
use windows::Foundation::TimeSpan;
use windows::UI::Composition::{CompositionPropertySet, Compositor, ContainerVisual, Visual};
use windows::core::{HSTRING, Interface, Param, Result, h};
use windows_numerics::{Vector2, Vector3};

/// How far a leaf is from the front, in an expression: `c` has the leaf's numbers and `d` the deck's.
const AWAY: &str = "Abs(c.n - d.at)";

/// A number of a property set that goes on springs, and where it is going.
struct Number {
    name: &'static HSTRING,
    run: RefCell<(f32, Motion)>,
}

impl Number {
    fn new(props: &CompositionPropertySet, name: &'static HSTRING, v: f32) -> Result<Self> {
        props.InsertScalar(name, v)?;
        Ok(Number { name, run: RefCell::new((v, Motion::rest(v))) })
    }

    fn to(&self) -> f32 {
        self.run.borrow().0
    }

    fn now(&self) -> f32 {
        self.run.borrow().1.value(Instant::now())
    }

    fn moving(&self) -> bool {
        self.run.borrow().1.moving(Instant::now())
    }

    fn put(&self, comp: &Compositor, props: &CompositionPropertySet, v: f32) -> Result<()> {
        *self.run.borrow_mut() = (v, Motion::rest(v));
        crate::rest(comp, props, self.name, v)
    }

    fn go(&self, comp: &Compositor, props: &CompositionPropertySet, v: f32, swing: Swing) -> Result<()> {
        let (to, motion) = &mut *self.run.borrow_mut();
        if *to == v {
            return Ok(());
        }
        *to = v;
        props.StartAnimation(self.name, &swing.spring(comp, motion, v, 1.0)?)
    }

    /// Be that much further on at once, and go on as it was going.
    fn shift(&self, comp: &Compositor, props: &CompositionPropertySet, by: f32) -> Result<()> {
        if !self.moving() {
            return self.put(comp, props, self.to() + by);
        }
        let (to, motion) = &mut *self.run.borrow_mut();
        *to += by;
        motion.shift(by);
        props.StartAnimation(self.name, &Swing::alone().spring(comp, motion, *to, 1.0)?)
    }
}

/// How the deck as a whole stands: so far from its place, and as big as that.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

impl Pose {
    /// In its place.
    pub const HOME: Pose = Pose { x: 0.0, y: 0.0, size: 1.0 };
}

pub struct Deck {
    comp: Compositor,
    /// Its corner is the middle of the leaf in front.
    holder: ContainerVisual,
    props: CompositionPropertySet,
    at: Number,
    /// x, y and size of its [`Pose`].
    pose: [Number; 3],
}

impl Deck {
    /// With leaf number `at` in front, whose middle is at `middle` in what will hold it, standing as `pose` says.
    pub fn new(painter: &Painter, middle: (f32, f32), at: f32, pose: Pose) -> Result<Self> {
        let comp = painter.comp.clone();
        let (holder, props) = (comp.CreateContainerVisual()?, comp.CreatePropertySet()?);
        let at = Number::new(&props, h!("at"), at)?;
        let pose = [Number::new(&props, h!("x"), pose.x)?, Number::new(&props, h!("y"), pose.y)?, Number::new(&props, h!("k"), pose.size)?];
        tie(&comp, &props, &holder.cast()?, h!("Offset"), &format!("Vector3({} + p.x, {} + p.y, 0)", middle.0, middle.1))?;
        tie(&comp, &props, &holder.cast()?, h!("Scale"), "Vector3(p.k, p.k, 1)")?;
        Ok(Deck { comp, holder, props, at, pose })
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.holder
    }

    /// The number of the leaf in front, or of the one that is coming.
    pub fn at(&self) -> f32 {
        self.at.to()
    }

    /// It is on its way to another.
    pub fn moving(&self) -> bool {
        self.at.moving()
    }

    /// Have leaf number `at` in front, on a spring.
    pub fn turn(&self, at: f32) -> Result<()> {
        self.at.go(&self.comp, &self.props, at, Swing::alone())
    }

    /// The numbers are others by that much: with every leaf told the same ([`Leaf::shift`]) nothing is seen of it.
    pub fn shift(&self, by: f32) -> Result<()> {
        self.at.shift(&self.comp, &self.props, by)
    }

    /// Go and stand so.
    pub fn stand(&self, pose: Pose) -> Result<()> {
        let swing = Swing::alone();
        self.pose.iter().zip([pose.x, pose.y, pose.size]).try_for_each(|(number, v)| number.go(&self.comp, &self.props, v, swing))
    }

    /// Fade all of it to `opacity` (0 to 1), a short one, from `from` if given.
    pub fn fade(&self, from: Option<f32>, opacity: f32) -> Result<()> {
        fade(&self.comp, &self.holder.cast()?, h!("Opacity"), from, opacity)
    }

    /// A leaf of `w` x `h` px in front, number `n`, under all there are; the first place is `reach` px out for it.
    pub fn leaf(&self, (w, h): (f32, f32), n: f32, reach: f32) -> Result<Leaf> {
        let comp = &self.comp;
        let (holder, inside, props) = (comp.CreateContainerVisual()?, comp.CreateContainerVisual()?, comp.CreatePropertySet()?);
        let (n, reach) = (Number::new(&props, h!("n"), n)?, Number::new(&props, h!("reach"), reach)?);
        props.InsertScalar(h!("seen"), 1.0)?;
        for (name, v) in [("x", 0.0), ("y", 0.0), ("w", w), ("h", h)] {
            props.InsertScalar(&HSTRING::from(name), v)?;
        }
        holder.Children()?.InsertAtTop(&inside)?;
        holder.SetSize(Vector2 { X: w, Y: h })?;
        holder.SetCenterPoint(Vector3 { X: w / 2.0, Y: h / 2.0, Z: 0.0 })?;
        let leaf = Leaf { comp: comp.clone(), holder, inside, props, deck: self.props.clone(), n, reach };
        let whole: Visual = leaf.holder.cast()?;
        let way = format!("({} * {AWAY} + {} * (1 - Pow(1 - Min({AWAY}, 1), {})))", WAY.0, 1.0 - WAY.0, WAY.1);
        leaf.tie(&whole, h!("Offset"), &format!("Vector3((c.n < d.at ? -1 : 1) * {way} * c.reach - {}, {}, 0)", w / 2.0, -h / 2.0))?;
        leaf.tie(&whole, h!("Scale"), &format!("Vector3(1 / (1 + {DEPTH} * {AWAY}), 1 / (1 + {DEPTH} * {AWAY}), 1)"))?;
        leaf.tie(&whole, h!("Opacity"), &format!("c.seen * Clamp(({} - {AWAY}) / {}, 0, 1)", SEEN.1, SEEN.1 - SEEN.0))?;
        self.holder.Children()?.InsertAtBottom(&leaf.holder)?;
        Ok(leaf)
    }
}

impl Drop for Deck {
    fn drop(&mut self) {
        if let Ok(p) = self.holder.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.holder));
        }
    }
}

/// One thing in a [`Deck`]. It leaves when dropped.
pub struct Leaf {
    comp: Compositor,
    holder: ContainerVisual,
    /// What it holds, over its shadow.
    inside: ContainerVisual,
    props: CompositionPropertySet,
    deck: CompositionPropertySet,
    n: Number,
    reach: Number,
}

impl Leaf {
    fn tie(&self, what: &Visual, property: &HSTRING, to: &str) -> Result<()> {
        let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
        e.SetReferenceParameter(h!("c"), &self.props)?;
        e.SetReferenceParameter(h!("d"), &self.deck)?;
        what.StartAnimation(property, &e)
    }

    /// Put `content` in it, over what is there.
    pub fn hold(&self, content: impl Param<Visual>) -> Result<()> {
        self.inside.Children()?.InsertAtTop(content)
    }

    /// With that shadow around `at`, a box in it.
    pub fn shade(&self, shade: &Shade, at: Shape) -> Result<()> {
        for (name, v) in at.numbers().into_iter().take(4) {
            self.props.InsertScalar(&HSTRING::from(name), v)?;
        }
        self.holder.Children()?.InsertAtBottom(&shade.under(&self.comp, &self.props, &self.inside)?)
    }

    /// `plate`, which it holds, is seen more the further it is: what darkens it.
    pub fn darken(&self, plate: &Plate) -> Result<()> {
        self.tie(&plate.visual().cast()?, h!("Opacity"), &format!("Min({} * {AWAY}, {})", DARK.0, DARK.1))
    }

    /// Its number.
    pub fn at(&self) -> f32 {
        self.n.to()
    }

    /// It is on its way to another.
    pub fn moving(&self) -> bool {
        self.n.moving()
    }

    /// It is number `n` from now on, and glides to its place.
    pub fn go(&self, n: f32) -> Result<()> {
        self.n.go(&self.comp, &self.props, n, Swing::alone())
    }

    /// The first place is that many px out for it: at once where nothing is seen of it (in front), and else on a spring.
    pub fn reach(&self, deck: &Deck, reach: f32) -> Result<()> {
        let seen = out(self.n.now() - deck.at.now()) * (self.reach.now() - reach).abs();
        if seen < 0.5 { self.reach.put(&self.comp, &self.props, reach) } else { self.reach.go(&self.comp, &self.props, reach, Swing::alone()) }
    }

    /// See [`Deck::shift`].
    pub fn shift(&self, by: f32) -> Result<()> {
        self.n.shift(&self.comp, &self.props, by)
    }

    /// Over all the others.
    pub fn raise(&self) -> Result<()> {
        let all = self.holder.Parent()?.Children()?;
        all.Remove(&self.holder)?;
        all.InsertAtTop(&self.holder)
    }

    /// Fade in, where it is.
    pub fn enter(&self) -> Result<()> {
        fade(&self.comp, &self.props.cast()?, h!("seen"), Some(0.0), 1.0)
    }

    /// Fade out, where it is. Keep it a quarter of a second.
    pub fn leave(&self) -> Result<()> {
        fade(&self.comp, &self.props.cast()?, h!("seen"), None, 0.0)
    }
}

impl Drop for Leaf {
    fn drop(&mut self) {
        if let Ok(p) = self.holder.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.holder));
        }
    }
}

fn fade(comp: &Compositor, what: &windows::UI::Composition::CompositionObject, name: &HSTRING, from: Option<f32>, to: f32) -> Result<()> {
    let fade = comp.CreateScalarKeyFrameAnimation()?;
    if let Some(from) = from {
        fade.InsertKeyFrame(0.0, from)?;
    }
    fade.InsertKeyFrame(1.0, to)?;
    fade.SetDuration(TimeSpan { Duration: 1_600_000 })?;
    what.StartAnimation(name, &fade)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Screen, Shot, shot};
    use lumbak_core::deck::{reach, rest, small};
    use windows::UI::Color;

    const SIZE: (f32, f32) = (240.0, 150.0);
    const MIDDLE: (f32, f32) = (400.0, 150.0);
    const WIDE: [f32; 5] = [SIZE.0; 5];

    struct Table {
        _engine: Engine,
        screen: Screen,
        deck: Deck,
        leaves: Vec<(Leaf, [Plate; 2])>,
    }

    /// Five of one size on white, each of a colour of its own, `at` in front; nearer ones over the others.
    fn table(at: usize) -> Result<Table> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, Screen::unseen(&engine, 800, 300, 1.0)?);
        let all = Shape { x: 0.0, y: 0.0, w: 800.0, h: 300.0, r: 0.0 };
        let white = Plate::new(&painter, all, Color { A: 255, R: 255, G: 255, B: 255 })?;
        screen.under(white.visual())?;
        std::mem::forget(white); // (it leaves when dropped)
        let deck = Deck::new(&painter, MIDDLE, at as f32, Pose::HOME)?;
        screen.over(deck.visual())?;
        let mut leaves = Vec::new();
        for n in 0..WIDE.len() {
            let leaf = deck.leaf(SIZE, n as f32, reach(&WIDE, at, n))?;
            let whole = Shape { x: 0.0, y: 0.0, w: SIZE.0, h: SIZE.1, r: 0.0 };
            let [face, dark] = [Color { A: 255, R: 50 * n as u8 + 50, G: 200, B: 0 }, Color { A: 255, R: 0, G: 0, B: 0 }].map(|tint| Plate::new(&painter, whole, tint));
            let plates = [face?, dark?];
            plates.iter().try_for_each(|plate| leaf.hold(plate.visual()))?;
            leaf.darken(&plates[1])?;
            leaves.push((leaf, plates));
        }
        let table = Table { _engine: engine, screen, deck, leaves };
        table.stack(at)?;
        Ok(table)
    }

    impl Table {
        fn stack(&self, at: usize) -> Result<()> {
            let mut order: Vec<usize> = (0..self.leaves.len()).collect();
            order.sort_by_key(|n| std::cmp::Reverse(n.abs_diff(at)));
            order.iter().try_for_each(|&n| self.leaves[n].0.raise())
        }

        /// On to that one, as the switcher does it: the order last.
        fn go(&self, at: usize, shifted: f32) -> Result<()> {
            self.leaves.iter().enumerate().try_for_each(|(n, (leaf, _))| leaf.reach(&self.deck, reach(&WIDE, at, n)))?;
            self.deck.turn(at as f32 + shifted)
        }

        /// With `at` in front and at rest, every leaf seen is where `lumbak_core::deck` says, and as big and as dark.
        fn rests(&self, seen: &Shot, at: usize) {
            for n in at.saturating_sub(2)..=(at + 2).min(4) {
                let away = n.abs_diff(at) as f32;
                let x = MIDDLE.0 + rest(&WIDE, at, n);
                let (half, high) = (SIZE.0 * small(away) / 2.0, SIZE.1 * small(away) / 2.0);
                // Its outer edge, which nothing is over.
                let edge = if n < at { x - half } else { x + half };
                let inward = if n < at { 4.0 } else { -4.0 };
                let [_, green, red, _] = seen.at((edge + inward) as i32, MIDDLE.1 as i32);
                let light = 1.0 - (DARK.0 * away).min(DARK.1);
                assert!((red as f32 - (50.0 * n as f32 + 50.0) * light).abs() < 5.0 && (green as f32 - 200.0 * light).abs() < 5.0, "{at} in front, {n}: {red} {green}, {light}");
                assert_ne!(seen.at((edge - inward) as i32, MIDDLE.1 as i32)[1], green, "{at} in front, {n}: wider than it should");
                let above = seen.at((edge + inward) as i32, (MIDDLE.1 - high - 4.0) as i32);
                assert_eq!(above, [255; 4], "{at} in front, {n}: higher than it should");
            }
        }
    }

    #[test]
    fn each_leaf_is_where_its_distance_says() -> Result<()> {
        let table = table(2)?;
        let seen = shot(&table.screen, 150)?;
        seen.keep("deck").expect("written");
        table.rests(&seen, 2);
        Ok(())
    }

    /// On to the next, the order changed halfway: they end as if they had always been so, also when it turns around on its way.
    #[test]
    fn it_turns_to_the_next_and_ends_there() -> Result<()> {
        let table = table(1)?;
        shot(&table.screen, 50)?;
        table.go(2, 0.0)?;
        std::thread::sleep(std::time::Duration::from_millis(40));
        table.go(1, 0.0)?;
        std::thread::sleep(std::time::Duration::from_millis(30));
        table.go(3, 0.0)?;
        table.stack(3)?;
        table.rests(&shot(&table.screen, 900)?, 3);
        Ok(())
    }

    /// Other numbers for the same places: nothing is seen, at rest or on the way.
    #[test]
    fn a_shift_of_all_the_numbers_is_not_seen() -> Result<()> {
        let table = table(1)?;
        let shift = |by| table.deck.shift(by).and_then(|()| table.leaves.iter().try_for_each(|(leaf, _)| leaf.shift(by)));
        shift(20.0)?;
        table.rests(&shot(&table.screen, 150)?, 1);
        table.go(2, 20.0)?;
        std::thread::sleep(std::time::Duration::from_millis(40));
        shift(-20.0)?;
        assert_eq!(table.deck.at(), 2.0);
        table.stack(2)?;
        table.rests(&shot(&table.screen, 900)?, 2);
        Ok(())
    }

    #[test]
    fn a_leaf_that_left_is_not_there() -> Result<()> {
        let table = table(0)?;
        table.leaves[0].0.leave()?;
        table.leaves[1].0.go(0.0)?;
        let seen = shot(&table.screen, 900)?;
        assert!(seen.at(MIDDLE.0 as i32, MIDDLE.1 as i32)[2].abs_diff(100) < 3, "the next one is in its place: {:?}", seen.at(400, 150));
        Ok(())
    }
}
