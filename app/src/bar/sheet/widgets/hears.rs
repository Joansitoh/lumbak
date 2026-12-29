//! In Lumbi's page: by whom what is said to it is heard. The best there is unless one is chosen among those there is a key
//! for; what each means is said under them: where the voice goes, and who pays.
use super::*;
use crate::thinks;
use lumbak_core::lumbi::Maker;
use lumbak_core::lumbi::here::MB;
use lumbak_core::lumbi::live::{HERE, Hears, SCRIBES};
use lumbak_platform::here::State;

fn of(chosen: &Settings) -> Hears { thinks::hears(&chosen.lumbi_hears, Maker::of(&chosen.lumbi_ai)) }

/// Where what is said goes with it, and who pays; and with this PC, what there is of what it takes.
fn about(hears: Hears, there: bool, here: State) -> String {
    let say = crate::say::<String>;
    let name = hears.to().map(Maker::name).unwrap_or_default();
    match hears {
        Hears::Live(_) => say(format!("You talk with {name} itself: what you say goes to it, and it charges your key."), format!("Hablas con {name} directamente: lo que digas va allí, y lo cobra a tu clave.")),
        Hears::Scribe(_) if !there => say(format!("{name} has no key: Lumbi can't hear you by it."), format!("{name} no tiene clave: Lumbi no puede oírte así.")),
        Hears::Scribe(_) => say(format!("{name} writes down what you say: it goes there, and it charges your key."), format!("{name} escribe lo que dices: va allí, y lo cobra a tu clave.")),
        Hears::Here => match here {
            State::There => say("This PC writes down what you say: it is free, and your voice doesn't leave it.".into(), "Lo que dices lo escribe este PC: es gratis, y tu voz no sale de él.".into()),
            State::Missing => say(format!("Only short orders until you download this, once: {MB} MB, free."), format!("Solo órdenes cortas hasta que descargues esto, una vez: {MB} MB, gratis.")),
            State::Coming(part) => say(format!("Downloading… {part} %"), format!("Descargando… {part} %")),
            State::Lost => say("It didn't arrive whole. Check the connection and try again.".into(), "No ha llegado entero. Mira la conexión y vuelve a intentarlo.".into()),
        },
    }
}

