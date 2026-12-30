//! The keys of a tile, given to it in the panel: a click on one of the user's in the edit mode, or its menu outside it, and
//! this is what the panel says. A field where the keys that are held show as they go down; the first combination that can be one is kept
//! at once; and under it, in a line, what that does or why it can't be. What can be one is `lumbak_core::shortcut`'s; Windows is asked for
//! them, and the keys come here, by `crate::shortcuts`. (What is pressed here is said nowhere but on the screen.)
use super::*;
use crate::bar::menu::{self, About, Of, Offer};
use crate::bar::widget::AMBER;
use lumbak_core::shortcut::{self, ALT, CTRL, No, SHIFT, Shortcut, WIN};

/// The field, where its tile is in it, and the keys; and the line under it.
const FIELD: f32 = 136.0;
const OF: f32 = 18.0;
const KEYS: f32 = 66.0;
const SAID: f32 = 10.0;
const LINE: f32 = 20.0;
/// A key: how high it is, and wide at the least; what is at each side of its name; and from it to the next.
const CAP: f32 = 40.0;
const PAD: f32 = 9.0;
const NEXT: f32 = 6.0;
/// How much is seen of keys that are not (yet) the tile's.
const TRIED: f32 = 0.6;
/// Added to a key that comes up; one that goes down is told as it is.
pub const UP: usize = 1 << 16;

/// What the field shows.
#[derive(Clone, Copy, Default, PartialEq)]
enum Shows {
    /// The tile's own, or that there are none.
    #[default]
    Kept,
    /// Those held down, while there is nothing else.
    Held(u8),
    /// What can't be its own.
    Tried(Shortcut),
}

/// What is said under it.
#[derive(Clone, Copy, Default, PartialEq)]
enum Says {
    #[default]
    How,
    No(No),
    Types(char),
    Used,
    /// They were that one's.
    Was(Tile),
}

/// What a key pressed there asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    Back,
    /// The tile has these from now on, or none.
    Give(Option<Shortcut>),
}

/// What only Windows knows of some keys.
pub struct Windows<'a> {
    pub free: &'a dyn Fn(Shortcut) -> bool,
    pub types: &'a dyn Fn(Shortcut) -> Option<char>,
}

#[derive(Default)]
pub(in crate::bar::quick) struct Desk {
    /// Whose they are. (It stays when the page is left: its sign and its name go back to it.)
    pub of: Option<Tile>,
    /// It was opened from the edit mode.
    pub edits: bool,
    shows: Shows,
    says: Says,
    /// The last key that went down, until it comes up.
    down: Option<u16>,
}

impl Desk {
    /// A key went down there, or came up, with those held; the tile has `own` now.
    fn key(&mut self, key: usize, held: u8, own: Option<Shortcut>, windows: &Windows) -> Option<Asked> {
        let (up, key) = (key & UP != 0, (key & !UP) as u16);
        if up {
            let seen = self.down.take_if(|down| *down == key).is_some();
            if shortcut::holds(key).is_some() {
                self.shows = match self.shows {
                    _ if held == 0 => Shows::Kept,
                    Shows::Held(_) => Shows::Held(held),
                    shows => shows,
                };
            // (It never went down: the program that has them took it on its way here.)
            } else if let Some(one) = Shortcut::new(held, key).filter(|one| !seen && one.allowed() != Err(No::Bare)) {
                (self.shows, self.says) = (Shows::Tried(one), one.allowed().map_or_else(Says::No, |()| Says::Used));
            }
            return None;
        }
        if let Some(one) = shortcut::holds(key) {
            if self.shows != Shows::Held(held | one) {
                (self.shows, self.says) = (Shows::Held(held | one), Says::How);
            }
            return None;
        }
        // (One that stays down is told again and again.)
        if self.down.replace(key) == Some(key) {
            return None;
        }
        match (held, key) {
            (0, 0x1B /* Esc */ | 0xA6 /* the mouse's back button */) => return Some(Asked::Back),
            (0, 0x08 | 0x2E /* Backspace, Delete */) => {
                (self.shows, self.says) = (Shows::Kept, Says::How);
                return own.map(|_| Asked::Give(None));
            }
            _ => {}
        }
        let one = Shortcut::new(held, key)?;
        if Some(one) == own && self.says != Says::Used {
            self.shows = Shows::Kept;
            return None;
        }
        self.says = match one.allowed() {
            Err(no) => Says::No(no),
            Ok(()) => match (windows.types)(one) {
                Some(what) => Says::Types(what),
                None if !(windows.free)(one) => Says::Used,
                None => {
                    (self.shows, self.says) = (Shows::Kept, Says::How);
                    return Some(Asked::Give(Some(one)));
                }
            },
        };
        self.shows = Shows::Tried(one);
        None
    }
}

