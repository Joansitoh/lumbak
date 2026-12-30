//! Beside what is found, the one chosen: its icon big, its name, what it is and where, and what can be done with it, as rows
//! with their keys. What those are, what they say and what they do is the menu's of a right click on it (start_item.rs).
//!
//! It goes with what is chosen, a moment later: the letters being typed never wait for it, and a pointer that goes across the
//! list to a row of it leaves it as it was. Where the menu is narrow ([`Room::beside`]) there is none.
use super::item::{asks, told};
use super::*;
use lumbak_core::offers::{self, Do};
use lumbak_core::search::Kind;
use std::mem::take;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::KillTimer;

/// Between the list and this, and how narrow each can be; and how wide this at most.
const GAP: f32 = 12.0;
const LIST: f32 = 284.0;
const LEAST: f32 = 272.0;
const MOST: f32 = 340.0;
/// Over its rows: the icon, the name and two lines more. And a row, and how few of them are worth it.
const HEAD: f32 = 148.0;
const LINE: f32 = 33.0;
const FEWEST: usize = 3;
/// Around the rows, and at the sides of what the head says.
const RIM: f32 = 6.0;
const BIG: f32 = 48.0;
const SIGN: f32 = 28.0;
/// From a row's side to its words; how high a key is, and what is between two.
const WORDS: f32 = 34.0;
const CAP: f32 = 20.0;
const APART: f32 = 4.0;
/// How long after the keys, and after the pointer came to rest on one, in ms.
pub(super) const TYPED: u32 = 60;
pub(super) const RESTED: u32 = 140;

impl Room {
    /// The list and what goes beside it, if there is room for both.
    pub(super) fn beside(&self) -> Option<(Room, Shape)> {
        let k = self.row / ROW; // (the scale)
        let gap = (GAP * k).round();
        let side = (self.wide * 0.4).clamp(LEAST * k, MOST * k).round();
        let wide = self.wide - gap - side;
        let fits = wide >= (LIST * k).floor() && rows_in(self.high, k) >= FEWEST;
        let columns = ((wide / (CELL.0 * k)) as usize).max(1); // (for how many rows go side by side)
        fits.then_some((Room { wide, columns, ..*self }, Shape { x: wide + gap, y: 0.0, w: side, h: self.high, r: self.round }))
    }
}

/// How many rows fit under its head, in that height.
fn rows_in(high: f32, scale: f32) -> usize {
    ((high / scale - HEAD - RIM) / LINE).max(0.0) as usize
}

/// A line of the head: what it says, and how far down.
type Line = Option<(String, f32, Surface)>;

struct Row {
    what: Do,
    at: Shape,
    face: Surface,
    /// It was done, and says so.
    done: bool,
}

pub(super) struct Side {
    /// From the list's top left corner.
    at: Shape,
    /// What it tells of; the same as the loop knows it (`start_item`); and whether its icon is still to come.
    key: Key,
    what: String,
    waits: bool,
    icon: Option<Surface>,
    lines: [Line; 3],
    rows: Vec<Row>,
    /// The row that is lit, and whether the keys lit it: only then is Enter for it.
    hot: Option<usize>,
    keyed: bool,
    name: Text,
    sign: Text,
    light: Plate,
    _ground: Plate,
    view: View,
}

impl Side {
    fn lit(&mut self, to: Option<usize>, keyed: bool) -> Result<()> {
        self.keyed = keyed && to.is_some();
        if to != self.hot {
            if let Some(i) = to {
                let at = self.rows[i].at;
                if self.hot.is_some() { self.light.go(at)? } else { self.light.put(at)? }
            }
            if to.is_some() != self.hot.is_some() {
                self.light.fade(if to.is_some() { 1.0 } else { 0.0 })?;
            }
            self.hot = to;
        }
        Ok(())
    }

    fn over(&self, x: f32, y: f32) -> bool {
        x >= self.at.x && x < self.at.x + self.at.w && y >= 0.0 && y < self.at.h
    }

    /// The row at that point, from the list's top left corner.
    fn row(&self, x: f32, y: f32) -> Option<usize> {
        self.rows.iter().position(|r| x >= self.at.x + r.at.x && x < self.at.x + r.at.x + r.at.w && y >= r.at.y && y < r.at.y + r.at.h)
    }
}

/// A moment's wait for what is chosen to be told of: `WM_START_SIDE` comes when it is over.
pub(super) struct Rest {
    timer: usize,
    of: Option<Key>,
}

impl Rest {
    fn new(of: Option<Key>, ms: u32) -> Rest {
        unsafe extern "system" fn over(_: HWND, _: u32, _: usize, _: u32) {
            crate::post(crate::WM_START_SIDE);
        }
        Rest { timer: unsafe { SetTimer(None, 0, ms, Some(over)) }, of }
    }
}

impl Drop for Rest {
    fn drop(&mut self) {
        unsafe { _ = KillTimer(None, self.timer) };
    }
}

