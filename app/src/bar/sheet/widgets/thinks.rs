//! In Lumbi's page: who thinks of what it doesn't know by itself. Nobody, until the person chooses one, in a box that says
//! where what they ask goes and what it costs; and once there is one, which of its models.
use super::*;
use crate::thinks;
use lumbak_core::lumbi::{MAKERS, Maker, SOON, wire};

/// What a click there asks for, besides other settings.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::bar::sheet) enum Mind {
    /// The box of that one opens; or none.
    Open(Option<&'static str>),
    /// It is the one from now on.
    Use,
    /// It isn't any more.
    Off,
    /// What hears on this PC is brought; or stops coming, or goes.
    Bring(bool),
    /// Windows, that fell over, is tried again.
    Again,
}

/// How many models are shown before one has to type to find the rest.
const SOME: usize = 12;

impl Doing {
    /// The box of that one, with what it needs looked for.
    pub fn consider(&mut self, id: Option<&'static str>) {
        self.offer(None);
        self.mind = id.and_then(Maker::of).map(|maker| (maker, thinks::there(maker)));
    }

    /// Whose box it is has all it needs.
    fn minded(&self) -> Option<&'static Maker> {
        let (maker, there) = self.mind?;
        (there || maker.page().is_some() && told_of::pasted(self.key.text()).is_some()).then_some(maker)
    }

    /// The settings with it, and its key kept, if it can be.
    pub fn mind(&mut self, chosen: &Settings) -> Option<Settings> {
        let maker = self.minded()?;
        if let Some(key) = told_of::pasted(self.key.text()) && maker.page().is_some() && !thinks::keep(maker, key) {
            self.lost = true;
            return None;
        }
        self.offer(None);
        self.filter.clear();
        Some(Settings { lumbi_ai: maker.id.into(), lumbi_model: String::new(), lumbi_effort: String::new(), lumbi_sees: false, lumbi_free: false, ..chosen.clone() })
    }

    /// The settings with nobody. Its key goes too, if it was given for this alone.
    pub fn unmind(&mut self, chosen: &Settings) -> Settings {
        self.offer(None);
        self.filter.clear();
        if let Some(maker) = Maker::of(&chosen.lumbi_ai) { thinks::forget(maker, chosen.ai_providers.iter().any(|ai| ai.id() == maker.id)); }
        Settings { lumbi_ai: String::new(), lumbi_model: String::new(), lumbi_effort: String::new(), lumbi_sees: false, lumbi_free: false, ..chosen.clone() }
    }
}

pub(super) fn emblem(maker: &Maker) -> Emblem { maker.ai().map_or(Emblem::Glyph("\u{E977}"), Emblem::Brand) }

/// Where what is asked goes, and who pays: in one sentence.
fn goes(maker: &Maker) -> String {
    let name = maker.name();
    if maker.local() { crate::say("It runs on this PC: nothing you ask leaves it.".into(), "Funciona en este PC: nada de lo que pidas sale de él.".into()) }
    else if maker.program() { crate::say(format!("What you ask goes to {name} by its own program, and uses up your plan."), format!("Lo que pidas va a {name} por su propio programa, y gasta de tu plan.")) }
    else { crate::say(format!("What you ask goes to {name}, which charges it to your key."), format!("Lo que pidas va a {name}, que lo cobra a tu clave.")) }
}