/// What is written on each of the keys held.
fn held(held: u8) -> Vec<String> {
    [(CTRL, "Ctrl"), (ALT, "Alt"), (SHIFT, crate::say("Shift", "Mayús")), (WIN, "Win")].into_iter().filter(|(one, _)| held & one != 0).map(|(_, name)| name.to_string()).collect()
}

/// And on that key.
fn cap(key: u16) -> String {
    let say = |english: &str, spanish: &str| crate::say(english, spanish).to_string();
    match key {
        0x08 => say("Backspace", "Retroceso"),
        0x09 => "Tab".into(),
        0x0D => say("Enter", "Intro"),
        0x13 => say("Pause", "Pausa"),
        0x1B => "Esc".into(),
        0x20 => say("Space", "Espacio"),
        0x21 => say("Page up", "Re Pág"),
        0x22 => say("Page down", "Av Pág"),
        0x23 => say("End", "Fin"),
        0x24 => say("Home", "Inicio"),
        0x25 => "←".into(),
        0x26 => "↑".into(),
        0x27 => "→".into(),
        0x28 => "↓".into(),
        0x2D => say("Insert", "Insert"),
        0x2E => say("Delete", "Supr"),
        0x60..=0x69 => format!("Num {}", key - 0x60),
        0x6A => "Num *".into(),
        0x6B => "Num +".into(),
        0x6D => "Num -".into(),
        0x6E => "Num .".into(),
        0x6F => "Num /".into(),
        0x70..=0x87 => format!("F{}", key - 0x6F),
        // (A sign: what is on it in the user's keyboard.)
        _ => lumbak_platform::typing::on_key(key).map_or_else(|| "?".into(), |sign| sign.to_uppercase().to_string()),
    }
}

fn caps(keys: Shortcut) -> Vec<String> {
    held(keys.held).into_iter().chain([cap(keys.key)]).collect()
}

/// The same in one line, for a tile.
pub(in crate::bar::quick) fn written(keys: Shortcut) -> String {
    caps(keys).join("+")
}

fn asks() -> &'static str {
    crate::say("Press the keys", "Pulsa las teclas")
}

fn unkey() -> &'static str {
    crate::say("Remove", "Quitar")
}

/// The line under the field, and whether it is that something is wrong.
fn line(says: Says, has: bool) -> (String, bool) {
    let say = |english: &str, spanish: &str| crate::say(english, spanish).to_string();
    match says {
        Says::How if has => (say("Works in any program. Press others to change it", "Vale en cualquier programa. Pulsa otras para cambiarlo"), false),
        Says::How => (say("With Ctrl, Alt or Win, or a function key", "Con Ctrl, Alt o Win, o una tecla de función"), false),
        Says::No(No::Bare) => (say("It needs Ctrl, Alt or Win too", "Le falta Ctrl, Alt o Win"), true),
        Says::No(No::Common) => (say("Programs use that one: add Alt or Win", "Ese lo usan los programas: añade Alt o Win"), true),
        Says::No(No::Windows) => (say("Windows keeps that one for itself", "Ese se lo queda Windows"), true),
        Says::Types(what) => (crate::say(format!("On your keyboard that types {what}"), format!("En tu teclado eso escribe {what}")), true),
        Says::Used => (say("Windows or another program already uses it", "Windows u otro programa ya lo usa"), true),
        Says::Was(tile) => {
            let name = told(tile).1;
            (crate::say(format!("It was for “{name}”, which has none now"), format!("Era de «{name}», que se queda sin atajo")), false)
        }
    }
}

/// A key in the field, or what it says while there is none.
struct Cap {
    says: String,
    piece: Piece,
    wide: f32,
    seen: f32,
}

pub(super) struct Board {
    pub stand: Stand,
    /// The field, once painted.
    field: Option<Piece>,
    caps: Vec<Cap>,
    said: Option<(Piece, String)>,
}

impl Board {
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        Ok(Board { stand: Stand::new(painter, wide)?, field: None, caps: Vec::new(), said: None })
    }
}