/// The keys that do that, as they are written on them; the first of them that fit.
fn keys(what: Do) -> &'static [&'static [&'static str]] {
    match what {
        Do::Open => &[&["\u{E751}"]],
        // (Shift and Enter are enough.)
        Do::Elevate => &[&["Ctrl", "\u{E752}", "\u{E751}"], &["\u{E752}", "\u{E751}"]],
        _ => &[],
    }
}

/// That name in one line, or in two if it is too long for one.
fn broken<'a>(pen: &Text, name: &'a str, room: f32) -> Result<Vec<&'a str>> {
    if pen.measure(name)?.0 <= room {
        return Ok(vec![name]);
    }
    let mut at = None;
    for (i, _) in name.char_indices().filter(|c| matches!(c.1, ' ' | '_' | '-')) {
        if pen.measure(&name[..=i])?.0 > room {
            break;
        }
        at = Some(i + 1);
    }
    Ok(at.map_or(vec![name], |at| vec![name[..at].trim_end(), name[at..].trim_start()]))
}

/// Where a file is, without its first folders if all of them don't fit: the last says the most.
fn ending(pen: &Text, folder: &str, room: f32) -> Result<String> {
    let (mut rest, mut said) = (folder, folder.to_string());
    while pen.measure(&said)?.0 > room
        && let Some((_, after)) = rest.split_once('\\').filter(|(_, after)| !after.is_empty())
    {
        rest = after;
        said = format!("\u{2026}\\{rest}");
    }
    Ok(said)
}

impl Start {
    /// The bar has these pins now, for what is beside what is found to say which it can have.
    pub fn on_bar(&mut self, pins: &lumbak_core::state::State) {
        self.on_bar = pins.pins.clone();
        self.folding.all = pins.start_folders().to_vec();
        self.sizes.clone_from(&pins.tile_sizes);
    }
}

impl Open {
    /// What is to be told of beside the list: what is chosen in it. (With the keys in the foot, what was.)
    fn to_tell(&self) -> Option<Key> {
        let page = &self.page;
        if page.list != List::Found || self.room.beside().is_none() {
            return None;
        }
        match page.chosen {
            Some(i) => Some(page.places[i].key),
            None if page.places.iter().any(Place::can_be_chosen) => self.side.as_ref().map(|s| s.key),
            None => None,
        }
    }

    /// What is chosen may be another: it is told of in `ms`, if it still is then.
    pub(super) fn follow(&mut self, ms: u32) {
        let to = self.to_tell();
        if to == self.side.as_ref().map(|s| s.key) {
            self.rest = None;
        } else if self.rest.as_ref().is_none_or(|rest| rest.of != to) {
            self.rest = Some(Rest::new(to, ms));
        }
    }

    /// What each thing of the list was called is another's name now.
    pub(super) fn side_stale(&mut self) {
        if let Some(side) = &mut self.side {
            side.key = Key::Nothing;
        }
    }

    /// The light of the list is on what is told of.
    fn side_chosen(&mut self) -> Result<()> {
        let told = self.side.as_ref().and_then(|side| self.page.places.iter().position(|p| p.key == side.key));
        if told.is_some() && told != self.page.chosen { self.page.choose(told) } else { Ok(()) }
    }

    /// The keys go in, to that row: the list's light is dimmed, for Enter is not for it.
    fn side_in(&mut self, row: usize) -> Result<()> {
        self.glow(None, false)?;
        self.side_chosen()?;
        self.page.light.fade(0.5)?;
        self.side.as_mut().map_or(Ok(()), |side| side.lit(Some(row), true))
    }

    /// And out, to the list. Whether they were in.
    pub(super) fn side_out(&mut self) -> Result<bool> {
        let Some(side) = self.side.as_mut().filter(|side| side.keyed) else { return Ok(false) };
        side.lit(None, false)?;
        self.page.light.fade(1.0)?;
        Ok(true)
    }

    /// What is at that point, from the list's top left corner: a row, or nothing (of it: true).
    pub(super) fn side_pick(&self, x: f32, y: f32) -> Option<Pick> {
        let side = self.side.as_ref()?;
        side.row(x, y).map(|i| Pick::Do(side.rows[i].what))
    }

    /// The pointer is there, in the glass at `glass`. Whether it is on this, which stays as it is then.
    pub(super) fn side_point(&mut self, glass: Shape, at: Option<(f32, f32)>, chooses: bool) -> Result<bool> {
        let (left, top) = (glass.x + self.edge, glass.y + self.top);
        let on = at.map(|(x, y)| (x - left, y - top)).filter(|(x, y)| self.side.as_ref().is_some_and(|side| side.over(*x, *y)));
        let row = on.and_then(|(x, y)| self.side.as_ref()?.row(x, y));
        if row.is_some() || chooses {
            self.side_out()?;
        }
        if on.is_some() {
            self.side_chosen()?;
        }
        match &mut self.side {
            Some(side) if !side.keyed => side.lit(row, false)?,
            _ => {}
        }
        Ok(on.is_some())
    }
}

impl Bar {
    /// The moment is over: what is chosen is told of.
    pub fn start_side(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        let Some(mut open) = self.start.take_if(|open| open.rest.take().is_some()) else { return Ok(()) };
        let told = self.tell_side(painter, start, &mut open);
        self.start = Some(open);
        told
    }

