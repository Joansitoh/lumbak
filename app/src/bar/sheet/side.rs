//! The pages' names down the window's left side, in their groups.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Tab {
    Style,
    /// Its colours.
    Look,
    /// The bar itself: where it is, when it shows, its apps, the music.
    Content,
    Notices,
    /// The clock, and the tray with its panel.
    Clock,
    /// Its icons: all of them, or one app's.
    Icons,
    /// What the user adds to it.
    Widgets,
    /// The AIs the user has connected, for whoever uses them.
    Accounts,
    Lumbi,
    Start,
    Switcher,
    System,
    Performance,
    /// What the search found: it has no name down the side.
    Found,
}

/// A page's name down the side.
pub(super) struct Entry {
    pub(super) tab: Tab,
    /// The group it starts, if it starts one (with no name, only some air).
    pub(super) group: Option<&'static str>,
    pub(super) sign: &'static str,
    pub(super) name: &'static str,
    pub(super) about: &'static str,
}

pub(super) fn entries() -> [Entry; Sheet::PAGES] {
    let say = crate::say::<&'static str>;
    let entry = |tab, group, sign, name, about| Entry { tab, group, sign, name, about };
    [
        entry(Tab::Style, Some(say("Personalization", "Personalización")), "\u{E771}", say("Style", "Estilo"), say("The look of it all, its corners and its font.", "El aspecto de todo, sus esquinas y su fuente.")),
        entry(Tab::Look, None, "\u{E790}", say("Colors and background", "Colores y fondo"), say("The accent, and the glass of the bar, its panels and menus.", "El acento, y el cristal de la barra, sus paneles y sus menús.")),
        entry(Tab::Icons, None, "\u{E8B9}", say("Icons", "Iconos"), say("Ready-made packs, their color and design, and each app's own.", "Paquetes listos, su color y diseño, y el de cada app.")),
        entry(Tab::Content, Some(say("Taskbar", "Barra de tareas")), "\u{E90E}", say("Bar and apps", "Barra y apps"), say("Where it is, when it shows and what is on it.", "Dónde está, cuándo se ve y qué lleva.")),
        entry(Tab::Notices, None, "\u{EA8F}", say("Notifications", "Notificaciones"), say("How new ones come, and where they stay.", "Cómo llegan las nuevas y dónde se quedan.")),
        entry(Tab::Clock, None, "\u{E823}", say("Clock and tray", "Reloj y bandeja"), say("The time, the calendar and the status panel.", "La hora, el calendario y el panel de estado.")),
        entry(Tab::Widgets, None, "\u{E74C}", say("Widgets", "Widgets"), say("Extra information on the bar.", "Información extra en la barra.")),
        entry(Tab::Start, Some(say("Menus", "Menús")), "\u{E80A}", say("Start menu", "Menú Inicio"), say("Choose the Start menu and what it shows.", "Elige el menú Inicio y qué muestra.")),
        entry(Tab::Switcher, None, "\u{E765}", say("Keyboard shortcuts", "Atajos de teclado"), say("What Alt + Tab, Win + Tab and Win + C open.", "Qué abren Alt + Tab, Win + Tab y Win + C.")),
        entry(Tab::Accounts, Some(say("Artificial intelligence", "Inteligencia artificial")), "\u{E99A}", say("AI accounts", "Cuentas de IA"), say("Connect them once: the widget, the quick settings and Lumbi use them.", "Conéctalas una vez: las usan el widget, los ajustes rápidos y Lumbi.")),
        entry(Tab::Lumbi, None, "", "Lumbi", say("An early version: it can get things wrong, above all by voice.", "Una versión muy temprana: puede equivocarse, sobre todo por voz.")),
        entry(Tab::System, Some(""), "\u{E713}", say("System", "Sistema"), say("Updates, startup and language.", "Actualizaciones, inicio e idioma.")),
        entry(Tab::Performance, None, "\u{EC4A}", say("Performance", "Rendimiento"), say("How much memory and processor lumbak uses.", "Cuánta memoria y procesador usa lumbak.")),
    ]
}

