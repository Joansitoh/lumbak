//! What each tile says, and how it is painted in each of its shapes.
use super::*;

/// All there is of a tile.
pub(super) struct Dress {
    /// Its box, the circle of its icon (in a theme with any) and its colour over them, how much is seen of each, and where they go, from
    /// where the tile is held.
    pub(super) ground: Plate,
    pub(super) circle: Option<Plate>,
    pub(super) lit: Plate,
    pub(super) seen: [f32; 3],
    pub(super) own: Shape,
    pub(super) around: Shape,
    glow: Shape,
    /// Its sign, its name, and the rest, each with what it says; and where those first two go, here and in the head of its subview.
    pub(super) words: [(Piece, String); 3],
    pub(super) signs: [Shape; 2],
}

/// What a tile says: its sign and its name; how it is, in all the ways there are to say it, with how much each takes; the padlock before
/// that and what it takes; how many wait on it; and the sign of what a click opens.
struct Saying {
    what: String,
    name: String,
    told: Vec<((f32, f32), String)>,
    lock: Option<&'static str>,
    beside: f32,
    badge: Option<String>,
    opens: Option<&'static str>,
}

/// How a tile is to be: where each part goes, from its own corner; how much is seen of its box, of the circle of its icon, and of its
/// colour, and of its sign; how far `by` that corner is from where it is held; and what is painted for its words.
struct Goal {
    own: Shape,
    around: Shape,
    lit: Shape,
    signs: [Shape; 2],
    seen: [f32; 3],
    pale: f32,
    by: (f32, f32),
    said: [String; 3],
}

impl Dress {
    /// All of it goes to its place, or is there.
    pub(super) fn settle(&self, swing: Option<Swing>) -> Result<()> {
        let places = [self.signs[0], self.signs[1], self.own];
        for ((word, _), at) in self.words.iter().zip(places) {
            if let Some(swing) = swing { word.go(at.x, -at.y, swing)? } else { word.hold(at.x, -at.y)? }
        }
        for (plate, at) in [(Some(&self.ground), self.own), (self.circle.as_ref(), self.around), (Some(&self.lit), self.glow)] {
            let Some(plate) = plate else { continue };
            if let Some(swing) = swing { plate.go_as(at, swing)? } else { plate.put(at)? }
        }
        Ok(())
    }

    /// Painted for the first time, and in its place.
    fn new(painter: &Painter, holder: &Piece, style: &Style, goal: Goal, written: &dyn Fn(usize) -> Result<Piece>) -> Result<Self> {
        let Goal { own, around, lit, signs, seen, pale, said, .. } = goal;
        let circled = style.theme.wide.circle.max(style.theme.small.circle) > 0.0;
        let circle = if circled { Some(Plate::new(painter, around, RAISED)?) } else { None };
        let (ground, lit_up) = (Plate::new(painter, own, style.card)?, Plate::new(painter, lit, style.lit)?);
        let over = holder.surface.visual().Children()?;
        for (plate, seen) in [(Some(&lit_up), seen[2]), (circle.as_ref(), seen[1]), (Some(&ground), seen[0])] {
            let Some(plate) = plate else { continue };
            plate.visual().SetOpacity(seen)?;
            over.InsertAtBottom(plate.visual())?;
        }
        let [sign, name, more] = said;
        let words = [(written(0)?, sign), (written(1)?, name), (written(2)?, more)];
        words[0].0.surface.visual().SetOpacity(pale)?;
        let dress = Dress { ground, circle, lit: lit_up, seen, own, around, glow: lit, words, signs };
        dress.settle(None)?;
        Ok(dress)
    }

