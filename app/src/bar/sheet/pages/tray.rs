//! The tray's icons and the panel the system's signs open, each as a board ([`board`]) where they are put in order by hand: what is on
//! the bar, what is behind its arrow and what isn't put, Windows' own signs among them; and the panel's tiles.
use super::*;
use crate::acts::signs::{self, Goes};
use crate::bar::Drawn;
use crate::bar::quick::told as tile;
use crate::feeds::writing;
use board::{Form, Put, Thing, Zone};
use lumbak_core::drawer::{self, Group};
use lumbak_core::quick::{Change, Section, Tile};
use lumbak_core::theme;
use lumbak_core::vault::lock::After;

/// The places of the tray's board, and what each is of the tray; and of the panel's, whose first two are its sections as they go.
const TRAY: [Option<Group>; 3] = [Some(Group::Bar), Some(Group::Drawer), None];
const LOOSE: usize = 2;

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

/// The panel's two kinds of tiles, as they go in it: whether each is the wide ones.
fn kinds(chosen: &Settings) -> [bool; 2] {
    let at = |of| chosen.quick_sections.iter().position(|one| *one == of);
    let small = at(Section::Small).is_some_and(|small| at(Section::Wide).is_some_and(|wide| small < wide));
    [!small, small]
}

/// What a tile is known by in the settings.
fn key(of: Tile) -> String {
    Tile::ALL.iter().find(|one| one.0 == of).map_or("", |one| one.1).into()
}

fn face(of: Tile) -> Drawn {
    Drawn::Glyph(tile(of).0.chars().next().unwrap_or(' '))
}

/// What the loop is told for that icon of the tray to be there. `order`: what there would be in a place, with it.
pub(in crate::bar::sheet) fn to_tray(key: &str, to: Put, order: impl Fn(usize, usize) -> Vec<String>, last: bool) -> Said {
    let goes = match to {
        Put::Add => Goes::On,
        Put::Off => Goes::Off,
        Put::At(zone, at) => {
            let after = order(zone, at).into_iter().skip_while(|one| one != key).nth(1);
            TRAY[zone].map_or(Goes::Off, |group| Goes::To(group, after))
        }
    };
    Said::Tray(key.into(), goes, last)
}

/// The settings with that tile of the panel there.
pub(in crate::bar::sheet) fn to_panel(chosen: &Settings, key: &str, to: Put, order: impl Fn(usize, usize) -> Vec<String>) -> Settings {
    let of = |name: &str| Tile::ALL.iter().find(|one| one.1 == name).map(|one| one.0);
    let Some(one) = of(key) else { return chosen.clone() };
    with(chosen, |s| {
        let wide = match to {
            Put::Off => None,
            Put::At(zone, _) => Some(kinds(chosen)[zone.min(1)]),
            Put::Add => Some(Tile::WIDE.contains(&one)),
        };
        // (A section that isn't on the panel comes back with it, and with no more than it.)
        if let Some(wide) = wide
            && let section = if wide { Section::Wide } else { Section::Small }
            && !s.quick_sections.contains(&section)
        {
            if wide { s.quick_wide.clear() } else { s.quick_small.clear() }
            s.quick_sections.insert(if wide { 0 } else { s.quick_sections.iter().position(|one| *one == Section::Foot).unwrap_or(s.quick_sections.len()) }, section);
        }
        let change = match (wide, to) {
            (None, _) => Change::Away(one),
            (Some(wide), Put::At(zone, at)) => Change::Put(one, wide, order(zone, at).iter().filter_map(|name| of(name)).collect()),
            (Some(wide), _) => Change::Add(one, wide),
        };
        change.done(&mut s.quick_wide, &mut s.quick_small);
        s.keys_follow();
    })
}

/// All that can be on the tray, and where it is.
fn on_tray(chosen: &Settings) -> Vec<Thing> {
    let here = signs::here();
    let mut all: Vec<Thing> = Vec::new();
    // (With only one of the system's left it stays on the bar: the panel is opened from it.)
    let opens = |one: &&signs::Here| one.id.starts_with(drawer::SIGN) && one.id != drawer::LANGUAGE && one.group == Group::Bar;
    let one_left = here.iter().filter(opens).count() == 1;
    for one in here {
        // (Two windows of one program may have an icon each, and go together.)
        if all.iter().any(|there| there.key == one.id) { continue }
        let system = one.id.starts_with(drawer::SIGN);
        let stays = system && one_left && one.id != drawer::LANGUAGE && one.group == Group::Bar;
        let goes = [true, !system, !stays].into_iter().zip(0..).filter(|one| one.0).map(|one| one.1).collect();
        let tip = if stays { crate::say("It opens the panel: one of them has to stay.", "Abre el panel: tiene que quedar uno.").into() } else { one.name.clone() };
        all.push(Thing { key: one.id, face: one.icon, name: one.name, tip, zone: one.group as usize, goes, fixed: one.fixed });
    }
    let off = |key: String, face, name: &str, tip: &str, goes| Thing { key, face, name: name.into(), tip: tip.into(), zone: LOOSE, goes, fixed: false };
    if let Some(sign) = writing::waits() {
        let (name, tip) = (crate::say("Language", "Idioma"), crate::say("The keyboard's: ESP, ENG… Click it to change.", "El del teclado: ESP, ENG… Al hacer clic lo cambias."));
        all.push(off(drawer::LANGUAGE.into(), Drawn::Glyph(sign), name, tip, vec![0, LOOSE]));
    }
    for one in Tile::loose(&[Section::Wide], &[], &[]).into_iter().filter(|one| !chosen.look.flat() || !one.is_ours()) {
        let key = signs::id_of(one);
        if !all.iter().any(|there| there.key == key) { all.push(off(key, face(one), tile(one).1, about(one), vec![0, 1, LOOSE])) }
    }
    all
}