/// What a tile is called.
pub fn name(tile: Tile) -> &'static str {
    told(tile).1
}

impl Bar {
    /// Whether a small tile says how it is, and so has an arrow for its subview.
    pub fn small_tells(chosen: &lumbak_core::settings::Settings) -> bool {
        theme::named(chosen.quick_theme).small.tells()
    }

    /// Whether the subview of that tile is what shows.
    pub fn shows_view(&self, tile: Tile) -> bool {
        self.viewing() && self.quick.view == Some(tile)
    }

    /// The keys of that tile are to be chosen, the next time the panel is told how things are.
    pub fn keys_open(&mut self, of: Tile) {
        self.quick.desk = Desk { of: Some(of), edits: self.quick.editing, ..Desk::default() };
        (self.quick.view, self.quick.editing, self.quick.taken) = (Some(Tile::Keys), false, None);
    }

    /// Whose keys are being chosen: what is pressed is for that.
    pub fn keys_of(&self) -> Option<Tile> {
        self.quick.desk.of.filter(|_| self.viewing() && self.quick.view == Some(Tile::Keys))
    }

    /// The tile at that point of the first view or of the edit mode, if it is one of the user's.
    pub fn tile_beneath(&self, x: f32, y: f32) -> Option<Tile> {
        match self.hit(x, y) {
            Some(Hit::Quick(Spot::Tile(tile) | Spot::View(tile) | Spot::Hold(tile), _)) if self.open == Some(Panel::Quick) && !self.viewing() && tile != Tile::Theme => Some(tile),
            _ => None,
        }
    }

    /// The menu of a tile, there or among the tray's icons (`pinned`: it is one of them).
    pub fn tile_menu(&mut self, engine: &Engine, painter: &Painter, on: Option<Hit>, tile: Option<Tile>, pinned: bool, point: (f32, f32)) -> Result<bool> {
        let (Some(on), Some(tile)) = (on, tile) else { return Ok(false) };
        let say = crate::say::<&'static str>;
        let offer = |act, sign, name: &str| Offer { act, sign, name: name.into() };
        let mut offers = vec![if pinned { offer(menu::Act::Tray(tile, false), "\u{E77A}", say("Unpin from the tray", "Desanclar de la bandeja")) } else { offer(menu::Act::Tray(tile, true), "\u{E718}", say("Pin to the tray", "Anclar a la bandeja")) }];
        // (They are chosen in the panel.)
        if matches!(on, Hit::Quick(..)) {
            offers.push(offer(menu::Act::Keys(tile), KEYED, say("Choose a shortcut…", "Elegir un atajo…")));
        }
        self.menu(engine, painter, point, Some(&About { on, name: name(tile), of: Of::Offers(&[offers]) })).map(|()| true)
    }

    /// The button came up on one of the user's tiles, in the edit mode, without having moved it.
    pub fn tile_pressed(&mut self) -> Option<Tile> {
        self.quick.taken.take_if(|taken| !taken.moves && taken.home.is_some()).map(|taken| taken.tile)
    }

    /// A key went down there, or came up ([`UP`]), with those `held`.
    pub fn keys_press(&mut self, key: usize, held: u8, windows: &Windows) -> Option<Asked> {
        let own = shortcut::of(&self.chosen.quick_keys, self.keys_of()?);
        self.quick.desk.key(key, held, own, windows)
    }

    /// The tile has been given the last ones, which were that other's.
    pub fn keys_were(&mut self, whose: Option<Tile>) {
        self.quick.desk.says = whose.map_or(Says::How, Says::Was);
    }

    /// Those it has are another program's.
    pub fn keys_used(&mut self) {
        self.quick.desk.says = Says::Used;
    }

