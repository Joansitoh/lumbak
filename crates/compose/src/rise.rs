//! What comes up from behind an edge: a square panel of one colour over what is behind it, blurred. It has no rim
//! and no spring. It rises the last bit and is cut where it comes from, as if the edge were in front of it. On a
//! screen where all hangs from the top edge it comes down instead; and from a side, sideways.
use crate::coat::{Sheet, pour, tie};
use crate::{Painter, Screen, Shape, effect};
use lumbak_core::edge::Edge;
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::{CompositionBrush, CompositionPropertySet, Compositor, InsetClip, ScalarKeyFrameAnimation, SpriteVisual, Visual};
use windows::core::{HSTRING, Interface, Param, Result, h};
use windows_numerics::{Vector2, Vector3};

/// The blur's standard deviation, px at 100 %: a glass's.
const BLUR: f32 = 30.0;

pub struct Rise {
    /// Where it is: nothing of it shows outside.
    place: SpriteVisual,
    clip: InsetClip,
    body: SpriteVisual,
    /// Where it comes from.
    edge: Edge,
    /// The numbers all of a coated one goes by, and how high it was made.
    numbers: Option<(CompositionPropertySet, f32)>,
}

impl Rise {
    /// On `screen`, at `at` (its corners are square, whatever `at` says), over all there is there. Out of sight
    /// until it is told to [`come`](Rise::come).
    pub fn new(painter: &Painter, screen: &Screen, at: Shape, tint: Color) -> Result<Self> {
        let comp = &painter.comp;
        let size = Vector2 { X: at.w, Y: at.h };
        let place = comp.CreateSpriteVisual()?;
        place.SetSize(size)?;
        place.SetOffset(Vector3 { X: at.x, Y: at.y, Z: 0.0 })?;
        let clip = comp.CreateInsetClip()?;
        place.SetClip(&clip)?;
        let body = comp.CreateSpriteVisual()?;
        body.SetSize(size)?;
        body.SetOpacity(0.0)?;
        // Past its edges, for the blur to have something to read there; and cut to them, or that much more of it
        // would show ahead while it moves.
        body.SetClip(&comp.CreateInsetClip()?)?;
        let pad = (3.0 * BLUR * screen.scale).ceil();
        let behind = comp.CreateSpriteVisual()?;
        // (Under a tint that lets nothing through there is nothing to blur.)
        if tint.A < 255 {
            behind.SetBrush(&effect::behind(comp, BLUR * screen.scale, 1.0)?)?;
        }
        behind.SetSize(Vector2 { X: at.w + 2.0 * pad, Y: at.h + 2.0 * pad })?;
        behind.SetOffset(Vector3 { X: -pad, Y: -pad, Z: 0.0 })?;
        let colour = comp.CreateSpriteVisual()?;
        colour.SetBrush(&comp.CreateColorBrushWithColor(tint)?)?;
        colour.SetSize(size)?;
        body.Children()?.InsertAtTop(&behind)?;
        body.Children()?.InsertAtTop(&colour)?;
        place.Children()?.InsertAtTop(&body)?;
        screen.root().Children()?.InsertAtTop(&place)?;
        Ok(Rise { place, clip, body, edge: screen.edge, numbers: None })
    }

    /// Under that glass, which was there before.
    pub fn under(&self, over: &crate::Glass) -> Result<()> {
        let all = self.place.Parent()?.Children()?;
        all.Remove(&self.place)?;
        all.InsertBelow(&self.place, over.top())
    }

    /// It comes down from the top edge: what is next to the bar is its top.
    pub fn hangs(&self) -> bool {
        self.edge == Edge::Top
    }

