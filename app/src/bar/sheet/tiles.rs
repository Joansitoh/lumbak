//! The card of the status pill's panel, in the page of the clock and the tray: its sections, and the tiles in them. It is a card as the
//! widgets' are, and its parts move by themselves the same way: one that goes up a place, one that leaves, one added.
use lumbak_core::vault::lock::After;
use super::widgets::Part;
use super::*;
use crate::bar::quick::told as tile;
use lumbak_core::quick::{Change, Section, Tile};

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

fn section(section: Section) -> (&'static str, &'static str) {
    let say = crate::say::<(&'static str, &'static str)>;
    match section {
        Section::Wide => say(("Wide tiles", "Each one says how it is, two per row."), ("Botones anchos", "Cada uno dice cómo está, dos por fila.")),
        Section::Sliders => say(("Sliders", "The volume and the brightness of each screen."), ("Deslizadores", "El volumen y el brillo de cada pantalla.")),
        Section::Small => say(("Small tiles", "Quick switches and shortcuts, four in a row."), ("Botones pequeños", "Interruptores y accesos rápidos, cuatro por fila.")),
        Section::Foot => say(("Bottom row", "Battery, settings, lock and power."), ("Fila de abajo", "Batería, configuración, bloquear y apagar.")),
    }
}

/// What the head of the card says: a glyph, a name, and what it is.
pub(super) fn told() -> (&'static str, &'static str, &'static str) {
    let say = crate::say::<&'static str>;
    ("\u{E9E9}", say("Status panel", "Panel de estado"), say("Choose what the network, sound and battery panel shows.", "Elige qué muestra el panel de red, sonido y batería."))
}

/// A place up and a place down: arrows, not the chevrons that fold a card.
const UP: &str = "\u{E74A}";
const DOWN: &str = "\u{E74B}";
/// Out to the wide tiles, and in to the small ones.
const WIDER: &str = "\u{E740}";
const SMALLER: &str = "\u{E73F}";
/// How far in what is in a section is, under it.
const INSIDE: f32 = 16.0;

/// Of the settings, the list a tile goes in.
fn list(of: &mut Settings, wide: bool) -> &mut Vec<Tile> {
    if wide { &mut of.quick_wide } else { &mut of.quick_small }
}

