//! How much is used of what the user has with each provider of AI, as its widget tells it: on the pill, by its logo, the
//! limit that matters most of the ones chosen for it; and in the panel whose each is and all its limits, with when each
//! starts anew, in pages if they don't fit. Where the numbers come from is `crate::ai`'s; what of them is said,
//! `lumbak_core::ai`'s.
use crate::bar::*;
use crate::bar::widget::{BREAK, EDGE, HEAD, Has, Mark, Of, Row, Says, Value};
use lumbak_compose::{Level, logo};
use lumbak_core::ai::{self as told_of, Ai, Fail, Limit, MONTH, SESSION, Sign, Usage, WEEK, When, tightest, when};
use lumbak_core::blocks::Kind;
use lumbak_core::settings::{AiShows, ValueLook, Widget};
use windows::core::w;

/// A provider's line, which says whose the plan is; and from it to its first limit.
const WHOSE: f32 = 20.0;
const CLOSER: f32 = 10.0;
/// From one of its limits to the next: well less than to another provider.
const NEXT: f32 = 4.0;
/// What a limit takes: with one line under its bar, and with two.
const LIMIT: [f32; 2] = [46.0, 56.0];
/// Its logo, and from it to the name.
const BRAND: f32 = 16.0;
const NAME: f32 = 8.0;
/// The highest it is before it goes in pages.
const PAGE: f32 = 460.0;
/// An amount's line; the pages' foot, and in it the buttons at each side of "1 / 3", as far from its middle.
const SUM: f32 = 20.0;
const FOOT: f32 = 26.0;
const TURN: (f32, f32, f32) = (34.0, 24.0, 28.0);

/// Between the account and its plan.
const DOT: &str = " · ";

/// A provider's logo, in its own colour or in the words', with so much of it seen.
pub fn brand(dc: &Context, ai: Ai, at: (f32, f32), wide: f32, seen: f32) -> Result<()> {
    let own = |tint: u32| Color { A: 255, R: (tint >> 16) as u8, G: (tint >> 8) as u8, B: tint as u8 };
    logo(dc, ai.source().logo, at, wide, Color { A: (255.0 * seen) as u8, ..ai.source().tint.map_or(WHITE, own) })
}

/// An amount, as the user's language writes it. `brief`: for the pill.
fn amount(limit: &Limit, brief: bool) -> Option<String> {
    Some(told_of::amount(limit.used, limit.unit?, brief, crate::lang::spanish()))
}

/// What a limit is called: by its name, or how long its window is.
fn title(limit: &Limit) -> String {
    if let Some((english, spanish)) = limit.name {
        return crate::say(english, spanish).to_string();
    }
    // (Beside a long name there is room for no more than "7 d".)
    let brief = limit.model.as_ref().is_some_and(|model| model.chars().count() > 8);
    let long = match limit.long {
        Some(minutes @ (SESSION | WEEK)) if brief => if minutes == WEEK { "7 d" } else { "5 h" }.to_string(),
        Some(SESSION) => crate::say("5 hours", "5 horas").to_string(),
        Some(WEEK) => crate::say("Week", "Semana").to_string(),
        Some(MONTH) => crate::say("Month", "Mes").to_string(),
        Some(1440) => crate::say("Day", "Día").to_string(),
        Some(minutes) if minutes % (24 * 60) == 0 => format!("{} {}", minutes / (24 * 60), crate::say("days", "días")),
        Some(minutes) if minutes % 60 == 0 => format!("{} h", minutes / 60),
        Some(minutes) => format!("{minutes} min"),
        None => crate::say("Limit", "Límite").to_string(),
    };
    match (&limit.model, limit.long) {
        (Some(model), None) => model.clone(),
        (Some(model), Some(_)) => format!("{long}, {model}"),
        (None, _) => long,
    }
}

/// When that is, `left` seconds from `now`: "in 2 h 14 min", "Thu 09:00", "12 Dec". `about`: what goes before it, if it is
/// only more or less then.
fn moment(now: i64, left: i64, about: &str) -> String {
    let at = || crate::lang::local(now + left);
    match when(left) {
        When::In(0, minutes) => format!("{} {about}{minutes} min", crate::say("in", "en")),
        When::In(hours, 0) => format!("{} {about}{hours} h", crate::say("in", "en")),
        When::In(hours, minutes) => format!("{} {about}{hours} h {minutes} min", crate::say("in", "en")),
        When::Day => format!("{about}{} {}", crate::lang::date(&at(), w!("ddd")), crate::lang::time(Some(&at()), false)),
        When::Date => format!("{about}{}", crate::lang::date(&at(), w!("d MMM"))),
    }
}