impl<'a> Plan<'a> {
    pub(super) fn mind_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, on, nothing) = (crate::say::<&'static str>, chosen.has(Widget::Lumbi), Doing::new());
        let doing = self.doing.unwrap_or(&nothing);
        let filter = doing.filter.text().trim().to_lowercase();
        let dim = |plan: &mut Plan<'a>, words: &str, high: f32| -> Result<f32> {
            plan.word(if on { Pen::Dim } else { Pen::FaintDim }, words, plan.px(18.0), plan.px(high / 2.0), w - plan.px(36.0))?;
            Ok(plan.px(high))
        };
        if let Some(maker) = Maker::of(&chosen.lumbi_ai) {
            self.under(parts, "mind", |plan| {
                let (high, pad, side) = (plan.px(ROW), plan.px(18.0), plan.px(BRAND.0));
                let mid = high / 2.0;
                plan.rule(w);
                plan.logos.push((emblem(maker), (pad, mid - side / 2.0), side, if on { 1.0 } else { ASLEEP }));
                let left = plan.button(say("Take away", "Quitar"), on.then_some(Act::Mind(Mind::Off)), w - pad, mid)?;
                let (x, pens) = (pad + side + plan.px(14.0), if on { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) });
                let model = match (&*chosen.lumbi_model, maker.program()) { ("", true) => say("the model it is set to", "el modelo que tenga puesto"), ("", false) => say("choose a model below", "elige un modelo abajo"), (m, _) => m };
                plan.word(pens.0, &format!("{} · {model}", maker.name()), x, mid - plan.px(9.0), left - plan.px(14.0) - x)?;
                plan.word(pens.1, &goes(maker), x, mid + plan.px(10.0), left - plan.px(14.0) - x)?;
                Ok(high)
            })?;
            let levels = thinks::levels(maker, &chosen.lumbi_model);
            if !levels.is_empty() {
                let to = |level: &str| Some(Settings { lumbi_effort: level.into(), ..chosen.clone() });
                let words: Vec<(&str, Option<Settings>, bool)> = std::iter::once((say("Automatic", "Automático"), to(""), chosen.lumbi_effort.is_empty()))
                    .chain(levels.iter().map(|(id, name)| (&**name, to(id), *id == chosen.lumbi_effort))).collect();
                let effort = (say("Effort", "Esfuerzo"), say("Higher is slower.", "Más alto, más lento."), Control::Words(&words), on);
                self.under(parts, "effort", |plan| plan.lines(0.0, 0.0, w, &[effort], true))?;
            }
            let name = maker.name();
            let about = crate::say(format!("Their picture, or the names in them, go to {name}. Off, it asks in each task."), format!("Su imagen, o sus nombres, van a {name}. Si no, lo pide en cada tarea."));
            let sees = [
                (say("See your windows without asking", "Ver tus ventanas sin preguntar"),
                &*about, Control::Switch(chosen.lumbi_sees, Some(Settings { lumbi_sees: !chosen.lumbi_sees, ..chosen.clone() })), on),
                (say("Let it work without asking at each step", "Dejar que trabaje sin preguntar cada paso"),
                    say("It always asks before sending, buying, deleting, installing or signing in.", "Siempre pregunta antes de enviar, comprar, borrar, instalar o iniciar sesión."),
                    Control::Switch(chosen.lumbi_free, Some(Settings { lumbi_free: !chosen.lumbi_free, ..chosen.clone() })), on),
            ];
            self.under(parts, "sees", |plan| plan.lines(0.0, 0.0, w, &sees, true))?;
            self.under(parts, "its models", |plan| plan.finder(w, say("Its model", "Su modelo"), doing.filter.text(), true, on))?;
            let models = match thinks::models(maker) {
                None => { return self.under(parts, "asking", |plan| dim(plan, say("Asking which it has…", "Preguntando cuáles tiene…"), 40.0)); }
                Some(Err(why)) => { self.under(parts, "trouble", |plan| dim(plan, &thinks::wrong(why, maker), 40.0))?; Vec::new() }
                Some(Ok(models)) => models,
            };
            let mut all: Vec<(String, String)> = models.into_iter().filter(|(id, name)| id.to_lowercase().contains(&filter) || name.to_lowercase().contains(&filter)).collect();
            // (One it didn't list, by its name: as it is typed.)
            let typed = doing.filter.text().trim();
            if all.is_empty() && wire::model(typed) { all.push((typed.into(), crate::say(format!("Use “{typed}”"), format!("Usar «{typed}»")))); }
            if maker.program() && filter.is_empty() { all.insert(0, (String::new(), say("The one it is set to", "El que tenga puesto").into())); }
            let more = all.len().saturating_sub(SOME);
            all.truncate(SOME);
            for (n, row) in all.chunks(ACROSS).enumerate() {
                let tiles = row.iter().map(|(id, name)| Tile {
                    emblem: emblem(maker), name: name.rsplit('/').next().unwrap_or(name).to_string().into(), lit: *id == chosen.lumbi_model, quiet: false,
                    // (Each has its own levels.)
                    act: Act::Become(Settings { lumbi_model: id.clone(), lumbi_effort: if *id == chosen.lumbi_model { chosen.lumbi_effort.clone() } else { String::new() }, ..chosen.clone() }), bar: None,
                });
                self.under(parts, format!("model {n}"), |plan| plan.tiles(tiles, w, on))?;
            }
            if more > 0 { self.under(parts, "more", |plan| dim(plan, &crate::say(format!("And {more} more: type to find them."), format!("Y {more} más: escribe para encontrarlos.")), 34.0))?; }
            return self.under(parts, "end", |plan| Ok(plan.px(10.0)));
        }
        self.under(parts, "minds", |plan| plan.finder(w, say("Choose an AI", "Elige una IA"), doing.filter.text(), doing.mind.is_none(), on))?;
        let kinds = [(say("With your plan, by its own program", "Con tu plan, por su propio programa"), 0), (say("With a key, paid by use", "Con una clave, se paga por uso"), 1), (say("On this PC", "En este PC"), 2)];
        for (name, kind) in kinds {
            let mut of: Vec<&'static Maker> = MAKERS.iter().filter(|m| (if m.program() { 0 } else if m.local() { 2 } else { 1 }) == kind && m.name().to_lowercase().contains(&filter)).collect();
            if of.is_empty() { continue }
            // (Those among the user's accounts come first: Lumbi goes by the first account of each.)
            of.sort_by_key(|maker| !chosen.ai_providers.iter().any(|ai| ai.id() == maker.id));
            self.under(parts, name, |plan| {
                plan.word(if on { Pen::Small } else { Pen::FaintDim }, name, plan.px(18.0), plan.px(16.0), f32::MAX)?;
                Ok(plan.px(30.0))
            })?;
            for (n, row) in of.chunks(ACROSS).enumerate() {
                let tiles = row.iter().map(|maker| {
                    let lit = doing.mind.is_some_and(|m| m.0.id == maker.id);
                    Tile { emblem: emblem(maker), name: maker.name().into(), lit, quiet: false, act: Act::Mind(Mind::Open((!lit).then_some(maker.id))), bar: None }
                });
                self.under(parts, format!("{name} {n}"), |plan| plan.tiles(tiles, w, on))?;
                if let Some((maker, there)) = doing.mind.filter(|m| on && row.iter().any(|r| r.id == m.0.id)) {
                    self.under(parts, BOX, |plan| plan.consider(maker, there, w, doing))?;
                }
            }
        }
        let soon: Vec<&str> = SOON.iter().filter_map(|id| Ai::of(id)).map(|ai| ai.source().name).collect();
        self.under(parts, "soon", |plan| dim(plan, &format!("{}: {}.", say("Soon", "Próximamente"), soon.join(", ")), 44.0))
    }

    /// The box to choose that one: where what is asked goes; and its key, or whether its program is there.
    fn consider(&mut self, maker: &'static Maker, there: bool, w: f32, doing: &Doing) -> Result<f32> {
        let (say, pad, name, key) = (crate::say::<&'static str>, self.px(18.0), maker.name(), doing.key.text());
        let (x, inner) = (2.0 * pad, w - 4.0 * pad);
        let mut lines = vec![goes(maker)];
        if maker.program() {
            lines.push(if there { say("Lumbi stops it if it goes to do anything by itself. What is said may stay in its own history.", "Lumbi la para si intenta hacer algo por su cuenta. Lo que se diga puede quedar en su historial.").into() }
                else { thinks::trouble(lumbak_platform::brain::Trouble::NoProgram, maker) });
        } else if maker.page().is_some() {
            lines.push(match key {
                _ if doing.lost => say("Windows didn't keep it: try again.", "Windows no la ha guardado: vuelve a intentarlo."),
                "" if there => say("There is a key already: use that one, or paste another.", "Ya hay una clave: usa esa, o pega otra."),
                _ if !key.is_empty() && told_of::pasted(key).is_none() => say("That doesn't look like a key.", "Eso no parece una clave."),
                _ => say("Paste an ordinary key. Windows keeps it in its Credential Manager.", "Pega una clave normal. La guarda Windows en su Administrador de credenciales."),
            }.into());
        }
        let mut y = self.px(22.0);
        self.word(Pen::Face, &crate::say(format!("{name} thinks for Lumbi"), format!("{name} piensa por Lumbi")), x, y, inner)?;
        for line in &lines {
            y += self.px(20.0);
            self.word(Pen::Dim, line, x, y, inner)?;
        }
        y += self.px(18.0);
        if maker.page().is_some() { y = self.paste(x, y, inner, key, None)?; }
        let mid = y + self.px(15.0);
        let left = self.button(say("Use it", "Usarla"), doing.minded().map(|_| Act::Mind(Mind::Use)), x + inner, mid)?;
        self.button(say("Cancel", "Cancelar"), Some(Act::Mind(Mind::Open(None))), left - self.px(8.0), mid)?;
        if let Some(page) = maker.page() {
            let what = say("Get a key", "Crear una clave");
            let wide = self.wide(Pen::Face, what)? + 2.0 * self.px(14.0);
            self.button(what, Some(Act::Ai(Ask::Page(page))), x + wide, mid)?;
        }
        let end = mid + self.px(15.0 + 16.0);
        self.fills.insert(0, (Shape { x: pad, y: 0.0, w: w - 2.0 * pad, h: end, r: self.px(14.0) }, RAISED));
        Ok(end + self.px(GAP))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::card_of;

    fn doing(change: impl FnOnce(&mut Doing)) -> Doing {
        let mut doing = Doing::new();
        doing.unfold(Some(Of::Mind));
        change(&mut doing);
        doing
    }

    /// Nobody until one is chosen in its box, which says who pays; one with a key wants it first; and nothing is chosen by
    /// itself when it is taken away.
    #[test]
    fn who_thinks_is_chosen_knowing_where_it_goes() -> Result<()> {
        const OF: Of = Of::Mind;
        for (language, ..) in Language::ALL {
            crate::lang::choose(language);
            let none = Settings { widgets: vec![Widget::Lumbi], ..Settings::default() };
            assert!(none.lumbi_ai.is_empty());
            for maker in &MAKERS {
                let mut open = doing(|d| d.consider(Some(maker.id)));
                let (parts, acts, words, _) = card_of(OF, &none, &open)?;
                assert!(parts.contains(&BOX.to_string()) && words.contains(&goes(maker)), "{}", maker.id);
                assert!(acts.contains(&Act::Mind(Mind::Use)) == maker.page().is_none(), "{}", maker.id);
                if maker.page().is_some() {
                    assert!(open.mind(&none).is_none());
                    "sk-made-up-0123456789".encode_utf16().for_each(|unit| _ = open.line(&none).unwrap().typed(unit));
                    let (_, acts, words, _) = card_of(OF, &none, &open)?;
                    assert!(acts.contains(&Act::Mind(Mind::Use)) && !words.iter().any(|w| w.contains("made-up")));
                }
                let to = open.mind(&none).unwrap();
                assert!(to.lumbi_ai == maker.id && to.lumbi_model.is_empty() && open.key.text().is_empty());
                assert!(card_of(OF, &to, &open)?.1.contains(&Act::Mind(Mind::Off)));
                assert!(open.unmind(&to) == none);
            }
        }
        Ok(())
    }

    /// Lumbi goes by the first account of each: with only the second of one, nobody comes before the others.
    #[test]
    fn who_thinks_goes_by_the_first_account() -> Result<()> {
        let first = |ids: &[&str]| {
            let chosen = Settings { widgets: vec![Widget::Lumbi], ai_providers: ids.iter().filter_map(|id| Ai::of(id)).collect(), ..Settings::default() };
            card_of(Of::Mind, &chosen, &doing(|_| ())).map(|card| card.1)
        };
        assert!(first(&["openrouter"])? != first(&[])? && first(&["openrouter:2"])? == first(&[])?);
        Ok(())
    }

    /// How much it thinks is offered beside its model, where it can be told; and with another model, or another who thinks, it is
    /// as it was.
    #[test]
    fn how_much_it_thinks_is_of_the_model() -> Result<()> {
        const OF: Of = Of::Mind;
        let one = Settings { widgets: vec![Widget::Lumbi], lumbi_ai: "claude_cli".into(), lumbi_model: "opus".into(), lumbi_effort: "max".into(), ..Settings::default() };
        for (language, ..) in Language::ALL {
            crate::lang::choose(language);
            let (parts, acts, ..) = card_of(OF, &one, &doing(|_| ()))?;
            assert!(parts.contains(&"effort".to_string()));
            let becomes: Vec<&Settings> = acts.iter().filter_map(|a| if let Act::Become(to) = a { Some(to) } else { None }).collect();
            assert!(["", "low", "xhigh"].iter().all(|level| becomes.iter().any(|to| to.lumbi_effort == *level && to.lumbi_model == "opus")));
            assert!(becomes.iter().filter(|to| to.lumbi_model != "opus").all(|to| to.lumbi_effort.is_empty()));
        }
        // (It is started with it, by the program itself: nothing to ask it.)
        let (parts, ..) = card_of(OF, &Settings { lumbi_ai: "antigravity".into(), ..one.clone() }, &doing(|_| ()))?;
        assert!(!parts.contains(&"effort".to_string()), "nobody said that it can be told");
        assert!(doing(|_| ()).unmind(&one).lumbi_effort.is_empty());
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): the card with nobody, with a box open, and with one chosen.
    #[test]
    fn how_it_looks() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let none = Settings { widgets: vec![Widget::Lumbi], ..Settings::default() };
        let one = Settings { lumbi_ai: "claude_cli".into(), lumbi_model: "haiku".into(), ..none.clone() };
        thinks::look(Maker::of("claude_cli").unwrap(), "haiku", || ());
        for (name, chosen, box_of) in [("none", &none, None), ("program", &none, Some("antigravity")), ("key", &none, Some("anthropic")), ("one", &one, None)] {
            let doing = doing(|d| d.consider(box_of));
            let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 2400 };
            let window = Window::new(&engine, Some(heard), "", monitor, PANE)?;
            let mut body = super::super::super::Body::new(&painter, &window, (Sheet::LUMBI, None, &doing), chosen)?;
            for down in [560.0, 1100.0] {
                body.roll(down)?;
                lumbak_compose::shot_of(&window, 900)?.keep(&format!("mind-{name}-{down}")).map_err(windows::core::Error::from)?;
            }
        }
        Ok(())
    }
}
