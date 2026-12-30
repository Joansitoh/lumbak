//! What all of our own glass is of: its dye (`lumbak_core::tint::Dye`), said once for the bar and for all that comes out of it.
//! Glasses of the same tint share one brush, as what is of the accent does (tint.rs): the dye changes, those few brushes are told
//! and every glass on every monitor follows, with nobody going through them. The liquid look's lens is told too, for what is behind it.
use crate::{Painter, lens};
use lumbak_core::tint::{Dye, blurs};
use std::cell::{Cell, OnceCell, RefCell};
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::{CompositionColorBrush, CompositionGraphicsDevice, CompositionObject, CompositionPropertySet, Compositor, Visual};
use windows::core::{HSTRING, Interface, Result, h};

/// How long it takes to be of another dye, as anything of another accent (`glass::recolour`).
pub(crate) const FADE: i64 = 160;

pub(crate) struct Cloth {
    pub comp: Compositor,
    dye: Cell<Dye>,
    /// That, in the blurred look and in the liquid one.
    blur: Cell<[f32; 2]>,
    /// One for each tint a glass has of its own: made when first asked for, and kept. There are two or three.
    brushes: RefCell<Vec<(Color, CompositionColorBrush)>>,
    /// "through": 1, or 0 while nothing is seen through any of it. "blur": how much more blurred it is than each glass is by itself.
    props: CompositionPropertySet,
    /// What it is painted on, once there is a [`Painter`]: the liquid look's edge and shadow are.
    pub surfaces: OnceCell<CompositionGraphicsDevice>,
}

/// That tint, dyed.
fn dyed(dye: Dye, own: Color) -> Color {
    let [r, g, b, a] = dye.on([own.R, own.G, own.B, own.A]);
    Color { A: a, R: r, G: g, B: b }
}

impl Cloth {
    pub fn new(comp: &Compositor) -> Result<Self> {
        let props = comp.CreatePropertySet()?;
        [h!("through"), h!("blur")].into_iter().try_for_each(|name| props.InsertScalar(name, 1.0))?;
        Ok(Cloth { comp: comp.clone(), dye: Cell::default(), blur: Cell::new([1.0; 2]), brushes: RefCell::default(), props, surfaces: OnceCell::new() })
    }

    pub fn dye(&self) -> Dye {
        self.dye.get()
    }

    /// The brush of every glass whose own tint is that.
    pub fn brush(&self, own: Color) -> Result<CompositionColorBrush> {
        let mut brushes = self.brushes.borrow_mut();
        if let Some((_, brush)) = brushes.iter().find(|(tint, _)| *tint == own) {
            return Ok(brush.clone());
        }
        let brush = self.comp.CreateColorBrushWithColor(dyed(self.dye(), own))?;
        brushes.push((own, brush.clone()));
        Ok(brush)
    }

    /// `behind`, a glass's blur (or its bend), is there only while something is seen through the glass: with no size, Windows has nothing to blur.
    pub fn over(&self, behind: &Visual) -> Result<()> {
        let e = self.comp.CreateExpressionAnimationWithExpression(h!("Vector3(cloth.through, cloth.through, 1)"))?;
        e.SetReferenceParameter(h!("cloth"), &self.props)?;
        behind.StartAnimation(h!("Scale"), &e)
    }

    /// And `brush`, that blur, which is of so many px by itself, is of as many as the user chose.
    pub fn blurs(&self, brush: &CompositionObject, own: f32) -> Result<()> {
        let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("{own} * cloth.blur")))?;
        e.SetReferenceParameter(h!("cloth"), &self.props)?;
        brush.StartAnimation(h!("Blur.BlurAmount"), &e)
    }

    /// The same, for what is behind the liquid look.
    pub fn liquid(&self) -> f32 {
        self.blur.get()[1]
    }

    fn blur(&self, to: [f32; 2]) -> Result<()> {
        if self.blur.replace(to) == to {
            return Ok(());
        }
        lens::blur(to[1]);
        fade(&self.comp, &self.props, to[0])
    }

    fn set(&self, to: Dye) -> Result<()> {
        let was = self.dye.replace(to);
        if was == to {
            return Ok(());
        }
        for (own, brush) in &*self.brushes.borrow() {
            crate::glass::through(&self.comp, &brush.cast()?, &[(1.0, dyed(to, *own))], FADE)?;
        }
        lens::dye(to);
        match (was.is_solid(), to.is_solid()) {
            // (Not before the tint has covered it.)
            (false, true) => {
                let goes = self.comp.CreateScalarKeyFrameAnimation()?;
                goes.InsertKeyFrame(1.0, 0.0)?;
                goes.SetDuration(TimeSpan { Duration: 10_000 })?;
                goes.SetDelayTime(TimeSpan { Duration: FADE * 10_000 })?;
                self.props.StartAnimation(h!("through"), &goes)
            }
            (true, false) => crate::rest(&self.comp, &self.props, h!("through"), 1.0),
            _ => Ok(()),
        }
    }
}

