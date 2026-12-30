//! How new notifications come, and where they stay.
use super::*;
use settings::News;

impl Plan<'_> {
    pub(super) fn notices_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        // (A menu bar has them with the clock, and nowhere else.)
        let (pill, shown) = (!chosen.look.flat() && !self.mac, chosen.pill_notifications);
        let mut rows = vec![
            switch(chosen, |s| &mut s.pill_notifications, say("Show new ones", "Mostrar las nuevas"), say("They come out of the bar for a few seconds.", "Salen de la barra unos segundos."), true),
            (
                say("Hide Windows' own banners", "Ocultar los avisos de Windows"),
                if pill { say("New notifications show only on the pill.", "Las notificaciones nuevas salen solo en la píldora.") } else { say("This look always hides them: it has its own.", "Este estilo siempre los oculta: tiene los suyos.") },
                Control::Switch(chosen.quiet_banners || !pill, Some(with(chosen, |s| s.quiet_banners ^= true))),
                pill && shown,
            ),
            switch(chosen, |s| &mut s.notices_full_screen, say("Over full-screen apps too", "También sobre apps en pantalla completa"),
                say("Only their card. Point at it and the taskbar comes too.", "Solo su tarjeta. Pon el ratón encima y sale también la barra."), shown),
            switch(chosen, |s| &mut s.code_notices, say("Show sign-in codes big", "Mostrar en grande los códigos de acceso"),
                // (Without a mailbox no text is read.)
                if chosen.mail_boxes.is_empty() || !chosen.mail_notices {
                    say("With a button to copy them.", "Con un botón para copiarlos.")
                } else {
                    say("With a button to copy them. The text of new mail is read only to look for one.", "Con un botón para copiarlos. Del correo nuevo se lee el texto solo para buscar uno.")
                }, shown),
        ];
        // (With no mailbox there is nothing to tell.)
        if !chosen.mail_boxes.is_empty() {
            rows.push(switch(chosen, |s| &mut s.mail_notices, say("New mail", "Correo nuevo"),
                say("From your mailboxes. Each stays in the list until you read it.", "De tus buzones. Cada uno queda en la lista hasta que lo leas."), true));
        }
        let end = self.rows(x, y, inner, &rows)?;
        let end = self.rows(x, end + self.px(14.0), inner, &[(
            say("Where they are", "Dónde están"),
            say("Win+N opens them there too.", "Win+N las abre también ahí."),
            Control::Words(&words(chosen, |s| &mut s.notifications, &[(say("Main pill", "Píldora principal"), News::Pill), (say("On their own", "Aparte"), News::Own), (say("With the clock", "Con el reloj"), News::Clock)])),
            pill,
        )])?;
        // (With one bar there is nothing to choose.)
        let there = if chosen.screens == settings::Screens::All { monitors::places() } else { Vec::new() };
        if there.len() < 2 {
            return Ok(end);
        }
        let one = chosen.notices_on != settings::ALL;
        let end = self.rows(x, end + self.px(14.0), inner, &[(
            say("Monitors", "Monitores"),
            say("The ones where new ones come out.", "En cuáles salen las nuevas."),
            Control::Words(&[
                (say("All", "Todos"), with(chosen, |s| s.notices_on = settings::ALL.into()), !one),
                (say("Only one", "Solo uno"), if one { chosen.clone() } else { with(chosen, |s| s.notices_on = settings::MAIN.into()) }, one),
            ]),
            shown,
        )])?;
        self.monitors((&there, shown), chosen, x, end + self.px(14.0), inner)
    }
}