/// What is under a limit's bar: when it starts anew; and under that, if it ends before.
fn words(limit: &Limit, now: i64) -> String {
    let mut words = match limit.resets {
        Some(at) => format!("{} {}", crate::say("Resets", "Se reinicia"), moment(now, at - now, "")),
        None if limit.used == 0.0 => crate::say("Not used yet", "Sin usar todavía").to_string(),
        None => String::new(),
    };
    let ends = if limit.told(AiShows::Used) == Some(100) {
        Some(crate::say("Limit reached", "Límite alcanzado").to_string())
    } else {
        limit.runs_out(now).map(|left| format!("{} {}", crate::say("Runs out", "Se agota"), moment(now, left, "~")))
    };
    if let Some(ends) = ends {
        words = if words.is_empty() { ends } else { format!("{words}\n{ends}") };
    }
    words
}

/// How high its line is, unscaled: an amount is only words.
fn high(limit: &Limit, now: i64) -> f32 {
    match limit.unit {
        Some(_) => SUM,
        None => LIMIT[usize::from(words(limit, now).contains('\n'))],
    }
}

/// Why its numbers aren't of now, and what the user can do about it.
pub fn reason(ai: Ai, fail: Fail) -> String {
    let name = ai.source().name;
    let app = match ai.source().sign {
        Sign::App { app, .. } => app,
        Sign::Key { .. } => match fail {
            Fail::SignedOut => return crate::say("There is no key for it", "No tiene clave").to_string(),
            Fail::Rejected => return crate::say(format!("{name} turned the key down"), format!("{name} no acepta la clave")),
            _ => name,
        },
    };
    match fail {
        // (The first is the program's own, and the others are signed in to from here.)
        Fail::SignedOut | Fail::Expired if ai.number() > 1 => crate::say("Not signed in", "Sin sesión iniciada").to_string(),
        Fail::Old => crate::say(format!("Update {app} to see its limits"), format!("Actualiza {app} para ver sus límites")),
        Fail::Expired => crate::say(format!("Sign-in expired: open {app} to renew it"), format!("Sesión caducada: abre {app}")),
        Fail::Rejected | Fail::SignedOut => crate::say(format!("Sign in again in {app}"), format!("Vuelve a iniciar sesión en {app}")),
        Fail::Busy => crate::say(format!("{name} asks to wait a few minutes"), format!("{name} pide esperar unos minutos")),
        Fail::Offline => crate::say(format!("No connection with {name}"), format!("Sin conexión con {name}")),
        Fail::Answer(code) => crate::say(format!("{name} answered with error {code}"), format!("{name} respondió con el error {code}")),
        Fail::Unexpected => crate::say(format!("Could not read {name}'s limits"), format!("No se pudieron leer los límites de {name}")),
        Fail::Empty => crate::say("This account has no limits to show", "Esta cuenta no tiene límites que mostrar").to_string(),
    }
}

impl Bar {
    /// These are the plans as last read (one that hasn't been isn't among them), and `levels` how far the rings are filled.
    pub fn plans(&mut self, painter: &Painter, plans: &[(Ai, Usage)], levels: &[(Ai, Level)], since: Option<i64>, now: i64) -> Result<()> {
        let (look, shows) = (self.chosen.ai_look, self.chosen.ai_shows);
        let value = |(ai, usage): &(Ai, Usage)| {
            let limit = tight(usage, now);
            let part = limit.as_ref().and_then(|l| l.told(shows));
            Value {
                mark: Mark::Logo(*ai),
                says: match limit.as_ref().and_then(|l| amount(l, true)) {
                    Some(amount) => Says::One(amount, Of::Sum),
                    None => Says::One(part.map_or("–".to_string(), |part| format!("{part}%")), Of::Hundred),
                },
                level: levels.iter().find(|l| look == ValueLook::Rings && l.0 == *ai && part.is_some()).map(|l| &l.1),
                chart: Vec::new(),
                old: usage.fail.is_some(),
            }
        };
        let pill = if self.chosen.has(Widget::Ai) { self.chosen.ai_pill() } else { Vec::new() };
        let mut values: Vec<Value> = plans.iter().filter(|(ai, _)| pill.contains(ai)).map(value).collect();
        // With none of them on it the pill is still the way to the panel: the first says so for all.
        if values.is_empty() && self.chosen.has(Widget::Ai) {
            values.extend(plans.first().map(value));
        }
        self.tell_pill(Widget::Ai, painter, look, values)?;
        let known: Vec<(String, String)> = plans.iter().filter_map(|(ai, usage)| {
            let limit = tight(usage, now)?;
            Some((self.chosen.ai_told(*ai), amount(&limit, true).or_else(|| Some(format!("{}%", limit.told(shows)?)))?))
        }).collect();
        self.brief_told(lumbak_core::quick::Tile::Ai, quick::brief::widgets::ai((!self.chosen.ai_providers.is_empty()).then_some(&known[..])));
        let rings = plans.iter().map(|(ai, usage)| {
            let part = tight(usage, now).and_then(|limit| limit.told(shows));
            center::Gauge { on: center::On::Brand(*ai), part: part.map(|part| part as f32 / 100.0), low: false }
        });
        self.gauges.tell(lumbak_core::mac::Card::Ai, rings.collect());
        self.in_start(Kind::Ai, |bar| bar.limits(painter, plans, since, now))?;
        self.in_subview(Widget::Ai, |bar| bar.limits(painter, plans, since, now))?;
        if self.grown(Widget::Ai) { self.limits(painter, plans, since, now) } else { Ok(()) }
    }

