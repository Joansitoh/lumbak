//! The call going on and the one that comes in, as their widget tells them. On the pill: the app's icon and a round key each for
//! the microphone and the sound, red while they are muted; beside it, who calls and the keys to answer or not. How long it has
//! lasted comes between the icon and the keys while the pointer is there, and of those two the one that isn't under the pointer
//! makes room; or it is always there (`Settings::talk_time`). It has no panel: a click on it, but on a key, brings the app. Which call it is, is `crate::talk`'s.
use super::*;
use lumbak_core::sounds::Sound;
use lumbak_core::talk::{Keys, What, outline};
use lumbak_core::timer;
use lumbak_core::toast::Tone;
use std::time::{Duration, Instant};

const OF: Widget = Widget::Talk;
const ICON: f32 = 22.0;
const ROUND: f32 = 28.0;
/// From the icon to the words, from those to the first key, from one key to the next, and from the call to the one that comes in.
const WORDS: f32 = 7.0;
const BEFORE: f32 = 9.0;
const NEXT: f32 = 6.0;
const APART: f32 = 16.0;
/// The most a name takes, and the words of a key; and the air at the sides of these.
const NAME: f32 = 130.0;
const LABEL: f32 = 96.0;
const SIDE: f32 = 11.0;

/// How long it has lasted; and what a key does: it takes the call, or ends it (or something is muted).
const GREEN: Color = Color { A: 255, R: 104, G: 214, B: 138 };
const TAKES: Color = Color { A: 255, R: 38, G: 150, B: 78 };
const RED: Color = Color { A: 255, R: 214, G: 58, B: 62 };
/// The line around the app's icon while the user is heard: how thick it is, and the air to the icon.
const VOICE: (f32, f32) = (2.0, 1.5);
const REST: Color = Color { A: 34, ..WHITE };

const MICROPHONE: [&str; 2] = ["\u{E720}", "\u{F781}"];
const HEADPHONES: &str = "\u{E7F6}";
const TAKE: &str = "\u{E717}";
const HANG_UP: &str = "\u{E778}";

/// What of it is clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    /// The icon of the call's app, and all of the pill that is no key.
    App,
    Microphone,
    Sound,
    /// Who calls, and one of the buttons of that toast, by its place there.
    Caller,
    Button(usize),
}

/// The call going on.
#[derive(Clone, PartialEq)]
pub struct Call {
    pub app: String,
    pub name: String,
    pub began: Instant,
    pub microphone: Option<Sound>,
    pub sound: Option<Sound>,
    /// The user is heard in it now, as far as its app says.
    pub heard: bool,
}

/// The one that comes in, with its toast's own buttons.
#[derive(Clone, PartialEq)]
pub struct Rings {
    pub id: u32,
    pub app: String,
    pub who: String,
    pub buttons: Vec<(String, Tone)>,
    pub keys: Keys,
}

impl Call {
    pub fn is_muted(&self, what: What) -> bool {
        self.of(what).is_some_and(|s| s.muted)
    }

    fn of(&self, what: What) -> Option<Sound> {
        match what {
            What::Microphone => self.microphone,
            What::Sound => self.sound,
        }
    }

}

/// "02:05", for a call that began then: with the same figures for the whole of the first hour. (Where a bar stands there is no
/// room for the seconds after that.)
fn lasts(began: Instant, stands: bool) -> String {
    let label = timer::label(Duration::from_secs(began.elapsed().as_secs()));
    match label.split_once(':') {
        Some((hours, rest)) if stands && rest.len() > 2 => format!("{hours}h{}", &rest[..2]),
        _ => format!("{label:0>5}"),
    }
}

/// It with every figure the same: as wide as any other so long.
fn mold(time: &str) -> String {
    time.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect()
}

fn what_of(key: Key) -> Option<What> {
    match key {
        Key::Microphone => Some(What::Microphone),
        Key::Sound => Some(What::Sound),
        _ => None,
    }
}