    /// It takes another shape, or says something else: only what is another is painted again. What gave its place to others. (`counts`: what
    /// it says are numbers that go on changing.)
    fn goes_to(&mut self, goal: Goal, other: bool, counts: bool, written: &dyn Fn(usize) -> Result<Piece>) -> Result<Vec<Surface>> {
        let Goal { own, around, lit, signs, seen, pale, by, said } = goal;
        for (n, plate) in [Some(&self.ground), self.circle.as_ref(), Some(&self.lit)].into_iter().enumerate() {
            if let Some(plate) = plate.filter(|_| self.seen[n] != seen[n]) {
                plate.fade(seen[n])?;
            }
        }
        if other {
            self.words[0].0.surface.fade(pale)?;
        }
        let mut gone = Vec::new();
        for (n, ((word, was), now)) in self.words.iter_mut().zip(said).enumerate().filter(|(_, ((_, was), now))| was != now) {
            let new = written(n)?;
            match n {
                // Its name is written in another size: it goes on from the old one's, as big as that was, and nobody sees which is which.
                1 if other => {
                    new.takes(word, self.signs[1].h / signs[1].h, Swing::alone())?;
                    word.surface.visual().SetOpacity(0.0)?;
                }
                0 | 1 => {
                    new.takes(word, 1.0, Swing::alone())?;
                    new.surface.visual().SetOpacity(0.0)?;
                    new.surface.fade(if n == 0 { pale } else { 1.0 })?;
                }
                // (Numbers that go on changing: fading, all the line would blink each time.)
                _ if !other && counts => {
                    new.put(by.0, -by.1)?;
                    word.surface.visual().SetOpacity(0.0)?;
                    gone.push(std::mem::replace(word, new).surface);
                    *was = now;
                    continue;
                }
                _ => {
                    new.put(by.0, -by.1)?;
                    new.surface.enter_after(if other { 90 } else { 30 }, 0.0, 0.0)?;
                }
            }
            let old = std::mem::replace(word, new);
            if !(n == 1 && other) {
                old.surface.leave()?;
            }
            gone.push(old.surface);
            *was = now;
        }
        (self.own, self.around, self.glow, self.seen, self.signs) = (own, around, lit, seen, signs);
        Ok(gone)
    }
}

/// A tile's glyph and its name, for the panel and for the settings window.
pub fn told(tile: Tile) -> (&'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match tile {
        Tile::Network => ("\u{E701}", say("Network", "Red")),
        Tile::Bluetooth => ("\u{E702}", "Bluetooth"),
        Tile::Sound => ("\u{E767}", say("Sound", "Sonido")),
        Tile::Power => ("\u{E945}", say("Power", "Energía")),
        Tile::Quiet => ("\u{E708}", say("Quiet", "No molestar")),
        Tile::Dark => ("\u{E793}", say("Dark", "Oscuro")),
        Tile::Awake => ("\u{EC32}", say("Keep awake", "Sin reposo")),
        Tile::Night => ("\u{F08C}", say("Night light", "Luz nocturna")),
        Tile::Saver => ("\u{EC0A}", say("Saver", "Ahorro")),
        Tile::Airplane => ("\u{E709}", say("Airplane", "Avión")),
        Tile::Hotspot => ("\u{E88A}", say("Hotspot", "Zona Wi-Fi")),
        Tile::Snip => ("\u{E7A8}", say("Screenshot", "Captura")),
        Tile::Picker => ("\u{EF3C}", say("Pick colour", "Color")),
        Tile::Cast => ("\u{E703}", say("Cast", "Transmitir")),
        Tile::Project => ("\u{E7F4}", say("Project", "Proyectar")),
        Tile::Access => ("\u{E776}", say("Accessibility", "Accesibilidad")),
        Tile::Captions => ("\u{E7F0}", say("Captions", "Subtítulos")),
        Tile::Sharing => ("\u{E72D}", say("Sharing", "Compartir")),
        Tile::Settings => ("\u{E713}", say("Settings", "Configuración")),
        // (As the widget they are of.)
        Tile::Load | Tile::Ai | Tile::Devices => tile.widget().map_or(("", ""), |widget| {
            let (glyph, name, _) = sheet::widgets::told(widget);
            (glyph, name)
        }),
        Tile::Mail => ("\u{E715}", say("Mail", "Correo")),
        Tile::Vault => ("\u{E8D7}", say("Passwords", "Contraseñas")),
        Tile::Theme => ("\u{E790}", say("Theme", "Tema")),
        Tile::Keys => (KEYED, say("Shortcut", "Atajo")),
        Tile::Calc => ("\u{E8EF}", say("Calculator", "Calculadora")),
        Tile::Notes => ("\u{E70B}", say("Notes", "Notas")),
        Tile::Agenda => ("\u{E787}", say("Calendar", "Calendario")),
    }
}

