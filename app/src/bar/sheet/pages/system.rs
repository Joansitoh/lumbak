//! Updates, startup, the language, and the copy of the configuration.
use super::*;
use settings::Channel;

impl Plan<'_> {
    pub(super) fn system_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let (say, between) = (crate::say::<&'static str>, self.between());
        // (First: it is where the sign of a new version leads.)
        let top = self.part("\u{E895}", say("Version and updates", "Versión y actualizaciones"), x, y)?;
        let end = self.updates((x, top, inner), chosen)?;
        let end = self.group("\u{E7E8}", say("When the PC starts", "Al encender el PC"), (x, end + between, inner), &[
            switch(chosen, |s| &mut s.start_with_windows, say("Start with Windows", "Iniciar con Windows"), say("lumbak opens when you sign in.", "lumbak se abre al iniciar sesión."), true),
            // (The main pill asks. What is kept is all that can worry anybody.)
            switch(chosen, |s| &mut s.resume_apps, say("Bring back the apps you had open", "Recuperar las apps que tenías abiertas"),
                say("It asks you first. Only which apps and where they were is saved.", "Antes te pregunta. Solo se guarda qué apps eran y dónde estaban."), !chosen.look.flat()),
        ])?;
        let mut rows = vec![(
            say("Language", "Idioma"),
            say("For lumbak's texts and dates.", "El de los textos y las fechas de lumbak."),
            Control::Language(chosen.language),
            true,
        )];
        let stand = crate::program::admin::stand();
        if stand != Stand::Hidden {
            let row = say("Control administrator windows too", "Controlar también las ventanas de administrador");
            rows.push((row, crate::program::admin::hint(stand), Control::Admin(matches!(stand, Stand::On | Stand::Asking(true))), true));
        }
        let end = self.group("\u{E713}", say("General", "General"), (x, end + between, inner), &rows)?;
        let [out, brought] = carry::hints();
        let button = |name, about, does, ask| (name, about, Control::Button(does, Some(Act::Carry(ask))), true);
        let mut rows = vec![
            button(say("Export the configuration", "Exportar la configuración"), out, say("Export", "Exportar"), carry::Ask::Out),
            button(say("Import a configuration", "Importar una configuración"), brought, say("Import", "Importar"), carry::Ask::In),
        ];
        if carry::can_go_back() {
            rows.push(button(say("Undo the import", "Deshacer la importación"), say("Back to what you had before it.", "Vuelve a lo que tenías antes."), say("Undo", "Deshacer"), carry::Ask::Back));
        }
        let end = self.group("\u{E74E}", say("Copy of your configuration", "Copia de tu configuración"), (x, end + between, inner), &rows)?;
        let report = button(say("Create a report for GitHub", "Crear un informe para GitHub"), carry::report_hint(), say("Create", "Crear"), carry::Ask::Report);
        self.group("\u{E9D9}", say("If something fails", "Si algo falla"), (x, end + between, inner), &[report])
    }

    /// What lumbak is, and how it comes by its next version.
    fn updates(&mut self, (x, y, w): At, chosen: &Settings) -> Result<f32> {
        let y = self.update_card(x, y, w)? + self.px(14.0);
        let say = crate::say::<&'static str>;
        self.rows(x, y, w, &[
            ("lumbak", say("A taskbar for Windows.", "Una barra de tareas para Windows."), Control::Said(&crate::program::update::said_version()), true),
            (
                say("What's new", "Novedades"),
                say("What this version brings, and all that has changed.", "Lo que trae esta versión y todo lo que ha cambiado."),
                Control::Button(say("See", "Ver"), Some(Act::Latest(latest::Ask::Open))),
                true,
            ),
            (
                say("Update channel", "Canal de actualizaciones"),
                say("Nightly gets new things sooner, but less tested.", "Nightly recibe antes las novedades, pero menos probadas."),
                Control::Words(&words(chosen, |s| &mut s.update_channel, &[(say("Stable", "Estable"), Channel::Stable), ("Nightly", Channel::Nightly)])),
                true,
            ),
            (
                say("Restart lumbak", "Reiniciar lumbak"),
                say("If something looks wrong. The taskbar is back in a moment.", "Si algo se ve mal. La barra vuelve en un momento."),
                Control::Button(say("Restart", "Reiniciar"), Some(Act::Restart)),
                true,
            ),
        ])
    }
}