/// What a key looks like.
enum Face<'a> {
    /// The microphone or the headphones, which can be crossed.
    Mutes(What),
    Sign(&'static str, Color),
    /// Its toast's own words.
    Says(&'a str, Color),
}

struct Round {
    key: Key,
    at: Shape,
    /// (Held for it to be there: a plate that is let go shows no more.)
    _ground: Plate,
    light: Plate,
    lit: bool,
    /// The ground of what is muted, and both signs. (None of these on one that can't be.)
    red: Option<Plate>,
    signs: Vec<Surface>,
    muted: bool,
}

impl Round {
    fn mute(&mut self, muted: bool) -> Result<()> {
        if std::mem::replace(&mut self.muted, muted) == muted {
            return Ok(());
        }
        let seen = |on: bool| if on { 1.0 } else { 0.0 };
        self.red.iter().try_for_each(|red| red.fade(seen(muted)))?;
        self.signs.iter().enumerate().try_for_each(|(n, sign)| sign.fade(seen((n == 1) == muted)))
    }

    fn point(&mut self, on: bool) -> Result<()> {
        if std::mem::replace(&mut self.lit, on) == on { Ok(()) } else { self.light.fade(if on { 1.0 } else { 0.0 }) }
    }
}

enum Said {
    Time(Digits),
    Name(Surface),
    Nothing,
}

/// The call, or the one that comes in, as it is on the pill.
struct Group {
    /// What it was made of: of anything else it is another.
    is: String,
    app: String,
    pin: Pin,
    name: Surface,
    /// Its picture, once it is known.
    icon: Surface,
    drawn: bool,
    /// Around it, while the user is heard. (It hangs from it.)
    voice: Plate,
    said: Said,
    /// The time that is out only with the pointer on the pill, and since when it counts.
    time: Option<(Digits, Instant)>,
    /// What holds the keys, which go to the icon when what is said goes.
    keys: Surface,
    round: Vec<Round>,
    /// The icon's own key, and how far what is it goes.
    whose: (Key, f32),
    wide: f32,
    /// How much shorter it is without what it says.
    cut: f32,
}

impl Group {
    fn width(&self, narrow: bool) -> f32 {
        if narrow { self.wide - self.cut } else { self.wide }
    }

    fn fold(&self, narrow: bool, stands: bool) -> Result<()> {
        let (seen, to) = if narrow { (0.0, -self.cut) } else { (1.0, 0.0) };
        match &self.said {
            Said::Time(time) => time.fade(seen)?,
            Said::Name(name) => name.fade(seen)?,
            Said::Nothing => {}
        }
        if stands { self.keys.slide(0.0, to) } else { self.keys.glide(to) }
    }
}

/// What of the widget is only its own.
#[derive(Default)]
pub struct Talk {
    groups: Vec<Group>,
    /// The time is out: with the pill longer before all that is on it, where the icon goes, or after, where the keys do; and how
    /// much longer it is.
    out: Option<(bool, f32)>,
}

impl Bar {
    /// This is the call going on, if there is one, and the one that comes in. Told every second while its time is seen.
    pub fn talk(&mut self, painter: &Painter, icons: &mut Icons, call: Option<&Call>, rings: Option<&Rings>) -> Result<()> {
        let on = self.chosen.has(OF);
        let (call, rings) = (call.filter(|_| on), rings.filter(|_| on));
        if call.is_none() && rings.is_none() {
            self.talk.out = None;
            return self.idle(OF);
        }
        let (stands, was) = (self.stands(), self.widget_wide(OF));
        let first = !std::mem::replace(&mut self.widgets[OF as usize].shows, true);
        let mut old = std::mem::take(&mut self.talk.groups);
        if first {
            old.clear(); // (they went under the edge with the pill)
        }
        let time = call.map(|call| lasts(call.began, stands)).unwrap_or_default();
        let mold = if self.chosen.talk_time { mold(&time) } else { "out".to_string() };
        let is = [
            call.map(|call| format!("in {stands} {mold} {}", call.app)),
            rings.map(|rings| format!("rings {stands} {} {} {:?} {:?}", rings.id, rings.who, rings.buttons, rings.keys)),
        ];
        let (mut groups, mut come_in) = (Vec::new(), Vec::new());
        for (n, is) in is.into_iter().enumerate().filter_map(|(n, is)| Some((n, is?))) {
            let there = old.iter().position(|group| group.is == is);
            come_in.push(there.is_none());
            groups.push(match (there, call, rings) {
                (Some(at), ..) => old.swap_remove(at),
                (None, Some(call), _) if n == 0 => self.call_group(painter, is, call, &mold)?,
                (None, _, Some(rings)) => self.ring_group(painter, is, rings)?,
                _ => continue,
            });
        }
        let others = first || !old.is_empty() || come_in.contains(&true);
        for group in &mut groups {
            if let (Said::Time(digits), Some(_)) = (&group.said, call) {
                digits.show(&time)?;
                if stands {
                    digits.place(((self.px(self.high()) - digits.wide(&time)) / 2.0).round(), self.px(ICON))?;
                }
            }
            for round in &mut group.round {
                if let (Some(what), Some(call)) = (what_of(round.key), call) {
                    round.mute(call.is_muted(what))?;
                }
            }
            let side = self.px(ICON);
            if !group.drawn && let Some(icon) = icons.get(&group.app, side as u32) {
                group.icon.paint(|dc| picture(dc, &icon.bgra, (icon.w, icon.h), (0.0, 0.0), (side, side)))?;
                group.icon.arrive()?;
                if icon.w == icon.h {
                    group.voice.put(self.around(outline(&icon.bgra, icon.w as usize)))?;
                }
                group.drawn = true;
            }
        }
        self.talk.groups = groups;
        self.hears(call)?;
        // (An hour has gone and it is longer, or there is no such time any more.)
        let out = self.talk.out.and_then(|(before, _)| Some((before, self.time_long()?)));
        if others || std::mem::replace(&mut self.talk.out, out) != out {
            let (widths, between) = ([false, true].map(|narrow| self.talk.groups.iter().map(|g| g.width(narrow)).sum::<f32>()), self.px(APART));
            let gaps = between * (self.talk.groups.len() - 1) as f32;
            self.widgets[OF as usize].own = Some((widths[0] + gaps, widths[1] + gaps));
            self.lay()?;
            self.spread_talk(|n| first || come_in[n])?;
            self.part_talk()?;
            let (grows, way) = (self.widget_wide(OF) > was, self.px(6.0));
            for (group, _) in self.talk.groups.iter().zip(&come_in).filter(|(_, new)| **new && !first) {
                come(&group.name, false, if grows { 110 } else { 40 }, way)?;
            }
            for group in old {
                group.name.exit(0.0, way)?;
                self.bin(group);
            }
        }
        self.set_time()
    }

    /// Whether the user is heard in that call: a green line around its app's icon.
    pub fn hears(&self, call: Option<&Call>) -> Result<()> {
        let on = call.is_some_and(|call| call.heard && !call.is_muted(What::Microphone));
        let of = |group: &&Group| group.whose.0 == Key::App;
        self.talk.groups.iter().filter(of).try_for_each(|group| group.voice.show(if on { 1.0 } else { 0.0 }, if on { 90 } else { 220 }))
    }

    /// That line, for an icon with so much air at its edge and corners so round (`outline`).
    fn around(&self, (air, round): (f32, f32)) -> Shape {
        let (side, out) = (self.px(ICON), self.px(VOICE.0 + VOICE.1));
        let from = air * side - out;
        Shape { x: from, y: from, w: side - 2.0 * from, h: side - 2.0 * from, r: if round > 0.0 { round * side + out } else { 0.0 } }
    }

    /// The groups go to their places on the pill; those that `are_there` are put.
    fn spread_talk(&self, are_there: impl Fn(usize) -> bool) -> Result<()> {
        let (swing, narrow) = (self.widgets[OF as usize].glass.swing(), self.fit.narrow[OF as usize]);
        for (n, (group, x)) in self.talk.groups.iter().zip(self.talk_places()).enumerate() {
            if are_there(n) {
                group.pin.put(x)?;
                if narrow {
                    group.fold(true, self.stands())?;
                }
            } else {
                group.pin.go(x, swing)?;
            }
        }
        Ok(())
    }

    /// Where each starts, from the middle of the pill.
    fn talk_places(&self) -> Vec<f32> {
        let narrow = self.fit.narrow[OF as usize];
        let (before, long) = self.time_out().unwrap_or((true, 0.0));
        let mut x = -self.widget_wide(OF) / 2.0 + if before { long } else { 0.0 };
        self.talk.groups.iter().map(|group| {
            let at = x;
            x += group.width(narrow) + self.px(APART) + if group.time.is_some() && !before { long } else { 0.0 };
            at
        }).collect()
    }

    // ---- The time, with the pointer there

    /// How far the icon and the keys are from their place with the time in, for it to be between them.
    fn parted(&self, group: &Group) -> (f32, f32) {
        match self.talk.out {
            Some((before, long)) if group.time.is_some() => if before { (-long, 0.0) } else { (0.0, long) },
            _ => (0.0, 0.0),
        }
    }

    fn part_talk(&self) -> Result<()> {
        for group in self.talk.groups.iter().filter(|group| group.time.is_some()) {
            let ((icon, keys), in_middle) = (self.parted(group), ((self.px(self.high()) - self.px(ICON)) / 2.0).round());
            let ((x, y), (to_x, to_y)) = (self.pair((icon, in_middle)), self.pair((keys, 0.0)));
            group.icon.slide(x, y)?;
            group.keys.slide(to_x, to_y)?;
        }
        Ok(())
    }

    /// How much of the pill the time takes now, and whether it is before all the rest.
    pub(in crate::bar) fn time_out(&self) -> Option<(bool, f32)> {
        self.talk.out
    }

    /// How long the time is with the air between it and the rest. None: it isn't one that comes and goes.
    fn time_long(&self) -> Option<f32> {
        let (digits, began) = self.talk.groups.iter().find_map(|group| group.time.as_ref())?;
        let size = (digits.wide(&mold(&lasts(*began, self.stands()))), digits.high());
        Some((self.pair(size).0 + self.px(if self.stands() { 0.0 } else { WORDS })).ceil())
    }

    /// The time is the one of now, in its place after the icon.
    fn set_time(&self) -> Result<()> {
        let (Some(_), Some(group)) = (self.talk.out, self.talk.groups.iter().find(|group| group.time.is_some())) else { return Ok(()) };
        let Some((digits, began)) = &group.time else { return Ok(()) };
        let time = lasts(*began, self.stands());
        let (size, across) = ((digits.wide(&time), digits.high()), self.px(self.high()));
        let along = self.parted(group).0 + self.px(ICON) + self.px(if self.stands() { 0.0 } else { WORDS });
        let (x, y) = self.pair((along, ((across - self.pair(size).1) / 2.0).round()));
        digits.place(x, y)?;
        digits.show(&time)
    }

    /// The pointer is there, or gone: on the pill, the time comes out, and the pill is longer by the end that has room for it (with
    /// none in the row, it doesn't).
    pub(in crate::bar) fn over_talk(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let pill = self.in_row()[OF.part() as usize];
        let on = self.held_part().is_none() && at.is_some_and(|(x, y)| x >= pill.x && x < pill.x + pill.w && y >= pill.y && y < pill.y + pill.h);
        let was = self.talk.out;
        if on == was.is_some() || on && (self.carrying() || !self.widgets[OF as usize].shows) {
            return Ok(());
        }
        let long = if on { self.time_long() } else { None };
        let on_icon = at.is_some_and(|(x, y)| self.talk_at(x, y) == Some(Key::App));
        self.talk.out = long.and_then(|long| self.end_for_time(long, on_icon));
        if self.talk.out == was {
            return Ok(());
        }
        self.set_time()?;
        for (digits, _) in self.talk.groups.iter().filter_map(|group| group.time.as_ref()) {
            digits.fade(if on { 1.0 } else { 0.0 })?;
        }
        self.lay()?;
        self.spread_talk(|_| false)?;
        self.part_talk()?;
        crate::post(crate::WM_TALK); // (each second from now on, or no more)
        Ok(())
    }

    /// Where a time so long goes with nothing pushed out of the screen, nor an app to another row: if it can be, with what is
    /// under the pointer where it is.
    fn end_for_time(&mut self, long: f32, on_icon: bool) -> Option<(bool, f32)> {
        if let Some(flat) = &self.flat {
            let row = |more: f32| {
                let mut parts = self.parts(flat);
                parts.widgets[OF as usize] += more;
                let row = flat.skin.sizes.row(parts);
                (row.rows, if row.rows > 1 { row.each } else { 0 })
            };
            return (row(0.0) == row(long)).then_some((true, long));
        }
        // (After the rest it would push away the keys of who calls.)
        let ends = if self.talk.groups.len() > 1 { &[true][..] } else if on_icon { &[false, true] } else { &[true, false] };
        ends.iter().map(|before| (*before, long)).find(|out| {
            self.talk.out = Some(*out);
            let ((row, most), air, end) = (self.laid(), self.air(), self.screen.long());
            most == 0.0 && lumbak_core::settings::Part::ALL.iter().filter(|(part, _)| self.has(*part)).all(|(part, _)| {
                let (from, wide) = self.run(row[*part as usize]);
                from >= air - 0.5 && from + wide <= end - air + 0.5
            })
        })
    }

    /// Somebody can see how long the call has lasted.
    pub fn times_call(&self) -> bool {
        self.widgets[OF as usize].shows && (self.chosen.talk_time || self.talk.out.is_some())
    }

    /// Told the short way from now on, or whole.
    pub(super) fn fold_talk(&self) -> Result<()> {
        self.talk.groups.iter().try_for_each(|group| group.fold(self.fit.narrow[OF as usize], self.stands()))?;
        self.part_talk()?;
        self.spread_talk(|_| false)
    }

    fn call_group(&self, painter: &Painter, is: String, call: &Call, mold: &str) -> Result<Group> {
        let face = self.flat.as_ref().map_or(&self.face, |f| &f.word);
        let pen = self.pens.as_ref().filter(|_| self.stands()).map_or(face, |pens| &pens.small);
        // (Windows' own bars may be of any colour, and green isn't read on all of them.)
        let pen = if self.flat() { pen.clone() } else { pen.tinted(GREEN) };
        let time = Digits::new(painter, &pen, "0123456789:h", 8)?;
        let keys = [(Key::Microphone, Face::Mutes(What::Microphone)), (Key::Sound, Face::Mutes(What::Sound))];
        if self.chosen.talk_time {
            let size = (time.wide(mold), time.high());
            return self.group(painter, is, (Key::App, &call.app), (Said::Time(time), size), &keys);
        }
        let mut group = self.group(painter, is, (Key::App, &call.app), (Said::Nothing, (0.0, 0.0)), &keys)?;
        time.visual().SetOpacity(if self.talk.out.is_some() { 1.0 } else { 0.0 })?;
        group.name.visual().Children()?.InsertAtTop(time.visual())?;
        group.time = Some((time, call.began));
        Ok(group)
    }

    fn ring_group(&self, painter: &Painter, is: String, rings: &Rings) -> Result<Group> {
        let face = self.flat.as_ref().map_or(&self.face, |f| &f.word);
        // (At a side there is no room for words: a click on the icon does what one on the notification does.)
        let said = if self.stands() || rings.who.is_empty() { (Said::Nothing, (0.0, 0.0)) } else {
            let (w, h) = face.measure(&rings.who)?;
            let w = w.min(self.px(NAME)).ceil();
            let name = Surface::new(painter, w as u32 + 1, h as u32)?;
            name.paint(|dc| face.draw(dc, &rings.who, 0.0, 0.0, w))?;
            (Said::Name(name), (w, h))
        };
        let keys: Vec<(Key, Face)> = match rings.keys {
            Keys::Told { decline, accept } => vec![(Key::Button(decline), Face::Sign(HANG_UP, RED)), (Key::Button(accept), Face::Sign(TAKE, TAKES))],
            Keys::Words if self.stands() => Vec::new(),
            Keys::Words => rings.buttons.iter().enumerate().map(|(n, (label, tone))| (Key::Button(n), Face::Says(label, match tone {
                Tone::Good => TAKES,
                Tone::Bad => RED,
                Tone::Plain => REST,
            }))).collect(),
        };
        self.group(painter, is, (Key::Caller, &rings.app), said, &keys)
    }

    /// An icon, what is said and some keys, one after another along the bar.
    fn group(&self, painter: &Painter, is: String, (whose, app): (Key, &str), (said, size): (Said, (f32, f32)), keys: &[(Key, Face)]) -> Result<Group> {
        let (stands, across, side) = (self.stands(), self.px(self.high()), self.px(ICON));
        let at = |along: f32, (w, h): (f32, f32)| if stands { (((across - w) / 2.0).round(), along) } else { (along, ((across - h) / 2.0).round()) };
        let name = Surface::new(painter, 1, 1)?;
        let inside = name.visual().Children()?;
        // Until its picture comes, and if it has none.
        let icon = Surface::new(painter, side as u32, side as u32)?;
        icon.paint(|dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: self.round(6.0) }, REST)?;
            let (w, h) = self.glyph.measure(TAKE)?;
            self.glyph.draw(dc, TAKE, ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
        })?;
        let (x, y) = at(0.0, (side, side));
        icon.place(x, y)?;
        inside.InsertAtTop(icon.visual())?;
        let voice = Plate::new(painter, self.around((0.0, self.round(6.0) / side)), Color { A: 0, ..GREEN })?.hidden()?;
        voice.edge(self.px(VOICE.0), GREEN)?;
        icon.visual().Children()?.InsertAtTop(voice.visual())?;
        let mut along = side;
        if size.0 > 0.0 {
            // (Under an icon, what is said is close enough with the air of its own box.)
            let after = if stands { 0.0 } else { self.px(WORDS) };
            let (x, y) = at(along + after, size);
            match &said {
                Said::Time(time) => time.place(x, y).and_then(|()| inside.InsertAtTop(time.visual()))?,
                Said::Name(name) => name.place(x, y).and_then(|()| inside.InsertAtTop(name.visual()))?,
                Said::Nothing => {}
            }
            along += after + self.pair(size).0;
        }
        let (cut, own) = (along - side, if whose == Key::Caller { along } else { side });
        let holder = Surface::new(painter, 1, 1)?;
        inside.InsertAtTop(holder.visual())?;
        let mut round = Vec::new();
        for (n, (key, face)) in keys.iter().enumerate() {
            along += self.px(if n > 0 || stands { NEXT } else { BEFORE });
            let h = self.px(ROUND.min(self.high() - 6.0));
            let w = match face {
                Face::Says(label, _) => self.face.measure(label)?.0.min(self.px(LABEL)).ceil() + 2.0 * self.px(SIDE),
                _ => h,
            };
            let (x, y) = at(along, (w, h));
            round.push(self.round_key(painter, &holder, *key, face, Shape { x, y, w, h, r: self.round(ROUND / 2.0) })?);
            along += self.pair((w, h)).0;
        }
        let pin = Pin::new(painter, self.pair((along, across)))?;
        pin.visual().Children()?.InsertAtTop(name.visual())?;
        pin.on(&self.widgets[OF as usize].glass, across)?;
        Ok(Group { is, app: app.to_string(), pin, name, icon, drawn: false, voice, said, time: None, keys: holder, round, whose: (whose, own), wide: along, cut })
    }

    /// A key there, in what holds it.
    fn round_key(&self, painter: &Painter, on: &Surface, key: Key, face: &Face, at: Shape) -> Result<Round> {
        let inside = on.visual().Children()?;
        let plate = |tint| Plate::new(painter, at, tint);
        let ground = plate(match face {
            Face::Mutes(_) => REST,
            Face::Sign(_, tint) | Face::Says(_, tint) => *tint,
        })?;
        inside.InsertAtTop(ground.visual())?;
        let red = if matches!(face, Face::Mutes(_)) { Some(plate(RED)?.hidden()?) } else { None };
        red.iter().try_for_each(|red| inside.InsertAtTop(red.visual()))?;
        let light = plate(Color { A: 34, ..WHITE })?.hidden()?;
        inside.InsertAtTop(light.visual())?;
        let sheet = |draw: &dyn Fn(&Context) -> Result<()>| {
            let sheet = Surface::new(painter, at.w as u32, at.h as u32)?;
            sheet.paint(draw)?;
            sheet.place(at.x, at.y)?;
            inside.InsertAtTop(sheet.visual())?;
            Ok::<_, windows::core::Error>(sheet)
        };
        let middle = |dc: &Context, sign: &str| {
            let (w, h) = self.glyph.measure(sign)?;
            self.glyph.draw(dc, sign, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
        };
        let signs = match face {
            Face::Mutes(What::Microphone) => MICROPHONE.iter().map(|sign| sheet(&|dc| middle(dc, sign))).collect::<Result<Vec<_>>>()?,
            Face::Mutes(What::Sound) => vec![sheet(&|dc| middle(dc, HEADPHONES))?, sheet(&|dc| {
                middle(dc, HEADPHONES)?;
                // (Windows has no crossed one: the line, with some of the key's red at its sides.)
                let (side, scale) = (self.px(14.0), self.screen.scale);
                let across = Shape { x: ((at.w - side) / 2.0).round(), y: ((at.h - side) / 2.0).round(), w: side, h: side, r: 0.0 };
                [(4.0, RED), (1.5, WHITE)].into_iter().try_for_each(|(thick, tint)| line(dc, [Some(1.0), Some(0.0)].into_iter(), across, thick * scale, tint))
            })?],
            Face::Sign(sign, _) => vec![sheet(&|dc| middle(dc, sign))?],
            Face::Says(label, _) => vec![sheet(&|dc| {
                let (w, h) = self.face.measure(label)?;
                let room = at.w - 2.0 * self.px(SIDE);
                self.face.draw(dc, label, ((at.w - w.min(room)) / 2.0).round(), ((at.h - h) / 2.0).round(), room + 1.0)
            })?],
        };
        if let Some(crossed) = signs.get(1) {
            crossed.visual().SetOpacity(0.0)?;
        }
        Ok(Round { key, at, _ground: ground, light, lit: false, red, signs, muted: false })
    }

    /// Where everything that answers of it is, in the screen's window.
    fn talk_keys(&self) -> Vec<(Key, Shape)> {
        let mut all = Vec::new();
        if !self.widgets[OF as usize].shows {
            return all;
        }
        let (at, narrow) = (self.in_row()[OF.part() as usize], self.fit.narrow[OF as usize]);
        let ((from, long), across) = (self.run(at), self.row_in(at));
        for (group, x) in self.talk.groups.iter().zip(self.talk_places()) {
            let start = from + long / 2.0 + x;
            // (All as high as the bar: what is over and under a key is the key's.)
            let there = |along: f32, long: f32| {
                let ((x, y), (w, h)) = (self.pair((start + along, across)), self.pair((long, self.px(self.high()))));
                Shape { x, y, w, h, r: 0.0 }
            };
            let (icon, keys) = self.parted(group);
            all.push((group.whose.0, there(icon, if narrow { self.px(ICON) } else { group.whose.1 })));
            all.extend(group.round.iter().map(|round| {
                let (along, long) = self.run(round.at);
                (round.key, there(along + keys - if narrow { group.cut } else { 0.0 }, long))
            }));
        }
        all
    }

    /// The key of it at that point.
    pub fn talk_at(&self, x: f32, y: f32) -> Option<Key> {
        self.talk_keys().into_iter().find(|(_, at)| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h).map(|(key, _)| key)
    }

    /// The middle of a key on the pill.
    pub fn talk_foot(&self, key: Key) -> Option<(f32, f32)> {
        self.talk_keys().into_iter().find(|(k, _)| *k == key).map(|(_, at)| (at.x + at.w / 2.0, at.y + at.h / 2.0))
    }

    /// In the air at its start, where a click is only on the pill. (For the trial.)
    pub fn talk_blank(&self) -> (f32, f32) {
        let at = self.in_row()[OF.part() as usize];
        self.pair((self.run(at).0 + self.px(3.0), self.row_in(at) + self.px(self.high() / 2.0)))
    }

    /// The pointer is on that, or on nothing of it: the light over it.
    pub(in crate::bar) fn point_talk(&mut self, on: Option<Hit>) -> Result<()> {
        let on = if let Some(Hit::Talk(key)) = on { Some(key) } else { None };
        self.talk.groups.iter_mut().flat_map(|group| &mut group.round).try_for_each(|round| round.point(on == Some(round.key)))
    }
}

#[cfg(test)]
mod tests;
