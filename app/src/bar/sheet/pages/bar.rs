//! The bar itself: where it is, when it shows, its apps, the music.
use super::*;
use lumbak_core::hook::SECTIONS;
use settings::{ButtonSize, Look, Overflow, Screens};

impl Plan<'_> {
    pub(super) fn bar_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (ours, mac, between) = (!chosen.look.flat(), self.mac, self.between());
        let end = self.position((x, y, inner), chosen)?;
        let end = if !mac { end } else {
            self.group("\u{E8A3}", "Dock", (x, end + between, inner), &[
                switch(chosen, |s| &mut s.dock_grows, say("Magnify the icons", "Ampliar los iconos"), say("They grow as the mouse passes over them.", "Crecen al pasar el ratón por encima."), true),
                (say("How much", "Cuánto"), say("At 100 %, twice as big.", "Al 100 %, el doble de grandes."), Control::Slider(Dial::Grow, chosen.dock_growth), chosen.dock_grows),
            ])?
        };
        let end = self.group("\u{E7F4}", say("Screens", "Pantallas"), (x, end + between, inner), &[
            (
                say("Monitors", "Monitores"),
                say("The ones that show the bar.", "En cuáles aparece la barra."),
                Control::Words(&words(chosen, |s| &mut s.screens, &[(say("All", "Todos"), Screens::All), (say("Main only", "Solo el principal"), Screens::MainOnly)])),
                true,
            ),
            switch(chosen, |s| &mut s.apps_by_monitor, say("Separate apps by monitor", "Separar las apps por monitor"),
                say("Each bar shows only the apps open on its monitor.", "Cada barra muestra solo las apps abiertas en su monitor."), chosen.screens == Screens::All),
        ])?;
        let end = self.group("\u{E71D}", "Apps", (x, end + between, inner), &[
            (
                say("Apps pinned to Windows' taskbar", "Apps ancladas en la barra de Windows"),
                &crate::acts::bar_pins::hint(),
                Control::Button(say("Import", "Importar"), Some(Act::Carry(carry::Ask::Pins))),
                true,
            ),
            (
                say("Button size", "Tamaño de los botones"),
                say("The smaller they are, the more apps fit.", "Cuanto más pequeños, más apps caben."),
                Control::Words(&words(chosen, |s| &mut s.button_size, &[(say("Normal", "Normal"), ButtonSize::Normal), (say("Small", "Pequeño"), ButtonSize::Small), (say("Compact", "Compacto"), ButtonSize::Compact)])),
                !mac && chosen.look != Look::WindowsVista,
            ),
            (
                say("When there are too many apps", "Si hay demasiadas apps"),
                say("Shrink the bar, or move along it with the wheel.", "Encoger la barra, o moverte por ella con la rueda."),
                Control::Words(&words(chosen, |s| &mut s.overflow, &[(say("Shrink", "Encoger"), Overflow::Compress), (say("Scroll", "Desplazar"), Overflow::Scroll)])),
                ours && !mac,
            ),
            (
                say("App names", "Nombres de las apps"),
                say("Beside each icon. Not in the Islands style.", "Al lado de cada icono. En el estilo Islas no salen."),
                Control::Switch(chosen.app_names, None),
                !mac,
            ),
            switch(chosen, |s| &mut s.window_marks, say("A mark for each window", "Una marca por ventana"),
                say("Shows how many windows each app has open, up to three.", "Indica cuántas ventanas tiene abiertas cada app, hasta tres."), ours && !mac),
            switch(chosen, |s| &mut s.drag_previews, say("Drag windows out of the previews", "Arrastrar ventanas desde las miniaturas"),
                say("Drop the picture anywhere to move its window there.", "Suelta la miniatura donde quieras para llevar allí la ventana."), true),
            switch(chosen, |s| &mut s.end_task, say("End task on right click", "Finalizar tarea con clic derecho"),
                say("Force closes the app: whatever you haven't saved is lost.", "Fuerza el cierre de la app: se pierde lo que no hayas guardado."), true),
        ])?;
        let end = self.group("\u{E8D6}", say("Music", "Música"), (x, end + between, inner), &[
            switch(chosen, |s| &mut s.pill_media, say("What is playing", "Lo que suena"), say("The song you are listening to, with its cover.", "La canción que estás escuchando, con su portada."), ours),
            switch(chosen, |s| &mut s.pill_waves, say("Waves", "Ondas"),
                say("An animation beside the song that follows the sound.", "Una animación junto a la canción que sigue el sonido."), ours && chosen.pill_media),
            switch(chosen, |s| &mut s.pill_artist, say("Artist", "Artista"), say("Beside the song's name.", "Al lado del nombre de la canción."), ours && chosen.pill_media),
        ])?;
        if ours { Ok(end) } else { self.note(say("This look doesn't show the music on the bar.", "Este estilo no muestra la música en la barra."), x, end, inner) }
    }

    /// At which edge it is, when it shows, and how its parts are moved.
    fn position(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (ours, mac) = (!chosen.look.flat(), self.mac);
        let top = self.part("\u{E90E}", say("Position", "Posición"), x, y)?;
        // (One of a flat look lies, so far: `Settings::edge`.)
        let all = edges().into_iter().take(if chosen.look.flat() { 2 } else { 4 }).filter(|(edge, _)| !mac || *edge != Edge::Top);
        let all: Vec<_> = all.map(|(edge, name)| ((edge, chosen.look), name, with(chosen, |s| s.position = edge), edge == chosen.edge())).collect();
        let end = self.cards((x, top, inner), &all, Plan::placed, true)?;
        let hides = [(say("Never", "Nunca"), false, false), (say("If covered", "Si la tapan"), true, true), (say("Always", "Siempre"), true, false)].map(|(name, hides, covered)| {
            let now = chosen.hide_automatically == hides && (!hides || chosen.hide_only_covered == covered);
            (name, with(chosen, |s| (s.hide_automatically, s.hide_only_covered) = (hides, covered)), now)
        });
        let first = (Settings::default().order, None);
        self.rows(x, end + self.px(14.0), inner, &[
            (
                say("Hide automatically", "Ocultar automáticamente"),
                say("Move the mouse to the edge of the screen to show it.", "Lleva el ratón al borde de la pantalla para que aparezca."),
                Control::Words(&hides),
                true,
            ),
            switch(chosen, |s| &mut s.lock_bar, say("Lock the taskbar", "Bloquear la barra de tareas"),
                say("If off, drag any part of the bar to move it.", "Si lo desactivas, arrastra cualquier parte de la barra para moverla."), ours),
            (
                say("Places at the other edges", "Sitios en los otros bordes"),
                say("Drag a part of the bar off it to hook it to one.", "Arrastra una parte fuera de la barra para engancharla en uno."),
                Control::Words(&words(chosen, |s| &mut s.hook_sections, &[("3", SECTIONS[0]), ("5", SECTIONS[1]), ("7", SECTIONS[2]), ("9", SECTIONS[3])])),
                true,
            ),
            (
                say("Order of the bar", "Orden de la barra"),
                say("Puts each part of the bar back in its first place.", "Devuelve cada parte de la barra a su sitio original."),
                Control::Button(say("Put back", "Restablecer"), (ours && (chosen.order, chosen.order_cuts) != first).then(|| Act::Become(with(chosen, |s| (s.order, s.order_cuts) = first)))),
                ours,
            ),
        ])
    }
}
