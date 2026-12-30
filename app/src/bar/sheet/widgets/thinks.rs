//! In Lumbi's page: who thinks of what it doesn't know by itself. Nobody, until the person chooses one, in a box that says
//! where what they ask goes and what it costs; and once there is one, which of its models.
use lumbak_core::line_up::LineUp;
use super::*;
use crate::thinks::{self, Stands};
use lumbak_core::lumbi::{MAKERS, Maker, SOON, wire};
use lumbak_platform::brain::Trouble;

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
}

/// How many models are shown before one has to type to find the rest.
const SOME: usize = 12;

/// Whoever was chosen isn't connected any more.
pub(super) fn lacking(chosen: &Settings) -> bool { Maker::of(&chosen.lumbi_ai).is_some_and(|maker| matches!(thinks::stands(maker, chosen), Stands::Lacks(_))) }

impl Doing {
    /// The box of that one.
    pub fn consider(&mut self, id: Option<&'static str>) {
        self.offer(None);
        self.mind = id.and_then(Maker::of);
    }

    /// Whose box it is has all it needs.
    fn minded(&self, chosen: &Settings) -> Option<&'static Maker> {
        self.mind.filter(|maker| thinks::stands(maker, chosen) == Stands::Ready || maker.page().is_some() && told_of::pasted(self.key.text()).is_some())
    }

    /// The settings with it, and its key kept, if it can be.
    pub fn mind(&mut self, chosen: &Settings) -> Option<Settings> {
        let maker = self.minded(chosen)?;
        if let Some(key) = told_of::pasted(self.key.text()) && maker.page().is_some() && !thinks::keep(maker, key) {
            self.lost = true;
            return None;
        }
        self.offer(None);
        self.filter.clear();
        // (One that was chosen already is connected again, as it was.)
        Some(thinks::chosen(maker.id, chosen))
    }

    /// The settings with nobody. Its key goes too, if it was given for this alone.
    pub fn unmind(&mut self, chosen: &Settings) -> Settings {
        self.offer(None);
        self.filter.clear();
        if let Some(maker) = Maker::of(&chosen.lumbi_ai) { thinks::forget(maker, chosen.ai_providers.iter().any(|ai| ai.id() == maker.id)); }
        thinks::chosen("", chosen)
    }
}

pub(super) fn emblem(maker: &Maker) -> Emblem { maker.ai().map_or(Emblem::Glyph("\u{E977}"), Emblem::Brand) }

/// One that can't think yet, or any more.
fn out() -> &'static str { crate::say("Not connected", "Sin conectar") }