impl<'a> Plan<'a> {
    pub(super) fn hears_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let Some(keys) = thinks::hearers() else { return Ok(()) };
        self.hears_so(parts, w, chosen, keys, (of(chosen), thinks::here()))
    }

    fn hears_so(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings, keys: Vec<&'static str>, (hears, here): (Hears, State)) -> Result<()> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Lumbi));
        let there = hears.to().is_none_or(|maker| keys.contains(&maker.id));
        let pens = if on { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) };
        self.under(parts, "hears", |plan| {
            let (pad, mid) = (plan.px(18.0), plan.px(ROW / 2.0));
            plan.rule(w);
            let mut room = w - 2.0 * pad;
            let goes = match hears {
                Hears::Here => Some(match here {
                    State::There => (say("Remove", "Quitar"), Act::Mind(Mind::Bring(false))),
                    State::Coming(_) => (say("Cancel", "Cancelar"), Act::Mind(Mind::Bring(false))),
                    State::Missing | State::Lost => (say("Download", "Descargar"), Act::Mind(Mind::Bring(true))),
                }),
                _ => None,
            };
            if let Some((what, act)) = goes { room = plan.button(what, on.then_some(act), w - pad, mid)? - 2.0 * pad; }
            // (Something is wrong with it, and it is told beside its name.)
            if matches!((hears, here), (Hears::Here, State::Lost)) {
                let x = pad + plan.wide(Pen::Face, say("How it hears you", "Cómo te oye"))? + plan.px(8.0);
                plan.word(Pen::Glyph, "\u{E7BA}", x, plan.px(22.0), f32::MAX)?;
            }
            for (pen, words, y) in [(pens.0, say("How it hears you", "Cómo te oye"), 22.0), (pens.1, &*about(hears, there, here), 41.0)] { plan.word(pen, words, pad, plan.px(y), room)?; }
            Ok(plan.px(ROW))
        })?;
        if matches!(hears, Hears::Here) {
            self.under(parts, "takes", |plan| {
                plan.word(pens.1, say("It only takes anything while you talk with Lumbi: some 70 MB of memory, and a little processor as you speak.", "Solo consume mientras hablas con Lumbi: unos 70 MB de memoria, y algo de procesador al hablar."), plan.px(18.0), plan.px(17.0), w - plan.px(36.0))?;
                Ok(plan.px(34.0))
            })?;
        }
        let mut all = vec![("", Emblem::Glyph("\u{E945}"), say("Automatic", "Automático")), (HERE, Emblem::Glyph("\u{E977}"), say("On this PC", "En este PC"))];
        for scribe in SCRIBES.iter().filter(|s| keys.contains(&s.id) || s.id == chosen.lumbi_hears) {
            if let Some(maker) = Maker::of(scribe.id) { all.push((scribe.id, super::thinks::emblem(maker), maker.name())); }
        }
        // (With nobody else to choose, there is nothing to.)
        if all.len() == 2 { all.clear(); }
        for (n, row) in all.chunks(ACROSS).enumerate() {
            let tiles = row.iter().map(|(id, emblem, name)| Tile {
                emblem: *emblem, name: (*name).into(), lit: *id == chosen.lumbi_hears, quiet: false,
                act: Act::Become(Settings { lumbi_hears: (*id).into(), ..chosen.clone() }), bar: None,
            });
            self.under(parts, format!("hears {n}"), |plan| plan.tiles(tiles, w, on))?;
        }
        if hears.to().is_some_and(|maker| maker.id == "google") {
            self.under(parts, "google", |plan| {
                plan.word(pens.1, say("On its free plan, Google may use what you say to improve its products.", "En su plan gratuito, Google puede usar lo que digas para mejorar sus productos."), plan.px(18.0), plan.px(17.0), w - plan.px(36.0))?;
                Ok(plan.px(34.0))
            })?;
        }
        // (Who holds the conversation answers with its own voice.)
        if matches!(hears, Hears::Live(_)) { return Ok(()) }
        let aloud = [(say("Read its answers aloud", "Leer sus respuestas en voz alta"), say("In a conversation by voice, with one of Windows' voices.", "En una conversación por voz, con una de las voces de Windows."),
            Control::Switch(chosen.lumbi_aloud, Some(Settings { lumbi_aloud: !chosen.lumbi_aloud, ..chosen.clone() })), on)];
        self.under(parts, "aloud", |plan| plan.lines(0.0, 0.0, w, &aloud, true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::card_of;

    /// Whoever hears is said, with where the voice goes; only those with a key are offered; and what it takes is told
    /// while it is this PC. (Each line fits: `card_of`.)
    #[test]
    fn who_hears_is_chosen_knowing_where_it_goes() -> Result<()> {
        for (language, ..) in Language::ALL {
            crate::lang::choose(language);
            let by = |hears: &str, thinks: &str| Settings { widgets: vec![Widget::Lumbi], lumbi_hears: hears.into(), lumbi_ai: thinks.into(), ..Settings::default() };
            // (Of the made-up keys there are, OpenAI's and Venice's.)
            for (hears, thinks, here, live) in [("", "", true, false), ("", "claude_cli", true, false), ("", "google", false, true), ("", "openai", false, true), ("", "venice", false, false), (HERE, "openai", true, false), ("openai", "claude_cli", false, false), ("zai", "", false, false)] {
                let chosen = by(hears, thinks);
                let (parts, acts, words, _) = card_of(Of::Voice, &chosen, &Doing::new())?;
                assert_eq!(parts.contains(&"takes".to_string()), here, "{hears} {thinks}");
                assert_eq!(parts.contains(&"aloud".to_string()), !live, "{hears} {thinks}");
                let offered: Vec<&str> = acts.iter().filter_map(|a| if let Act::Become(to) = a { (to.lumbi_hears != hears).then_some(&*to.lumbi_hears) } else { None }).collect();
                assert_eq!(offered, ["", HERE, "openai", "venice"].into_iter().filter(|id| *id != hears).collect::<Vec<_>>(), "{hears} {thinks}");
                if let Some(maker) = of(&chosen).to() { assert!(words.iter().any(|w| w.contains(maker.name()) && w.len() > 30)); }
            }
        }
        Ok(())
    }

    /// Whatever there is on this PC to hear by is told in a line that fits, with what to do about it.
    #[test]
    fn what_is_missing_is_told_with_what_to_do() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let (texts, w) = (letters(&painter), SIZE.0 - SIDE - 2.0 * EDGE);
        for (language, ..) in Language::ALL {
            crate::lang::choose(language);
            let chosen = Settings { widgets: vec![Widget::Lumbi], lumbi_hears: HERE.into(), ..Settings::default() };
            for (here, act, warns) in [
                (State::Missing, Act::Mind(Mind::Bring(true)), false), (State::Coming(37), Act::Mind(Mind::Bring(false)), false), (State::Lost, Act::Mind(Mind::Bring(true)), true), (State::There, Act::Mind(Mind::Bring(false)), false),
            ] {
                let mut parts = Vec::new();
                Plan::new(&texts, 1.0).hears_so(&mut parts, w, &chosen, Vec::new(), (Hears::Here, here))?;
                assert_eq!(parts.iter().filter(|part| part.key.starts_with("hears ")).count(), 0);
                let plan = &parts[0].plan;
                assert!(plan.spots.iter().any(|spot| spot.1 == act), "{here:?}");
                assert!(plan.words.iter().any(|word| word.1 == "\u{E7BA}") == warns, "{here:?}");
                for (pen, what, x, _, room) in &plan.words { assert!(plan.wide(*pen, what)? <= *room && x + plan.wide(*pen, what)? <= w, "{what}"); }
            }
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`).
    #[test]
    fn how_it_looks() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        for (name, thinks, hears) in [("windows", "", ""), ("google", "google", ""), ("here", "", HERE)] {
            let chosen = Settings { widgets: vec![Widget::Lumbi], lumbi_ai: thinks.into(), lumbi_hears: hears.into(), ..Settings::default() };
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 2400 }, PANE)?;
            let mut body = super::super::super::Body::new(&painter, &window, (Sheet::LUMBI, None, &Doing::new()), &chosen)?;
            body.roll(150.0)?;
            lumbak_compose::shot_of(&window, 900)?.keep(&format!("hears-{name}")).map_err(windows::core::Error::from)?;
        }
        Ok(())
    }
}