    /// One of Windows 7's, with the finish of `sheet`: its corners are as round as `at` says, and it isn't cut, for its
    /// shadow to be seen.
    pub fn coated(painter: &Painter, screen: &Screen, at: Shape, sheet: Sheet) -> Result<Self> {
        let comp = &painter.comp;
        let size = Vector2 { X: at.w, Y: at.h };
        let place = comp.CreateSpriteVisual()?;
        place.SetSize(size)?;
        place.SetOffset(Vector3 { X: at.x, Y: at.y, Z: 0.0 })?;
        // (All that is as big as it is says so by its parent's size.)
        let all = |pad: f32, of: &SpriteVisual| -> Result<()> {
            of.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
            of.SetSize(Vector2 { X: 2.0 * pad, Y: 2.0 * pad })
        };
        let body = comp.CreateSpriteVisual()?;
        body.SetSize(size)?;
        body.SetOpacity(0.0)?;
        let outline = comp.CreateRoundedRectangleGeometry()?;
        outline.SetSize(size)?;
        outline.SetCornerRadius(Vector2 { X: at.r, Y: at.r })?;
        body.SetClip(&comp.CreateGeometricClipWithGeometry(&outline)?)?;
        let numbers = comp.CreatePropertySet()?;
        for (name, v) in (Shape { x: 0.0, y: 0.0, ..at }).numbers() {
            numbers.InsertScalar(&HSTRING::from(name), v)?;
        }
        for what in [body.cast()?, outline.cast()?] {
            tie(comp, &numbers, &what, h!("Size"), "Vector2(p.w, p.h)")?;
        }
        if screen.edge == Edge::Bottom {
            tie(comp, &numbers, &place.cast()?, h!("Offset.Y"), &format!("{} - p.h", at.y + at.h))?;
        }
        if let Some(shade) = sheet.shade {
            place.Children()?.InsertAtTop(&shade.under(comp, &numbers, &body.cast()?)?)?;
        }
        let pad = (3.0 * sheet.blur * screen.scale).ceil();
        if sheet.tint.A < 255 {
            let behind = comp.CreateSpriteVisual()?;
            behind.SetBrush(&effect::behind(comp, sheet.blur * screen.scale, 1.0)?)?;
            all(pad, &behind)?;
            behind.SetOffset(Vector3 { X: -pad, Y: -pad, Z: 0.0 })?;
            body.Children()?.InsertAtTop(&behind)?;
        }
        for brush in [comp.CreateColorBrushWithColor(sheet.tint)?.cast::<CompositionBrush>()?, pour(comp, sheet.coat.ramp, sheet.coat.to)?] {
            let over = comp.CreateSpriteVisual()?;
            over.SetBrush(&brush)?;
            all(0.0, &over)?;
            body.Children()?.InsertAtTop(&over)?;
        }
        let lines = comp.CreateShapeVisual()?;
        lines.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
        sheet.coat.lines(comp, &numbers, &lines)?;
        sheet.coat.sheet(comp, &numbers, &lines, screen.scale)?;
        body.Children()?.InsertAtTop(&lines)?;
        place.Children()?.InsertAtTop(&body)?;
        screen.root().Children()?.InsertAtTop(&place)?;
        Ok(Rise { place, clip: comp.CreateInsetClip()?, body, edge: screen.edge, numbers: Some((numbers, at.h)) })
    }

    /// Get so high in `ms`, a coated one, away from the edge it stands on, slowing down all the way as a [`View`](crate::View)
    /// that is [cut](crate::View::cut) in the same time does.
    pub fn tall(&self, high: f32, ms: i64) -> Result<()> {
        let Some((numbers, _)) = &self.numbers else { return Ok(()) };
        numbers.StartAnimation(h!("h"), &slowly(&self.body.Compositor()?, high, ms)?)
    }

    /// Puts `content` on it as [`hold`](Rise::hold) does, where it is with the height the panel was made with; it goes
    /// along with the panel's foot when that is another.
    pub fn stick(&self, content: impl Param<Visual>) -> Result<()> {
        let Some((numbers, high)) = &self.numbers else { return self.hold(content) };
        let comp = self.body.Compositor()?;
        let foot = comp.CreateContainerVisual()?;
        tie(&comp, numbers, &foot.cast()?, h!("Offset.Y"), &format!("p.h - {high}"))?;
        foot.Children()?.InsertAtTop(content)?;
        self.hold(&foot)
    }

    /// Puts `content` on it, over what it holds; its offset counts from the panel's top left corner.
    pub fn hold(&self, content: impl Param<Visual>) -> Result<()> {
        self.body.Children()?.InsertAtTop(content)
    }

    /// It stands right on the bar: its shadow falls everywhere but there. (A coated one's.)
    pub fn flush(&self) -> Result<()> {
        const FAR: f32 = -256.0; // (more than any shadow)
        let [left, top, right, bottom] = [Edge::Left, Edge::Top, Edge::Right, Edge::Bottom].map(|side| if side == self.edge { 0.0 } else { FAR });
        self.clip.SetLeftInset(left)?;
        self.clip.SetTopInset(top)?;
        self.clip.SetRightInset(right)?;
        self.clip.SetBottomInset(bottom)?;
        self.place.SetClip(&self.clip)
    }

    /// Puts `content` over it where it may stand out of a coated one's edges. It comes and goes by itself.
    pub fn over(&self, content: impl Param<Visual>) -> Result<()> {
        self.place.Children()?.InsertAtTop(content)
    }

    /// Come up the last `by` px, or down, or in.
    pub fn come(&self, by: f32) -> Result<()> {
        come_in(&self.body, self.edge.towards(by))
    }

    /// Come in from the side instead, all its width of the way.
    pub fn come_aside(&self) -> Result<()> {
        self.body.SetOpacity(1.0)?;
        slow(&self.body, self.aside())
    }

