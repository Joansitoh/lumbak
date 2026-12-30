//! Its colours, and the glass of the bar, its panels and menus.
use super::*;
use settings::Glass;

impl Plan<'_> {
    pub(super) fn glass_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        // (Each of Windows' looks is one choice, with nothing of its own to choose: what is only of ours is asleep in it.)
        let ours = !chosen.look.flat();
        let accents = icons::accents(chosen, self.free == Some(Hue::Accent));
        let grounds = icons::grounds(chosen, self.free == Some(Hue::Ground));
        let effects = words(chosen, |s| &mut s.islands_glass, &[(say("Blurred", "Borroso"), Glass::Blur), (say("Liquid", "Líquido"), Glass::Liquid)]);
        let rows = [
            (
                say("Accent color", "Color de acento"),
                say("For switches and what is selected.", "En interruptores y lo seleccionado."),
                Control::Swatches(&accents),
                true,
            ),
            (
                say("Background color", "Color de fondo"),
                say("Also in the panels and menus.", "También en los paneles y menús."),
                Control::Swatches(&grounds),
                ours,
            ),
            (
                say("Intensity", "Intensidad"),
                say("At 100 %, nothing shows through.", "Al 100 % no se ve lo que hay detrás."),
                Control::Slider(Dial::Ground, chosen.bar_tint_strength),
                ours,
            ),
            (
                say("Background effect", "Efecto de fondo"),
                say("Liquid bends what is behind at its edges and glows with its colors.", "Líquido curva lo que hay detrás en sus bordes y brilla con sus colores."),
                Control::Words(&effects),
                ours,
            ),
            (
                say("Blur", "Desenfoque"),
                say("How blurred what is behind looks.", "Lo borroso que se ve lo que hay detrás."),
                Control::Slider(Dial::Blur, chosen.bar_blur),
                ours,
            ),
            switch(chosen, |s| &mut s.pointer_light, say("Light that follows the mouse", "Luz que sigue al ratón"),
                say("With Liquid, the edge also shines where you point.", "Con Líquido, el borde brilla también por donde pasas."), ours && chosen.islands_glass == Glass::Liquid),
        ];
        if ours {
            let end = self.group("\u{E790}", say("Color", "Color"), (x, y, inner), &rows[..3])?;
            self.group("\u{E91B}", say("Glass", "Cristal"), (x, end + self.between(), inner), &rows[3..])
        } else {
            // (Windows' looks have their own background and their own colours.)
            let [accent, _, _, effect, ..] = rows;
            self.rows(x, y, inner, &[accent, effect])
        }
    }
}