impl<'a> Plan<'a> {
    /// What is under the head: the sections in their order, and then the tiles of each kind, the user's and those there
    /// are to add.
    pub(super) fn quick_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        // (Windows' own looks are as Windows has them.)
        if !chosen.look.flat() {
            self.theme_parts(parts, w, chosen, self.free)?;
        }
        let shown = &chosen.quick_sections;
        let rest = Section::ALL.iter().map(|(section, _)| section).filter(|section| !shown.contains(section));
        // The foot is said where it is: at the end.
        let mut all: Vec<Section> = shown.iter().chain(rest).copied().filter(|section| *section != Section::Foot).collect();
        all.push(Section::Foot);
        for one in all {
            self.under(parts, section(one).0, |plan| plan.section(one, w, chosen))?;
            // Its tiles are right under it, while it is there: what is in a section is seen with it.
            let wide = match one {
                Section::Wide => true,
                Section::Small => false,
                _ => continue,
            };
            if !shown.contains(&one) {
                continue;
            }
            let (name, mine) = (section(one).0, if wide { &chosen.quick_wide } else { &chosen.quick_small });
            for (n, tile_of) in mine.iter().enumerate() {
                self.under(parts, tile(*tile_of).1, |plan| plan.tile(*tile_of, (wide, n), w, chosen))?;
            }
            // (Each is there to add once, where it was at first.)
            let mut more = Tile::loose(shown, &chosen.quick_wide, &chosen.quick_small);
            // (Windows' own looks have no place for a widget's panel in theirs.)
            more.retain(|one| one.goes_wide(shown) == wide && (!one.is_ours() || !chosen.look.flat()));
            if more.is_empty() {
                continue;
            }
            self.under(parts, format!("{name} more"), |plan| {
                plan.word(Pen::Small, crate::say("Add", "Añadir"), plan.px(18.0 + INSIDE), plan.px(18.0), f32::MAX)?;
                Ok(plan.px(32.0))
            })?;
            for (n, row) in more.chunks(widgets::ACROSS).enumerate() {
                self.under(parts, format!("{name} {n}"), |plan| plan.more(row, wide, w, chosen))?;
            }
        }
        if chosen.quick_wide.contains(&Tile::Vault) || chosen.quick_small.contains(&Tile::Vault) {
            let say = crate::say::<&'static str>;
            let words = After::ALL.map(|after| {
                let name = match after {
                    After::Minutes5 => "5 min",
                    After::Minutes15 => "15 min",
                    After::Hour => "1 h",
                    After::Hours4 => "4 h",
                    After::Windows => say("With Windows", "Con Windows"),
                };
                (name, Some(Settings { vault_lock: after, ..chosen.clone() }), after == chosen.vault_lock)
            });
            let row = (say("Lock the passwords", "Cerrar las contraseñas"), say("After this long unused. If Windows locks, always.", "Tras ese tiempo sin usarlas. Si se bloquea Windows, siempre."), Control::Words(&words), true);
            self.under(parts, "vault lock", |plan| plan.lines(0.0, 0.0, w, &[row], true))?;
        }
        self.under(parts, "end", |plan| Ok(plan.px(10.0)))
    }

    /// A section: whether it is there, and a place up or down.
    fn section(&mut self, one: Section, w: f32, chosen: &Settings) -> Result<f32> {
        let (high, pad) = (self.px(ROW), self.px(18.0));
        let ((name, about), mid) = (section(one), high / 2.0);
        let shown = chosen.quick_sections.contains(&one);
        self.rule(w);
        let mut to = chosen.clone();
        if shown { to.quick_sections.retain(|s| *s != one) } else { to.quick_sections.push(one) }
        let left = self.switch(shown, Some(Act::Become(to)), w - pad, mid, true)?;
        let first = chosen.quick_sections.iter().find(|s| **s != Section::Foot) == Some(&one);
        let mut to = chosen.clone();
        // (Whatever place the foot has among them, it says nothing.)
        let foot_last = |all: &mut Vec<Section>| lumbak_core::order::few(all, |s| *s == Section::Foot);
        foot_last(&mut to.quick_sections);
        settings::up(&mut to.quick_sections, one);
        let up = (shown && !first && one != Section::Foot).then_some(Act::Become(to));
        // (Down is the next one up.)
        let mut to = chosen.clone();
        foot_last(&mut to.quick_sections);
        let next = to.quick_sections.iter().skip_while(|s| **s != one).nth(1).copied().filter(|s| *s != Section::Foot && one != Section::Foot);
        let down = next.filter(|_| shown).map(|next| {
            settings::up(&mut to.quick_sections, next);
            Act::Become(to)
        });
        let left = self.tool(DOWN, down, left - self.px(10.0), mid)?;
        let left = self.tool(UP, up, left, mid)?;
        self.told(name, about, pad, mid, left)
    }

    /// One of the user's tiles, the `n`th of the wide ones or of the small: away with it, a place up or down, and to the other section.
    fn tile(&mut self, one: Tile, (wide, n): (bool, usize), w: f32, chosen: &Settings) -> Result<f32> {
        let (high, pad) = (self.px(ROW), self.px(18.0 + INSIDE));
        let ((sign, name), mid) = (tile(one), high / 2.0);
        self.fill(Shape { x: pad, y: 0.0, w: w - pad - self.px(18.0), h: 1.0, r: 0.0 }, Color { A: 14, ..WHITE });
        let with = |change: &dyn Fn(&mut Vec<Tile>)| {
            let mut to = chosen.clone();
            change(list(&mut to, wide));
            to.keys_follow();
            Act::Become(to)
        };
        let left = self.tool("\u{E711}", Some(with(&|all| all.retain(|t| *t != one))), w - self.px(12.0), mid)?;
        let below = (if wide { &chosen.quick_wide } else { &chosen.quick_small }).get(n + 1).copied();
        let left = self.tool(DOWN, below.map(|below| with(&|all| settings::up(all, below))), left, mid)?;
        let left = self.tool(UP, (n > 0).then(|| with(&|all| settings::up(all, one))), left, mid)?;
        let mut to = chosen.clone();
        Change::Add(one, !wide).done(&mut to.quick_wide, &mut to.quick_small);
        let both = [Section::Wide, Section::Small].iter().all(|section| chosen.quick_sections.contains(section));
        let left = self.tool(if wide { SMALLER } else { WIDER }, both.then_some(Act::Become(to)), left, mid)?;
        self.word(Pen::Glyph, sign, pad, mid, f32::MAX)?;
        self.told(name, about(one), pad + self.px(34.0), mid, left)
    }

    /// A row's name and what it is about, from `x` to `right`. How high the row is.
    fn told(&mut self, name: &str, about: &str, x: f32, mid: f32, right: f32) -> Result<f32> {
        let room = right - self.px(14.0) - x;
        self.name(name, about, 0.0, self.px(ROW));
        self.word(Pen::Face, name, x, mid - self.px(9.0), room)?;
        self.word(Pen::Dim, about, x, mid + self.px(10.0), room)?;
        Ok(self.px(ROW))
    }

    /// Some of the tiles there are to add, side by side: a click, and it goes after the user's.
    fn more(&mut self, row: &[Tile], wide: bool, w: f32, chosen: &Settings) -> Result<f32> {
        for (n, one) in row.iter().enumerate() {
            // (Under its section, as far in as its tiles.)
            let (in_by, at, (sign, name)) = (self.px(INSIDE), self.beside(n, w), tile(*one));
            let at = Shape { x: at.x + in_by * (1.0 - n as f32 / widgets::ACROSS as f32), w: at.w - in_by / widgets::ACROSS as f32, ..at };
            self.fill(at, RAISED);
            self.name(name, about(*one), 0.0, at.h);
            self.word(Pen::Glyph, sign, at.x + self.px(12.0), at.h / 2.0, f32::MAX)?;
            let start = at.x + self.px(40.0);
            self.word(Pen::Face, name, start, at.h / 2.0, at.x + at.w - self.px(8.0) - start)?;
            let mut to = chosen.clone();
            Change::Add(*one, wide).done(&mut to.quick_wide, &mut to.quick_small);
            self.spots.push((at, Act::Become(to)));
        }
        Ok(self.px(widgets::TILE + widgets::GAP))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The card's parts for those settings: their names and what can be clicked, in their order. Every word fits.
    fn card(chosen: &Settings) -> Result<Vec<(String, Vec<Settings>)>> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = widgets::letters(&painter);
        let w = SIZE.0 - SIDE - 2.0 * EDGE;
        let mut parts = Vec::new();
        Plan::new(&texts, 1.0).quick_parts(&mut parts, w, chosen)?;
        let mut end = 0.0;
        let mut told = Vec::new();
        for part in parts {
            assert_eq!(part.y, end, "{}", part.key);
            end += part.h;
            for (pen, what, x, _, room) in &part.plan.words {
                let wide = part.plan.wide(*pen, what)?;
                assert!(wide <= *room && x + wide <= w, "{}: {what}", part.key);
            }
            told.push((part.key, part.plan.spots.into_iter().filter_map(|(_, act)| if let Act::Become(to) = act { Some(to) } else { None }).collect()));
        }
        assert!(told.iter().enumerate().all(|(n, one)| told[..n].iter().all(|other| other.0 != one.0)), "each part has a name of its own");
        Ok(told)
    }

    #[test]
    fn every_tile_is_the_users_or_can_be_added_and_all_fits() -> Result<()> {
        for language in [Language::En, Language::Es] {
            crate::lang::choose(language);
            let first = Settings::default();
            let none = Settings { quick_wide: Vec::new(), quick_small: Vec::new(), ..first.clone() };
            for chosen in [Settings { look: lumbak_core::settings::Look::Windows10, ..none.clone() }, first.clone(), none] {
                let clicks: Vec<Settings> = card(&chosen)?.into_iter().flat_map(|part| part.1).collect();
                for (one, name) in Tile::ALL {
                    if one.is_ours() && chosen.look.flat() {
                        continue;
                    }
                    let has = |s: &Settings| s.quick_wide.contains(&one) || s.quick_small.contains(&one);
                    assert_eq!(clicks.iter().filter(|to| has(to) != has(&chosen)).count(), 1, "{name}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_section_goes_up_and_the_foot_stays_last() -> Result<()> {
        crate::lang::choose(Language::En);
        use Section::*;
        let clicks = |chosen: &Settings, name: &str| Ok::<_, windows::core::Error>(card(chosen)?.into_iter().find(|part| part.0 == name).map(|part| part.1.into_iter().map(|to| to.quick_sections).collect::<Vec<_>>()).unwrap_or_default());
        let first = Settings::default();
        assert_eq!(clicks(&first, "Wide tiles")?, [vec![Sliders, Small, Foot], vec![Sliders, Wide, Small, Foot]]);
        assert_eq!(clicks(&first, "Small tiles")?, [vec![Wide, Sliders, Foot], vec![Wide, Small, Sliders, Foot]]);
        assert_eq!(clicks(&first, "Bottom row")?, [vec![Wide, Sliders, Small]]);
        // One that isn't there comes at the end, and has no place to go up from.
        let less = Settings { quick_sections: vec![Foot, Small], ..first };
        assert_eq!(clicks(&less, "Wide tiles")?, [vec![Foot, Small, Wide]]);
        assert_eq!(clicks(&less, "Small tiles")?, [vec![Foot]]);
        Ok(())
    }

    #[test]
    fn a_tile_goes_up_one_place_or_away() -> Result<()> {
        crate::lang::choose(Language::En);
        let chosen = Settings { quick_small: vec![Tile::Dark, Tile::Night], ..Settings::default() };
        let of = |name: &str| Ok::<_, windows::core::Error>(card(&chosen)?.into_iter().find(|part| part.0 == name).map(|part| part.1.into_iter().map(|to| to.quick_small).collect::<Vec<_>>()).unwrap_or_default());
        // (And the last one, to the wide tiles.)
        assert_eq!(of("Night light")?, [vec![Tile::Dark], vec![Tile::Night, Tile::Dark], vec![Tile::Dark]]);
        assert_eq!(of("Dark")?, [vec![Tile::Night], vec![Tile::Night, Tile::Dark], vec![Tile::Night]]);
        Ok(())
    }

    #[test]
    fn a_tile_goes_from_one_section_to_the_other_if_both_show() -> Result<()> {
        crate::lang::choose(Language::En);
        let last = |chosen: &Settings, name: &str| Ok::<_, windows::core::Error>(card(chosen)?.into_iter().find(|part| part.0 == name).and_then(|mut part| part.1.pop()).map(|to| (to.quick_wide, to.quick_small)));
        let chosen = Settings { quick_wide: vec![Tile::Sound], quick_small: vec![Tile::Dark, Tile::Night], ..Settings::default() };
        assert_eq!(last(&chosen, "Dark")?, Some((vec![Tile::Sound, Tile::Dark], vec![Tile::Night])));
        assert_eq!(last(&chosen, "Sound")?, Some((vec![], vec![Tile::Dark, Tile::Night, Tile::Sound])));
        // With only one of them there is nowhere to go; and what is in the other can be added to it.
        let alone = Settings { quick_sections: vec![Section::Small, Section::Foot], ..chosen };
        assert_eq!(last(&alone, "Dark")?, Some((vec![Tile::Sound], vec![Tile::Night, Tile::Dark])));
        assert!(card(&alone)?.iter().flat_map(|part| &part.1).any(|to| to.quick_wide.is_empty() && to.quick_small.ends_with(&[Tile::Sound])));
        Ok(())
    }
}