/// "blur" of those goes there, as long as another dye takes.
pub(crate) fn fade(comp: &Compositor, props: &CompositionPropertySet, to: f32) -> Result<()> {
    let goes = comp.CreateScalarKeyFrameAnimation()?;
    goes.InsertKeyFrame(1.0, to)?;
    goes.SetDuration(TimeSpan { Duration: FADE * 10_000 })?;
    props.StartAnimation(h!("blur"), &goes)
}

impl Painter {
    /// What is behind all of our glass is that blurred from now on, 0 to 100 (`lumbak_core::tint::blurs`).
    pub fn blur(&self, chosen: u8) -> Result<()> {
        self.cloth.blur(blurs(chosen))
    }

    /// All of our glass is of that dye from now on: what there is goes to it, and what is made later has it.
    pub fn dye(&self, to: Dye) -> Result<()> {
        self.cloth.set(to)
    }

    /// What a glass of ours whose own tint is that is of now: for one that follows no dye ([`Glass::within`](crate::Glass::within)).
    pub fn dyed(&self, own: Color) -> Color {
        dyed(self.cloth.dye(), own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Glass, Screen, Shape, Shot, shot};
    use windows_numerics::{Vector2, Vector3};

    const TINT: Color = Color { A: 120, R: 22, G: 26, B: 34 };
    const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
    const PILL: Shape = Shape { x: 10.0, y: 60.0, w: 80.0, h: 30.0, r: 15.0 };
    const PANEL: Shape = Shape { x: 100.0, y: 10.0, w: 90.0, h: 80.0, r: 12.0 };

    /// A monitor that isn't there, half white and half blue.
    fn wall(engine: &Engine) -> Result<Screen> {
        let screen = Screen::unseen(engine, 200, 100, 0.2)?;
        for (x, tint) in [(0.0, Color { A: 255, R: 255, G: 255, B: 255 }), (50.0, Color { A: 255, R: 20, G: 90, B: 220 }), (140.0, Color { A: 255, R: 240, G: 220, B: 90 })] {
            let part = engine.comp.CreateSpriteVisual()?;
            part.SetSize(Vector2 { X: 200.0 - x, Y: 100.0 })?;
            part.SetOffset(Vector3 { X: x, Y: 0.0, Z: 0.0 })?;
            part.SetBrush(&engine.comp.CreateColorBrushWithColor(tint)?)?;
            screen.over(&part)?;
        }
        Ok(screen)
    }

    /// The most two pictures differ in any px.
    fn apart(a: &Shot, b: &Shot) -> u8 {
        a.px.as_flattened().iter().zip(b.px.as_flattened()).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or_default()
    }

    /// Undyed, our glass is px for px as one that knows nothing of dyes; dyed it all goes, what there was and what comes later; and
    /// undyed again it is as it was, the blur too.
    #[test]
    fn all_of_our_glass_is_of_one_dye_and_of_none_as_it_was() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let (plain, ours) = (wall(&engine)?, wall(&engine)?);
        let on = engine.comp.CreateSpriteVisual()?;
        plain.over(&on)?;
        let _plain = [Glass::within(&painter, &on, 0.2, PILL, TINT)?, Glass::within(&painter, &on, 0.2, PANEL, PANE)?];
        let before = shot(&plain, 700)?;
        let pill = Glass::new(&engine, &ours, PILL, TINT)?;
        let panel = pill.another_new(&ours, PANEL, PANE)?;
        let undyed = shot(&ours, 700)?;
        assert!(apart(&before, &undyed) <= 1); // (the card rounds as it likes when it is busy)

        painter.dye(Dye::new(Some([16, 32, 64]), 100))?;
        let solid = shot(&ours, 700)?;
        assert_eq!([solid.at(30, 75), solid.at(70, 75), solid.at(120, 50), solid.at(170, 50)], [[64, 32, 16, 255]; 4]);
        assert_eq!(solid.at(5, 5), [255; 4], "nothing but the glass");
        drop(panel);
        let _later = Glass::new(&engine, &ours, PANEL, PANE)?;
        assert_eq!(apart(&solid, &shot(&ours, 700)?), 0);

        painter.dye(Dye::default())?;
        assert!(apart(&before, &shot(&ours, 700)?) <= 1);
        assert_eq!(engine.cloth.brushes.borrow().len(), 2);

        // Less blurred, what is behind is seen as it is: its two colours end where they do. And as it was, it is again.
        let step = |shot: &Shot| shot.at(48, 75)[2].abs_diff(shot.at(52, 75)[2]);
        painter.blur(0)?;
        let sharp = shot(&ours, 700)?;
        assert!(step(&sharp) > 2 * step(&undyed).max(1), "{} {}", step(&sharp), step(&undyed));
        painter.blur(Dye::OWN)?;
        assert!(apart(&before, &shot(&ours, 700)?) <= 1);
        Ok(())
    }
}