    /// It goes, with what it is beside.
    pub(super) fn shut_side(&mut self, open: &mut Open) -> Result<()> {
        open.rest = None;
        let Some(side) = open.side.take() else { return Ok(()) };
        leave(side.view.visual())?;
        self.bin(side);
        Ok(())
    }

    fn make_side(&self, painter: &Painter, open: &Open, at: Shape) -> Result<Side> {
        let view = View::new(painter, at.w, at.h)?;
        view.place(at.x, open.top - open.edge)?;
        let all = view.visual().Children()?;
        let ground = Plate::new(painter, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, LIGHT)?.hidden()?;
        all.InsertAtTop(ground.visual())?;
        all.InsertAtTop(light.visual())?;
        open.plate.surface.visual().Children()?.InsertAtTop(view.visual())?;
        arrive(view.visual())?;
        let (name, sign) = (Text::new(painter, self.px(16.0), 600, WHITE)?, Text::glyphs(painter, self.px(SIGN), WHITE)?);
        Ok(Side { at, key: Key::Nothing, what: String::new(), waits: false, icon: None, lines: [None, None, None], rows: Vec::new(), hot: None, keyed: false, name, sign, light, _ground: ground, view })
    }

    /// What is chosen is told of, whatever it was: what both have stays and goes to its place, and the rest fades.
    pub(super) fn tell_side(&mut self, painter: &Painter, start: &mut Start, open: &mut Open) -> Result<()> {
        let (Some(key), Some((_, at))) = (open.to_tell(), open.room.beside()) else { return self.shut_side(open) };
        let Some((what, name, thing)) = start.thing_of(key) else { return self.shut_side(open) };
        if open.side.as_ref().is_some_and(|side| side.at != at) {
            self.shut_side(open)?;
        }
        open.rest = None;
        let mut side = match open.side.take() {
            Some(side) => side,
            None => self.make_side(painter, open, at)?,
        };
        let another = side.what != what;
        (side.key, side.what) = (key, what);
        let (kind, folder) = match key {
            Key::Thing(i) => {
                let entry = start.entry(i);
                let kind = match entry.kind {
                    Kind::File => crate::say("File", "Archivo"),
                    Kind::Folder => crate::say("Folder", "Carpeta"),
                    Kind::Known if entry.page() => crate::say("Setting", "Ajuste"),
                    Kind::Known => crate::say("App", "Aplicación"),
                };
                (kind, if entry.page() { &entry.folder } else if entry.file() { entry.key.trim_end_matches('\\').rsplit_once('\\').map_or("", |path| path.0) } else { "" })
            }
            _ => ("", ""),
        };

        // The head. Each line in the middle; one that says the same goes to its place, if it has another.
        let room = at.w - 2.0 * self.px(2.0 * RIM);
        let name_in = broken(&side.name, &name, room)?;
        let high = side.name.measure("0")?.1;
        let under = self.px(BIG + 20.0) + high * name_in.len() as f32;
        let place = ending(&self.dim, folder, room)?;
        let says = [(name_in, self.px(BIG + 18.0)), (vec![kind], under), (vec![&*place], under + self.dim.measure("0")?.1)];
        let mut gone = Vec::new();
        for (n, (parts, y)) in says.into_iter().enumerate() {
            let pen = if n == 0 { &side.name } else { &self.dim };
            let text = parts.join("\n");
            match &mut side.lines[n] {
                Some((was, up, face)) if *was == text => {
                    if std::mem::replace(up, y) != y {
                        face.slide(0.0, y)?;
                    }
                    continue;
                }
                line => gone.extend(line.take().map(|line| line.2)),
            }
            if text.is_empty() {
                continue;
            }
            let high = pen.measure("0")?.1;
            let face = Surface::new(painter, at.w as u32, (high * parts.len() as f32) as u32)?;
            face.paint(|dc| {
                parts.iter().enumerate().try_for_each(|(i, part)| {
                    let wide = pen.measure(part)?.0.min(room);
                    pen.draw(dc, part, ((at.w - wide) / 2.0).round(), high * i as f32, room)
                })
            })?;
            face.place(0.0, y)?;
            side.view.visual().Children()?.InsertAtTop(face.visual())?;
            face.enter(0.0, 0.0)?;
            side.lines[n] = Some((text, y, face));
        }

        // What can be done with it, the first always in the same place.
        let (wide, line) = (at.w - 2.0 * self.px(RIM), self.px(LINE));
        let place_of = |n: usize| Shape { x: self.px(RIM), y: self.px(HEAD) + line * n as f32, w: wide, h: line, r: self.round(ROUND - 4.0) };
        let mut had = take(&mut side.rows);
        for (n, what) in offers::first(thing, rows_in(at.h, self.screen.scale)).into_iter().enumerate() {
            let to = place_of(n);
            let row = match had.iter().position(|row| row.what == what && !(row.done && another)) {
                Some(i) => {
                    let mut row = had.swap_remove(i);
                    if row.at != to {
                        row.face.slide(to.x, to.y)?;
                        row.at = to;
                    }
                    row
                }
                None => self.side_row(painter, &side, what, to, false)?,
            };
            side.rows.push(row);
        }
        gone.extend(had.into_iter().map(|row| row.face));
        let hot = side.hot.filter(|i| *i < side.rows.len());
        if hot != side.hot {
            side.lit(hot, side.keyed)?;
        }

        if another {
            side.waits = true;
            gone.extend(side.icon.take());
        }
        for face in gone {
            face.leave()?;
            self.bin(face);
        }
        self.side_icon(painter, start, &mut side)?;
        start.icons.fetch(start.tell[1]);
        if side.keyed {
            open.page.light.fade(0.5)?; // (the list may have been filled again)
        }
        open.side = Some(side);
        Ok(())
    }

