//! How much memory and processor lumbak uses, and what makes it less.
use super::*;

impl Plan<'_> {
    pub(super) fn performance_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let end = self.rows(x, y, inner, &[
            switch(chosen, |s| &mut s.light_motion, say("Performance mode", "Modo rendimiento"),
                say("Short, simple animations: panels fade in, and nothing moves by itself.", "Animaciones cortas: los paneles aparecen con un fundido y nada se mueve solo."), true),
        ])?;
        let end = self.usage(x, end + self.between(), inner)?;
        // (Windows' own Start in use is one that is to be quick.)
        if !crate::own_start(chosen) {
            return Ok(end);
        }
        self.rows(x, end + self.between(), inner, &[
            switch(chosen, |s| &mut s.rest_windows, say("Let Windows' Start and search rest", "Dejar en reposo el Inicio y la búsqueda de Windows"),
                say("You use lumbak's: theirs give back the memory they hold.", "Usas los de lumbak: los suyos devuelven la memoria que guardan."), true),
        ])
    }
}