pub(in crate::bar) fn mode(mode: Mode) -> &'static str {
    let say = crate::say::<&'static str>;
    match mode {
        Mode::Efficiency => say("Efficiency", "Eficiencia"),
        Mode::Balanced => say("Balanced", "Equilibrado"),
        Mode::Performance => say("Performance", "Rendimiento"),
    }
}

/// Where the sound goes, by its name. Windows says after it, in brackets, whose it is: its subview has it whole.
pub(super) fn output<'a>(q: &Quick<'a>) -> &'a str {
    q.outputs.iter().find(|o| o.2).map_or("", |o| o.1.split(" (").next().unwrap_or(o.1))
}

/// What a tile says: its glyph, its name, and how things are, which a small one has no room for.
pub(super) fn says(tile: Tile, q: &Quick) -> (String, String, String) {
    let (glyph, name) = told(tile);
    let say = |english: &str, spanish: &str| crate::say(english, spanish).to_string();
    let (off, on) = (say("Off", "Desactivado"), say("On", "Activado"));
    let wifi = matches!(q.network.kind, NetworkKind::Wifi { .. });
    match tile {
        // (With a radio the tile is of the Wi-Fi, whatever else is plugged in.)
        Tile::Network => match q.state.wifi {
            Some(true) if wifi => (status::network_glyph(q.network).into(), "Wi-Fi".into(), q.network.name.clone()),
            Some(true) => (glyph.into(), "Wi-Fi".into(), on),
            Some(false) => (glyph.into(), "Wi-Fi".into(), off),
            None if q.network.name.is_empty() => (status::network_glyph(q.network).into(), name.into(), say("Offline", "Sin conexión")),
            None => (status::network_glyph(q.network).into(), name.into(), q.network.name.clone()),
        },
        Tile::Bluetooth => (glyph.into(), name.into(), match (q.state.bluetooth, q.devices) {
            (Some(false), _) => off,
            (_, []) => on,
            (_, [one]) => one.clone(),
            (_, many) => format!("{} {}", many.len(), crate::say("devices", "dispositivos")),
        }),
        Tile::Sound => (glyph.into(), name.into(), output(q).into()),
        Tile::Power => (glyph.into(), name.into(), q.state.mode.map_or_else(|| say("Settings", "Configuración"), |is| mode(is).into())),
        _ => (glyph.into(), name.into(), q.state.on(tile).map_or_else(String::new, |is| if is { on } else { off })),
    }
}

/// What the foot of the edit mode says; and a section with no tile, in it.
pub(super) fn hint() -> &'static str {
    crate::say("Drag to move, click for a shortcut", "Arrastra para mover, clic para un atajo")
}

pub(super) fn hollow(section: Section) -> &'static str {
    if section == Section::Wide { crate::say("Drag a button here to make it wide", "Arrastra aquí un botón para hacerlo ancho") } else { crate::say("Drag a button here to make it small", "Arrastra aquí un botón para hacerlo pequeño") }
}