    /// In its head, what takes them out; and where that starts, or the head ends. And in the field, the tile they are of.
    pub(super) fn keys_head(&self, laying: &mut Laying, q: &Quick, end: f32) -> Result<f32> {
        let Some(of) = self.quick.desk.of else { return Ok(end) };
        let (px, scale) = (|v: f32| self.px(v), self.screen.scale);
        let (glyph, title, (sign, name, _)) = (&self.glyph, &self.title, says(of, q));
        let ((sw, sh), (nw, nh)) = (glyph.measure(&sign)?, title.measure(&name)?);
        let (room, high) = (px(WIDE) - 2.0 * px(EDGE + PAD), sh.max(nh));
        let nw = (nw.ceil() + 1.0).min(room - sw - px(NEAR));
        let (x, y) = (((px(WIDE) - sw - px(NEAR) - nw) / 2.0).round(), self.under_head() + px(OF));
        let middle = |h: f32| y + ((high - h) / 2.0).round();
        laying.piece(Key::Sign(of, sign.clone()), Shape { x, y: middle(sh), w: sw.ceil() + 1.0, h: sh, r: 0.0 }, |dc| glyph.draw(dc, &sign, 0.0, 0.0, f32::MAX))?;
        laying.piece(Key::Title(of, name.clone(), nw as u32), Shape { x: x + sw.ceil() + px(NEAR), y: middle(nh), w: nw, h: nh, r: 0.0 }, |dc| title.draw(dc, &name, 0.0, 0.0, nw))?;
        if shortcut::of(&self.chosen.quick_keys, of).is_none() {
            return Ok(end);
        }
        let soft = if self.flat() { 0.0 } else { 1.0 };
        let w = self.face.measure(unkey())?.0 + px(26.0);
        let at = Shape { x: end - w, y: px(EDGE), w, h: px(HEAD), r: px(HEAD) / 2.0 * soft };
        laying.spots.push((at, Spot::Unkey));
        laying.piece(Key::Unkey, at, |dc| chip(dc, &self.face, scale, soft, 0.0, 0.0, unkey()).map(drop))?;
        Ok(at.x)
    }

    pub(super) fn tell_keys(&mut self, body: &mut Body) -> Result<()> {
        let Content::Keys(board) = &mut body.content else { return Ok(()) };
        let (px, soft) = (|v: f32| self.px(v), if self.flat() { 0.0 } else { 1.0 });
        let (edge, inner) = (px(EDGE), px(WIDE) - 2.0 * px(EDGE));
        let (desk, face, dim) = (&self.quick.desk, &self.face, &self.dim);
        let own = desk.of.and_then(|of| shortcut::of(&self.chosen.quick_keys, of));
        let (mut gone, seen): (Vec<Piece>, _) = (Vec::new(), board.field.is_some() && !self.quick.unseen());
        if board.field.is_none() {
            let field = board.stand.piece(inner as u32, px(FIELD) as u32)?;
            field.surface.paint(|dc| fill(dc, Shape { x: 0.0, y: 0.0, w: inner, h: px(FIELD), r: px(self.rounded()) * soft }, self.raised()))?;
            field.put(edge, 0.0)?;
            board.field = Some(field);
        }

        // The keys, in the middle of it: those that stay make room for the ones that come.
        let (says, whole) = match desk.shows {
            Shows::Kept => (own.map(caps).unwrap_or_default(), true),
            Shows::Held(one) => (held(one), false),
            Shows::Tried(one) => (caps(one), false),
        };
        let none = says.is_empty();
        let says = if none { vec![asks().to_string()] } else { says };
        let (light, mut old, mut now) = (if whole { 1.0 } else { TRIED }, std::mem::take(&mut board.caps), Vec::new());
        for what in says {
            if let Some(n) = old.iter().position(|cap| cap.says == what) {
                now.push((old.remove(n), false));
                continue;
            }
            let pen = if none { dim } else { face };
            let (w, h) = pen.measure(&what)?;
            let wide = if none { w.ceil() + 1.0 } else { (w.ceil() + 2.0 * px(PAD)).max(px(CAP)) };
            let piece = board.stand.piece(wide as u32, px(CAP) as u32)?;
            piece.surface.paint(|dc| {
                if !none {
                    // (Its foot is a little darker, as that of a key.)
                    let r = px(10.0) * soft;
                    fill(dc, Shape { x: 0.0, y: 0.0, w: wide, h: px(CAP), r }, Color { A: 26, ..WHITE })?;
                    fill(dc, Shape { x: 0.0, y: 0.0, w: wide, h: px(CAP - 3.0), r }, Color { A: 30, ..WHITE })?;
                }
                let high = if none { px(CAP) } else { px(CAP - 3.0) };
                pen.draw(dc, &what, ((wide - w) / 2.0).round(), ((high - h) / 2.0).round(), f32::MAX)
            })?;
            now.push((Cap { says: what, piece, wide, seen: 1.0 }, true));
        }
        let all = now.iter().map(|(cap, _)| cap.wide).sum::<f32>() + px(NEXT) * (now.len() - 1) as f32;
        let mut x = edge + ((inner - all) / 2.0).round();
        for (cap, new) in &mut now {
            if *new { cap.piece.put(x, -px(KEYS))? } else { cap.piece.go(x, -px(KEYS), Swing::alone())? }
            if *new && seen {
                cap.piece.surface.enter_after(if none { 90 } else { 0 }, 0.0, px(6.0))?;
            }
            if cap.seen != light {
                cap.seen = light;
                cap.piece.surface.fade(light)?;
            }
            x += cap.wide + px(NEXT);
        }
        board.caps = now.into_iter().map(|(cap, _)| cap).collect();
        for cap in old {
            cap.piece.surface.leave()?;
            gone.push(cap.piece);
        }

        // What there is to say of them.
        let (what, wrong) = line(desk.says, own.is_some());
        if board.said.as_ref().is_none_or(|(_, was)| *was != what) {
            let piece = board.stand.piece(inner as u32, px(LINE) as u32)?;
            let pen = if wrong { dim.tinted(AMBER) } else { dim.clone() };
            let (w, h) = pen.measure(&what)?;
            piece.surface.paint(|dc| pen.draw(dc, &what, ((inner - w) / 2.0).round().max(0.0), ((px(LINE) - h) / 2.0).round(), inner))?;
            piece.put(edge, -px(FIELD + SAID))?;
            if seen {
                piece.surface.enter_after(60, 0.0, px(4.0))?;
            }
            if let Some((old, _)) = board.said.replace((piece, what)) {
                old.surface.leave()?;
                gone.push(old);
            }
        }
        (body.spots, body.long) = (Vec::new(), px(FIELD + SAID + LINE));
        self.bin(gone);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::super::tests::{at, has, open, tell};
    use super::*;
    use crate::bar::seen::{Seen, looked_at};
    use lumbak_core::settings::{Language, Look, Settings};

    const M: u16 = 0x4D;
    const E: u16 = 0x45;
    const F9: u16 = 0x78;
    const MAIL: Shortcut = Shortcut { held: CTRL | ALT, key: M };

    /// A Windows where another program has F9, and AltGr+E types €.
    fn made_up() -> Windows<'static> {
        Windows { free: &|keys| keys.key != F9, types: &|keys| (keys.held == CTRL | ALT && keys.key == E).then_some('€') }
    }

