//! The search of the settings: a box over the pages' names. What there is to be found is what the pages say of themselves as
//! they are laid out ([`Plan::name`]): each row, card, tile and part of a page, so nothing has to be written down twice, and
//! an option is found from the day it is there. It is all gathered with the first letter and let go with the search.
//!
//! The results are a page as the others, after the last of them. One of them leads to its page, with it in sight and lit
//! for a moment.
use lumbak_core::line_up::LineUp;
use super::*;
use crate::bar::start::written;
use lumbak_core::field::Field;
use lumbak_core::search::fold;

/// What Windows makes of Ctrl+F.
pub(super) const FIND: u16 = 0x06;
/// How many results there are at most: with more, one goes on typing.
const MOST: usize = 30;

/// Words people use that ours aren't, and what they mean here (as [`fold`] leaves them, in each language).
const ALSO: [(&str, &[&str]); 24] = [
    ("transpar", &["intensidad", "intensity", "efecto", "effect"]),
    ("borros", &["desenfoque"]),
    ("nitid", &["desenfoque"]),
    ("opaci", &["intensidad", "intensity"]),
    ("sesion", &["recuperar"]),
    ("session", &["bring back"]),
    ("restaurar", &["recuperar", "restablecer"]),
    ("restore", &["bring", "put back"]),
    ("cancion", &["musica", "suena"]),
    ("song", &["music", "playing"]),
    ("spotify", &["musica", "music"]),
    ("aviso", &["notificaciones", "avisos"]),
    ("banner", &["notifications", "notificaciones"]),
    ("tema", &["estilo", "tema"]),
    ("theme", &["style", "theme"]),
    ("consumo", &["rendimiento", "memoria"]),
    ("buscar", &["busqueda", "buscar"]),
    ("tamano", &["tamano", "ancho"]),
    ("respaldo", &["copia"]),
    ("backup", &["copy of", "copia"]),
    ("proveedor", &["cuentas de"]),
    ("provider", &["ai accounts"]),
    ("clave", &["cuentas de"]),
    ("api", &["ai accounts", "cuentas de"]),
];

/// Something of a page with a name: what is said of it, the part of the page it is in, and from where to where it is.
pub(super) struct Named {
    pub name: String,
    pub about: String,
    pub part: String,
    pub at: (f32, f32),
}

/// As it is compared: without its accents nor its hyphens (“wifi” is Wi-Fi).
fn bare(text: &str) -> String { fold(text).replace('-', "") }

/// That, and where: its page, and the card it is in with the part of it.
#[derive(Clone)]
pub struct Found {
    tab: usize,
    card: Option<(Of, Option<String>)>,
    name: String,
    /// Under its name: the page, and the part of it.
    way: String,
    /// From where to where in the page, if it is on no card.
    at: Option<(f32, f32)>,
    /// What it is found by, folded: its name; and all that is said of it.
    by: [String; 2],
}

impl Found {
    fn new(tab: usize, page: &str, card: Option<(Of, Option<String>)>, one: Named) -> Found {
        let Named { name, about, part, at } = one;
        let way = if part.is_empty() || part == name { page.to_string() } else { format!("{page} \u{203A} {part}") };
        let by = [bare(&name), bare(&format!("{way} {about}"))];
        Found { tab, at: card.is_none().then_some(at), card, name, way, by }
    }

    /// Its number among the pages, and what the Start menu says of it: its name, its page's sign, and where it is.
    pub(super) fn tab(&self) -> usize { self.tab }

    pub(in crate::bar) fn told(&self) -> (&str, Option<char>, String) {
        let page = &entries()[self.tab];
        // (Of a page, `way` is what it is about.)
        let place = if self.name == page.name { page.name } else { &self.way };
        (&self.name, page.sign.chars().next(), format!("lumbak \u{203A} {place}"))
    }

    /// The same, as it is among those.
    pub(super) fn among(&self, all: Vec<Found>) -> Option<Found> {
        all.into_iter().find(|one| one.tab == self.tab && one.name == self.name && one.way == self.way)
    }

    #[cfg(test)]
    pub fn called(&self) -> String { format!("{} ({})", self.name, self.way) }
}

