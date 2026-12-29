//! What lies under a painted picture and goes where it goes, whatever takes it there: a light under an app's icon, how far
//! something has got. The compositor follows it; whoever moves the picture needs not know.
use crate::{Painter, Surface};
use windows::UI::Composition::{ContainerVisual, Visual};
use windows::core::{Interface, Param, Result, h};

/// Leaves the tree when dropped, with what it holds.
pub struct Under {
    visual: ContainerVisual,
}

impl Under {
    /// Under `above`, which something holds already; its corner is that one's, and it fades with it.
    pub fn new(painter: &Painter, above: &Surface) -> Result<Self> {
        let visual = painter.comp.CreateContainerVisual()?;
        for (property, as_its) in [(h!("Offset"), h!("above.Offset")), (h!("Opacity"), h!("above.Opacity"))] {
            let e = painter.comp.CreateExpressionAnimationWithExpression(as_its)?;
            e.SetReferenceParameter(h!("above"), above.visual())?;
            visual.StartAnimation(property, &e)?;
        }
        let under = Under { visual };
        under.follow(above)?;
        Ok(under)
    }

    /// `above` may be in something else now: be there too.
    pub fn follow(&self, above: &Surface) -> Result<()> {
        let home = above.visual().Parent()?;
        if self.visual.Parent().as_ref() == Ok(&home) {
            return Ok(());
        }
        self.leave();
        home.Children()?.InsertBelow(&self.visual, above.visual())
    }

    pub fn hold(&self, what: impl Param<Visual>) -> Result<()> {
        self.visual.Children()?.InsertAtTop(what)
    }

    /// (With all it holds, which goes along.)
    fn leave(&self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }

    #[doc(hidden)]
    pub fn visual(&self) -> Result<Visual> {
        self.visual.cast()
    }
}

impl Drop for Under {
    fn drop(&mut self) {
        crate::let_go(&self.visual);
    }
}