impl Bar {
    /// What a tile says in that shape, `wide`. Nothing is read for this: it is what is known already.
    fn saying(&self, q: &Quick, (one, form): (Tile, Form), wide: f32, [names, dim, mark]: [&Text; 3]) -> Result<Saying> {
        let tiles = self.quick.style.tiles(form);
        let (added, tells) = (form != Form::More, tiles.tells());
        let (what, name, state) = says(one, q);
        let unread = if one == Tile::Mail { self.quick.mail.count() } else { None };
        let (state, badge) = if tells { (state, None) } else { (String::new(), unread.filter(|_| added)) };
        // While the tiles are edited it says its keys: a wide one instead of how it is, and a small one instead of its name, if they fit.
        let keys = shortcut::of(&self.chosen.quick_keys, one).filter(|_| added && self.quick.editing).map(keys::written);
        let name = match &keys {
            // (Its icon alone has no name to read.)
            _ if tiles.form == theme::Form::Icon => String::new(),
            Some(keys) if !tells && names.measure(keys)?.0 <= wide => keys.clone(),
            _ => name,
        };
        let mut told = Vec::new();
        for said in match &keys {
            _ if !tells => Vec::new(),
            Some(keys) => vec![keys.clone()],
            None => self.brief(one, q, state),
        } {
            told.push((dim.measure(&said)?, said));
        }
        // Whether the passwords are open, or the mail isn't: a padlock, before the words that say so, or in the corner its arrow isn't in.
        let lock = match one {
            _ if !added || keys.is_some() => None,
            Tile::Vault => self.quick.vault.lock.and_then(subview::vault::Locked::sign),
            Tile::Mail => self.quick.mail.is_shut().then_some("\u{E72E}"),
            _ => None,
        };
        let (lw, _) = lock.map_or(Ok((0.0, 0.0)), |of| mark.measure(of))?;
        let beside = if tells && lock.is_some() && !told.is_empty() { (lw + self.px(5.0)).round() } else { 0.0 };
        told.iter_mut().for_each(|(size, _)| size.0 += beside);
        let opens = match q.state.does(one) {
            _ if !added => Some(PLUS),
            _ if keys.is_some() && !tells => Some(KEYED),
            // (There all of it but its circle opens it.)
            _ if self.is_loose() => None,
            Does::Open(_) => Some(AWAY),
            // (There is nothing to open while the tiles are edited.)
            _ if q.state.views(one) && !(tells && self.quick.editing) => Some(INTO),
            _ => None,
        };
        // (An icon alone says nothing but what it is.)
        let opens = opens.filter(|_| tiles.form != theme::Form::Icon || !added || keys.is_some());
        Ok(Saying { what, name, told, lock, beside, badge, opens })
    }