/// How well what is in `by` answers to a word: less is better. None: it doesn't.
fn answers(by: &[String; 2], word: &str) -> Option<u32> {
    let starts = |text: &str, word: &str| text.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(word));
    let plain = |word: &str| {
        if by[0].starts_with(word) { Some(0) } else if starts(&by[0], word) { Some(1) } else if by[0].contains(word) { Some(3) } else if starts(&by[1], word) { Some(4) } else { None }
    };
    // (A word that is still being typed means it already.)
    let also = ALSO.iter().filter(|(said, _)| word.starts_with(said) || word.len() > 3 && said.starts_with(word)).flat_map(|(_, means)| means.iter());
    plain(word).or_else(|| also.filter(|means| by.iter().any(|by| starts(by, means) || by.contains(**means) && means.contains(' '))).map(|_| 2).next())
}

/// It is called just that, or it is a page that begins so.
fn just(one: &Found, typed: &str) -> bool {
    let (name, typed) = (bare(&one.name), typed.trim());
    name.trim() == typed || one.at.is_none() && name.starts_with(typed)
}

/// All there is to be found, for who has no such window (`Sheet::lead`): not where, so nothing is measured.
pub(in crate::bar) fn known(painter: &Painter, chosen: &Settings) -> Result<Vec<Found>> {
    let any = || Text::new(painter, 13.0, 400, WHITE);
    all(&[any()?, any()?, any()?, any()?, any()?, any()?, any()?], 0.0, SIZE.0 - SIDE, chosen)
}

/// Those of them that are called so: what is only said of one is for the settings' own search. By their places, best first.
pub(in crate::bar) fn named(all: &[Found], typed: &str) -> Vec<usize> {
    let typed = bare(typed);
    if typed.len() < 2 { return Vec::new() }
    let mut found: Vec<(bool, u32, usize)> = all.iter().enumerate().filter_map(|(at, one)| {
        let ranks = typed.split_whitespace().map(|word| answers(&one.by, word).filter(|rank| *rank < 3));
        Some((!just(one, &typed), ranks.sum::<Option<u32>>()?, at))
    }).collect();
    found.line_up();
    let mut told: Vec<usize> = Vec::new();
    for (.., at) in found {
        // (Told by their names, two alike would be one.)
        if !told.iter().any(|t| all[*t].name == all[at].name) { told.push(at); }
    }
    told
}

/// Those of `all` that have every word typed, the best first (a page or an option called just that, before all) and, of two as good, in the pages' order.
fn sift(all: &[Found], typed: &str) -> Vec<Found> {
    let typed = bare(typed);
    let mut found: Vec<(u32, &Found)> = all.iter().filter_map(|one| Some((typed.split_whitespace().map(|word| answers(&one.by, word)).sum::<Option<u32>>()?, one))).collect();
    found.line_up_by_key(|(rank, one)| (!just(one, &typed), *rank));
    let mut told: Vec<Found> = Vec::new();
    for (_, one) in found {
        if told.len() < MOST && !told.iter().any(|t| t.name == one.name && t.way == one.way) { told.push(one.clone()); }
    }
    told
}

/// All there is to be found, in the pages' order.
pub(super) fn all(texts: &[Text; 7], scale: f32, wide: f32, chosen: &Settings) -> Result<Vec<Found>> {
    let mut all = Vec::new();
    for (tab, entry) in entries().iter().enumerate() {
        // (Of a page it says what it is about.)
        all.push(Found { at: None, way: entry.about.into(), ..Found::new(tab, entry.name, None, Named { name: entry.name.into(), about: entry.about.into(), part: String::new(), at: (0.0, 0.0) }) });
        // What is under a card's head is only there while it is unfolded.
        let cards: Vec<Option<Of>> = match entry.tab {
            Tab::Widgets => Widget::OFFERED.into_iter().map(|widget| Some(Of::Widget(widget))).collect(),
            _ => vec![None],
        };
        for (n, unfolded) in cards.into_iter().enumerate() {
            let mut doing = Doing::new();
            doing.unfold(unfolded);
            let mut plan = Plan { doing: Some(&doing), ..Plan::new(texts, scale) };
            plan.page(entry.tab, chosen, wide)?;
            if n == 0 { all.extend(std::mem::take(&mut plan.named).into_iter().map(|one| Found::new(tab, entry.name, None, one))); }
            for (of, key, named) in plan.in_cards() {
                let head = super::widgets::called(of);
                for one in named {
                    // (Every head is there each time.)
                    if key.is_some() || n == 0 { all.push(Found::new(tab, entry.name, Some((of, key.clone())), Named { part: head.into(), ..one })); }
                }
            }
        }
    }
    Ok(all)
}

