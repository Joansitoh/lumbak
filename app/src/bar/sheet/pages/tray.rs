//! The tray's icons and the panel the system's signs open: what is on it, and the way to both on the bar itself, where things are put in
//! order by hand.
use super::*;
use crate::bar::quick::told as tile;
use lumbak_core::quick::{Change, Section, Tile};
use lumbak_core::theme;
use lumbak_core::vault::lock::After;

/// Which PCs have that tile, of one that not all do; or what a press on it does.
fn about(tile: Tile) -> &'static str {
    let say = crate::say::<&'static str>;
    match tile {
        Tile::Network => say("Turns Wi-Fi on and off, and lists the networks.", "Enciende y apaga el Wi-Fi y muestra las redes."),
        Tile::Bluetooth => say("Turns Bluetooth on and off, and lists your devices.", "Enciende y apaga el Bluetooth y muestra tus dispositivos."),
        Tile::Sound => say("Choose where sound plays: speakers, headphones…", "Elige por dónde suena: altavoces, auriculares…"),
        Tile::Power => say("Choose between saving power and full speed.", "Elige entre ahorrar energía o máximo rendimiento."),
        Tile::Quiet => say("Silences notifications.", "Silencia las notificaciones."),
        Tile::Dark => say("Switches between the light and the dark theme.", "Cambia entre el tema claro y el oscuro."),
        Tile::Awake => say("Keeps the PC and the screen from sleeping.", "Evita que el PC y la pantalla se suspendan."),
        Tile::Picker => say("Copies the color of any point of the screen.", "Copia el color de cualquier punto de la pantalla."),
        Tile::Snip => say("Takes a picture of the part of the screen you choose.", "Captura la parte de la pantalla que elijas."),
        Tile::Cast | Tile::Project => say("Opens Windows' own panel.", "Abre el panel de Windows."),
        Tile::Saver => say("Opens its Windows settings. Only with a battery.", "Abre su configuración de Windows. Solo con batería."),
        Tile::Airplane => say("Opens its Windows settings. Only with Wi-Fi or Bluetooth.", "Abre su configuración de Windows. Solo con Wi-Fi o Bluetooth."),
        Tile::Hotspot => say("Opens its Windows settings. Only with Wi-Fi.", "Abre su configuración de Windows. Solo con Wi-Fi."),
        Tile::Night | Tile::Access | Tile::Captions | Tile::Sharing => say("Opens its Windows settings.", "Abre su configuración de Windows."),
        Tile::Settings => say("Opens Windows' settings.", "Abre la configuración de Windows."),
        Tile::Load => say("How busy the PC is, also without its widget.", "Lo ocupado que está el PC, también sin su widget."),
        Tile::Ai => say("What you have used, also without its widget.", "Lo que has gastado, también sin su widget."),
        Tile::Devices => say("Their batteries, also without the widget.", "Sus baterías, también sin su widget."),
        Tile::Theme | Tile::Keys => "",
        Tile::Mail => say("Your last messages and how many are unread.", "Tus últimos mensajes y cuántos hay sin leer."),
        Tile::Vault => say("Finds and copies the passwords of your Bitwarden.", "Busca y copia las contraseñas de tu Bitwarden."),
        Tile::Calc => say("A calculator in the panel, by mouse or keyboard.", "Una calculadora en el panel, con ratón o teclado."),
        Tile::Notes => say("Your notes in the panel, with checklists and reminders.", "Tus notas en el panel, con listas y recordatorios."),
        Tile::Agenda => say("What you have each day, with reminders.", "Lo que tienes cada día, con recordatorios."),
    }
}

/// The settings with the sliders in that place among the tiles, or without them.
fn sliders(chosen: &Settings, at: Option<usize>) -> Settings {
    with(chosen, |s| {
        s.quick_sections.retain(|one| *one != Section::Sliders);
        if let Some(at) = at { s.quick_sections.insert(at, Section::Sliders) }
    })
}

/// With that tile on the panel, last of its kind; or without it.
fn turned(chosen: &Settings, one: Tile, on: bool) -> Settings {
    with(chosen, |s| {
        // (With neither section of them there, a tile brings both back.)
        if on && !s.quick_sections.iter().any(|of| matches!(of, Section::Wide | Section::Small)) {
            s.quick_sections.splice(..0, [Section::Wide, Section::Small]);
        }
        let change = if on { Change::Add(one, one.goes_wide(&s.quick_sections)) } else { Change::Away(one) };
        change.done(&mut s.quick_wide, &mut s.quick_small);
        s.keys_follow();
    })
}