    /// The panel shows this: for each provider whose plan it is, why its numbers are not of now if they aren't, and each
    /// limit; if they don't all fit, those of its page. The oldest of them is of `since`. Before it opens, and while it is open.
    pub fn limits(&mut self, painter: &Painter, plans: &[(Ai, Usage)], since: Option<i64>, now: i64) -> Result<()> {
        const OF: Widget = Widget::Ai;
        let (mut board, shows, inner, head) = (self.begin_lines(OF), self.chosen.ai_shows, self.inner(), self.px(HEAD));
        // (Two in one place, so that only the second changes.)
        let told = if shows == AiShows::Left { crate::say("Left", "Queda") } else { crate::say("Used", "Usado") };
        let told = since.map_or(told.to_string(), |at| format!("{told}{DOT}{}", crate::lang::time(Some(&crate::lang::local(at)), false)));
        // (Under a head that has the title, with nobody to tell of there is nothing to say how it is told.)
        let from = if !self.headed() { 0 } else if plans.is_empty() { 2 } else { 1 };
        for (key, tall) in [("", 0.0), (&*told, head)].into_iter().skip(from) {
            let line = board.take(key).map_or_else(|| self.words(OF, key, (tall, head, 0.0), |dc| {
                if key.is_empty() {
                    return self.face.draw(dc, crate::say("AI usage", "Uso de IA"), 0.0, 0.0, f32::MAX);
                }
                self.dim.draw(dc, &told, if self.headed() { 0.0 } else { self.head_end() - self.dim.measure(&told)?.0 }, 0.0, f32::MAX)
            }), Ok)?;
            board.push(line);
        }
        let (pages, foot) = self.split(plans, now);
        // (A block of Start's has one, whatever page the panel is at.)
        let page = if self.framed.is_some() && !self.headed() { 0 } else { self.page.min(pages.len() - 1) };
        if self.framed.is_none() || self.headed() {
            (self.pages, self.page) = (pages.len(), page);
        }
        for (n, (ai, usage)) in plans[pages[page].clone()].iter().enumerate() {
            let (id, name, account) = (ai.id(), self.chosen.ai_told(*ai), &usage.account);
            let (key, over) = (format!("{id}\n{name}\n{}\n{}", account.name, account.plan), if n > 0 { self.px(BREAK) } else { 0.0 });
            let mut whose = board.take(&key).map_or_else(|| self.words(OF, &key, (self.px(WHOSE), self.px(WHOSE), over), |dc| {
                let (logo_w, name_x) = (self.px(BRAND), self.px(BRAND + NAME));
                brand(dc, *ai, (0.0, ((self.face.measure(&name)?.1 - logo_w) / 2.0).round()), logo_w, 1.0)?;
                // The plan whole, and the account as far as there is room, up to it.
                let plan = if account.name.is_empty() || account.plan.is_empty() { account.plan.clone() } else { format!("{DOT}{}", account.plan) };
                let plan_x = inner - self.dim.measure(&plan)?.0;
                self.dim.draw(dc, &plan, plan_x, 0.0, f32::MAX)?;
                // (With a long name of the user's own there may be none left for whose it is.)
                let named = self.face.measure(&name)?.0.min(plan_x - name_x - self.px(EDGE));
                self.face.draw(dc, &name, name_x, 0.0, named)?;
                let room = plan_x - name_x - named - self.px(EDGE);
                if room < self.px(EDGE) {
                    return Ok(());
                }
                self.dim.draw(dc, &account.name, plan_x - self.dim.measure(&account.name)?.0.min(room), 0.0, room)
            }), Ok)?;
            whose.over(over);
            board.push(whose);
            if let Some(why) = usage.fail.map(|fail| reason(*ai, fail)) {
                let key = format!("{id}!{why}");
                let line = board.take(&key).map_or_else(|| self.words(OF, &key, (self.px(WHOSE), self.px(WHOSE), self.px(CLOSER) / 2.0), |dc| self.dim.draw(dc, &why, 0.0, 0.0, inner)), Ok)?;
                board.push(line);
            }
            for (nth, limit) in usage.limits.iter().map(|l| l.at(now)).enumerate() {
                let (title, over) = (title(&limit), self.px(if nth == 0 { CLOSER } else { NEXT }));
                let key = format!("{id}/{nth}/{title}"); // (two may be called the same)
                // An amount is a line of words: what it is, and at the other end how much.
                if let Some(much) = amount(&limit, false) {
                    let key = format!("{key}/{much}");
                    let mut row = board.take(&key).map_or_else(|| self.words(OF, &key, (self.px(SUM), self.px(SUM), over), |dc| {
                        let much_x = inner - self.face.measure(&much)?.0;
                        self.dim.draw(dc, &title, 0.0, 0.0, much_x - self.px(EDGE))?;
                        self.face.draw(dc, &much, much_x, 0.0, f32::MAX)
                    }), Ok)?;
                    row.age(usage.fail.is_some())?;
                    board.push(row);
                    continue;
                }
                let mut row = match board.take(&key) {
                    Some(row) => row,
                    None => self.full(OF, painter, &key, &title, over)?,
                };
                let mark = limit.pace(shows, now).filter(|_| self.chosen.ai_pace).map(|at| (at, limit.told(AiShows::Used) == Some(100) || limit.runs_out(now).is_some()));
                self.fill_up(&mut row, limit.told(shows), mark, &words(&limit, now))?;
                row.takes(self.px(high(&limit, now)));
                row.age(usage.fail.is_some())?;
                board.push(row);
            }
        }
        if foot {
            let key = format!("page {}/{}", self.page, pages.len());
            let row = board.take(&key).map_or_else(|| self.foot(painter, &key, pages.len()), Ok)?;
            board.push(row);
        }
        let tall = self.end_lines(OF, board)?;
        self.set_button(painter, OF, tall)
    }

