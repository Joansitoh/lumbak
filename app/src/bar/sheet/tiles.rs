//! The card of the status pill's panel, in the Content page: its sections, and the tiles in them. It is a card as the
//! widgets' are, and its parts move by themselves the same way: one that goes up a place, one that leaves, one added.
use super::widgets::Part;
use super::*;
use crate::bar::quick::told as tile;
use lumbak_core::quick::{Section, Tile};

/// Which PCs have that tile, of one that not all do; or what a press on it does.
fn about(tile: Tile) -> &'static str {
    let say = crate::say::<&'static str>;
    match tile {
        Tile::Network => say("On and off, where there is Wi-Fi. Its list has the networks.", "Enciende y apaga, donde haya Wi-Fi. Su lista lleva a las redes."),
        Tile::Bluetooth => say("On and off, and what is connected. Only where there is one.", "Enciende y apaga, y lo conectado. Solo donde lo haya."),
        Tile::Sound => say("Where the sound goes, to choose another.", "Por dónde suena, para elegir otra salida."),
        Tile::Power => say("How hard the PC works, to choose another mode.", "Cuánto se esfuerza el PC, para elegir otro modo."),
        Tile::Quiet => say("Switches Windows' do not disturb.", "Activa el no molestar de Windows."),
        Tile::Dark => say("Switches apps and Windows between light and dark.", "Pasa las apps y Windows de claro a oscuro."),
        Tile::Awake => say("Neither the screen nor the PC sleeps while it is on.", "Ni la pantalla ni el PC se suspenden mientras está activo."),
        Tile::Picker => say("A click on the screen copies the colour under it.", "Un clic en la pantalla copia el color que hay debajo."),
        Tile::Snip => say("Opens Windows' screen snip.", "Abre el recorte de pantalla de Windows."),
        Tile::Cast | Tile::Project => say("Opens Windows' own panel.", "Abre el panel de Windows."),
        Tile::Saver => say("Opens Windows' page. Only with a battery.", "Abre la página de Windows. Solo con batería."),
        Tile::Airplane => say("Opens Windows' page. Only with Wi-Fi or Bluetooth.", "Abre la página de Windows. Solo con Wi-Fi o Bluetooth."),
        Tile::Hotspot => say("Opens Windows' page. Only with Wi-Fi.", "Abre la página de Windows. Solo con Wi-Fi."),
        Tile::Night | Tile::Access | Tile::Captions | Tile::Sharing => say("Opens Windows' page.", "Abre la página de Windows."),
        Tile::Settings => say("Opens Windows' settings.", "Abre la configuración de Windows."),
    }
}

fn section(section: Section) -> (&'static str, &'static str) {
    let say = crate::say::<(&'static str, &'static str)>;
    match section {
        Section::Wide => say(("Wide tiles", "Sound, network, Bluetooth and power: two in a row, each with how it is."), ("Botones anchos", "Sonido, red, Bluetooth y energía: dos por fila, con su estado.")),
        Section::Sliders => say(("Sliders", "The volume, and how bright each screen is."), ("Deslizadores", "El volumen y el brillo de cada pantalla.")),
        Section::Small => say(("Small tiles", "Quick switches and shortcuts, four in a row."), ("Botones pequeños", "Interruptores y accesos rápidos, cuatro por fila.")),
        Section::Foot => say(("Foot", "The battery, the settings, locking and leaving. Always the last."), ("Pie", "La batería, la configuración, bloquear y apagar. Siempre al final.")),
    }
}

/// What the head of the card says: a glyph, a name, and what it is.
pub(super) fn told() -> (&'static str, &'static str, &'static str) {
    let say = crate::say::<&'static str>;
    ("\u{E9E9}", say("Status panel", "Panel de estado"), say("What the panel of network, sound and battery has, and in what order.", "Qué lleva el panel de red, sonido y batería, y en qué orden."))
}