impl Plan<'_> {
    /// That is there, from `top` to `end`.
    pub(super) fn name(&mut self, name: &str, about: &str, top: f32, end: f32) {
        self.named.push(Named { name: name.into(), about: about.into(), part: self.section.clone(), at: (top, end) });
    }

    /// The page of the results. Where it ends.
    pub(super) fn results(&mut self, x: f32, y: f32, w: f32) -> Result<f32> {
        let found = self.doing.map_or(&[][..], |doing| &doing.found);
        if found.is_empty() {
            self.word(Pen::Face, crate::say("Nothing by that name", "No hay nada con ese nombre"), x, y + self.px(20.0), w)?;
            self.word(Pen::Dim, crate::say("Try another word.", "Prueba con otra palabra."), x, y + self.px(40.0), w)?;
            return Ok(y + self.row);
        }
        let (row, pad) = (self.px(54.0), self.px(18.0));
        self.fill(Shape { x, y, w, h: row * found.len() as f32, r: self.px(16.0) }, RAISED);
        for (n, one) in found.iter().enumerate() {
            let at = Shape { x, y: y + row * n as f32, w, h: row, r: self.px(16.0) };
            let (mid, arrow) = (at.y + row / 2.0, self.wide(Pen::Glyph, "\u{E76C}")?);
            if n > 0 { self.fill(Shape { x: x + pad, y: at.y, w: w - 2.0 * pad, h: 1.0, r: 0.0 }, Color { A: 20, ..WHITE }); }
            let room = w - 3.0 * pad - arrow;
            self.word(Pen::Face, &one.name, x + pad, mid - self.px(9.0), room)?;
            self.word(Pen::Dim, &one.way, x + pad, mid + self.px(10.0), room)?;
            self.word(Pen::Glyph, "\u{E76C}", x + w - pad - arrow, mid, f32::MAX)?;
            self.spots.push((at, Act::Go(n)));
        }
        Ok(y + row * found.len() as f32)
    }
}

/// Where the box is, on the window's side.
pub(super) fn place(scale: f32, mac: bool) -> Shape {
    let px = |v: f32| (v * scale).round();
    if mac {
        return super::macos::seek(scale);
    }
    Shape { x: px(12.0), y: px(14.0), w: px(SIDE - 24.0), h: px(34.0), r: px(10.0) }
}

/// What is typed, as it shows in the box.
pub(super) struct Line {
    line: Surface,
    caret: Plate,
    pen: Text,
    scale: f32,
}

impl Line {
    pub fn new(painter: &Painter, side: &Surface, scale: f32, mac: bool) -> Result<Line> {
        let (px, at) = (|v: f32| (v * scale).round(), place(scale, mac));
        let line = Surface::new(painter, (at.w - px(50.0)) as u32, at.h as u32)?;
        line.place(at.x + px(if mac { 32.0 } else { 38.0 }), at.y)?;
        side.visual().hold(line.visual())?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: px(8.0), w: px(2.0), h: at.h - 2.0 * px(8.0), r: px(1.0) }, accent::LIVE)?;
        caret.visual().SetOpacity(0.0)?;
        line.visual().hold(caret.visual())?;
        let line = Line { line, caret, pen: Text::new(painter, px(13.0), 400, WHITE)?, scale };
        line.say(&Field::default(), false)?;
        Ok(line)
    }

    fn say(&self, field: &Field, on: bool) -> Result<()> {
        written(&self.line, &self.caret, &self.pen, field, crate::say("Search settings", "Buscar un ajuste"), self.scale)?;
        if on { self.caret.blink() } else { self.caret.fade(0.0) }
    }
}