    /// Those keys go down one after another, and come up again: what the last one asked for.
    fn press(mut to: impl FnMut(usize, u8) -> Option<Asked>, holding: u8, key: u16) -> Option<Asked> {
        let each: Vec<(u8, usize)> = [(CTRL, 0x11), (ALT, 0x12), (SHIFT, 0x10), (WIN, 0x5B)].into_iter().filter(|(one, _)| holding & one != 0).collect();
        let mut now = 0;
        for (one, key) in &each {
            now |= one;
            assert_eq!(to(*key, now), None);
        }
        let asked = to(key.into(), now);
        // (It stays down for a while.)
        assert_eq!((to(key.into(), now), to(usize::from(key) | UP, now)), (None, None));
        for (one, key) in &each {
            now &= !one;
            assert_eq!(to(key | UP, now), None);
        }
        asked
    }

    #[test]
    fn the_first_that_can_be_one_is_kept_and_the_rest_say_why_not() {
        let mut desk = Desk::default();
        let mut own = None;
        for (held, key, asked, says) in [
            (0, M, None, Says::No(No::Bare)),
            (CTRL, M, None, Says::No(No::Common)),
            (WIN, 0x4C, None, Says::No(No::Windows)),
            (ALT, 0x73, None, Says::No(No::Windows)),
            (CTRL | ALT, E, None, Says::Types('€')),
            (0, F9, None, Says::Used),
            (CTRL | ALT, M, Some(MAIL), Says::How),
            // (The same again changes nothing.)
            (CTRL | ALT, M, None, Says::How),
        ] {
            let got = press(|key, held| desk.key(key, held, own, &made_up()), held, key);
            assert_eq!(got, asked.map(|keys| Asked::Give(Some(keys))), "{held} {key:#x}");
            // (Let go, what was wrong is still said; and the field has the tile's own again.)
            assert!(desk.says == says, "{held} {key:#x}");
            assert!(held == 0 || desk.shows == Shows::Kept, "{held} {key:#x}");
            own = own.or(asked);
        }
        // Alone, Backspace and Delete take them out, and Esc and the mouse's button go back.
        let mut of = |key: usize, own| desk.key(key, 0, own, &made_up());
        assert_eq!([of(0x08, own), of(0x2E, own), of(0x2E, None), of(0x1B, None), of(0xA6, own)], [Some(Asked::Give(None)), Some(Asked::Give(None)), None, Some(Asked::Back), Some(Asked::Back)]);
    }