    /// A tile in that shape: the one there was, which goes to it on its way, or a new one. `by`: how far from where it is held its corner is.
    pub(super) fn tile_as(&self, painter: &Painter, laying: &mut Laying, q: &Quick, (one, form): (Tile, Form), at: Shape, by: (f32, f32)) -> Result<()> {
        let px = |v: f32| self.px(v);
        let style = &*self.quick.style;
        let tiles = style.tiles(form);
        let (added, tells) = (form != Form::More, tiles.tells());
        let on = added && q.state.on(one) == Some(true);
        let [glyph, names, dim, mark] = style.pens(form, one, on);

        let Saying { what, name, mut told, lock, beside, badge, opens } = self.saying(q, (one, form), at.w, [&names, &dim, &mark])?;
        let (lw, lh) = lock.map_or(Ok((0.0, 0.0)), |of| mark.measure(of))?;
        let views = q.state.views(one);

        // Where it all goes, from its own corner.
        let ((gw, gh), (nw, nh)) = (glyph.measure(&what)?, names.measure(&name)?);
        // (Of all it could say, the first that fits; or the shortest.)
        let laid = |told: (f32, f32)| tiles.face((at.w, at.h), [(gw, gh), (nw, nh), told], !self.is_loose() && (views || opens.is_some() && told.0 > 0.0), self.screen.scale);
        let fits = told.iter().position(|(size, _)| size.0 <= laid(*size).state.w).or(told.len().checked_sub(1));
        let (told, state) = fits.map(|n| told.swap_remove(n)).unwrap_or_default();
        let face = laid(told);
        // (On a flat bar every corner is square: `at` says it.)
        let soft = self.soft();
        let put = |p: Place, r: f32| Shape { x: by.0 + p.x, y: by.1 + p.y, w: p.w, h: p.h, r: r.min(p.w / 2.0).min(p.h / 2.0) * soft };
        let round = px(tiles.round);
        let own = put(face.own, round);
        let around = put(face.circle.unwrap_or(face.sign), f32::MAX);
        let lit = if face.circle == Some(face.lit) { around } else { put(face.lit, round) };
        // (With no name, where it would come from: its icon.)
        let named = if name.is_empty() { Place { h: nh, ..face.sign } } else { face.name };
        let signs = [put(face.sign, 0.0), put(named, 0.0)];
        let rest = |dc: &Context| -> Result<()> {
            dim.draw(dc, &state, face.state.x + beside, face.state.y, face.state.w - beside)?;
            let mid = style::arrow_at(style, tiles, Shape { x: 0.0, y: 0.0, ..at });
            if let Some(of) = lock {
                let (x, y) = if beside > 0.0 { (face.state.x, face.state.y + (told.1 - lh) / 2.0) } else { (at.w - mid.0 - lw / 2.0, mid.1 - lh / 2.0) };
                mark.tinted(dim.colour()).draw(dc, of, x.round(), y.round(), f32::MAX)?;
            }
            match (&badge, opens) {
                (Some(many), _) => self.mail_badge(dc, many, (at.w - px(5.0), px(5.0))),
                (_, Some(of)) => {
                    let mid = if of == INTO || !tells || tiles.form == theme::Form::Above { mid } else { (at.w - px(13.0), px(12.0)) };
                    let (w, h) = mark.measure(of)?;
                    mark.draw(dc, of, (mid.0 - w / 2.0).round(), (mid.1 - h / 2.0).round(), f32::MAX)
                }
                _ => Ok(()),
            }
        };
        let inks = [&glyph, &names, &dim].map(|pen| { let c = pen.colour(); u32::from_be_bytes([c.A, c.R, c.G, c.B]) });
        let room = if tells { face.name.w } else { 0.0 };
        let said = [format!("{what}{}", inks[0]), format!("{name}{}{tells}{room}", inks[1]), format!("{:?}{state}{lock:?}{badge:?}{opens:?}{}{}{}", tiles.form, inks[2], if tells { at.w } else { 0.0 }, at.h)];

        // (It is the one there was in another shape, if it was in one.)
        let key = |form| Key::Tile(one, form);
        let mut other = false;
        if let Some(was) = laying.old.iter_mut().find(|p| matches!(p.key, Key::Tile(of, _) if of == one)) {
            other = was.key != key(form);
            was.key = key(form);
        }
        let stand = laying.stand;
        // (Nothing is painted on the piece itself, so it needs no room.)
        let part = laying.piece(key(form), Shape { w: 1.0, h: 1.0, ..at }, |_| Ok(()))?;
        part.at = Shape { x: at.x - by.0, y: at.y - by.1, ..at };
        let holder = &part.piece;
        let written = |n: usize| -> Result<Piece> {
            let (w, h) = [(gw + 1.0, gh), (nw.min(face.name.w) + 1.0, nh), (at.w, at.h)][n];
            let word = stand.within(holder, w.ceil() as u32, h.ceil() as u32)?;
            word.surface.paint(|dc| match n {
                0 => glyph.draw(dc, &what, 0.0, 0.0, f32::MAX),
                1 => names.draw(dc, &name, 0.0, 0.0, face.name.w),
                _ => rest(dc),
            })?;
            Ok(word)
        };
        let (faint, pale) = if added { (1.0, 1.0) } else { (FAINT, DIMMED) };
        // How much is seen of its box, of the circle of its icon, and of its colour.
        let seen = [
            faint,
            if face.circle.is_some() { faint } else { 0.0 },
            if on { 1.0 } else { 0.0 },
        ];
        let goal = Goal { own, around, lit, signs, seen, pale, by, said };
        let Inside::Tile(dress) = &mut part.inside else {
            let dress = Dress::new(painter, holder, style, goal, &written)?;
            part.inside = Inside::Tile(Box::new(dress));
            return Ok(());
        };
        let gone = dress.goes_to(goal, other, one.widget().is_some(), &written)?;
        laying.signs.extend(gone);
        Ok(())
    }
}
