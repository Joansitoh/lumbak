//! The look of it all: which it is, its icons, its corners and its font.
use super::*;

impl Plan<'_> {
    pub(super) fn style_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let ours = !chosen.look.flat();
        let end = self.looks(x, y, inner, 3, chosen)?;
        let end = self.rows_apart((x, end + self.px(12.0), inner), &[switch(chosen, |s| &mut s.look_icons, say("Matching icons", "Iconos a juego"), &icons::with_looks(), true)])?;
        let top = self.part("\u{E8D2}", say("Corners and font", "Esquinas y fuente"), x, end + self.between())?;
        self.rows_apart((x, top, inner), &[
            (
                say("Corners", "Esquinas"),
                say("How rounded the bar and its panels are.", "Lo redondeados que son la barra y sus paneles."),
                Control::Slider(Dial::Corners, lumbak_core::mac::corners(chosen)),
                ours && !self.mac,
            ),
            (
                say("Font", "Fuente"),
                say("Of the bar, its panels and these settings. Segoe UI is Windows' own.", "La de la barra, sus paneles y estos ajustes. Segoe UI es la de Windows."),
                Control::Words(&words(chosen, |s| &mut s.font, &[("Inter", settings::Font::Inter), ("Segoe UI", settings::Font::Windows)])),
                ours,
            ),
        ])
    }
}
