//! The page of the AI accounts: the ones the user has, the ones there are to connect, and where they are seen. Whoever uses
//! them (the widget, the quick settings, Lumbi) only chooses among these, so nothing here sleeps, whatever is on.
use super::*;

/// The provider's state, for its row and for its box: whose the sign-in is or how its key ends, or why it can't be asked.
fn state(ai: Ai) -> String {
    let Some(known) = crate::ai::known(ai) else {
        return crate::say("Looking for its sign-in…", "Buscando su sesión…").to_string();
    };
    if let Some(fail) = known.fail {
        return super::super::reason(ai, fail);
    }
    let (name, plan) = (&known.account.name, &known.account.plan);
    match (ai.by_key(), name.is_empty()) {
        (true, true) => crate::say("With its key", "Con su clave").to_string(),
        (true, false) => format!("{} {name}", crate::say("Key ending in", "Clave que acaba en")),
        (false, true) if plan.is_empty() => crate::say("Signed in", "Con sesión").to_string(),
        (false, true) => plan.clone(),
        (false, false) if plan.is_empty() => name.clone(),
        (false, false) => format!("{name} · {plan}"),
    }
}

/// What the user has to know before adding that one.
fn hint(ai: Ai) -> Option<&'static str> {
    let say = crate::say::<&'static str>;
    match ai.source().id {
        "copilot" => Some(say("The sign-in is that of its plugin for JetBrains or Vim: VS Code hides its own.", "La sesión es la de su plugin de JetBrains o Vim: VS Code esconde la suya.")),
        "gemini" => Some(say("Only Workspace, education and Code Assist accounts say their limits.", "Solo las cuentas de Workspace, educación y Code Assist dicen sus límites.")),
        "antigravity" => Some(say("Its sign-in lasts an hour, and only Antigravity renews it: open it to have new numbers.", "Su sesión dura una hora y solo Antigravity la renueva: ábrelo para tener datos nuevos.")),
        "anthropic_admin" | "openai_admin" | "fal" => Some(say("It takes an Admin key: the others can't see what is spent.", "Hace falta una clave de administrador: las otras no ven el gasto.")),
        "zenmux" => Some(say("It takes a management key, not one for the models.", "Hace falta una clave de gestión, no una para los modelos.")),
        _ => None,
    }
}

/// Which of the providers there are to connect go by what narrows the list. (One the user has isn't offered again: here, and
/// nowhere else, is where that is decided.)
fn offered(chosen: &Settings, filter: &str) -> Vec<Ai> {
    let filter = filter.trim().to_lowercase();
    Ai::all().filter(|ai| !chosen.ai_providers.contains(ai) && ai.source().name.to_lowercase().contains(&filter)).collect()
}

impl Doing {
    /// The page of the accounts is the one shown: who is signed in may be others than the last time. (That is looked at on this PC:
    /// nobody is asked.)
    pub fn accounts(&mut self, chosen: &Settings) {
        self.unfold(Some(Of::Connect));
        crate::ai::look(chosen.ai_providers.clone(), || crate::post(crate::WM_AI));
    }
}

impl<'a> Plan<'a> {
    /// The page: the ones the user has, the ones there are to connect, and where they are seen.
    pub(in crate::bar::sheet) fn accounts(&mut self, x: f32, mut y: f32, w: f32, chosen: &Settings) -> Result<f32> {
        for of in [Of::Connected, Of::Connect, Of::Seen] {
            y = self.card(of, x, y, w, chosen)? + self.px(14.0);
        }
        Ok(y - self.px(14.0))
    }