/// What page `tab` is called. (After the last there are the search's results.)
pub(super) fn entry(tab: usize) -> Entry {
    entries().into_iter().nth(tab).unwrap_or_else(|| Entry {
        tab: Tab::Found,
        group: None,
        sign: "",
        name: crate::say("Results", "Resultados"),
        about: crate::say("Enter opens the first one, Esc goes back.", "Intro abre el primero, Esc vuelve atrás."),
    })
}

/// Where the name of entry `n` is, down the side. Its group's name, if it starts one, is over it.
pub(super) fn item(n: usize, scale: f32, mac: bool) -> Shape {
    let px = |v: f32| (v * scale).round();
    if mac {
        return macos::item(n, scale);
    }
    let before = entries().iter().take(n + 1).filter_map(|e| e.group).map(|name| if name.is_empty() { px(14.0) } else { px(28.0) }).sum::<f32>();
    Shape { x: px(12.0), y: px(58.0) + n as f32 * px(32.0) + before, w: px(SIDE - 24.0), h: px(30.0), r: px(9.0) }
}

/// The line beside the name of the page chosen.
pub(super) fn line(n: usize, scale: f32, mac: bool) -> Shape {
    let (at, px) = (item(n, scale, mac), |v: f32| (v * scale).round());
    Shape { x: at.x, y: at.y + at.h / 2.0 - px(8.0), w: px(3.0), h: px(16.0), r: px(1.5) }
}

/// The dot that says a new version waits, beside the name of the page that has it.
pub(super) fn sign_of_new(scale: f32, mac: bool) -> Shape {
    let (at, side) = (item(Sheet::SYSTEM, scale, mac), (8.0 * scale).round());
    Shape { x: at.x + at.w - (12.0 * scale).round() - side, y: at.y + ((at.h - side) / 2.0).round(), w: side, h: side, r: side / 2.0 }
}

/// The search's sign and the pages' names in their groups, on the window's side.
pub(super) fn names(painter: &Painter, texts: &[Text; 7], (scale, mac): (f32, bool), side: &Surface) -> Result<Surface> {
    let px = |v: f32| (v * scale).round();
    let mut down = Plan::new(texts, scale);
    let at = seek::place(scale, mac);
    down.word(Pen::Glyph, "\u{E721}", at.x + px(if mac { 8.0 } else { 12.0 }), at.y + at.h / 2.0, f32::MAX)?;
    for (n, entry) in entries().iter().enumerate() {
        let at = item(n, scale, mac);
        let mid = at.y + at.h / 2.0;
        if mac {
            down.word(Pen::Face, entry.name, at.x + px(36.0), mid, at.w - px(40.0))?;
            continue;
        }
        if let Some(group) = entry.group {
            down.word(Pen::Small, group, px(26.0), at.y - px(11.0), f32::MAX)?;
        }
        // (Lumbi's sign is its own head, a bit wider than a glyph for as much of it to be seen.)
        if entry.tab == Tab::Lumbi { down.logos.push((Emblem::Lumbi, (at.x + px(13.0), mid - px(9.0)), px(18.0), 1.0)); }
        down.word(Pen::Glyph, entry.sign, at.x + px(14.0), mid, f32::MAX)?;
        down.word(Pen::Face, entry.name, at.x + px(44.0), mid, at.w - px(48.0))?;
    }
    let names = Surface::new(painter, side.size().0, side.size().1)?;
    let small = Text::glyphs(painter, px(12.0), WHITE)?;
    names.paint(|dc| {
        if mac {
            entries().iter().enumerate().try_for_each(|(n, entry)| macos::badge(dc, &small, entry, macos::badge_at(item(n, scale, mac), scale)))?;
        }
        down.paint_words(dc)?;
        entries().iter().enumerate().filter(|(_, entry)| entry.tab == Tab::Lumbi).try_for_each(|(n, entry)| {
            let at = item(n, scale, mac);
            super::widget::lumbi::alpha(dc, &texts[Pen::Small as usize], (at.x + px(if mac { 36.0 } else { 44.0 }) + down.wide(Pen::Face, entry.name)?, at.y + at.h / 2.0), scale)
        })
    })?;
    side.visual().Children()?.InsertAtTop(names.visual())?;
    Ok(names)
}