/// A place up and a place down: arrows, not the chevrons that fold a card.
const UP: &str = "\u{E74A}";
const DOWN: &str = "\u{E74B}";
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
                self.under(parts, tile(*tile_of).1, |plan| plan.tile(*tile_of, n, w, chosen))?;
            }
            let more: Vec<Tile> = Tile::ALL.iter().map(|(one, _)| *one).filter(|one| one.is_wide() == wide && !mine.contains(one)).collect();
            if more.is_empty() {
                continue;
            }
            self.under(parts, format!("{name} more"), |plan| {
                plan.word(Pen::Small, crate::say("Add", "Añadir"), plan.px(18.0 + INSIDE), plan.px(18.0), f32::MAX)?;
                Ok(plan.px(32.0))
            })?;
            for (n, row) in more.chunks(widgets::ACROSS).enumerate() {
                self.under(parts, format!("{name} {n}"), |plan| plan.more(row, w, chosen))?;
            }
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
        to.quick_sections.sort_by_key(|s| *s == Section::Foot);
        settings::up(&mut to.quick_sections, one);
        let up = (shown && !first && one != Section::Foot).then_some(Act::Become(to));
        // (Down is the next one up.)
        let mut to = chosen.clone();
        to.quick_sections.sort_by_key(|s| *s == Section::Foot);
        let next = to.quick_sections.iter().skip_while(|s| **s != one).nth(1).copied().filter(|s| *s != Section::Foot && one != Section::Foot);
        let down = next.filter(|_| shown).map(|next| {
            settings::up(&mut to.quick_sections, next);
            Act::Become(to)
        });
        let left = self.tool(DOWN, down, left - self.px(10.0), mid)?;
        let left = self.tool(UP, up, left, mid)?;
        self.told(name, about, pad, mid, left)
    }

    /// One of the user's tiles, the `n`th of its section: away with it, and a place up or down.
    fn tile(&mut self, one: Tile, n: usize, w: f32, chosen: &Settings) -> Result<f32> {
        let (high, pad) = (self.px(ROW), self.px(18.0 + INSIDE));
        let ((sign, name), mid) = (tile(one), high / 2.0);
        self.fill(Shape { x: pad, y: 0.0, w: w - pad - self.px(18.0), h: 1.0, r: 0.0 }, Color { A: 14, ..WHITE });
        let with = |change: &dyn Fn(&mut Vec<Tile>)| {
            let mut to = chosen.clone();
            change(list(&mut to, one.is_wide()));
            Act::Become(to)
        };
        let left = self.tool("\u{E711}", Some(with(&|all| all.retain(|t| *t != one))), w - self.px(12.0), mid)?;
        let below = (if one.is_wide() { &chosen.quick_wide } else { &chosen.quick_small }).get(n + 1).copied();
        let left = self.tool(DOWN, below.map(|below| with(&|all| settings::up(all, below))), left, mid)?;
        let left = self.tool(UP, (n > 0).then(|| with(&|all| settings::up(all, one))), left, mid)?;
        self.word(Pen::Glyph, sign, pad, mid, f32::MAX)?;
        self.told(name, about(one), pad + self.px(34.0), mid, left)
    }

    /// A row's name and what it is about, from `x` to `right`. How high the row is.
    fn told(&mut self, name: &str, about: &str, x: f32, mid: f32, right: f32) -> Result<f32> {
        let room = right - self.px(14.0) - x;
        self.word(Pen::Face, name, x, mid - self.px(9.0), room)?;
        self.word(Pen::Dim, about, x, mid + self.px(10.0), room)?;
        Ok(self.px(ROW))
    }

    /// Some of the tiles there are to add, side by side: a click, and it goes after the user's.
    fn more(&mut self, row: &[Tile], w: f32, chosen: &Settings) -> Result<f32> {
        for (n, one) in row.iter().enumerate() {
            // (Under its section, as far in as its tiles.)
            let (in_by, at, (sign, name)) = (self.px(INSIDE), self.beside(n, w), tile(*one));
            let at = Shape { x: at.x + in_by * (1.0 - n as f32 / widgets::ACROSS as f32), w: at.w - in_by / widgets::ACROSS as f32, ..at };
            self.fill(at, RAISED);
            self.word(Pen::Glyph, sign, at.x + self.px(12.0), at.h / 2.0, f32::MAX)?;
            let start = at.x + self.px(40.0);
            self.word(Pen::Face, name, start, at.h / 2.0, at.x + at.w - self.px(8.0) - start)?;
            let mut to = chosen.clone();
            list(&mut to, one.is_wide()).push(*one);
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
            for chosen in [first.clone(), Settings { quick_wide: Vec::new(), quick_small: Vec::new(), ..first.clone() }] {
                let clicks: Vec<Settings> = card(&chosen)?.into_iter().flat_map(|part| part.1).collect();
                for (one, name) in Tile::ALL {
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
        assert_eq!(clicks(&first, "Foot")?, [vec![Wide, Sliders, Small]]);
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
        assert_eq!(of("Night light")?, [vec![Tile::Dark], vec![Tile::Night, Tile::Dark]]);
        assert_eq!(of("Dark")?, [vec![Tile::Night], vec![Tile::Night, Tile::Dark]]);
        Ok(())
    }
}