    /// The user's, one under another in the order they are shown.
    pub(super) fn connected_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let nothing = Doing::new();
        let doing = self.doing.unwrap_or(&nothing);
        for (n, ai) in chosen.ai_providers.iter().enumerate() {
            self.under(parts, ai.source().id, |plan| plan.provider(*ai, n, w, chosen, doing))?;
        }
        Ok(())
    }

    /// The ones there are to connect, by kind. A part is a row of tiles: a box opens under its own, and the rows after it make room.
    pub(super) fn connect_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let (say, nothing) = (crate::say::<&'static str>, Doing::new());
        let doing = self.doing.unwrap_or(&nothing);
        let all = offered(chosen, doing.filter.text());
        if all.is_empty() {
            self.under(parts, "no such", |plan| {
                plan.rule(w);
                plan.word(Pen::Dim, say("There is no other provider with that name.", "No hay otro proveedor con ese nombre."), plan.px(18.0), plan.px(ROW / 2.0), w - plan.px(36.0))?;
                Ok(plan.px(ROW))
            })?;
            return Ok(());
        }
        for (is_plan, name) in [(true, say("Plans and apps", "Planes y apps")), (false, "APIs")] {
            let of: Vec<Ai> = all.iter().copied().filter(|ai| ai.source().plan == is_plan).collect();
            if of.is_empty() {
                continue;
            }
            // (The first is right under the head.)
            let air = if parts.is_empty() { 22.0 } else { 16.0 };
            self.under(parts, name, |plan| {
                if air > 16.0 { plan.rule(w); }
                plan.word(Pen::Small, name, plan.px(18.0), plan.px(air), f32::MAX)?;
                Ok(plan.px(air + 14.0))
            })?;
            for (n, row) in of.chunks(ACROSS).enumerate() {
                let tiles = row.iter().map(|ai| {
                    let lit = doing.adding == Some(*ai);
                    Tile { emblem: Emblem::Brand(*ai), name: ai.source().name.into(), lit, quiet: false, act: Act::Ai(Ask::Offer((!lit).then_some(*ai))), bar: None }
                });
                self.under(parts, format!("{name} {n}"), |plan| plan.tiles(tiles, w, true))?;
                if let Some(ai) = doing.adding.filter(|ai| row.contains(ai)) {
                    self.under(parts, BOX, |plan| plan.offer(ai, w, doing))?;
                }
            }
        }
        // (Air under the last tiles, as at their sides.)
        self.under(parts, "end", |plan| Ok(plan.px(10.0)))
    }

    /// Where they are seen, besides who only chooses among them: the bar's widget, as its own switch.
    pub(super) fn seen_parts(&self, parts: &mut Vec<Part<'a>>, w: f32, chosen: &Settings) -> Result<()> {
        let mut to = chosen.clone();
        to.turn(Widget::Ai);
        // (On with nobody signed in it isn't there: this says so before one wonders.)
        let about = match lacks(Widget::Ai, chosen, out) {
            Some(_) => crate::say("The AI usage widget. It comes out once an AI is connected.", "El widget de uso de IA. Sale en cuanto haya una IA conectada."),
            None => crate::say("The AI usage widget. Its look is chosen in Widgets.", "El widget de uso de IA. Su aspecto se elige en Widgets."),
        };
        let row = (crate::say("On the bar", "En la barra"), about, Control::Switch(chosen.has(Widget::Ai), Some(to)), true);
        self.under(parts, "bar", |plan| plan.lines(0.0, 0.0, w, &[row], true))
    }
}