    /// Which of them go on each page, and whether there is a foot to turn them.
    fn split(&self, plans: &[(Ai, Usage)], now: i64) -> (Vec<std::ops::Range<usize>>, bool) {
        let high = |(_, usage): &(Ai, Usage)| {
            let limits: f32 = usage.limits.iter().map(|l| self.px(NEXT) + self.px(high(&l.at(now), now))).sum();
            limits + self.px(CLOSER) + self.px(BREAK) + self.px(WHOSE) + if usage.fail.is_some() { self.px(WHOSE) + self.px(CLOSER) } else { 0.0 }
        };
        let tall: Vec<f32> = plans.iter().map(high).collect();
        // (A panel as high as the screen is no longer looked at in one go.)
        let room = if self.headed() { self.lines_room().min(self.px(PAGE)) } else { self.tallest().min(self.px(PAGE)) - 2.0 * self.px(EDGE) } - self.px(HEAD);
        // (Alone it is squeezed as far as it can be, as the load's is. And a block rolls.)
        if plans.len() < 2 || self.framed.is_some() && !self.headed() || tall.iter().sum::<f32>() <= room {
            return (told_of::pages(&tall, f32::MAX), false);
        }
        (told_of::pages(&tall, room - self.px(FOOT) - self.px(BREAK)), true)
    }

    /// "‹ 1 / 3 ›", with the light over its buttons.
    fn foot(&self, painter: &Painter, key: &str, of: usize) -> Result<Row> {
        let (at, high) = (self.page, self.px(FOOT));
        let mut row = self.words(Widget::Ai, key, (high, high, self.px(BREAK)), |dc| {
            let draw = |text: &str, middle: f32, face: &Text| {
                let (w, h) = face.measure(text)?;
                face.draw(dc, text, (middle - w / 2.0).round(), ((high - h) / 2.0).round(), f32::MAX)
            };
            draw(&format!("{} / {of}", at + 1), self.inner() / 2.0, &self.dim)?;
            let arrow = self.glyph_small(painter)?;
            for (next, sign) in [(false, "\u{E76B}"), (true, "\u{E76C}")] {
                let to = self.turn_button(next, self.inner());
                let faint = arrow.tinted(Color { A: if self.turns(next, of) { 200 } else { 60 }, ..WHITE });
                draw(sign, to.x + to.w / 2.0, &faint)?;
            }
            Ok(())
        })?;
        let light = Plate::new(painter, self.turn_button(true, self.inner()), Color { A: 22, ..WHITE })?.hidden()?;
        row.piece.surface.visual().Children()?.InsertAtTop(light.visual())?;
        row.has = Has::Foot(light, None);
        Ok(row)
    }