impl Plan<'_> {
    pub(super) fn tray_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (ours, mac) = (!chosen.look.flat(), self.mac);
        let end = self.group("\u{E70E}", say("Icons by the clock", "Iconos junto al reloj"), (x, y, inner), &[
            switch(chosen, |s| &mut s.language_sign, say("Keyboard language", "Idioma del teclado"),
                say("ESP, ENG… Click it to change. Only with two or more.", "ESP, ENG… Al hacer clic lo cambias. Solo si tienes dos o más."), true),
            (say("Hidden icons", "Iconos ocultos"), say("Which are kept behind the arrow, and which you never see.", "Cuáles se guardan tras la flecha y cuáles no ves nunca."),
                Control::Button(say("Choose", "Elegir"), Some(Act::Stow)), !mac),
            (say("Order", "Orden"), say("Drag them along the bar, also the network, the volume and the battery.", "Arrástralos por la barra, también la red, el volumen y la batería."),
                Control::Said(""), ours && !mac),
        ])?;

        let top = self.part_about("\u{E9E9}", say("Status panel", "Panel de estado"), say("It opens from the network, the volume and the battery.", "Se abre desde la red, el volumen y la batería."), x, end + self.between())?;
        let colours = icons::quick_tints(chosen, self.free == Some(Hue::Quick));
        let mut rows = vec![(
            say("Arrange its buttons", "Ordenar sus botones"),
            say("In the panel: drag them, make them wide or small, give them keys.", "En el panel: arrástralos, hazlos anchos o pequeños, dales un atajo."),
            Control::Button(say("Open", "Abrir"), Some(Act::Arrange)),
            ours,
        )];
        // (Windows' own looks are as Windows has them, and macOS' as that system.)
        if ours && !mac {
            rows.push((say("Theme", "Tema"), &theme::named(chosen.quick_theme).name[crate::lang::spanish() as usize], Control::Button(say("Choose", "Elegir"), Some(Act::Themes)), true));
            rows.push((say("Color", "Color"), say("The first is the theme's own.", "El primero es el del propio tema."), Control::Swatches(&colours), true));
        }
        let among = || chosen.quick_sections.iter().filter(|one| **one != Section::Foot);
        let (is, rest) = (among().position(|one| *one == Section::Sliders), among().filter(|one| **one != Section::Sliders).count());
        // (Their place is counted with the foot out of it, which may be anywhere in the list.)
        let apart = with(chosen, |s| lumbak_core::order::few(&mut s.quick_sections, |one| *one == Section::Foot));
        let mut places = vec![(say("Above", "Arriba"), Some(0))];
        if rest > 1 { places.push((say("In the middle", "En medio"), Some(1))) }
        if rest > 0 { places.push((say("Below", "Abajo"), Some(rest))) }
        places.push((say("Hidden", "Ocultos"), None));
        let places: Vec<_> = places.into_iter().map(|(name, at)| (name, sliders(&apart, at), is == at)).collect();
        rows.push((say("Volume and brightness", "Volumen y brillo"), say("Their sliders, among the buttons.", "Sus deslizadores, entre los botones."), Control::Words(&places), true));
        let foot = chosen.quick_sections.contains(&Section::Foot);
        let to = with(chosen, |s| if foot { s.quick_sections.retain(|one| *one != Section::Foot) } else { s.quick_sections.push(Section::Foot) });
        rows.push((say("Bottom row", "Fila de abajo"), say("Battery, settings, lock and power.", "Batería, configuración, bloquear y apagar."), Control::Switch(foot, Some(to)), true));
        let end = self.rows_apart((x, top, inner), &rows)?;

        let top = self.part_about("\u{E8A9}", say("Buttons of the panel", "Botones del panel"), say("Click one to add it or take it off.", "Pulsa uno para ponerlo o quitarlo."), x, end + self.between())?;
        let mut card = Plan { row: self.row, mac, ..Plan::new(self.texts, self.scale) };
        let high = card.buttons(inner, chosen)?;
        // (What there is to say of the passwords' comes out under them all with it.)
        let mut under = Plan { row: self.row, mac, ..Plan::new(self.texts, self.scale) };
        let has = chosen.quick_wide.contains(&Tile::Vault) || chosen.quick_small.contains(&Tile::Vault);
        let rows = if has { Some(under.locks(inner, chosen)?).map(|high| (under, high)) } else { None };
        Ok(self.card_of(x, top, inner, (card, high), rows))
    }

    /// After how long the passwords lock.
    fn locks(&mut self, w: f32, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let all = After::ALL.map(|after| {
            let name = match after {
                After::Minutes5 => "5 min",
                After::Minutes15 => "15 min",
                After::Hour => "1 h",
                After::Hours4 => "4 h",
                After::Windows => say("With Windows", "Con Windows"),
            };
            (name, with(chosen, |s| s.vault_lock = after), after == chosen.vault_lock)
        });
        self.lines(0.0, 0.0, w, &[(say("Lock the passwords", "Cerrar las contraseñas"), say("After this long unused. If Windows locks, always.", "Tras ese tiempo sin usarlas. Si se bloquea Windows, siempre."), Control::Words(&all), true)], true)
    }

    /// As [`Plan::part`], and beside the name what it is.
    fn part_about(&mut self, sign: &str, name: &str, about: &str, x: f32, top: f32) -> Result<f32> {
        let start = x + self.px(44.0) + self.wide(Pen::Face, name)?;
        self.word(Pen::Dim, about, start, top + self.px(11.0), f32::MAX)?;
        self.part(sign, name, x, top)
    }

    /// All the tiles there are, those on the panel lit, each where it always is. How high they are.
    fn buttons(&mut self, w: f32, chosen: &Settings) -> Result<f32> {
        let (flat, side, pad) = (chosen.look.flat(), self.px(widgets::TILE + widgets::GAP), self.px(18.0));
        let shown = |section, all: &[Tile], one| chosen.quick_sections.contains(&section) && all.contains(&one);
        // (Windows' own looks have no place for a widget's panel in theirs.)
        let all = Tile::loose(&[Section::Wide], &[], &[]).into_iter().filter(|one| !flat || !one.is_ours());
        let mut rows = 0;
        for (n, one) in all.enumerate() {
            rows = n / widgets::ACROSS + 1;
            let (sign, name) = tile(one);
            let on = shown(Section::Wide, &chosen.quick_wide, one) || shown(Section::Small, &chosen.quick_small, one);
            let at = self.beside(n % widgets::ACROSS, w);
            let at = Shape { y: pad + side * (rows - 1) as f32, ..at };
            let mid = at.y + at.h / 2.0;
            self.fill(at, if on { Color { A: 40, ..WHITE } } else { RAISED });
            self.name(name, about(one), at.y, at.y + at.h);
            self.word(Pen::Glyph, sign, at.x + self.px(12.0), mid, f32::MAX)?;
            let (start, end) = (at.x + self.px(40.0), at.x + at.w - self.px(32.0));
            self.word(if on { Pen::Face } else { Pen::Dim }, name, start, mid, end - start)?;
            self.word(Pen::Glyph, if on { "\u{E73E}" } else { "\u{E710}" }, end + self.px(6.0), mid, f32::MAX)?;
            self.tips.push((at, about(one).to_string()));
            self.spots.push((at, Act::Become(turned(chosen, one, !on))));
        }
        Ok(2.0 * pad + side * rows as f32 - self.px(widgets::GAP))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sliders_go_among_the_tiles_and_the_foot_is_let_be() {
        use Section::*;
        let first = Settings { quick_sections: vec![Wide, Sliders, Small, Foot], ..Settings::default() };
        let at = |at| sliders(&first, at).quick_sections;
        assert_eq!([at(Some(0)), at(Some(1)), at(Some(2)), at(None)], [vec![Sliders, Wide, Small, Foot], vec![Wide, Sliders, Small, Foot], vec![Wide, Small, Sliders, Foot], vec![Wide, Small, Foot]]);
    }

    #[test]
    fn a_button_is_put_on_the_panel_and_taken_off() {
        let first = Settings::default();
        let has = |s: &Settings, one| s.quick_wide.contains(&one) || s.quick_small.contains(&one);
        for (one, name) in Tile::ALL {
            let on = turned(&first, one, true);
            assert!(has(&on, one) && !has(&turned(&on, one, false), one), "{name}");
        }
        // With no buttons on it at all, one brings back the place for them.
        let bare = Settings { quick_sections: vec![Section::Foot], ..first };
        assert_eq!(turned(&bare, Tile::Calc, true).quick_sections, [Section::Wide, Section::Small, Section::Foot]);
    }
}