impl Plan<'_> {
    /// One of the user's providers: whose it is, and at its end its buttons, each before the one after it: one place up, and away with it.
    fn provider(&mut self, ai: Ai, n: usize, w: f32, chosen: &Settings, doing: &Doing) -> Result<f32> {
        let (say, high, pad) = (crate::say::<&'static str>, self.px(ROW), self.px(18.0));
        let (mid, side) = (high / 2.0, self.px(BRAND.0));
        self.rule(w);
        self.logos.push((Emblem::Brand(ai), (pad, mid - side / 2.0), side, 1.0));
        let leaves = doing.leaving == Some(ai);
        let left = if leaves {
            // (Where the cross was is the one that does nothing: a click too many deletes no key.)
            let left = self.button(say("Cancel", "Cancelar"), Some(Act::Ai(Ask::Stay)), w - pad, mid)?;
            self.button(say("Remove", "Quitar"), Some(Act::Ai(Ask::Remove(ai))), left - self.px(8.0), mid)?
        } else {
            let mut to = chosen.clone();
            to.ai_up(ai);
            let left = self.press_sign("\u{E711}", say("Remove", "Quitar"), Some(Act::Ai(Ask::Remove(ai))), w - self.px(12.0), mid)?;
            self.press_sign("\u{E74A}", say("Move up", "Subir"), (n > 0).then_some(Act::Become(to)), left, mid)?
        };
        let (x, name) = (pad + side + self.px(14.0), ai.source().name);
        let room = left - self.px(14.0) - x;
        let about = match leaves {
            true if chosen.lumbi_ai == ai.source().id => say("Its key is deleted from this PC, and Lumbi uses it.", "Su clave se borra de este PC, y Lumbi la usa.").to_string(),
            true => say("Its key is deleted from this PC too.", "Su clave también se borra de este PC.").to_string(),
            false => state(ai),
        };
        self.name(name, "", 0.0, high);
        self.word(Pen::Face, name, x, mid - self.px(9.0), room)?;
        self.word(Pen::Dim, &about, x, mid + self.px(10.0), room)?;
        Ok(high)
    }

    /// A button with a glyph, and what it is for over it.
    fn press_sign(&mut self, sign: &str, what: &str, act: Option<Act>, right: f32, y: f32) -> Result<f32> {
        let (there, side) = (act.is_some(), self.px(30.0));
        let left = self.tool(sign, act, right, y)?;
        if there { self.tips.push((Shape { x: left, y: y - side / 2.0, w: side, h: side, r: self.px(10.0) }, what.into())); }
        Ok(left)
    }

    /// The box that adds that one: the app that has to be signed in, and whether it is; or where its key is pasted.
    fn offer(&mut self, ai: Ai, w: f32, doing: &Doing) -> Result<f32> {
        let (say, pad, name) = (crate::say::<&'static str>, self.px(18.0), ai.source().name);
        let (x, inner) = (2.0 * pad, w - 4.0 * pad);
        let (mut y, key) = (self.px(22.0), doing.key.text());
        let (title, mut lines) = match ai.source().sign {
            Sign::App { app, .. } => (crate::say(format!("It goes by the sign-in of {app} on this PC"), format!("Usa la sesión de {app} en este PC")), vec![state(ai)]),
            Sign::Key { .. } => {
                let safe = say("Windows keeps it in its Credential Manager. Only its end is shown again.", "La guarda Windows en su Administrador de credenciales. Solo se vuelve a ver su final.");
                let had = crate::ai::known(ai).filter(|k| key.is_empty() && k.fail.is_none());
                let line = match had {
                    _ if doing.lost => say("Windows didn't keep it: try again.", "Windows no la ha guardado: vuelve a intentarlo.").to_string(),
                    _ if !key.is_empty() && told_of::pasted(key).is_none() => say("That doesn't look like a key.", "Eso no parece una clave.").to_string(),
                    Some(_) => format!("{}. {}", state(ai), say("Add it with that one, or paste another.", "Añádelo con esa, o pega otra.")),
                    None => safe.to_string(),
                };
                (crate::say(format!("Paste your {name} key"), format!("Pega tu clave de {name}")), vec![line])
            }
        };
        lines.extend(hint(ai).map(str::to_string));
        self.word(Pen::Face, &title, x, y, inner)?;
        for line in &lines {
            y += self.px(20.0);
            self.word(Pen::Dim, line, x, y, inner)?;
        }
        y += self.px(18.0);
        if ai.by_key() {
            y = self.paste(x, y, inner, key)?;
        }
        let mid = y + self.px(15.0);
        let left = self.button(say("Add", "Añadir"), doing.ready(ai).then_some(Act::Ai(Ask::Add)), x + inner, mid)?;
        self.button(say("Cancel", "Cancelar"), Some(Act::Ai(Ask::Offer(None))), left - self.px(8.0), mid)?;
        if let Sign::Key { page, .. } = ai.source().sign {
            let what = say("Get a key", "Crear una clave");
            let wide = self.wide(Pen::Face, what)? + 2.0 * self.px(14.0);
            self.button(what, Some(Act::Ai(Ask::Page(page))), x + wide, mid)?;
        }
        let end = mid + self.px(15.0 + 16.0);
        // (Under what is in it.)
        self.fills.insert(0, (Shape { x: pad, y: 0.0, w: w - 2.0 * pad, h: end, r: self.px(14.0) }, RAISED));
        Ok(end + self.px(GAP))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{card_of, with};
    use super::*;
    use crate::bar::sheet::{Body, Sheet, seek};

    fn doing(change: impl FnOnce(&mut Doing)) -> Doing {
        let mut doing = Doing::new();
        doing.unfold(Some(Of::Connect));
        change(&mut doing);
        doing
    }

    /// Those, with the widget off: nothing here goes by it.
    fn off(ids: &[&str]) -> Settings { Settings { widgets: Vec::new(), ..with(ids) } }

    /// All of the page with that being done in it: its parts' names, what can be clicked, and all its words. They all fit.
    fn page(chosen: &Settings, doing: &Doing) -> Result<(Vec<String>, Vec<Act>, Vec<String>)> {
        let mut all = (Vec::new(), Vec::new(), Vec::new());
        for of in [Of::Connected, Of::Connect, Of::Seen] {
            let (parts, acts, words, _) = card_of(of, chosen, doing)?;
            (all.0.extend(parts), all.1.extend(acts), all.2.extend(words));
        }
        Ok(all)
    }

    #[test]
    fn every_provider_is_the_users_or_can_be_added_and_its_box_fits() -> Result<()> {
        let _alone = crate::ai::alone();
        for (language, ..) in Language::ALL {
            crate::lang::choose(language);
            let chosen = off(&["claude_cli", "openrouter"]);
            let (parts, acts, words) = page(&chosen, &doing(|_| {}))?;
            assert_eq!((&parts[0][..], &parts[1][..], parts.last().map(|p| &p[..])), ("claude_cli", "openrouter", Some("bar")));
            for ai in Ai::all() {
                let mine = chosen.ai_providers.contains(&ai);
                assert!(acts.contains(&Act::Ai(Ask::Offer(Some(ai)))) != mine, "{}", ai.source().id);
                assert!(words.iter().any(|w| w == ai.source().name));
                if !mine {
                    let (parts, acts, _) = page(&chosen, &doing(|d| d.offer(Some(ai))))?;
                    let at = parts.iter().position(|p| p == BOX).unwrap();
                    assert!(parts[at - 1].contains(' ') && acts.contains(&Act::Ai(Ask::Offer(None))));
                    // An app is added as it is. A key has to be given first, and there is a page where it is made.
                    assert!(acts.contains(&Act::Ai(Ask::Add)) != ai.by_key());
                    assert!(acts.iter().any(|act| matches!(act, Act::Ai(Ask::Page(page)) if page.starts_with("https://"))) == ai.by_key());
                }
            }
        }
        Ok(())
    }

    #[test]
    fn the_list_is_narrowed_by_what_is_typed() -> Result<()> {
        let chosen = off(&["claude_cli"]);
        let names = |filter: &str| offered(&chosen, filter).into_iter().map(|ai| ai.source().id).collect::<Vec<_>>();
        assert_eq!([names("moon"), names(" GEMINI "), names("claude")], [vec!["moonshot", "moonshot_cn"], vec!["gemini"], vec![]]);
        let mut doing = doing(|_| {});
        "nobody".encode_utf16().for_each(|unit| _ = doing.line(&chosen).map(|line| line.typed(unit)));
        assert!(page(&chosen, &doing)?.0.contains(&"no such".to_string()));
        // Esc: the list is whole again; and then it is the window's.
        assert_eq!([doing.undo(), doing.undo()], [true, false]);
        Ok(())
    }

    #[test]
    fn a_key_is_shown_as_dots_and_kept_when_it_is_added() -> Result<()> {
        let _alone = crate::ai::alone();
        let (chosen, ai) = (off(&["claude_cli"]), Ai::of("venice").unwrap());
        let mut doing = doing(|d| d.offer(Some(ai)));
        assert!(doing.add(&chosen).is_none());
        assert!(doing.line(&chosen).unwrap().paste("made-up-key-of-nobody-9z8y\r\n"));
        let (_, acts, words) = page(&chosen, &doing)?;
        assert!(acts.contains(&Act::Ai(Ask::Add)) && words.iter().any(|w| *w == "•".repeat(26)) && !words.iter().any(|w| w.contains("9z8y")));
        let to = doing.add(&chosen).unwrap();
        assert!(to.ai_providers == [Ai::CLAUDE, ai] && to.widgets.is_empty() && doing.adding().is_none() && doing.key.text().is_empty());
        assert_eq!(state(ai).split(' ').next_back(), Some("…9z8y"));
        // Its key goes with it, so it is asked for twice; an app is taken away at once.
        assert!(doing.remove(ai, &to).is_none());
        for (language, ..) in Language::ALL {
            crate::lang::choose(language);
            for lumbi_ai in ["", "venice"] {
                assert!(page(&Settings { lumbi_ai: lumbi_ai.into(), ..to.clone() }, &doing)?.1.contains(&Act::Ai(Ask::Stay)));
            }
        }
        assert_eq!(doing.remove(ai, &to).unwrap(), chosen);
        assert!(crate::ai::known(ai).is_none());
        assert_eq!(doing.remove(Ai::CLAUDE, &chosen).unwrap().ai_providers, []);
        Ok(())
    }

    /// One place up, but the first; and the bar's widget on and off, which is the same setting as in its own page.
    #[test]
    fn they_go_up_and_the_widget_has_its_switch() -> Result<()> {
        let to = |chosen: &Settings| -> Result<Vec<Settings>> { Ok(page(chosen, &doing(|_| {}))?.1.into_iter().filter_map(|act| if let Act::Become(to) = act { Some(to) } else { None }).collect()) };
        let all = to(&off(&["claude_cli", "codex_local"]))?;
        assert!(all.len() == 2 && all[0].ai_providers == [Ai::CODEX, Ai::CLAUDE] && all[1].has(Widget::Ai));
        assert!(!to(&with(&["claude_cli"]))?[0].has(Widget::Ai));
        Ok(())
    }

    /// One taken away leaves, those under it go up, and nothing else is painted.
    #[test]
    fn the_parts_that_stay_are_moved_and_not_painted() -> Result<()> {
        use lumbak_compose::PAINTS;
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let texts = letters(&painter);
        let doing = doing(|_| {});
        let laid = |chosen: &Settings| {
            let mut plan = Plan { doing: Some(&doing), ..Plan::new(&texts, 1.0) };
            plan.page(Tab::Accounts, chosen, SIZE.0 - SIDE).map(|end| (plan, end))
        };
        let (plan, end) = laid(&off(&["claude_cli", "codex_local", "zed"]))?;
        let mut leaf = Leaf::new(&painter, plan, SIZE.0 - SIDE, end)?;
        let from = leaf.widgets[0].place("zed").unwrap();
        let (plan, end) = laid(&off(&["claude_cli", "zed"]))?;
        leaf.tell(&painter, plan, end, false)?;
        let to = leaf.widgets[0].place("zed").unwrap();
        assert!(to.0 == from.0 - ROW && leaf.widgets[0].place("codex_local").is_none());
        // Told the same again, nothing at all. (Other tests paint too: so only what this page says has left.)
        let (plan, end) = laid(&off(&["claude_cli", "zed"]))?;
        assert!(leaf.tell(&painter, plan, end, false)?.is_empty() && PAINTS.load(Relaxed) > 0);
        Ok(())
    }

    /// With the widget off: from its card to the page, and there one is found by typing and connected; and the search leads there.
    #[test]
    fn one_is_connected_with_the_widget_off() -> Result<()> {
        let _alone = crate::ai::alone();
        crate::lang::choose(Language::En);
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let chosen = off(&[]);
        accent::tell(&painter, &chosen, true)?;
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let doing = Doing::new();
        let body = Body::new(&painter, &window, (Sheet::WIDGETS, None, &doing), &chosen)?;
        let mut sheet = Sheet { tab: Sheet::WIDGETS, seek: seek::Seek::default(), lit: None, held: None, pointer: None, hot: None, picked: None, faces: None, picker: None, hint: None, list: None, doing, body, gone: Vec::new(), window };
        let h = sheet.window.hwnd();
        let place = |sheet: &Sheet, act: Act| sheet.body.page.leaf.spots.iter().position(|(_, a)| *a == act).map(Place::Page).unwrap();
        sheet.widget(&painter, &chosen, Widget::Ai)?;
        let manage = place(&sheet, Act::Ai(Ask::Accounts));
        sheet.press(&painter, &chosen, manage)?;
        assert!(sheet.tab == Sheet::ACCOUNTS && sheet.doing.unfolded == Some(Of::Connect));
        // What is typed narrows them, with no click.
        for unit in "zed".encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &chosen)?; }
        assert!(sheet.tab == Sheet::ACCOUNTS && sheet.doing.filter.text() == "zed");
        let zed = place(&sheet, Act::Ai(Ask::Offer(Ai::of("zed"))));
        sheet.press(&painter, &chosen, zed)?;
        let Said::Chosen(to, true) = sheet.hear(&Event::Key(h, 0x0D), &painter, &chosen)? else { panic!("it is connected with Enter") };
        assert!(to.ai_providers == [Ai::of("zed").unwrap()] && to.widgets.is_empty());
        sheet.tell(&painter, &to)?;
        // And from anywhere, by what it is called.
        for asked in ["account", "provider", "api key"] {
            sheet.turn(&painter, &to, 3)?;
            for unit in asked.encode_utf16() { sheet.hear(&Event::Char(h, unit), &painter, &to)?; }
            let first = sheet.doing.found.first().map(|one| one.called());
            sheet.hear(&Event::Key(h, 0x0D), &painter, &to)?;
            assert!(sheet.tab == Sheet::ACCOUNTS, "{asked}: {first:?}");
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): with none, with one, with many, narrowed, and with a box open; and the bar's card.
    #[test]
    fn how_it_looks() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
        let _alone = crate::ai::alone();
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        accent::tell(&painter, &Settings::default(), true)?;
        const MANY: [&str; 7] = ["claude_cli", "codex_local", "openrouter", "cursor", "deepseek", "elevenlabs", "zed"];
        let key = Ai::of("openrouter").unwrap();
        let shot = |name: &str, (tab, doing): (usize, &Doing), chosen: &Settings, scale: f32, downs: &[f32]| -> Result<()> {
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let own = window.scale();
            let size = window.fit(SIZE.0 * scale / own, SIZE.1 * scale / own);
            let mut body = Body::sized(&painter, &window, (size, scale), (tab, None, doing), chosen)?;
            for down in downs {
                body.roll(down * scale)?;
                lumbak_compose::shot_of(&window, 900)?.keep(&format!("accounts-{name}-{}-{down}", scale * 100.0)).map_err(windows::core::Error::from)?;
            }
            Ok(())
        };
        for (language, tongue) in [(Language::En, "en"), (Language::Es, "es")] {
            crate::lang::choose(language);
            // (What is known of the made-up ones.)
            let (many, none) = (off(&MANY), off(&[]));
            for id in ["openrouter", "deepseek", "elevenlabs"] { crate::ai::keep(Ai::of(id).unwrap(), "made-up-key-of-nobody-9z8y"); }
            crate::ai::look(many.ai_providers.clone(), || ());
            std::thread::sleep(std::time::Duration::from_millis(200));
            for scale in [1.0, 1.5] {
                let at = |name: &str| format!("{name}-{tongue}");
                shot(&at("none"), (Sheet::ACCOUNTS, &doing(|_| {})), &none, scale, &[0.0, 2000.0])?;
                shot(&at("one"), (Sheet::ACCOUNTS, &doing(|_| {})), &with(&["claude_cli"]), scale, &[0.0])?;
                shot(&at("many"), (Sheet::ACCOUNTS, &doing(|_| {})), &many, scale, &[0.0, 400.0, 2000.0])?;
                shot(&at("leaving"), (Sheet::ACCOUNTS, &doing(|d| d.leaving = Some(key))), &many, scale, &[0.0])?;
                shot(&at("app"), (Sheet::ACCOUNTS, &doing(|d| d.offer(Some(Ai::CODEX)))), &with(&["claude_cli"]), scale, &[60.0])?;
                shot(&at("key"), (Sheet::ACCOUNTS, &doing(|d| d.offer(Ai::of("zai")))), &with(&["claude_cli"]), scale, &[120.0])?;
                let mut typed = doing(|_| {});
                "mi".encode_utf16().for_each(|unit| _ = typed.line(&none).map(|line| line.typed(unit)));
                shot(&at("typed"), (Sheet::ACCOUNTS, &typed), &none, scale, &[0.0])?;
                let mut card = Doing::new();
                card.unfold(Some(Of::Widget(Widget::Ai)));
                for (name, chosen) in [("card", with(&MANY)), ("card-off", many.clone()), ("card-none", with(&[]))] {
                    shot(&at(name), (Sheet::WIDGETS, &card), &chosen, scale, &[60.0])?;
                }
            }
        }
        Ok(())
    }
}