/// The search, while the window is open.
#[derive(Default)]
pub(super) struct Seek {
    field: Field,
    /// It has the keyboard.
    pub on: bool,
    /// The page there was before the results.
    pub before: usize,
    all: Vec<Found>,
}

impl Sheet {
    /// The box as it is now.
    pub(super) fn say_sought(&self) -> Result<()> {
        self.body.seek.say(&self.seek.field, self.seek.on)
    }

    /// The box has the keyboard, or no longer.
    pub(super) fn seeking(&mut self, on: bool) -> Result<()> {
        if std::mem::replace(&mut self.seek.on, on) == on { return Ok(()) }
        self.say_sought()
    }

    /// It is over: nothing is looked for.
    pub(super) fn sought(&mut self) -> Result<()> {
        self.doing.found = Vec::new();
        if std::mem::take(&mut self.seek.on) || !self.seek.field.text().is_empty() {
            self.seek = Seek::default();
            self.say_sought()?;
        }
        Ok(())
    }

    /// What is lit is so by the keys, and not for being under a pointer that rests there.
    pub(super) fn keyed(&self) -> bool {
        matches!(self.hot, Some(Place::Page(_))) && !self.pointer.is_some_and(|(x, y)| self.body.at(x, y) == self.hot)
    }

    /// A letter for the box, wherever the keyboard was: the results come in place of the page, and with none left it comes back.
    pub(super) fn look_for(&mut self, painter: &Painter, chosen: &Settings, unit: u16) -> Result<()> {
        if !self.seek.field.typed(unit) { return if self.seek.on { self.say_sought() } else { Ok(()) } }
        self.seek.on = true;
        self.say_sought()?;
        let typed = self.seek.field.text().trim();
        if typed.is_empty() { return if self.tab == Self::FOUND { self.turn(painter, chosen, self.seek.before) } else { Ok(()) } }
        if self.seek.all.is_empty() {
            let body = &self.body;
            self.seek.all = all(&body.texts, body.scale, body.size.0 - body.px(SIDE), chosen)?;
        }
        self.doing.found = sift(&self.seek.all, typed);
        self.hot = None;
        if self.tab == Self::FOUND {
            self.body.roll(0.0)?;
            return self.tell(painter, chosen);
        }
        self.seek.before = self.tab;
        self.turn(painter, chosen, Self::FOUND)
    }

    /// To the `n`th of what was found.
    pub(super) fn go(&mut self, painter: &Painter, chosen: &Settings, n: usize) -> Result<()> {
        self.doing.found.get(n).cloned().map_or(Ok(()), |to| self.reach(painter, chosen, &to))
    }

    pub(super) fn reach(&mut self, painter: &Painter, chosen: &Settings, to: &Found) -> Result<()> {
        match &to.card {
            Some((of, _)) if !of.fixed() => self.unfold(painter, chosen, *of)?,
            _ => {
                self.doing.unfold(None);
                if self.tab == to.tab { self.tell(painter, chosen)? } else { self.turn(painter, chosen, to.tab)? }
            }
        }
        let body = &self.body;
        let place = match &to.card {
            Some((of, key)) => body.page.leaf.widgets.iter().find(|card| card.of == *of).and_then(|card| match key {
                Some(key) => card.place(key),
                None => Some(card.ground.to()).map(|at| (at.y, at.y + body.px(super::widgets::TITLE))),
            }),
            None => to.at,
        };
        let Some((top, end)) = place else { return Ok(()) };
        // (With what it is under, too: its part's name.)
        let (over, edge) = (self.body.px(44.0), self.body.px(EDGE));
        self.bring_in_sight(((top - over).max(0.0), end))?;
        let back = &self.body.page.leaf.back;
        let lit = Plate::new(painter, Shape { x: edge, y: top, w: back.size().0 as f32 - 2.0 * edge, h: end - top, r: self.body.px(16.0) }, Color { A: 70, ..accent::now() })?;
        lit.visual().SetOpacity(0.0)?;
        back.visual().hold(lit.visual())?;
        lit.pulse(2, 0.0)?;
        self.lit = Some(lit);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn everything(chosen: &Settings) -> Result<Vec<Found>> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        all(&super::super::widgets::letters(&painter), 1.0, SIZE.0 - SIDE, chosen)
    }