    /// The keys of that, after those words in a row so wide, each with its width; none if they don't fit.
    fn caps(&self, what: Do, words: &str, wide: f32) -> Result<Vec<(&'static str, f32)>> {
        let left = wide - self.px(WORDS) - self.dim.measure(words)?.0 - self.px(APART);
        for all in keys(what) {
            // (A sign, or a word with some air.)
            let long = |key: &str| -> Result<f32> { Ok(if key.is_ascii() { self.dim.measure(key)?.0 + 2.0 * self.px(6.0) } else { self.px(CAP + 2.0) }) };
            let caps = all.iter().map(|key| Ok((*key, long(key)?))).collect::<Result<Vec<_>>>()?;
            if caps.iter().map(|cap| cap.1 + self.px(APART)).sum::<f32>() <= left {
                return Ok(caps);
            }
        }
        Ok(Vec::new())
    }

    /// A row there: the sign, the words, and its keys at the end.
    fn side_row(&self, painter: &Painter, side: &Side, what: Do, at: Shape, done: bool) -> Result<Row> {
        let (sign, words) = if done { ("\u{E73E}", crate::say("Copied", "Copiado")) } else { told(what) };
        let (pen, keycap) = (self.dim.tinted(WHITE), self.glyph.tinted(self.dim.colour()));
        let (x, gap, cap) = (self.px(WORDS), self.px(APART), self.px(CAP));
        let (h, caps) = (pen.measure(words)?.1, self.caps(what, words, at.w)?);
        let pen_of = |key: &str| if key.is_ascii() { &self.dim } else { &keycap };
        let face = Surface::new(painter, at.w as u32, at.h as u32)?;
        face.paint(|dc| {
            let (gw, gh) = self.glyph.measure(sign)?;
            self.glyph.draw(dc, sign, self.px(10.0) + ((self.px(16.0) - gw) / 2.0).round(), ((at.h - gh) / 2.0).round(), f32::MAX)?;
            let mut right = at.w - gap;
            for (key, long) in caps.iter().rev() {
                right -= long;
                fill(dc, Shape { x: right, y: ((at.h - cap) / 2.0).round(), w: *long, h: cap, r: self.round(5.0) }, LIGHT)?;
                let (kw, kh) = pen_of(key).measure(key)?;
                pen_of(key).draw(dc, key, right + ((long - kw) / 2.0).round(), ((at.h - kh) / 2.0).round(), f32::MAX)?;
                right -= gap;
            }
            pen.draw(dc, words, x, ((at.h - h) / 2.0).round(), right - x)
        })?;
        face.place(at.x, at.y)?;
        side.view.visual().Children()?.InsertAtTop(face.visual())?;
        face.enter(0.0, 0.0)?;
        Ok(Row { what, at, face, done })
    }

    /// Its icon comes in, if it was still to come and has been read.
    fn side_icon(&self, painter: &Painter, start: &mut Start, side: &mut Side) -> Result<()> {
        if !side.waits {
            return Ok(());
        }
        let big = self.px(BIG);
        let sign = if let Key::Thing(i) = side.key { Some(start.entry(i)).filter(|e| e.page()).map(|e| e.sign.unwrap_or('\u{E713}')) } else { None };
        let icon = match sign {
            Some(sign) => {
                let (face, mut of) = (Surface::new(painter, big as u32, big as u32)?, [0; 4]);
                let of = &*sign.encode_utf8(&mut of);
                let (w, h) = side.sign.measure(of)?;
                face.paint(|dc| {
                    fill(dc, Shape { x: 0.0, y: 0.0, w: big, h: big, r: self.round(12.0) }, LIGHT)?;
                    side.sign.draw(dc, of, ((big - w) / 2.0).round(), ((big - h) / 2.0).round(), f32::MAX)
                })?;
                face
            }
            None => {
                start.big = big as u32;
                let Some(icon) = self.icon_of(painter, start, side.key, big)? else { return Ok(()) };
                icon
            }
        };
        icon.place(((side.at.w - big) / 2.0).round(), self.px(12.0))?;
        side.view.visual().Children()?.InsertAtTop(icon.visual())?;
        icon.enter(0.0, 0.0)?;
        (side.icon, side.waits) = (Some(icon), false);
        Ok(())
    }

    /// Icons were read.
    pub(super) fn side_icons(&self, painter: &Painter, start: &mut Start, open: &mut Open) -> Result<()> {
        open.side.as_mut().map_or(Ok(()), |side| self.side_icon(painter, start, side))
    }

