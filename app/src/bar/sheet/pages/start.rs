//! Which Start menu there is, what it shows, and where its search looks.
use super::*;

impl Plan<'_> {
    pub(super) fn start_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (flat, mac) = (chosen.look.flat(), self.mac);
        let all = [
            (StartMenu::Tile, if mac { say("macOS' own", "El de macOS") } else { say("Its own tile", "Su propio botón") }),
            (StartMenu::Pill, say("Main pill", "Píldora principal")),
            (StartMenu::Windows, say("Windows' own", "El de Windows")),
        ];
        // (The Dock has no pill for it to be in: it is an icon there then.)
        let one = if mac && chosen.start_menu == StartMenu::Pill { StartMenu::Tile } else { chosen.start_menu };
        let all: Vec<_> = all.into_iter().filter(|(style, _)| !mac || *style != StartMenu::Pill).map(|(style, name)| (style, name, with(chosen, |s| s.start_menu = style), style == one)).collect();
        let end = self.cards((x, y, inner), &all, Plan::starter, !flat)?;
        let end = if flat { self.note(say("This look always opens its own Start menu.", "Este estilo abre siempre su propio menú Inicio."), x, end, inner)? } else { end };
        // (What the kind chosen doesn't have is asleep.)
        let ours = !flat && chosen.start_menu != StartMenu::Windows;
        let end = self.start_opens((x, end + self.between(), inner), chosen, ours)?;
        let end = self.start_shows((x, end + self.between(), inner), chosen, ours)?;
        self.start_search((x, end + self.between(), inner), chosen, ours || flat)
    }

    /// The button of our own, where it opens and what opens it.
    fn start_opens(&mut self, (x, y, wide): At, chosen: &Settings, ours: bool) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (flat, mac) = (chosen.look.flat(), self.mac);
        let pill = ours && chosen.start_menu == StartMenu::Pill && !mac;
        let tile = ours && !pill;
        // (The user's own is always asked for: so is another in its place.)
        let act = |icon| if icon == StartIcon::Own { Act::Icons(own_icons::Ask::Start) } else { Act::Become(with(chosen, |s| *s.start_mark() = icon)) };
        // (Four square panes are Windows 10's own already, and 8.1's nearly.)
        let (look, now) = (Some(chosen.look).filter(|_| flat), if flat { chosen.start_icon_windows } else { chosen.start_icon });
        let all = StartIcon::ALL.into_iter().map(|one| one.0).filter(|icon| *icon != StartIcon::Windows || !matches!(look, Some(settings::Look::Windows10 | settings::Look::Windows81)));
        let marks: Vec<_> = all.map(|icon| ((icon, look), act(icon), icon == now)).collect();
        let tints = icons::start_tints(chosen, self.free == Some(Hue::Start));
        let (from, to) = if chosen.edge().stands() { (say("Top", "Arriba"), say("Bottom", "Abajo")) } else { (say("Left side", "Izquierda"), say("Right side", "Derecha")) };
        let sides = words(chosen, |s| &mut s.start_side, &[(from, StartSide::Start), (to, StartSide::End)]);
        // ("Where you click" is true of its button and of the main pill: the page is the same for both.)
        let places = words(chosen, |s| &mut s.start_place, &[(say("Where you click", "Donde haces clic"), StartPlace::Tile), (say("In the middle", "En el centro"), StartPlace::Middle)]);
        let end = self.group("\u{E8B0}", say("Button", "Botón"), (x, y, wide), &[
            (say("Icon", "Icono"), say("The last one is any picture of yours.", "El último es cualquier imagen tuya."), Control::Marks(&marks), tile || flat),
            (say("Icon color", "Color del icono"), say("A picture of several colors keeps its own.", "Una imagen de varios colores conserva los suyos."), Control::Swatches(&tints), tile || flat && now != StartIcon::Tiles),
            // (Windows' own Start has a button on our bars too; only in the pill is there none, and this sleeps: a row that went would have the
            // whole page come through itself.)
            (say("Where the button is", "Dónde está el botón"), say("Beside your apps. You can also drag it.", "Junto a tus apps. También puedes arrastrarlo."), Control::Words(&sides), !flat && !pill && !mac),
        ])?;
        let mut rows = vec![
            (say("Where it opens", "Dónde se abre"), say("In the middle it always opens in the same place.", "En el centro se abre siempre en el mismo sitio."), Control::Words(&places), ours && !mac),
            switch(chosen, |s| &mut s.start_key, say("Open with the Windows key", "Abrir con la tecla Windows"), say("If off, the key opens Windows' Start.", "Si lo desactivas, la tecla abre el Inicio de Windows."), ours),
        ];
        // (Only the menu of blocks has it.)
        if ours && !mac && !chosen.start_blocks.is_empty() {
            rows.push((
                say("Width", "Ancho"),
                say("In columns. Or press its pencil and drag its side.", "En columnas. O pulsa su lápiz y arrastra el borde."),
                Control::Slider(Dial::Wide, Dial::Wide.of(chosen)),
                true,
            ));
        }
        self.group("\u{E8A7}", say("How it opens", "Cómo se abre"), (x, end + self.between(), wide), &rows)
    }

    /// What it shows: the apps, and what is over and under them.
    fn start_shows(&mut self, (x, y, wide): At, chosen: &Settings, ours: bool) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (flat, mac) = (chosen.look.flat(), self.mac);
        let end = self.group("\u{E71D}", "Apps", (x, y, wide), &[
            switch(chosen, |s| &mut s.start_pins, say("Pinned apps", "Apps ancladas"), say("Shows the apps pinned to the bar first.", "Muestra primero las apps que tienes ancladas en la barra."), ours),
            // (Windows' looks always show the pins.)
            switch(chosen, |s| &mut s.start_windows, say("Windows' pinned apps", "Apps ancladas en Windows"),
                say("Adds those of Windows' Start. Removing them here keeps them there.", "Añade las del Inicio de Windows. Quitarlas aquí no las quita allí."), (ours && chosen.start_pins) || flat),
            // (The menu of Windows' looks has them too, at the top of its list.)
            switch(chosen, |s| &mut s.start_used, say("Most used", "Más usadas"), say("The apps you open most from this menu.", "Las apps que más abres desde este menú."), ours || flat),
        ])?;
        self.group("\u{E77B}", say("Top and bottom", "Cabecera y pie"), (x, end + self.between(), wide), &[
            switch(chosen, |s| &mut s.start_greeting, say("Greeting, day and time", "Saludo, día y hora"),
                say("Only if Start opens from the main pill.", "Solo si Inicio se abre desde la píldora principal."), ours && chosen.start_menu == StartMenu::Pill && !mac),
            switch(chosen, |s| &mut s.start_user, say("Your name", "Tu nombre"), say("Click it to open your Windows account.", "Al hacer clic se abre tu cuenta de Windows."), ours && !mac),
            switch(chosen, |s| &mut s.start_power, say("Lock and power", "Bloquear y apagar"), say("The buttons at the bottom of the menu.", "Los botones de la parte de abajo del menú."), ours && !mac),
        ])
    }

    /// Where the menu's search looks for files: the folders lumbak has a list of, each with its way out; what is left out; and
    /// Windows' index. Asleep if the menu is Windows'.
    fn start_search(&mut self, (x, y, wide): At, chosen: &Settings, awake: bool) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let add = |out| [(say("Add…", "Añadir…"), awake.then_some(own_icons::Ask::Folder(out)))];
        let (more, less) = (add(false), add(true));
        let now = &chosen.search;
        let one = |path, without: Settings| (files::title(path), path, Control::Button(say("Remove", "Quitar"), awake.then_some(Act::Become(without))), awake);
        let mut rows: Vec<Row> = vec![(
            say("Folders to search", "Carpetas donde buscar"),
            say("Any folder or drive. lumbak finds what is in them by itself.", "Cualquier carpeta o unidad. lumbak encuentra por sí solo lo que hay dentro."),
            Control::Icons(&more),
            awake,
        )];
        rows.extend(now.folders.iter().enumerate().map(|(n, path)| one(&path[..], with(chosen, |s| _ = s.search.folders.remove(n)))));
        rows.push((
            say("Leave out", "No buscar en"),
            say("Those of the system and of programs are never searched.", "En las del sistema y las de los programas nunca se busca."),
            Control::Icons(&less),
            awake,
        ));
        rows.extend(now.leave_out.iter().enumerate().map(|(n, path)| one(&path[..], with(chosen, |s| _ = s.search.leave_out.remove(n)))));
        // (Of the others Windows' index knows nothing.)
        rows.push(switch(chosen, |s| &mut s.search.hidden, say("Hidden files", "Archivos ocultos"),
            say("Also finds those in the folders you add.", "Encuentra también los que hay en las carpetas que añades."), awake && !now.folders.is_empty()));
        rows.push(switch(chosen, |s| &mut s.search.windows, say("Windows' index", "Índice de Windows"),
            say("What Windows already has listed, such as your documents.", "Lo que Windows ya tiene indexado, como tus documentos."), awake));
        let end = self.group("\u{E721}", say("Search", "Búsqueda"), (x, y, wide), &rows)?;
        self.note(say("Type > first to search for text inside the files.", "Escribe > delante para buscar texto dentro de los archivos."), x + self.px(18.0), end, wide)
    }
}