    /// A program that has the keys takes them before they get here: only their coming up is seen. (And one that was down before, alone,
    /// says nothing.)
    #[test]
    fn what_another_program_took_is_told_by_its_coming_up() {
        let mut desk = Desk::default();
        assert_eq!(desk.key(0x0D | UP, 0, None, &made_up()), None);
        assert!(desk.says == Says::How && desk.shows == Shows::Kept);
        assert_eq!([desk.key(0x11, CTRL, None, &made_up()), desk.key(0x12, CTRL | ALT, None, &made_up()), desk.key(usize::from(M) | UP, CTRL | ALT, None, &made_up())], [None; 3]);
        assert!(desk.says == Says::Used && desk.shows == Shows::Tried(MAIL));
    }

    /// From its menu it goes among the tray's icons, a click there is for it and not for a program, and with what it opens open
    /// the same point puts that away.
    #[test]
    fn a_tile_is_pinned_to_the_tray() -> Result<()> {
        use lumbak_core::state::State;
        for look in [Look::Islands, Look::Base, Look::Windows10] {
            let chosen = Settings { look, quick_small: vec![Tile::Mail, Tile::Vault, Tile::Ai, Tile::Notes], ..Settings::default() };
            let mut t = if look.flat() { Seen::on(chosen, 1.5, (1400, 1200))? } else { open(chosen, 1.5, (1400, 1200))? };
            let mut state = State::default();
            if !look.flat() {
                let (x, y) = at(&t.bar, Spot::Tile(Tile::Mail)).or_else(|| at(&t.bar, Spot::View(Tile::Mail))).unwrap();
                assert_eq!(t.bar.tile_beneath(x, y), Some(Tile::Mail));
                let on = t.bar.hit(x, y);
                assert!(t.bar.tile_menu(&t.engine, &t.painter, on, Some(Tile::Mail), false, (x, y))?);
                assert_eq!(t.bar.acts().iter().map(|(act, _)| *act).collect::<Vec<_>>(), [menu::Act::Tray(Tile::Mail, true), menu::Act::Keys(Tile::Mail)]);
                looked_at(&t, &format!("tray-{look:?}-menu"))?;
                t.bar.menu_away()?;
                t.bar.open(None)?;
            }
            let all = [Tile::Mail, Tile::Vault, Tile::Ai, Tile::Devices, Tile::Notes, Tile::Calc, Tile::Dark];
            all.iter().for_each(|tile| crate::signs::pin(&mut state, *tile, true, None));
            let mut sign = |t: &mut Seen, state: &mut State| crate::signs::sign(std::slice::from_mut(&mut t.bar), &t.painter, "\u{E839}\u{E767}", state);
            let known = sign(&mut t, &mut state)?;
            // (What only our own panel has is on no bar of Windows' looks.)
            let there: Vec<Tile> = (0..known.len()).filter_map(|n| crate::signs::tile(&known, n)).collect();
            assert_eq!(there, if look.flat() { vec![Tile::Dark] } else { all.to_vec() });
            looked_at(&t, &format!("tray-{look:?}-pinned"))?;
            if look.flat() {
                continue;
            }
            let icon = t.bar.tray_box(1);
            let (x, y) = ((icon.left + icon.right) as f32 / 2.0 - t.bar.screen.rect.left as f32, (icon.top + icon.bottom) as f32 / 2.0 - t.bar.screen.rect.top as f32);
            assert_eq!(t.bar.hit(x, y), Some(Hit::Tray(1)));
            t.bar.quick_view(Tile::Notes);
            t.bar.open(Some(Panel::Quick))?;
            tell(&mut t, 3)?;
            looked_at(&t, &format!("tray-{look:?}-open"))?;
            // (The panel may stand on the pill's own place: a click there puts it away.)
            assert!(matches!(t.bar.hit(x, y), Some(Hit::Tray(1))) || t.bar.hit(x, y) == Some(Hit::System) && t.bar.on_row((x, y)), "{look:?}");
            crate::signs::pin(&mut state, Tile::Vault, false, None);
            let known = sign(&mut t, &mut state)?;
            assert!(known.len() == 6 && !crate::signs::has(&state, Tile::Vault));
        }
        Ok(())
    }