    /// A click on that row, or Enter with the keys on it.
    pub(super) fn side_does(&mut self, painter: &Painter, open: &mut Open, what: Do) -> Result<Option<Ask>> {
        let Some(side) = &mut open.side else { return Ok(None) };
        // (Nothing else would say that it was: the menu stays as it is.)
        if let (Do::Copy | Do::CopyPath, Some(i)) = (what, side.rows.iter().position(|row| row.what == what && !row.done)) {
            let row = self.side_row(painter, side, what, side.rows[i].at, true)?;
            let old = std::mem::replace(&mut side.rows[i], row);
            old.face.leave()?;
            self.bin(old.face);
        }
        let key = &side.what;
        Ok(Some(asks(what, key).unwrap_or_else(|| Ask::Keep(what, key.clone()))))
    }

    /// A key that is for this: Tab, or the right arrow from the end of the list, goes in; there the arrows up and down and Tab go
    /// through the rows, Enter does one, and the left arrow and Esc go back. None: it is for the rest of the menu; or what it asks for.
    pub(super) fn side_key(&mut self, painter: &Painter, start: &mut Start, open: &mut Open, key: usize) -> Result<Option<Option<Ask>>> {
        if open.page.list != List::Found {
            return Ok(None);
        }
        let back = key == 0x09 && !cfg!(test) && unsafe { GetKeyState(VK_SHIFT.0.into()) } < 0;
        let Some(at) = open.side.as_ref().filter(|side| side.keyed).and_then(|side| side.hot) else {
            let comes = match key {
                // (From the foot, back from its first.)
                0x09 if back => open.keyed && open.doors.first().map(|d| d.1) == open.hot,
                0x09 => !open.keyed,
                0x27 => !open.keyed && open.page.chosen.is_some() && toward(&open.page.places, open.page.chosen, Way::Right).is_none(),
                _ => false,
            };
            if !comes {
                return Ok(None);
            }
            self.tell_side(painter, start, open)?; // (it may still have been waiting)
            let Some(last) = open.side.as_ref().and_then(|side| side.rows.len().checked_sub(1)) else { return Ok(None) };
            return open.side_in(if back { last } else { 0 }).map(|_| Some(None));
        };
        let Some(side) = &open.side else { return Ok(None) };
        let (last, what) = (side.rows.len() - 1, side.rows[at].what);
        let to = match key {
            0x0D => return self.side_does(painter, open, what).map(Some),
            0x25 | 0x1B => None,
            0x09 if back => at.checked_sub(1),
            0x09 if at == last => {
                open.side_out()?;
                return Ok(None); // (to the foot)
            }
            0x09 | 0x28 => Some((at + 1).min(last)),
            0x26 => Some(at.saturating_sub(1)),
            0x24 | 0x21 => Some(0),
            0x23 | 0x22 => Some(last),
            _ => Some(at),
        };
        match to {
            Some(to) => open.side_in(to)?,
            None => _ = open.side_out()?,
        }
        Ok(Some(None))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::edge::Edge;
    use lumbak_core::offers::Can;
    use lumbak_core::search::Item;
    use lumbak_core::settings::Look;

    const FILES: [(&str, bool); 3] = [(r"C:\Made up\Work\2026\Invoice 114.xlsx", false), (r"C:\Made up\Work\Inbox", true), (r"D:\Clients\Somebody and sons\Archive\2026\Autumn\Interview with a very long name that goes over to another line.txt", false)];

    /// Start of a made-up user.
    fn start() -> Start {
        let mut start = Start::of_nobody();
        let can = Can { elevate: true, place: true, uninstall: true, empty: false };
        let apps = ["Internet Reader", "Invoices", "Paint"].iter().enumerate().map(|(n, name)| Item { name: name.to_string(), key: Seen::app(n), can, ..Default::default() });
        let page = Item { name: "Installed apps".into(), key: "page:SettingsPageApps".into(), sign: Some('\u{E71D}'), ..Default::default() };
        start.index = Index::new(apps.chain([page]).collect());
        (start.stamp, start.user) = (Some(0), "Somebody".into());
        start
    }

    /// The menu of its own tile, which is wide enough.
    fn tile() -> Settings {
        Settings { start_menu: StartMenu::Tile, ..Settings::default() }
    }

    /// The menu open, with "in" typed and its files found; and the moment over, for the first to be told of.
    fn found(chosen: Settings, scale: f32, start: &mut Start) -> Result<Seen> {
        let mut seen = Seen::on(chosen, scale, ((1200.0 * scale) as i32, (760.0 * scale) as i32))?;
        if seen.bar.start_in_pill() {
            seen.bar.start_room(start, &[]);
            seen.bar.open(Some(Panel::Home))?;
        }
        seen.bar.start(&seen.engine, &seen.painter, start, &[])?;
        "in".encode_utf16().try_for_each(|unit| seen.bar.start_typed(&seen.painter, start, unit))?;
        start.pretend_found("in", &FILES);
        seen.bar.start_read(&seen.painter, start, Some(false))?;
        seen.bar.start_side(&seen.painter, start)?;
        Ok(seen)
    }

    fn key(seen: &mut Seen, start: &mut Start, key: usize) -> Result<Option<Ask>> {
        seen.bar.start_key(&seen.painter, start, key)
    }

    fn side(seen: &Seen) -> &Side {
        seen.bar.start.as_ref().unwrap().side.as_ref().unwrap()
    }

    fn offered(seen: &Seen) -> Vec<Do> {
        side(seen).rows.iter().map(|row| row.what).collect()
    }

    /// The middle of the row that does that, on the screen; and of the list's of that place.
    fn row_at(seen: &Seen, what: Do) -> (f32, f32) {
        let (glass, open, side) = (seen.bar.start_at().unwrap(), seen.bar.start.as_ref().unwrap(), side(seen));
        let at = side.rows.iter().find(|row| row.what == what).unwrap().at;
        (glass.x + open.edge + side.at.x + at.x + at.w / 2.0, glass.y + open.top + at.y + at.h / 2.0)
    }

    fn found_at(seen: &Seen, n: usize) -> (f32, f32) {
        let (glass, open) = (seen.bar.start_at().unwrap(), seen.bar.start.as_ref().unwrap());
        let at = open.page.places[n].at;
        (glass.x + open.edge + at.x + at.w / 2.0, glass.y + open.top + at.y + at.h / 2.0)
    }

    const ROOM: Room = Room { wide: 576.0, columns: 6, cell: (96.0, 88.0), row: 44.0, label: 32.0, round: 14.0, high: 352.0 };

    #[test]
    fn there_is_one_only_where_both_have_room() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let of = |wide: f32, rows: f32| Room { wide: (wide * scale).round(), row: (44.0f32 * scale).round(), high: rows * (44.0f32 * scale).round(), ..ROOM };
            let (list, at) = of(576.0, 8.0).beside().unwrap();
            assert!(list.wide >= 283.0 * scale && at.w >= 271.0 * scale && list.wide < at.x && (at.x + at.w - 576.0 * scale).abs() <= 1.0, "{scale}: {} {at:?}", list.wide);
            assert_eq!(rows_in(at.h, scale), 6);
            assert!(of(412.0, 8.0).beside().is_none() && of(576.0, 4.0).beside().is_none());
            // Wide, the list has the more; and one row a line until it would be too long.
            let (list, at) = of(1072.0, 8.0).beside().unwrap();
            assert!(at.w == 340.0 * scale && list.abreast() == 1);
        }
    }

    #[test]
    fn the_keys_go_in_do_things_and_come_back_and_typing_goes_on() -> Result<()> {
        let mut start = start();
        let mut seen = found(tile(), 1.0, &mut start)?;
        assert_eq!(offered(&seen), [Do::Open, Do::Elevate, Do::Place, Do::PinStart, Do::PinBar, Do::Uninstall]);
        let first = key(&mut seen, &mut start, 0x0D)?;
        // In by the right arrow, down to the third, and out: Enter is for the row while it is lit, and then for the app again.
        assert_eq!(key(&mut seen, &mut start, 0x27)?, None);
        assert_eq!(key(&mut seen, &mut start, 0x0D)?, first);
        key(&mut seen, &mut start, 0x28)?;
        key(&mut seen, &mut start, 0x28)?;
        let app = side(&seen).what.clone();
        assert_eq!(key(&mut seen, &mut start, 0x0D)?, Some(Ask::Place(app.clone())));
        key(&mut seen, &mut start, 0x28)?;
        assert_eq!(key(&mut seen, &mut start, 0x0D)?, Some(Ask::Keep(Do::PinStart, app.clone())));
        // As administrator it is the app that starts, whatever row is lit. (Asked, and never done here.)
        assert_eq!(seen.bar.start_raise(&seen.painter, &mut start)?, Some(Ask::Elevate(app)));
        assert!(!side(&seen).keyed);
        for out in [0x25, 0x1B] {
            key(&mut seen, &mut start, 0x09)?;
            assert!(side(&seen).keyed);
            assert_eq!(key(&mut seen, &mut start, out)?, None);
            assert!(!side(&seen).keyed && seen.bar.start_text() == "in");
        }
        // Tab goes through its rows, on to the foot, and round to the list.
        for _ in 0..6 {
            key(&mut seen, &mut start, 0x09)?;
        }
        assert!(side(&seen).keyed && side(&seen).hot == Some(5));
        key(&mut seen, &mut start, 0x09)?;
        assert!(!side(&seen).keyed && seen.bar.start.as_ref().unwrap().keyed);
        // A letter is written, whatever row is lit.
        key(&mut seen, &mut start, 0x26)?;
        key(&mut seen, &mut start, 0x09)?;
        seen.bar.start_typed(&seen.painter, &mut start, u16::from(b'v'))?;
        assert!(seen.bar.start_text() == "inv" && !seen.bar.start.as_ref().unwrap().side.as_ref().unwrap().keyed);
        // Nothing typed, nothing beside.
        key(&mut seen, &mut start, 0x1B)?;
        assert!(seen.bar.start.as_ref().unwrap().side.is_none() && seen.bar.start.as_ref().unwrap().rest.is_none());
        Ok(())
    }

    #[test]
    fn it_follows_the_pointer_only_where_it_rests() -> Result<()> {
        let mut start = start();
        let mut seen = found(tile(), 1.0, &mut start)?;
        let told = side(&seen).key;
        // Across another row to a row of what can be done: what is told of stays, and is what is chosen.
        let (over, open) = (found_at(&seen, 2), row_at(&seen, Do::Open));
        seen.bar.point(Some(over))?;
        assert!(seen.bar.start.as_ref().unwrap().rest.is_some() && side(&seen).key == told);
        seen.bar.point(Some(open))?;
        let menu = seen.bar.start.as_ref().unwrap();
        assert!(menu.rest.is_none() && menu.page.places[menu.page.chosen.unwrap()].key == told && side(&seen).hot == Some(0));
        // (What was left in the queue of a rest that was called off does nothing.)
        seen.bar.start_side(&seen.painter, &mut start)?;
        assert!(side(&seen).key == told && seen.bar.beneath(open.0, open.1) == Some(Hit::Found(Some(Pick::Do(Do::Open)))));
        // Rested on, it is told of; what both offer isn't painted again.
        seen.bar.point(Some(over))?;
        seen.bar.start_side(&seen.painter, &mut start)?;
        assert!(side(&seen).key != told);
        Ok(())
    }

    /// What can be done is the menu's of a right click, for each kind of thing; and it asks for the same.
    #[test]
    fn it_offers_what_the_menu_of_a_right_click_does() -> Result<()> {
        let mut start = start();
        let mut seen = found(tile(), 1.0, &mut start)?;
        for n in 0..seen.bar.start.as_ref().unwrap().page.places.len() {
            let what = side(&seen).what.clone();
            let theirs = seen.bar.start_asks(&seen.engine, &seen.painter, &start, &Default::default(), None, None)?.unwrap();
            assert_eq!(what, theirs, "{n}");
            let acts: Vec<Do> = seen.bar.acts().into_iter().filter_map(|act| if let crate::Act::Thing(what) = act.0 { Some(what) } else { None }).collect();
            let ours = offered(&seen);
            assert!(!ours.is_empty() && acts.iter().filter(|act| ours.contains(act)).eq(&ours), "{ours:?} of {acts:?}");
            seen.bar.menu_away()?;
            for row in ours {
                let ask = seen.bar.start_pick(&seen.painter, &mut start, Pick::Do(row))?;
                assert_eq!(ask, Some(asks(row, &what).unwrap_or(Ask::Keep(row, what.clone()))));
            }
            key(&mut seen, &mut start, 0x28)?;
            seen.bar.start_side(&seen.painter, &mut start)?;
        }
        Ok(())
    }

    #[test]
    fn what_is_pinned_from_it_can_be_unpinned_and_the_light_stays() -> Result<()> {
        let mut start = start();
        let mut seen = found(tile(), 1.0, &mut start)?;
        key(&mut seen, &mut start, 0x28)?;
        seen.bar.start_side(&seen.painter, &mut start)?;
        let (told, app) = (side(&seen).key, side(&seen).what.clone());
        start.on_bar(&lumbak_core::state::State { pins: vec![app.clone()], ..Default::default() });
        seen.bar.start_pinned(&seen.painter, &mut start, &[app])?;
        assert!(offered(&seen).contains(&Do::UnpinStart) && offered(&seen).contains(&Do::UnpinBar) && side(&seen).key == told);
        let open = seen.bar.start.as_ref().unwrap();
        assert!(open.page.places[open.page.chosen.unwrap()].key == told);
        Ok(())
    }

    #[test]
    fn in_every_language_the_keys_fit_after_the_words() -> Result<()> {
        for scale in [1.0, 1.25, 1.5] {
            let mut start = start();
            let seen = found(tile(), scale, &mut start)?;
            for words in ["Run as administrator", "Ejecutar como administrador", "Executar como administrador"] {
                assert!(!seen.bar.caps(Do::Elevate, words, side(&seen).rows[0].at.w)?.is_empty(), "{words} at {scale}");
            }
        }
        Ok(())
    }

    /// Asked for, they are the four with a word each and the way back, whole in the foot in every language; and who the user is comes back after.
    #[test]
    fn the_ways_of_leaving_have_their_room() -> Result<()> {
        for (spoken, ..) in crate::lang::measured() {
            crate::lang::choose(spoken);
            for menu in [StartMenu::Tile, StartMenu::Pill] {
                let mut start = start();
                start.user = "Somebody".into();
                let mut seen = found(Settings { start_menu: menu, ..Settings::default() }, 1.0, &mut start)?;
                let doors = |seen: &Seen| seen.bar.start.as_ref().unwrap().doors.clone();
                seen.bar.start_pick(&seen.painter, &mut start, Pick::Leaving)?;
                let (all, wide) = (doors(&seen), seen.bar.start.as_ref().unwrap().at.w);
                assert_eq!(all.iter().filter(|d| matches!(d.1, Pick::Power(_))).count(), 4);
                assert!(all.iter().all(|d| d.1 != Pick::Account && d.0.x >= 0.0 && d.0.x + d.0.w <= wide), "{spoken:?} {menu:?}: {:?} of {wide}", all.iter().map(|d| (d.0.x, d.0.w)).collect::<Vec<_>>());
                for (word, action) in [("Sign out", power::Action::SignOut), ("Shut down", power::Action::ShutDown)] {
                    let at = all.iter().find(|d| d.1 == Pick::Power(action)).unwrap().0;
                    let what = crate::say(word, match action { power::Action::SignOut => "Cerrar sesión", _ => "Apagar" });
                    assert!(crate::lang::fits(what, seen.bar.dim.measure(what)?.0, at.w), "{spoken:?} {menu:?}: {what}");
                }
                seen.bar.start_pick(&seen.painter, &mut start, Pick::Leaving)?;
                assert!(doors(&seen).iter().any(|d| d.1 == Pick::Account));
            }
        }
        Ok(())
    }

    #[test]
    fn it_leaves_no_big_icon_behind() -> Result<()> {
        let mut start = start();
        let seen = found(tile(), 1.0, &mut start)?;
        start.pins = vec![(Seen::app(0), "Internet Reader".into())];
        assert!(start.icons.have.keys().any(|key| key.1 == 48));
        drop(seen);
        start.rest();
        assert!(start.icons.have.keys().all(|key| key.1 != 48));
        Ok(())
    }

    /// The main pill's menu as it comes is narrow, and in blocks it is as wide as the other. At every edge all of it is in the glass.
    #[test]
    fn at_every_edge_and_scale_it_is_inside_or_isnt_there() -> Result<()> {
        for menu in [StartMenu::Tile, StartMenu::Pill] {
            for look in [Look::Islands, Look::Base] {
                for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.25), (Edge::Left, 1.5), (Edge::Right, 1.0)] {
                    let mut start = start();
                    let seen = found(Settings { look, position, start_menu: menu, ..Settings::default() }, scale, &mut start)?;
                    let (open, glass) = (seen.bar.start.as_ref().unwrap(), seen.bar.start_at().unwrap());
                    assert_eq!(open.side.is_some(), menu == StartMenu::Tile, "{menu:?} {look:?} {position:?}");
                    let Some(side) = &open.side else { continue };
                    assert!(open.edge + side.at.x + side.at.w <= glass.w && open.top + side.at.h <= glass.h);
                    assert!(side.rows.iter().all(|row| row.at.y + row.at.h <= side.at.h && row.at.x + row.at.w <= side.at.w));
                }
            }
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): each kind of thing, with the pointer and with the keys, and at each scale.
    #[test]
    fn what_it_looks_like() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let wide = |columns| {
            let mut menu = blocks::Menu::of(blocks::Style::Work.laid(), blocks::COLUMNS);
            menu.columns = columns;
            menu
        };
        let tile = tile();
        let shots = [
            ("islands", tile.clone(), 1.0),
            ("base", Settings { look: Look::Base, ..tile.clone() }, 1.25),
            ("middle-top", Settings { start_place: StartPlace::Middle, position: Edge::Top, ..tile.clone() }, 1.5),
            ("left", Settings { position: Edge::Left, ..tile.clone() }, 1.0),
            ("pill-blocks", Settings { start_menu: StartMenu::Pill, start_blocks: wide(12), ..tile.clone() }, 1.0),
            ("wide", Settings { start_blocks: wide(18), start_place: StartPlace::Middle, ..tile }, 1.0),
        ];
        for (name, chosen, scale) in shots {
            let mut start = start();
            let mut seen = found(chosen, scale, &mut start)?;
            let look = |seen: &mut Seen, start: &mut Start, what: &str| -> Result<()> {
                std::thread::sleep(std::time::Duration::from_millis(500));
                seen.bar.start_icons(&seen.painter, start)?;
                looked_at(seen, &format!("side-{name}-{what}"))
            };
            look(&mut seen, &mut start, "app")?;
            key(&mut seen, &mut start, 0x23)?;
            seen.bar.start_side(&seen.painter, &mut start)?;
            key(&mut seen, &mut start, 0x27)?;
            key(&mut seen, &mut start, 0x28)?;
            look(&mut seen, &mut start, "file")?;
            if name != "islands" {
                continue;
            }
            seen.bar.start_pick(&seen.painter, &mut start, Pick::Do(Do::CopyPath))?;
            look(&mut seen, &mut start, "copied")?;
            for n in 1..4 {
                key(&mut seen, &mut start, 0x25)?;
                key(&mut seen, &mut start, 0x26)?;
                seen.bar.start_side(&seen.painter, &mut start)?;
                look(&mut seen, &mut start, &format!("up-{n}"))?;
            }
            "zz".encode_utf16().try_for_each(|unit| seen.bar.start_typed(&seen.painter, &mut start, unit))?;
            seen.bar.start_side(&seen.painter, &mut start)?;
            look(&mut seen, &mut start, "nothing")?;
        }
        Ok(())
    }
}