    /// What people type leads to what they mean, the first of all, in both languages.
    #[test]
    fn what_people_type_is_found() -> Result<()> {
        for (language, asked) in [
            (Language::Es, &[
                ("sesion", "Recuperar las apps que tenías abiertas"), ("recuperar apps", "Recuperar las apps que tenías abiertas"), ("reloj", "Reloj"), ("segundos", "Segundos"),
                ("notificaciones", "Notificaciones"), ("música", "Música"), ("spotify", "Música"), ("actualiz", "Actualizaciones"), ("idioma", "Idioma"), ("wifi", "Zona Wi-Fi"),
                ("monitor", "Monitores"), ("acento", "Color de acento"), ("carrusel", "Carrusel"), ("transparencia", "Intensidad"), ("tecla windows", "Abrir con la tecla Windows"),
            ][..]),
            (Language::En, &[("restart", "Restart lumbak"), ("calendar", "Calendar"), ("theme", "Theme"), ("look", "Style"), ("battery", "Battery percentage"), ("banners", "Hide Windows' own banners"), ("arriba", "")][..]),
        ] {
            crate::lang::choose(language);
            let all = everything(&Settings::default())?;
            for (typed, first) in asked {
                let found = sift(&all, typed);
                assert_eq!(found.first().map_or("", |one| &one.name), *first, "{typed}: {:?}", found.iter().map(|f| (&f.name, &f.way)).take(6).collect::<Vec<_>>());
            }
        }
        Ok(())
    }

    /// From a letter to where it leads: the results in place of the page, the first with Enter, and Esc back to where one was.
    #[test]
    fn a_search_leads_to_its_page_and_esc_comes_back() -> Result<()> {
        crate::lang::choose(Language::Es);
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let chosen = Settings::default();
        accent::tell(&painter, &chosen, true)?;
        let mut sheet = None;
        // (Shown by nobody: the window is made as `open` does, and stays hidden.)
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let doing = Doing::new();
        let body = Body::new(&painter, &window, (3, None, &doing), &chosen)?;
        let sheet = sheet.insert(Sheet { tab: 3, seek: Seek::default(), lit: None, held: None, grip: None, pointer: None, hot: None, picked: None, faces: None, picker: None, hint: Default::default(), list: None, doing, body, gone: Vec::new(), window });
        let h = sheet.window.hwnd();
        let shot = |sheet: &Sheet, name: &str| if std::env::var_os("LUMBAK_SHOTS").is_some() { lumbak_compose::shot_of(&sheet.window, 900)?.keep(name).map_err(windows::core::Error::from) } else { Ok(()) };
        shot(sheet, "seek-before")?;
        let write = |sheet: &mut Sheet, text: &str| text.encode_utf16().try_for_each(|unit| sheet.hear(&Event::Char(h, unit), &painter, &chosen).map(|_| ()));
        write(sheet, "noti")?;
        assert!(sheet.tab == Sheet::FOUND && sheet.page() == 3 && sheet.doing.found[0].name == "Notificaciones");
        shot(sheet, "seek-found")?;
        sheet.hear(&Event::Key(h, ESC), &painter, &chosen)?;
        assert!(sheet.tab == 3 && sheet.seek.field.text().is_empty() && sheet.doing.found.is_empty());
        write(sheet, "sesion")?;
        sheet.hear(&Event::Key(h, 0x0D), &painter, &chosen)?;
        assert!(sheet.tab == Sheet::SYSTEM && sheet.lit.is_some() && !sheet.seek.on);
        shot(sheet, "seek-there")?;
        write(sheet, "bluetooth")?;
        sheet.hear(&Event::Key(h, 0x0D), &painter, &chosen)?;
        assert!(sheet.tab == Sheet::TRAY && sheet.lit.is_some());
        // From the Start menu, the same: to a card, to a page's row, and to one in the page that is there already.
        let known = known(&painter, &chosen)?;
        assert_eq!(known.iter().map(Found::called).collect::<Vec<_>>(), all(&super::super::widgets::letters(&painter), 1.0, SIZE.0 - SIDE, &chosen)?.iter().map(Found::called).collect::<Vec<_>>());
        for (typed, tab) in [("bluetooth", Sheet::TRAY), ("sesion", Sheet::SYSTEM), ("idioma", Sheet::SYSTEM)] {
            sheet.lit = None;
            sheet.lead(&painter, &chosen, &known[named(&known, typed)[0]])?;
            assert!(sheet.tab == tab && sheet.lit.is_some(), "{typed}");
        }
        sheet.turn(&painter, &chosen, Sheet::TRAY)?;
        // And with all of it deleted, the page that was comes back.
        write(sheet, "zzz")?;
        assert!(sheet.tab == Sheet::FOUND && sheet.doing.found.is_empty());
        write(sheet, "\u{8}\u{8}\u{8}")?;
        assert_eq!(sheet.tab, Sheet::TRAY);
        Ok(())
    }