    pub(in crate::bar) fn glyph_small(&self, painter: &Painter) -> Result<Text> {
        if self.flat() { Text::plain_glyphs(painter, self.px(11.0), WHITE) } else { Text::glyphs(painter, self.px(11.0), WHITE) }
    }

    fn turns(&self, next: bool, of: usize) -> bool {
        if next { self.page + 1 < of } else { self.page > 0 }
    }

    /// The button to the page before, or the next, in a foot so wide.
    fn turn_button(&self, next: bool, inner: f32) -> Shape {
        let (w, h, away) = (self.px(TURN.0), self.px(TURN.1), self.px(TURN.2));
        let middle = inner / 2.0;
        Shape { x: if next { middle + away } else { middle - away - w }, y: ((self.px(FOOT) - h) / 2.0).round(), w, h, r: self.round(TURN.1 / 2.0) }
    }

    /// Which of the foot's buttons is at that point of the screen's window: to the next page, or to the one before.
    pub(in crate::bar) fn page_button(&self, x: f32, y: f32) -> Option<bool> {
        let (left, top, inner) = self.foot_at().filter(|_| self.pages > 1)?;
        [false, true].into_iter().find(|next| {
            let b = self.turn_button(*next, inner);
            self.turns(*next, self.pages) && x >= left + b.x && x < left + b.x + b.w && y >= top + b.y && y < top + b.y + b.h
        })
    }

    /// Where the panel is, while it is open: its own, or the quick settings' with it inside.
    fn plans_at(&self) -> Option<Shape> {
        if self.widget_viewed() == Some(Widget::Ai) { Some(self.panel_at(Panel::Quick)) } else { self.grown(Widget::Ai).then(|| self.panel_at(Panel::Widget(Widget::Ai))) }
    }

    /// Where its foot is, and how wide.
    fn foot_at(&self) -> Option<(f32, f32, f32)> {
        if self.widget_viewed() == Some(Widget::Ai) {
            return self.lines_end().map(|(x, end, inner)| (x, end - self.px(FOOT), inner));
        }
        let at = self.plans_at()?;
        Some((at.x + self.px(EDGE), at.y + at.h - self.px(EDGE) - self.px(FOOT), self.inner()))
    }

    /// Whether the pointer there is over the panel, and it has pages to turn.
    pub fn pages_at(&self, x: f32, y: f32) -> bool {
        self.pages > 1 && self.plans_at().is_some_and(|at| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h)
    }

    /// The light of the foot is over that button, or out.
    pub(in crate::bar) fn point_page(&mut self, on: Option<bool>) -> Result<()> {
        let inner = self.foot_at().map_or(0.0, |at| at.2);
        let to = on.map(|next| self.turn_button(next, inner));
        let Some(Has::Foot(light, lit)) = self.foot_of(Widget::Ai) else { return Ok(()) };
        if *lit == on {
            return Ok(());
        }
        if let Some(to) = to {
            if lit.is_some() { light.go(to)? } else { light.put(to)? }
        }
        if lit.is_some() != on.is_some() {
            light.fade(if on.is_some() { 1.0 } else { 0.0 })?;
        }
        *lit = on;
        Ok(())
    }

    /// The panel goes to the next page, or to the one before, if there is one. (It has to be told again: `limits`.)
    pub fn turn_page(&mut self, next: bool) -> bool {
        let turns = self.plans_at().is_some() && self.turns(next, self.pages);
        if turns {
            self.page = if next { self.page + 1 } else { self.page - 1 };
        }
        turns
    }
}

/// What matters most of it now: its tightest limit.
fn tight(usage: &Usage, now: i64) -> Option<Limit> {
    let limits: Vec<Limit> = usage.limits.iter().map(|l| l.at(now)).collect();
    tightest(&limits).cloned()
}