    /// The panel on what the user has, told again after each thing.
    struct Page {
        t: Seen,
        chosen: Settings,
        name: String,
    }

    impl Page {
        fn told(&mut self, what: &str) -> Result<()> {
            tell(&mut self.t, 3)?;
            self.t.bar.quick_is_sound(what);
            looked_at(&self.t, &format!("keys-{}-{what}", self.name))
        }

        fn give(&mut self, keys: Option<Shortcut>) -> Result<Option<Tile>> {
            let was = shortcut::give(&mut self.chosen.quick_keys, self.t.bar.keys_of().unwrap(), keys);
            self.t.bar.keys_were(was);
            self.t.bar.set(&self.chosen)?;
            Ok(was)
        }

        fn press(&mut self, held: u8, key: u16) -> Option<Asked> {
            press(|key, held| self.t.bar.keys_press(key, held, &made_up()), held, key)
        }

        /// What the field and the line under it say.
        fn says(&self) -> (Vec<String>, String) {
            let Some(Content::Keys(board)) = self.t.bar.quick.body.as_ref().map(|body| &body.content) else { panic!("it isn't open") };
            (board.caps.iter().map(|cap| cap.says.clone()).collect(), board.said.as_ref().map(|(_, says)| says.clone()).unwrap_or_default())
        }
    }

    fn walk(language: Language, scale: f32) -> Result<()> {
        let quick_keys = vec![(Tile::Sound, Shortcut { held: CTRL | SHIFT, key: 0x53 }), (Tile::Dark, MAIL), (Tile::Load, Shortcut { held: CTRL | ALT | SHIFT | WIN, key: 0x79 })];
        let chosen = Settings { look: Look::Islands, quick_small: vec![Tile::Mail, Tile::Dark, Tile::Load, Tile::Night], quick_keys, ..Settings::default() };
        let t = open(chosen.clone(), scale, ((560.0 * scale) as i32, (840.0 * scale) as i32))?;
        let mut page = Page { t, chosen, name: format!("{language:?}-{}", scale * 100.0) };

        // A press on one of the user's tiles that doesn't move it; one on what there is to add adds it, as always.
        page.t.bar.quick_edit(true);
        page.told("1-edited")?;
        let (x, y) = at(&page.t.bar, Spot::Hold(Tile::Mail)).unwrap();
        page.t.bar.grab(x, y)?;
        page.t.bar.drag(x + 1.0, y)?;
        assert_eq!(page.t.bar.tile_pressed(), Some(Tile::Mail));
        assert!(page.t.bar.tile_dropped().is_none());
        let new = page.t.bar.quick.spots.iter().find_map(|(_, spot)| if let Spot::Add(tile) = spot { Some(*tile) } else { None }).unwrap();
        let (x, y) = at(&page.t.bar, Spot::Add(new)).unwrap();
        page.t.bar.grab(x, y)?;
        assert_eq!((page.t.bar.tile_pressed(), page.t.bar.tile_dropped()), (None, Some(Change::Add(new, false))));

        page.t.bar.keys_open(Tile::Mail);
        page.told("2-none")?;
        assert!(page.t.bar.keys_of() == Some(Tile::Mail) && !page.t.bar.editing() && has(&page.t.bar, Spot::Back) && !has(&page.t.bar, Spot::Unkey));
        assert_eq!(page.says().0, [asks()]);

        // As they go down; what can't be; and another tile's, which are this one's now.
        assert_eq!((page.t.bar.keys_press(0x11, CTRL, &made_up()), page.t.bar.keys_press(0x10, CTRL | SHIFT, &made_up())), (None, None));
        page.told("3-held")?;
        assert_eq!(page.says().0, held(CTRL | SHIFT));
        assert_eq!(page.t.bar.keys_press(0x11 | UP, 0, &made_up()), None);
        assert_eq!((page.t.bar.keys_press(0x11, CTRL, &made_up()), page.t.bar.keys_press(M.into(), CTRL, &made_up())), (None, None));
        page.told("4-common")?;
        assert_eq!(page.says(), (vec!["Ctrl".to_string(), "M".into()], line(Says::No(No::Common), false).0));
        assert_eq!((page.t.bar.keys_press(usize::from(M) | UP, CTRL, &made_up()), page.t.bar.keys_press(0x11 | UP, 0, &made_up())), (None, None));
        assert_eq!(page.press(CTRL | ALT, M), Some(Asked::Give(Some(MAIL))));
        assert_eq!(page.give(Some(MAIL))?, Some(Tile::Dark));
        page.told("5-taken")?;
        assert_eq!(page.says(), (caps(MAIL), line(Says::Was(Tile::Dark), true).0));
        assert!(has(&page.t.bar, Spot::Unkey) && shortcut::of(&page.chosen.quick_keys, Tile::Dark).is_none());
        // Told again nothing is new.
        tell(&mut page.t, 3)?;
        assert!(page.t.bar.quick.parts.iter().all(|p| !p.new));

        // Back it is where it was, and the tile says them.
        page.t.bar.quick_back();
        page.told("6-back")?;
        assert!(page.t.bar.editing() && !page.t.bar.viewing() && page.t.bar.keys_of().is_none());

        // From outside the edit mode, back is the first view; and taken out there are none.
        page.t.bar.quick_edit(false);
        page.told("7-first")?;
        let (x, y) = at(&page.t.bar, Spot::Tile(Tile::Mail)).unwrap();
        assert_eq!(page.t.bar.tile_beneath(x, y), Some(Tile::Mail));
        page.t.bar.keys_open(Tile::Mail);
        page.told("8-has")?;
        assert_eq!(page.press(0, 0x08), Some(Asked::Give(None)));
        assert_eq!(page.give(None)?, None);
        page.told("9-out")?;
        assert!(!has(&page.t.bar, Spot::Unkey) && page.says().0 == [asks()] && page.t.bar.tile_beneath(x, y).is_none());
        page.t.bar.quick_back();
        page.told("10-first")?;
        assert!(!page.t.bar.editing() && !page.t.bar.viewing());
        Ok(())
    }