    /// Every page as it is, for somebody to look at (`LUMBAK_SHOTS`).
    #[test]
    fn every_page_can_be_seen() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() { return Ok(()) }
        crate::lang::choose(Language::Es);
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        accent::tell(&painter, &Settings::default(), true)?;
        for tab in 0..Sheet::PAGES {
            let doing = Doing::new();
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let _body = Body::new(&painter, &window, (tab, None, &doing), &Settings::default())?;
            lumbak_compose::shot_of(&window, 700)?.keep(&format!("page-{tab}")).map_err(windows::core::Error::from)?;
        }
        // Start's in two looks of Windows, whose own mark is another.
        for look in [settings::Look::Windows10, settings::Look::Windows7] {
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let _body = Body::new(&painter, &window, (entries().iter().position(|e| e.tab == Tab::Start).unwrap_or(0), None, &Doing::new()), &Settings { look, start_icon_windows: settings::StartIcon::Dots, ..Settings::default() })?;
            lumbak_compose::shot_of(&window, 700)?.keep(&format!("page-start-{look:?}")).map_err(windows::core::Error::from)?;
        }
        // The rest of those that are longer.
        for (tab, downs) in [(0, &[900.0][..]), (Sheet::ICONS, &[330.0, 830.0]), (3, &[380.0, 900.0]), (Sheet::TRAY, &[400.0, 900.0]), (8, &[330.0, 700.0, 1100.0]), (9, &[900.0])] {
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let body = Body::new(&painter, &window, (tab, None, &Doing::new()), &Settings::default())?;
            for down in downs {
                body.page.roll.put(f32::min(*down, body.page.most))?;
                lumbak_compose::shot_of(&window, 700)?.keep(&format!("page-{tab}-{down}")).map_err(windows::core::Error::from)?;
            }
        }
        // The tray's with the passwords on the panel, and in macOS' look.
        for (look, down) in [(settings::Look::Base, 900.0), (settings::Look::Macos, 0.0), (settings::Look::Windows10, 0.0)] {
            let chosen = Settings { look, quick_wide: vec![lumbak_core::quick::Tile::Vault], ..Settings::default() };
            let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
            let body = Body::new(&painter, &window, (Sheet::TRAY, None, &Doing::new()), &chosen)?;
            body.page.roll.put(f32::min(down, body.page.most))?;
            lumbak_compose::shot_of(&window, 700)?.keep(&format!("page-tray-{look:?}")).map_err(windows::core::Error::from)?;
        }
        // A configuration that came, with the way back from it.
        crate::program::carry::tells(crate::program::carry::Told::Brought, Some(""));
        let window = Window::new(&engine, Some(heard), "", RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, PANE)?;
        let _body = Body::new(&painter, &window, (Sheet::SYSTEM, None, &Doing::new()), &Settings::default())?;
        lumbak_compose::shot_of(&window, 700)?.keep("page-brought").map_err(windows::core::Error::from)?;
        Ok(())
    }
}