/// And as a part of 100, if it is one.
pub fn told(usage: &Usage, shows: AiShows, now: i64) -> Option<u32> {
    tight(usage, now)?.told(shows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::widget::{CHART, WIDE};
    use lumbak_core::settings::Language;

    /// 2026-11-27, half past two in the world's time: a Friday wherever it is.
    const NOW: i64 = 1_795_789_800;
    const HOUR: i64 = 3600;

    fn limit(used: f64, left: Option<i64>) -> Limit {
        Limit::new(WEEK, used, left.map(|left| NOW + left))
    }

    /// In every language, one after the other.
    fn in_each(check: impl Fn(Language) -> Result<()>) -> Result<()> {
        crate::lang::measured().into_iter().try_for_each(|(language, ..)| {
            crate::lang::choose(language);
            check(language)
        })
    }

    #[test]
    fn whatever_is_said_of_a_limit_fits_beside_and_under_its_bar() -> Result<()> {
        let engine = Engine::new()?;
        let dim = Text::new(&Painter::new(&engine)?, 12.5, 400, WHITE)?;
        in_each(|_| {
            for left in [HOUR, 23 * HOUR + 59 * 60, 5 * 24 * HOUR, 6 * 24 * HOUR, 30 * 24 * HOUR] {
                let tallest = words(&Limit { long: Some(60 * 24 * 31), ..limit(99.0, Some(left)) }, NOW);
                assert!(dim.measure(&tallest)?.1 + 14.0 <= LIMIT[1], "{tallest}");
                for line in words(&Limit { long: Some(60 * 24 * 31), ..limit(99.0, Some(left)) }, NOW).lines() {
                    assert!(crate::lang::fits(line, dim.measure(line)?.0, WIDE - 2.0 * EDGE - CHART), "{line}");
                }
            }
            for model in [None, Some("Opus"), Some("Sonnet"), Some("Haiku"), Some("Gemini"), Some("Claude/GPT")] {
                for long in [SESSION, WEEK] {
                    let title = title(&Limit { long: Some(long), model: model.map(str::to_string), ..limit(0.0, None) });
                    assert!(crate::lang::fits(&title, dim.measure(&title)?.0, CHART - 8.0), "{title}");
                }
            }
            for ai in Ai::all() {
                for fail in [Fail::SignedOut, Fail::Expired, Fail::Rejected, Fail::Busy, Fail::Offline, Fail::Answer(503), Fail::Unexpected, Fail::Empty, Fail::Old] {
                    assert!(crate::lang::fits(&reason(ai, fail), dim.measure(&reason(ai, fail))?.0, WIDE - 2.0 * EDGE), "{}", reason(ai, fail));
                }
            }
            Ok(())
        })
    }

    /// Fourteen providers on a monitor that isn't there: four are on the pill, and the rest are found turning the panel's
    /// pages, by the buttons that are there and no others.
    #[test]
    fn the_pill_has_four_and_the_panel_all_of_them_in_pages() -> Result<()> {
        let (engine, all) = (Engine::new()?, Ai::all().take(14).collect::<Vec<_>>());
        let painter = Painter::new(&engine)?;
        let chosen = lumbak_core::settings::Settings { widgets: vec![Widget::Ai], ai_providers: all.clone(), ..Default::default() };
        let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, &chosen)?;
        bar.set(&chosen)?;
        let money = Limit { unit: Some(told_of::Unit::Usd), ..limit(12.5, None) };
        let of = |many: usize, fail| all[..many].iter().map(|ai| (*ai, Usage { account: Default::default(), limits: vec![limit(40.0, Some(HOUR)), money.clone()], fail })).collect::<Vec<_>>();
        bar.plans(&painter, &of(1, None), &[], Some(NOW), NOW)?;
        let one = bar.widget_wide(Widget::Ai);
        bar.plans(&painter, &of(4, None), &[], Some(NOW), NOW)?;
        let four = bar.widget_wide(Widget::Ai);
        bar.plans(&painter, &of(14, None), &[], Some(NOW), NOW)?;
        assert!(one > 0.0 && four > 3.0 * one && bar.widget_wide(Widget::Ai) == four);
        // (Four with much to say of each don't make a panel as tall as the screen.)
        let much: Vec<_> = of(4, None).into_iter().map(|(ai, u)| (ai, Usage { limits: u.limits.iter().cycle().take(6).cloned().collect(), ..u })).collect();
        bar.limits(&painter, &much, Some(NOW), NOW)?;
        assert!(bar.pages > 1 && bar.panel_at(Panel::Widget(Widget::Ai)).h <= bar.px(PAGE) + 1.0);
        // Another number moves nothing.
        bar.limits(&painter, &of(14, None), Some(NOW), NOW)?;
        bar.open(Some(Panel::Widget(Widget::Ai)))?;
        assert!(bar.pages > 1 && bar.panel_at(Panel::Widget(Widget::Ai)).h <= bar.tallest());
        let button = |bar: &Bar, next: bool| {
            let (at, b) = (bar.panel_at(Panel::Widget(Widget::Ai)), bar.turn_button(next, bar.inner()));
            bar.hit(at.x + bar.px(EDGE) + b.x + b.w / 2.0, at.y + at.h - bar.px(EDGE) - bar.px(FOOT) + b.y + b.h / 2.0)
        };
        assert!(button(&bar, false) != Some(Hit::Page(false)) && !bar.turn_page(false));
        for page in 1..bar.pages {
            assert!(button(&bar, true) == Some(Hit::Page(true)) && bar.turn_page(true));
            // (One of them fails meanwhile, which takes a line more.)
            bar.limits(&painter, &of(14, (page == 1).then_some(Fail::Offline)), Some(NOW), NOW)?;
            assert_eq!(bar.page, page);
        }
        bar.limits(&painter, &of(14, None), Some(NOW), NOW)?;
        assert!(button(&bar, true) != Some(Hit::Page(true)) && !bar.turn_page(true) && button(&bar, false) == Some(Hit::Page(false)));
        // The button in its head is where it is painted, at the same place on every page.
        let (widget, at) = bar.head_button().unwrap();
        assert!(widget == Widget::Ai && bar.hit(at.x + at.w / 2.0, at.y + at.h / 2.0) == Some(Hit::Again) && bar.tells(Hit::Again));
        // Fewer: they fit, and there is nothing to turn.
        bar.limits(&painter, &of(2, None), Some(NOW), NOW)?;
        assert!((bar.page, bar.pages) == (0, 1) && button(&bar, false) != Some(Hit::Page(false)));
        Ok(())
    }

    /// In the quick settings it goes by pages too, by the same buttons and none of it rolls. Back there it is at the page it was left at.
    #[test]
    fn in_the_quick_settings_it_has_pages_too() -> Result<()> {
        use super::quick::subview::tests as sub;
        let mut t = sub::open(sub::chosen(lumbak_core::settings::Look::Islands, Edge::Bottom), 1.0, (1000, 700))?;
        t.bar.quick_view(lumbak_core::quick::Tile::Ai);
        sub::tell(&mut t, 3)?;
        let all: Vec<_> = Ai::all().take(9).map(|ai| (ai, Usage { account: Default::default(), limits: vec![limit(40.0, Some(HOUR)), limit(70.0, Some(5 * HOUR))], fail: None })).collect();
        t.bar.plans(&t.painter, &all, &[], Some(NOW), NOW)?;
        super::seen::looked_at(&t, "sub-usage-pages")?;
        assert!(t.bar.pages > 1 && t.bar.page == 0 && !t.bar.quick_rolls_at_all());
        let button = |bar: &Bar, next: bool| {
            let ((x, y, inner), at) = (bar.foot_at().unwrap(), bar.panel_at(Panel::Quick));
            let b = bar.turn_button(next, inner);
            assert!(y + bar.px(FOOT) <= at.y + at.h && x >= at.x, "it is on the panel");
            bar.hit(x + b.x + b.w / 2.0, y + b.y + b.h / 2.0)
        };
        assert!(button(&t.bar, true) == Some(Hit::Page(true)) && button(&t.bar, false) != Some(Hit::Page(false)));
        t.bar.point_page(Some(true))?;
        for page in 1..t.bar.pages {
            assert!(t.bar.turn_page(true));
            t.bar.plans(&t.painter, &all, &[], Some(NOW), NOW)?;
            assert_eq!(t.bar.page, page);
        }
        assert!(button(&t.bar, true) != Some(Hit::Page(true)) && button(&t.bar, false) == Some(Hit::Page(false)));
        t.bar.quick_back();
        sub::tell(&mut t, 3)?;
        t.bar.quick_view(lumbak_core::quick::Tile::Ai);
        assert!(t.bar.page > 0 && t.bar.page == t.bar.pages - 1);
        Ok(())
    }

    /// Two accounts of one provider, called the same and as long as can be: each has its own lines, and all of it fits.
    #[test]
    fn two_accounts_of_a_provider_have_a_line_each() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let two = ["openrouter", "openrouter:2"].map(|id| Ai::of(id).unwrap());
        let mut chosen = lumbak_core::settings::Settings { widgets: vec![Widget::Ai], ai_providers: two.to_vec(), ..Default::default() };
        let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, &chosen)?;
        let account = told_of::Account { name: "…1a2b".into(), plan: "Max".into() };
        let of = |many: usize| two[..many].iter().map(|ai| (*ai, Usage { account: account.clone(), limits: vec![limit(40.0, Some(HOUR))], fail: None })).collect::<Vec<_>>();
        let tall = |bar: &mut Bar, chosen: &lumbak_core::settings::Settings, many: usize| -> Result<f32> {
            bar.set(chosen)?;
            bar.plans(&painter, &of(many), &[], Some(NOW), NOW)?;
            bar.open(Some(Panel::Widget(Widget::Ai)))?;
            bar.limits(&painter, &of(many), Some(NOW), NOW)?;
            Ok(bar.panel_at(Panel::Widget(Widget::Ai)).h)
        };
        let (one, both) = (tall(&mut bar, &chosen, 1)?, tall(&mut bar, &chosen, 2)?);
        two.iter().for_each(|ai| chosen.ai_call(*ai, &"W".repeat(24)));
        let called = tall(&mut bar, &chosen, 2)?;
        assert!(both > one && called == both, "{one} {both} {called}");
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): the panel with two accounts of Claude's, and two of another's.
    #[test]
    fn how_several_accounts_look() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
        for (language, tongue, name) in [(Language::En, "en", "Work"), (Language::Es, "es", "Trabajo")] {
            crate::lang::choose(language);
            for scale in [1.0, 1.5] {
                let all = ["claude_cli", "claude_cli:2", "openrouter", "openrouter:2"].map(|id| Ai::of(id).unwrap());
                let mut chosen = lumbak_core::settings::Settings { widgets: vec![Widget::Ai], ai_providers: all.to_vec(), ..Default::default() };
                chosen.ai_call(all[1], name);
                let mut t = crate::bar::seen::Seen::with(chosen, scale)?;
                let account = |ai: Ai| if ai.is_claude() { ("somebody@example.com", "Max") } else { ("…1a2b", "") };
                let plans = all.map(|ai| (ai, Usage { account: told_of::Account { name: account(ai).0.into(), plan: account(ai).1.into() }, limits: vec![limit(40.0, Some(HOUR))], fail: None }));
                t.bar.plans(&t.painter, &plans, &[], Some(NOW), NOW)?;
                t.bar.limits(&t.painter, &plans, Some(NOW), NOW)?;
                t.bar.open(Some(Panel::Widget(Widget::Ai)))?;
                t.seen(&format!("plans-several-{tongue}-{}", scale * 100.0))?;
            }
        }
        Ok(())
    }

    #[test]
    fn a_limit_says_when_it_starts_anew_and_whether_it_ends_before() -> Result<()> {
        in_each(|language| {
            let say = |used, left| words(&limit(used, left), NOW);
            if language != Language::En {
                let anew = say(10.0, Some(2 * HOUR + 14 * 60));
                assert!(anew.contains("14") && !anew.contains("Resets"), "{anew}");
                return Ok(());
            }
            assert_eq!([say(0.0, None), say(54.0, None)], ["Not used yet", ""]);
            assert_eq!([say(10.0, Some(2 * HOUR + 14 * 60)), say(10.0, Some(3 * HOUR))], ["Resets in 2 h 14 min", "Resets in 3 h"]);
            assert_eq!(say(100.0, Some(14 * 60)), "Resets in 14 min\nLimit reached");
            assert!(say(10.0, Some(4 * 24 * HOUR)).starts_with("Resets Tue "));
            // Half a week gone, and four fifths of it used: a day at that pace is what is left.
            assert!(say(80.0, Some(84 * HOUR)).ends_with("\nRuns out in ~21 h"));
            Ok(())
        })
    }

    #[test]
    fn the_pill_says_the_tightest_as_it_is_now() {
        let usage = Usage { account: Default::default(), limits: vec![limit(90.0, Some(60)), limit(40.0, Some(HOUR))], fail: None };
        assert_eq!([told(&usage, AiShows::Used, NOW), told(&usage, AiShows::Left, NOW), told(&usage, AiShows::Used, NOW + 60)], [Some(90), Some(10), Some(40)]);
        // Money is part of nothing.
        assert_eq!(told(&Usage { limits: vec![Limit { unit: Some(told_of::Unit::Usd), ..limit(12.5, None) }], ..usage.clone() }, AiShows::Used, NOW), None);
        assert_eq!(told(&Usage { limits: Vec::new(), ..usage }, AiShows::Used, NOW), None);
    }
}
