//! In Lumbi's page: by whom what is said to it is heard. The best there is unless one is chosen among those there is a key
//! for; what each means is said under them: where the voice goes, and who pays.
use super::*;
use crate::thinks;
use lumbak_core::lumbi::Maker;
use lumbak_core::lumbi::live::{Hears, SCRIBES, WINDOWS};
use lumbak_platform::live::Missing;

/// Where Windows is told that it may.
pub(super) const ONLINE: &str = "ms-settings:privacy-speech";

fn of(chosen: &Settings) -> Hears { Hears::of(&chosen.lumbi_hears, Maker::of(&chosen.lumbi_ai)) }

/// Where what is said goes with it, and who pays; and with Windows, whether something is missing.
fn about(hears: Hears, there: bool, missing: Option<Missing>) -> String {
    let say = crate::say::<String>;
    let name = hears.to().map(Maker::name).unwrap_or_default();
    match (hears, missing) {
        (Hears::Live(_), _) => say(format!("You talk with {name} itself: what you say goes to it, and it charges your key."), format!("Hablas con {name} directamente: lo que digas va allí, y lo cobra a tu clave.")),
        (Hears::Scribe(_), _) if !there => say(format!("{name} has no key: Lumbi can't hear you by it."), format!("{name} no tiene clave: Lumbi no puede oírte así.")),
        (Hears::Scribe(_), _) => say(format!("{name} writes down what you say: it goes there, and it charges your key."), format!("{name} escribe lo que dices: va allí, y lo cobra a tu clave.")),
        (_, None) => say("Windows writes down what you say: it is free, and goes to Microsoft.".into(), "Windows escribe lo que dices: es gratis, y va a Microsoft.".into()),
        (_, Some(Missing::Leave)) => say("Only short orders until you turn on online speech: free, by Microsoft.".into(), "Solo órdenes cortas hasta que actives la voz en línea: gratis, de Microsoft.".into()),
        (_, Some(Missing::Language)) => say("Windows can't take dictation in this language here: only short orders.".into(), "Aquí Windows no sabe tomar dictado en este idioma: solo órdenes cortas.".into()),
    }
}

impl<'a> Plan<'a> {
    pub(super) fn hears_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on) = (crate::say::<&'static str>, chosen.has(Widget::Lumbi));
        let Some((keys, missing)) = thinks::hearers() else { return Ok(()) };
        let hears = of(chosen);
        let there = hears.to().is_none_or(|maker| keys.contains(&maker.id));
        let missing = missing.filter(|_| matches!(hears, Hears::Windows));
        let pens = if on { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) };
        self.under(parts, "hears", |plan| {
            let (pad, mid) = (plan.px(18.0), plan.px(ROW / 2.0));
            plan.rule(w);
            let mut room = w - 2.0 * pad;
            if missing == Some(Missing::Leave) { room = plan.button(say("Turn it on", "Activarla"), on.then_some(Act::Ai(Ask::Page(ONLINE))), w - pad, mid)? - 2.0 * pad; }
            for (pen, words, y) in [(pens.0, say("How it hears you", "Cómo te oye"), 22.0), (pens.1, &*about(hears, there, missing), 41.0)] { plan.word(pen, words, pad, plan.px(y), room)?; }
            Ok(plan.px(ROW))
        })?;
        let mut all = vec![("", Emblem::Glyph("\u{E945}"), say("Automatic", "Automático")), (WINDOWS, Emblem::Glyph("\u{E770}"), "Windows")];
        for scribe in SCRIBES.iter().filter(|s| keys.contains(&s.id) || s.id == chosen.lumbi_hears) {
            if let Some(maker) = Maker::of(scribe.id) { all.push((scribe.id, super::thinks::emblem(maker), maker.name())); }
        }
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

    /// Whoever hears is said, with where the voice goes; only those with a key are offered; and Windows' page is a click away
    /// while Windows is the one and it isn't let. (Each line fits: `card_of`.)
    #[test]
    fn who_hears_is_chosen_knowing_where_it_goes() -> Result<()> {
        for (language, ..) in Language::ALL {
            crate::lang::choose(language);
            let by = |hears: &str, thinks: &str| Settings { widgets: vec![Widget::Lumbi], lumbi_hears: hears.into(), lumbi_ai: thinks.into(), ..Settings::default() };
            let online = Act::Ai(Ask::Page(ONLINE));
            // (Of the made-up keys there are, OpenAI's and Venice's.)
            for (hears, thinks, windows, live) in [("", "", true, false), ("", "claude_cli", true, false), ("", "google", false, true), ("", "openai", false, true), ("", "venice", false, false), (WINDOWS, "openai", true, false), ("openai", "claude_cli", false, false), ("zai", "", false, false)] {
                let chosen = by(hears, thinks);
                let (parts, acts, words, _) = card_of(Of::Voice, &chosen, &Doing::new())?;
                assert_eq!(acts.contains(&online), windows, "{hears} {thinks}");
                assert_eq!(parts.contains(&"aloud".to_string()), !live, "{hears} {thinks}");
                let offered: Vec<&str> = acts.iter().filter_map(|a| if let Act::Become(to) = a { (to.lumbi_hears != hears).then_some(&*to.lumbi_hears) } else { None }).collect();
                assert_eq!(offered, ["", WINDOWS, "openai", "venice"].into_iter().filter(|id| *id != hears).collect::<Vec<_>>(), "{hears} {thinks}");
                if let Some(maker) = of(&chosen).to() { assert!(words.iter().any(|w| w.contains(maker.name()) && w.len() > 30)); }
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
        for (name, thinks) in [("windows", ""), ("google", "google")] {
            let chosen = Settings { widgets: vec![Widget::Lumbi], lumbi_ai: thinks.into(), ..Settings::default() };
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 2400 }, PANE)?;
            let mut body = super::super::super::Body::new(&painter, &window, (Sheet::LUMBI, None, &Doing::new()), &chosen)?;
            body.roll(150.0)?;
            lumbak_compose::shot_of(&window, 900)?.keep(&format!("hears-{name}")).map_err(windows::core::Error::from)?;
        }
        Ok(())
    }
}