/// One whose program is there, with nobody signed in to it for Lumbi.
fn nearly() -> &'static str { crate::say("Sign in for Lumbi first", "Falta iniciar sesión para Lumbi") }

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
            let lacks = if let Stands::Lacks(why) = thinks::stands(maker, chosen) { Some(why) } else { None };
            self.under(parts, "mind", |plan| {
                let (high, pad, side) = (plan.row, plan.px(18.0), plan.px(BRAND.0));
                let mid = high / 2.0;
                plan.rule(w);
                plan.logos.push((emblem(maker), (pad, mid - side / 2.0), side, if on { 1.0 } else { ASLEEP }));
                let mut left = plan.button(say("Take away", "Quitar"), on.then_some(Act::Mind(Mind::Off)), w - pad, mid)?;
                if let Some(why) = lacks {
                    // (Its key is pasted under it, and what its program lacks is said there; an account has its own page.)
                    let act = match maker.signs().filter(|_| why == Trouble::SignedOut) {
                        Some(ai) => Act::Ai(Ask::Connect(ai)),
                        None => Act::Mind(Mind::Open(doing.mind.is_none().then_some(maker.id))),
                    };
                    left = plan.button(say("Connect", "Conectar"), on.then_some(act), left - plan.px(8.0), mid)?;
                }
                let (x, pens) = (pad + side + plan.px(14.0), if on { (Pen::Face, Pen::Dim) } else { (Pen::Faint, Pen::FaintDim) });
                let model = match (&*chosen.lumbi_model, maker.program()) { ("", true) => say("the model it is set to", "el modelo que tenga puesto"), ("", false) => say("choose a model below", "elige un modelo abajo"), (m, _) => m };
                let (name, about) = if lacks.is_some() { (maker.name().to_string(), out().to_string()) } else { (format!("{} · {model}", maker.name()), goes(maker)) };
                plan.word(pens.0, &name, x, mid - plan.px(9.0), left - plan.px(14.0) - x)?;
                plan.word(pens.1, &about, x, mid + plan.px(10.0), left - plan.px(14.0) - x)?;
                Ok(high)
            })?;
            if lacks.is_some() {
                // (The rest is of who can think. It comes back with it, as it was.)
                if doing.mind.is_some_and(|of| on && of.id == maker.id) { self.under(parts, BOX, |plan| plan.consider(maker, w, chosen, doing))?; }
                return Ok(());
            }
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
        if thinks::unknown() { return self.under(parts, "looking", |plan| dim(plan, say("Looking which are connected…", "Mirando cuáles están conectadas…"), 44.0)) }
        let kinds = [(say("With your plan, by its own program", "Con tu plan, por su propio programa"), 0), (nearly(), 3), (say("With a key, paid by use", "Con una clave, se paga por uso"), 1), (say("On this PC", "En este PC"), 2), (out(), 4)];
        for (name, kind) in kinds {
            // (Until its program answers one isn't said to be out: it would come and go.)
            let kind_of = |m: &Maker| match thinks::stands(m, chosen) {
                Stands::Lacks(Trouble::SignedOut) => 3,
                Stands::Lacks(_) => 4,
                _ if m.program() => 0,
                _ if m.local() => 2,
                _ => 1,
            };
            let mut of: Vec<&'static Maker> = MAKERS.iter().filter(|m| kind_of(m) == kind && m.name().to_lowercase().contains(&filter)).collect();
            if of.is_empty() { continue }
            // (Those among the user's accounts come first: Lumbi goes by the first account of each.)
            of.line_up_by_key(|maker| !chosen.ai_providers.iter().any(|ai| ai.id() == maker.id));
            self.under(parts, name, |plan| {
                plan.word(if on { Pen::Small } else { Pen::FaintDim }, name, plan.px(18.0), plan.px(16.0), f32::MAX)?;
                Ok(plan.px(30.0))
            })?;
            for (n, row) in of.chunks(ACROSS).enumerate() {
                let tiles = row.iter().map(|maker| {
                    let lit = doing.mind.is_some_and(|m| m.id == maker.id);
                    Tile { emblem: emblem(maker), name: maker.name().into(), lit, quiet: kind >= 3 && !lit, act: Act::Mind(Mind::Open((!lit).then_some(maker.id))), bar: None }
                });
                self.under(parts, format!("{name} {n}"), |plan| plan.tiles(tiles, w, on))?;
                if let Some(maker) = doing.mind.filter(|m| on && row.iter().any(|r| r.id == m.id)) {
                    self.under(parts, BOX, |plan| plan.consider(maker, w, chosen, doing))?;
                }
            }
        }
        let soon: Vec<&str> = SOON.iter().filter_map(|id| Ai::of(id)).map(|ai| ai.source().name).collect();
        self.under(parts, "soon", |plan| dim(plan, &format!("{}: {}.", say("Soon", "Próximamente"), soon.join(", ")), 44.0))
    }

    /// The box to choose that one: where what is asked goes; and its key, or what its program lacks, with the way to have it.
    fn consider(&mut self, maker: &'static Maker, w: f32, chosen: &Settings, doing: &Doing) -> Result<f32> {
        let (say, pad, name, key, stands) = (crate::say::<&'static str>, self.px(18.0), maker.name(), doing.key.text(), thinks::stands(maker, chosen));
        let (x, inner, there) = (2.0 * pad, w - 4.0 * pad, stands == Stands::Ready);
        let mut lines = vec![goes(maker)];
        if maker.program() {
            let line = match stands {
                // (Where to is what the button does.)
                Stands::Lacks(Trouble::SignedOut) if maker.signs() == Some(Ai::ANTIGRAVITY) => {
                    lines.push(thinks::wrong(Trouble::SignedOut, maker));
                    say("The one your PC already has is only looked at, to tell you its limits.", "La que ya tiene tu PC solo se mira, para decirte sus límites.").into()
                }
                Stands::Lacks(why) => thinks::trouble(why, maker),
                Stands::Looking => say("Looking for its sign-in…", "Buscando su sesión…").into(),
                Stands::Ready => say("Lumbi stops it if it goes to do anything by itself. What is said may stay in its own history.", "Lumbi la para si intenta hacer algo por su cuenta. Lo que se diga puede quedar en su historial.").into(),
            };
            lines.push(line);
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
        let uses = doing.minded(chosen).map(|_| Act::Mind(Mind::Use));
        let connect = say("Connect", "Conectar");
        let first = match stands {
            Stands::Ready | Stands::Looking => Some((say("Use it", "Usarla"), uses)),
            Stands::Lacks(Trouble::NoProgram) => maker.signs().and_then(accounts::setup).map(|page| (say("Get it", "Instalarla"), Some(Act::Ai(Ask::Page(page))))),
            Stands::Lacks(Trouble::SignedOut) => maker.signs().map(|ai| (if ai == Ai::ANTIGRAVITY { say("Sign in with Google", "Iniciar sesión con Google") } else { connect }, Some(Act::Ai(Ask::Connect(ai))))),
            Stands::Lacks(_) => Some((connect, uses)),
        };
        let left = match first { Some((what, act)) => self.button(what, act, x + inner, mid)? - self.px(8.0), None => x + inner };
        self.button(say("Cancel", "Cancelar"), Some(Act::Mind(Mind::Open(None))), left, mid)?;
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
        let _alone = connected();
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let none = all();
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

    /// Everybody is signed in, and nobody has a key.
    fn connected() -> std::sync::MutexGuard<'static, ()> {
        let alone = crate::feeds::ai::alone();
        // (What another test had one say of its models goes.)
        thinks::forget(Maker::of("claude_cli").unwrap(), true);
        crate::feeds::ai::suppose(None, None, &[Ai::CLAUDE, Ai::CODEX, Ai::of("grok").unwrap(), Ai::of("antigravity:2").unwrap()]);
        alone
    }

    /// The settings that go with it: Antigravity's account is one of the person's.
    fn all() -> Settings { Settings { widgets: vec![Widget::Lumbi], ai_providers: vec![Ai::of("antigravity:2").unwrap()], ..Settings::default() } }

    /// Those that aren't connected come last, under a head of their own, and none of them can be used: each says what it lacks and leads to it.
    #[test]
    fn only_who_is_connected_can_be_used() -> Result<()> {
        let _alone = connected();
        let who = |chosen: &Settings| -> Result<(Vec<&'static str>, usize)> {
            let (parts, acts, words, _) = card_of(Of::Mind, chosen, &doing(|_| ()))?;
            assert!(parts.contains(&out().to_string()));
            let ids: Vec<&'static str> = acts.iter().filter_map(|act| if let Act::Mind(Mind::Open(Some(id))) = act { Some(*id) } else { None }).collect();
            // (So many tiles are named before that head.)
            let before = words.iter().take_while(|word| *word != out() && *word != nearly()).filter(|word| MAKERS.iter().any(|m| m.name() == *word)).count();
            Ok((ids, before))
        };
        let (chosen, own) = (all(), Settings { ai_providers: vec![Ai::ANTIGRAVITY], ..all() });
        let (ids, connected) = who(&chosen)?;
        assert!(ids.len() == MAKERS.len() && connected == 10 && ids[..connected].contains(&"antigravity") && !ids[..connected].contains(&"openrouter"));
        // Of Antigravity only an account of lumbak's counts: its program isn't run for its own.
        let (ids, connected) = who(&own)?;
        assert!(connected == 7 && ids[connected] == "antigravity");
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let acts = |chosen: &Settings, id| card_of(Of::Mind, chosen, &doing(|d| d.consider(Some(id)))).map(|card| card.1);
            let lacks = acts(&own, "antigravity")?;
            assert!(lacks.contains(&Act::Ai(Ask::Connect(Ai::ANTIGRAVITY))) && !lacks.contains(&Act::Mind(Mind::Use)) && doing(|d| d.consider(Some("antigravity"))).mind(&own).is_none());
            assert!(acts(&chosen, "antigravity")?.contains(&Act::Mind(Mind::Use)));
            // Until its program has answered it can't be used, and isn't said to be out.
            crate::feeds::ai::forget(Ai::CODEX);
            assert!(!acts(&chosen, "codex_local")?.contains(&Act::Mind(Mind::Use)) && who(&chosen)?.1 == 10);
            crate::feeds::ai::suppose(None, None, &[Ai::CLAUDE, Ai::CODEX, Ai::of("grok").unwrap(), Ai::of("antigravity:2").unwrap()]);
        }
        Ok(())
    }

    /// One that was chosen and isn't connected any more stays chosen, and says so with the way back; which leaves it as it was.
    #[test]
    fn who_was_chosen_says_that_it_is_out() -> Result<()> {
        let _alone = connected();
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let gone = Settings { ai_providers: Vec::new(), lumbi_ai: "antigravity".into(), ..all() };
            let (parts, acts, words, _) = card_of(Of::Mind, &gone, &doing(|_| ()))?;
            assert!(parts == ["mind"] && acts == [Act::Mind(Mind::Off), Act::Ai(Ask::Connect(Ai::ANTIGRAVITY))] && words.contains(&out().to_string()));
            assert!(lacking(&gone) && doing(|_| ()).line(&gone).is_none());
            // By its key: it is pasted under it.
            let gone = Settings { lumbi_ai: "deepseek".into(), lumbi_model: "one".into(), lumbi_sees: true, ..all() };
            let open = Act::Mind(Mind::Open(Some("deepseek")));
            assert!(card_of(Of::Mind, &gone, &doing(|_| ()))?.1.contains(&open));
            let mut doing = doing(|d| d.consider(Some("deepseek")));
            doing.line(&gone).unwrap().paste("sk-made-up-0123456789");
            let (parts, acts, ..) = card_of(Of::Mind, &gone, &doing)?;
            assert!(parts == ["mind", BOX] && acts.contains(&Act::Mind(Mind::Use)) && acts.contains(&Act::Mind(Mind::Open(None))));
            assert!(doing.mind(&gone).unwrap() == gone && !lacking(&gone));
            doing.unmind(&gone);
        }
        Ok(())
    }

    /// Lumbi goes by the first account of each: with only the second of one, nobody comes before the others.
    #[test]
    fn who_thinks_goes_by_the_first_account() -> Result<()> {
        let _alone = connected();
        let first = |ids: &[&str]| {
            let chosen = Settings { widgets: vec![Widget::Lumbi], ai_providers: ids.iter().filter_map(|id| Ai::of(id)).collect(), ..Settings::default() };
            card_of(Of::Mind, &chosen, &doing(|_| ())).map(|card| card.1)
        };
        assert!(first(&["openrouter"])? != first(&[])? && first(&["openrouter:2"])? == first(&[])?);
        crate::lang::choose(Language::En);
        Ok(())
    }

    /// How much it thinks is offered beside its model, where it can be told; and with another model, or another who thinks, it is
    /// as it was.
    #[test]
    fn how_much_it_thinks_is_of_the_model() -> Result<()> {
        const OF: Of = Of::Mind;
        let _alone = connected();
        let one = Settings { lumbi_ai: "claude_cli".into(), lumbi_model: "opus".into(), lumbi_effort: "max".into(), ..all() };
        for (language, ..) in crate::lang::measured() {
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
        let _alone = connected();
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let none = all();
        let one = Settings { lumbi_ai: "claude_cli".into(), lumbi_model: "haiku".into(), ..none.clone() };
        let out = Settings { ai_providers: Vec::new(), ..none.clone() };
        let gone = |id: &str| Settings { lumbi_ai: id.into(), ..out.clone() };
        thinks::look(Maker::of("claude_cli").unwrap(), "haiku", || ());
        for (language, tongue) in [(Language::En, "en"), (Language::Es, "es")] {
            crate::lang::choose(language);
            for (name, chosen, box_of) in [("none", &none, None), ("program", &none, Some("antigravity")), ("key", &none, Some("anthropic")), ("one", &one, None),
                ("out", &out, Some("antigravity")), ("gone", &gone("antigravity"), None), ("gone-key", &gone("deepseek"), Some("deepseek"))] {
                let doing = doing(|d| d.consider(box_of));
                let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 2400 };
                let window = Window::new(&engine, Some(heard), "", monitor, PANE)?;
                let mut body = super::super::super::Body::new(&painter, &window, (Sheet::LUMBI, None, &doing), chosen)?;
                for down in [560.0, 1100.0] {
                    body.roll(down)?;
                    lumbak_compose::shot_of(&window, 900)?.keep(&format!("mind-{name}-{tongue}-{down}")).map_err(windows::core::Error::from)?;
                }
            }
        }
        Ok(())
    }
}