    #[test]
    fn keys_are_given_from_the_edit_mode_taken_from_another_tile_and_taken_out() -> Result<()> {
        for (language, scale) in [(Language::En, 1.0), (Language::Es, 1.0), (Language::En, 1.5), (Language::Es, 1.5)] {
            crate::lang::choose(language);
            walk(language, scale)?;
        }
        crate::lang::choose(Language::En);
        Ok(())
    }

    /// Whatever is said has room, and so have the most keys there can be, in each language.
    #[test]
    fn all_of_it_fits() -> Result<()> {
        for language in crate::lang::measured().into_iter().map(|l| l.0) {
            crate::lang::choose(language);
            let t = open(Settings::default(), 1.0, (560, 840))?;
            let (inner, bar) = (WIDE - 2.0 * EDGE, &t.bar);
            let mut all: Vec<Says> = vec![Says::How, Says::No(No::Bare), Says::No(No::Common), Says::No(No::Windows), Says::Types('W'), Says::Used];
            all.extend(Tile::ALL.map(|(tile, _)| Says::Was(tile)));
            for (what, _) in all.into_iter().flat_map(|says| [line(says, true), line(says, false)]) {
                assert!(crate::lang::fits(&what, bar.dim.measure(&what)?.0, inner), "{what}");
            }
            for keys in (0x08..0xFF).filter_map(|key| Shortcut::new(15, key)) {
                let caps = caps(keys);
                let mut wide = NEXT * (caps.len() - 1) as f32;
                for cap in &caps {
                    wide += (bar.face.measure(cap)?.0.ceil() + 2.0 * PAD).max(CAP);
                }
                assert!(wide <= inner - 8.0, "{caps:?}: {wide}");
            }
            let (name, chip) = (bar.title.measure(told(Tile::Keys).1)?.0, bar.face.measure(unkey())?.0 + 26.0);
            assert!(crate::lang::fits(told(Tile::Keys).1, SIGN + 20.0 + 2.0 * NEAR + name + chip, inner));
            let done = bar.face.measure(crate::say("Done", "Listo"))?.0 + 26.0;
            assert!(crate::lang::fits(hint(), bar.dim.measure(hint())?.0 + 8.0 + done, inner), "{}", hint());
        }
        crate::lang::choose(Language::En);
        Ok(())
    }
}
