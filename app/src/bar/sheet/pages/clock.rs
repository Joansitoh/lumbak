//! The clock, and the tray with its panel.
use super::*;

impl Plan<'_> {
    pub(super) fn clock_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (ours, mac) = (!chosen.look.flat(), self.mac);
        // (Windows' looks have both in one already: they don't show the first.)
        let end = self.group("\u{E823}", say("Clock", "Reloj"), (x, y, inner), &[
            switch(chosen, |s| &mut s.clock_in_status, say("Join the clock and the tray", "Unir el reloj y la bandeja"), say("One click opens the status panel.", "Un clic abre el panel de estado."), !mac),
            switch(chosen, |s| &mut s.clock_date, say("Date", "Fecha"), say("The day and month, before the time.", "El día y el mes, delante de la hora."), ours && !mac),
            (
                say("Time format", "Formato de hora"),
                "",
                Control::Words(&words(chosen, |s| &mut s.hours, &[(say("As Windows", "Como Windows"), Hours::Windows), ("12 h", Hours::Twelve), ("24 h", Hours::Whole)])),
                true,
            ),
            switch(chosen, |s| &mut s.clock_seconds, say("Seconds", "Segundos"), "", true),
            (
                say("Calendar", "Calendario"),
                say("In the main pill's panel, or by clicking the clock.", "En el panel de la píldora principal o al hacer clic en el reloj."),
                Control::Words(&[
                    (say("Main pill", "Píldora principal"), with(chosen, |s| s.calendar_on_clock = false), !chosen.calendar_on_clock && !mac),
                    (say("Clock", "Reloj"), with(chosen, |s| s.calendar_on_clock = true), chosen.calendar_on_clock || mac),
                ]),
                ours && !mac,
            ),
        ][usize::from(!ours)..])?;
        let end = self.group("\u{E9E9}", say("Tray", "Bandeja"), (x, end + self.between(), inner), &[
            switch(chosen, |s| &mut s.language_sign, say("Keyboard language", "Idioma del teclado"),
                say("Click it to change. Only with two or more.", "Al hacer clic lo cambias. Solo si tienes dos o más."), true),
        ])?;
        // (The last: it grows and shrinks, and nothing of the page is under it to be painted again.)
        self.card(Of::Quick, x, end + self.px(widgets::GAP), inner, chosen)
    }
}