    /// Its anchor, when it is out of sight at its side: the right, but beside a bar at the left.
    fn aside(&self) -> Vector2 {
        Vector2 { X: if self.edge == Edge::Left { 1.0 } else { -1.0 }, Y: 0.0 }
    }

    /// And go back there, faster and faster. Keep it until it has gone (a sixth of a second).
    pub fn go_aside(&self) -> Result<()> {
        let comp = self.body.Compositor()?;
        let fast = comp.CreateCubicBezierEasingFunction(Vector2 { X: 1.0, Y: 0.0 }, Vector2 { X: 1.0, Y: 1.0 })?;
        let way = comp.CreateVector2KeyFrameAnimation()?;
        way.InsertKeyFrameWithEasingFunction(1.0, self.aside(), &fast)?;
        way.SetDuration(TimeSpan { Duration: 1_670_000 })?;
        self.body.StartAnimation(h!("AnchorPoint"), &way)
    }

    /// Show it without its first `far` px, going there in `ms` (0: at once), slowing down all the way as what
    /// [comes](Rise::come) does. So it unfolds up from its foot, and folds. (Without the last ones where it hangs: it
    /// unfolds down.)
    pub fn cut(&self, far: f32, ms: i64) -> Result<()> {
        if ms == 0 {
            return if self.hangs() { self.clip.SetBottomInset(far) } else { self.clip.SetTopInset(far) };
        }
        self.clip.StartAnimation(if self.hangs() { h!("BottomInset") } else { h!("TopInset") }, &slowly(&self.body.Compositor()?, far, ms)?)
    }

    /// Fade away where it is. Keep it until it has gone (an eighth of a second).
    pub fn go(&self) -> Result<()> {
        let fade = self.body.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, 0.0)?;
        fade.SetDuration(TimeSpan { Duration: 1_200_000 })?;
        self.body.StartAnimation(h!("Opacity"), &fade)
    }
}

impl Drop for Rise {
    fn drop(&mut self) {
        crate::let_go(&self.place);
    }
}

/// `visual` and all it holds come in: they fade in while they come up the last `by` px, fast at first and slowing
/// down all the way. (The way is made with its anchor: what decides its place is left alone.)
pub fn rise(visual: &SpriteVisual, by: f32) -> Result<()> {
    come_in(visual, (0.0, by))
}

/// The same from so many px to the right and under its place.
fn come_in(visual: &SpriteVisual, (dx, dy): (f32, f32)) -> Result<()> {
    let comp = visual.Compositor()?;
    let fade = comp.CreateScalarKeyFrameAnimation()?;
    fade.InsertKeyFrame(0.0, 0.0)?;
    fade.InsertKeyFrame(1.0, 1.0)?;
    fade.SetDuration(TimeSpan { Duration: 1_500_000 })?;
    visual.StartAnimation(h!("Opacity"), &fade)?;
    let size = visual.Size()?;
    slow(visual, Vector2 { X: -dx / size.X.max(1.0), Y: -dy / size.Y.max(1.0) })
}

/// The way of a number to `to` in `ms`, slowing down all of it.
pub(crate) fn slowly(comp: &Compositor, to: f32, ms: i64) -> Result<ScalarKeyFrameAnimation> {
    let slow = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.0, Y: 0.0 }, Vector2 { X: 0.0, Y: 1.0 })?;
    let way = comp.CreateScalarKeyFrameAnimation()?;
    way.InsertKeyFrameWithEasingFunction(1.0, to, &slow)?;
    way.SetDuration(TimeSpan { Duration: ms * 10_000 })?;
    Ok(way)
}

/// To its place from `from`, its anchor there (in parts of its size), slowing down all the way.
fn slow(visual: &SpriteVisual, from: Vector2) -> Result<()> {
    let comp = visual.Compositor()?;
    let way = comp.CreateVector2KeyFrameAnimation()?;
    way.InsertKeyFrame(0.0, from)?;
    let slow = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.0, Y: 0.0 }, Vector2 { X: 0.0, Y: 1.0 })?;
    way.InsertKeyFrameWithEasingFunction(1.0, Vector2 { X: 0.0, Y: 0.0 }, &slow)?;
    way.SetDuration(TimeSpan { Duration: 2_500_000 })?;
    visual.StartAnimation(h!("AnchorPoint"), &way)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Plate, View};

    /// Nothing here is on any screen: only that Windows takes all that is asked of it.
    #[test]
    fn windows_takes_the_way_up_and_an_edged_plate() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let view = View::new(&painter, 300.0, 200.0)?;
        rise(view.visual(), 40.0)?;
        let plate = Plate::new(&painter, Shape { x: 0.0, y: 0.0, w: 100.0, h: 100.0, r: 0.0 }, Color::default())?;
        plate.edge(2.0, Color { A: 128, R: 255, G: 255, B: 255 })
    }
}
