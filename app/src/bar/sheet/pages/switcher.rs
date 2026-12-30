//! What Alt + Tab, Win + Tab and Win + C open.
use super::*;

impl Plan<'_> {
    pub(super) fn switcher_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let (say, mac) = (crate::say::<&'static str>, self.mac);
        // (In macOS' look Windows' own is none of them, nor the one with only icons: what there is then is what `keyed` says.)
        let keyed = lumbak_core::mac::keyed(chosen);
        let chosen = &*keyed;
        let all = [
            (AltTab::Windows, say("Windows' own", "El de Windows")),
            (AltTab::Pictures, say("Pictures", "Miniaturas")),
            (AltTab::Carousel, say("Carousel", "Carrusel")),
            (AltTab::Icons, say("Icons", "Iconos")),
            (AltTab::List, say("List", "Lista")),
        ];
        let all = all.into_iter().filter(|(style, _)| !mac || !matches!(style, AltTab::Windows | AltTab::Icons));
        let all: Vec<_> = all.map(|(style, name)| (style, name, with(chosen, |s| s.alt_tab = style), style == chosen.alt_tab)).collect();
        let end = self.cards((x, y, inner), &all, Plan::switcher, true)?;
        let end = self.switcher_rows((x, end + self.px(14.0), inner), chosen)?;
        let end = if mac { end } else {
            self.group("\u{E7C4}", say("Task view", "Vista de tareas"), (x, end + self.px(22.0), inner), &[(
                say("With Win + Tab", "Con Win + Tab"),
                say("All your windows at once, and your desktops.", "Todas tus ventanas a la vez, y tus escritorios."),
                Control::Words(&words(chosen, |s| &mut s.win_tab, &[(say("lumbak's", "La de lumbak"), WinTab::Lumbak), (say("Windows'", "La de Windows"), WinTab::Windows)])),
                true,
            )])?
        };
        self.group("\u{E90D}", say("Charms bar", "Barra de accesos"), (x, end + self.px(22.0), inner), &[
            switch(chosen, |s| &mut s.charms, say("Open with Win + C", "Abrir con Win + C"),
                say("Search, Start, Devices and Settings at the right edge, as in Windows 8.", "Buscar, Inicio, Dispositivos y Configuración en el borde derecho, como en Windows 8."), true),
        ])
    }

    /// The options of our own switcher: all of them asleep while it is Windows' that comes up.
    fn switcher_rows(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (ours, air) = (chosen.alt_tab != AltTab::Windows, self.px(14.0));
        let dims = chosen.alt_tab_behind == AltTabBehind::Dim;
        let end = self.rows(x, y, inner, &[
            switch(chosen, |s| &mut s.alt_tab_keys, say("Show the keys", "Mostrar las teclas"), say("A line at the bottom says what each key does.", "Una línea abajo recuerda para qué sirve cada tecla."), ours),
            (
                say("Size", "Tamaño"),
                say("With many windows open, they get smaller to fit.", "Con muchas ventanas se reducen para que quepan."),
                Control::Words(&words(chosen, |s| &mut s.alt_tab_size, &[(say("Small", "Pequeño"), AltTabSize::Small), (say("Medium", "Mediano"), AltTabSize::Medium), (say("Large", "Grande"), AltTabSize::Large)])),
                ours,
            ),
            switch(chosen, |s| &mut s.alt_tab_docked, say("Open from the bar", "Abrir desde la barra"),
                say("It comes out of the bar, not in the middle of the screen.", "Sale de la barra y no en el centro de la pantalla."), ours),
            (
                say("Dim the screen", "Oscurecer la pantalla"),
                say("While you choose a window.", "Mientras eliges una ventana."),
                Control::Switch(dims, Some(with(chosen, |s| s.alt_tab_behind = if dims { AltTabBehind::Nothing } else { AltTabBehind::Dim }))),
                ours,
            ),
        ])?;
        let end = self.rows(x, end + air, inner, &[
            switch(chosen, |s| &mut s.alt_tab_minimized, say("Include minimised windows", "Incluir ventanas minimizadas"), "", ours),
            switch(chosen, |s| &mut s.alt_tab_here, say("Only this monitor's windows", "Solo las ventanas de este monitor"),
                say("Shows those on the monitor the mouse is on.", "Muestra las del monitor donde tienes el ratón."), ours),
            switch(chosen, |s| &mut s.alt_tab_apps, say("Group by app", "Agrupar por app"),
                say("Each app shows once and takes you to its last window you used.", "Cada app sale una vez y te lleva a su última ventana usada."), ours),
        ])?;
        self.rows(x, end + air, inner, &[
            switch(chosen, |s| &mut s.alt_tab_search, say("Type to search", "Escribir para buscar"),
                say("Holding Alt, type the name of a window or an app.", "Con Alt pulsado, escribe el nombre de una ventana o app."), ours),
        ])
    }
}