/// The panel's tiles, and those that could be.
fn on_panel(chosen: &Settings) -> Vec<Thing> {
    let ours = |one: &Tile| !chosen.look.flat() || !one.is_ours();
    let thing = |one: Tile, zone| Thing { key: key(one), face: face(one), name: tile(one).1.into(), tip: about(one).into(), zone, goes: vec![0, 1, LOOSE], fixed: false };
    let mut all: Vec<Thing> = Vec::new();
    for (zone, wide) in kinds(chosen).into_iter().enumerate() {
        let (section, tiles) = if wide { (Section::Wide, &chosen.quick_wide) } else { (Section::Small, &chosen.quick_small) };
        if chosen.quick_sections.contains(&section) { all.extend(tiles.iter().copied().filter(ours).map(|one| thing(one, zone))) }
    }
    let there: Vec<String> = all.iter().map(|one| one.key.clone()).collect();
    all.extend(Tile::loose(&[Section::Wide], &[], &[]).into_iter().filter(|one| ours(one) && !there.contains(&key(*one))).map(|one| thing(one, LOOSE)));
    all
}

impl Plan<'_> {
    pub(super) fn tray_page(&mut self, (x, y, inner): At, chosen: &Settings) -> Result<f32> {
        let say = crate::say::<&'static str>;
        let (ours, mac) = (!chosen.look.flat(), self.mac);
        let place = |name, about, form| Zone { name, about, form, off: false };
        let rest = || Zone { off: true, ..place(say("Not added", "Sin poner"), say("Click one to add it.", "Haz clic en uno para ponerlo."), Form::Icon) };
        let sorts = say("Drag to sort, click to remove.", "Arrastra para ordenar, clic para quitar.");
        let end = self.board(0, (x, y, inner), ("\u{E823}", say("Icons by the clock", "Iconos junto al reloj")), &[
            place(say("On the bar", "En la barra"), sorts, Form::Icon),
            place(say("Behind the arrow", "Tras la flecha"), say("Seen when you click it.", "Se ven al pulsarla."), Form::Icon),
            rest(),
        ], on_tray(chosen))?;

        let forms = kinds(chosen).map(|wide| if wide { Form::Wide } else { Form::Small });
        let end = self.board(1, (x, end + self.between(), inner), ("\u{E9E9}", say("Status panel", "Panel de estado")), &[
            place(say("Its buttons", "Sus botones"), sorts, forms[0]),
            place("", "", forms[1]),
            rest(),
        ], on_panel(chosen))?;

        let colours = icons::quick_tints(chosen, self.free == Some(Hue::Quick));
        let mut rows = Vec::new();
        // (Windows' own looks are as Windows has them, and macOS' as that system.)
        if ours && !mac {
            rows.push((say("Theme", "Tema"), &theme::named(chosen.quick_theme).name[crate::lang::spanish() as usize][..], Control::Button(say("Choose", "Elegir"), Some(Act::Themes)), true));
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
        let mut card = Plan { row: self.row, mac, free: self.free, ..Plan::new(self.texts, self.scale) };
        let high = card.lines(0.0, 0.0, inner, &rows, false)?;
        // (What there is to say of the passwords' comes out under them all with it.)
        let mut under = Plan { row: self.row, mac, ..Plan::new(self.texts, self.scale) };
        let has = chosen.quick_wide.contains(&Tile::Vault) || chosen.quick_small.contains(&Tile::Vault);
        let rows = if has { Some(under.locks(inner, chosen)?).map(|high| (under, high)) } else { None };
        Ok(self.card_of(x, end + self.px(14.0), inner, (card, high), rows))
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

    /// With no board: what there is in each place is the settings' own.
    fn done(from: &Settings, one: Tile, to: Put) -> Settings {
        let order = |zone: usize, at: usize| {
            let mut all: Vec<String> = on_panel(from).into_iter().filter(|there| there.zone == zone && there.key != key(one)).map(|there| there.key).collect();
            all.insert(at, key(one));
            all
        };
        to_panel(from, &key(one), to, order)
    }

    #[test]
    fn a_tile_is_put_on_the_panel_and_taken_off() {
        let first = Settings::default();
        let has = |s: &Settings, one| s.quick_wide.contains(&one) || s.quick_small.contains(&one);
        for (one, name) in Tile::ALL {
            let on = done(&first, one, Put::Add);
            assert!(has(&on, one) && !has(&done(&on, one, Put::Off), one), "{name}");
        }
        // With no place for them at all, one brings its own back.
        let bare = Settings { quick_sections: vec![Section::Foot], ..first };
        let now = done(&bare, Tile::Calc, Put::Add);
        assert_eq!((now.quick_sections, now.quick_small), (vec![Section::Small, Section::Foot], vec![Tile::Calc]));
    }

    #[test]
    fn a_tile_goes_before_another_and_from_one_kind_to_the_other() {
        let first = Settings::default();
        let now = done(&first, Tile::Sound, Put::At(0, 0));
        assert_eq!(now.quick_wide, [Tile::Sound, Tile::Network, Tile::Bluetooth, Tile::Power]);
        let now = done(&now, Tile::Dark, Put::At(0, 1));
        assert_eq!(now.quick_wide, [Tile::Sound, Tile::Dark, Tile::Network, Tile::Bluetooth, Tile::Power]);
        assert!(!now.quick_small.contains(&Tile::Dark));
        // (The small ones first, if the user has them so.)
        let other = Settings { quick_sections: vec![Section::Small, Section::Wide], ..first };
        assert_eq!(done(&other, Tile::Sound, Put::At(0, 0)).quick_small[0], Tile::Sound);
    }
}
