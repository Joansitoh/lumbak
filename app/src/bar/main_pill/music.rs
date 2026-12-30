//! What the pill says of the music, in one line: the track's picture, its title, who sings it, and the waves of what sounds
//! at the right end, in the picture's colour. The picture and the waves are the pill's own and not of a face, so that from one
//! track to the next only what is another changes: the words, and the picture through the last one. With the pointer on it
//! the artist and the waves give way to the player's buttons.
use crate::bar::main_pill::cover::Art;
use crate::bar::*;
use lumbak_compose::{Pin, Sound, Waves};

/// The picture, and from the pill's end to it and from it to the words.
const SIDE: f32 = 26.0;
const EDGE: f32 = 9.0;
const NEXT: f32 = 10.0;
/// An app's icon in its place, on a plate of its colour.
const APP: f32 = 16.0;
/// The picture in a menu bar, which is lower; how round it is there; and its app's icon.
const LOW: (f32, f32, f32) = (18.0, 4.5, 13.0);
/// The waves: how many bars, how thick each is (and the gap after it), how high at its strongest, and from the words
/// to them and from them to the pill's end.
const BARS: usize = 5;
const THICK: f32 = 2.0;
const HIGH: f32 = 12.0;
const BEFORE: f32 = 14.0;
const AFTER: f32 = 13.0;
/// In a pill that stands: from the picture to the waves under it, and from them to the pill's end.
const UNDER: f32 = 6.0;
const FOOT: f32 = 11.0;
/// How well the waves are seen while the music is paused and they lie still.
const PAUSED: f32 = 0.35;
/// The player's buttons, at the pill's end while the pointer is on it: what each takes, its glyph's size, and from the
/// title to them and from them to the end.
const KEY: f32 = 24.0;
const SIGN: f32 = 12.0;
const CLOSE: f32 = 4.0;
const END: f32 = 10.0;
const KEYS: [Spot; 3] = [Spot::Previous, Spot::Play, Spot::Next];
/// The words have as much room as they need within these. (With the least there is still some of the title beside the
/// buttons.)
const WORDS: (f32, f32) = (84.0, 234.0);
/// From the title to the artist, and the least of the artist that is worth showing: a few letters.
const APART: f32 = 8.0;
const LETTERS: f32 = 34.0;

/// How much of `room` the title takes and how much the artist: the title all it needs, and the artist what is left, or
/// nothing if that is less than `least` and than it needs.
fn share(title: f32, artist: f32, room: f32, apart: f32, least: f32) -> (f32, f32) {
    let left = room - title - apart;
    if artist > 0.0 && left >= artist.min(least) { (title, artist.min(left)) } else { (title.min(room), 0.0) }
}

/// Whether the face for music is the one that shows, and how.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Out,
    Paused,
    Playing,
}


pub(in crate::bar) struct Music {
    stage: Stage,
    /// What stands at the left end. None before the first.
    art: Option<Art>,
    /// How big it is.
    side: f32,
    /// How round that was cut: as the pills are (`Settings::corners`), a circle in a whole pill.
    round: f32,
    /// The picture is on the first; the other holds the last one, going. Both in `left`.
    arts: [Surface; 2],
    left: Pin,
    /// In `right`.
    waves: Waves,
    right: Pin,
    /// The buttons, over the waves; whether the pointer is on the pill, which shows them; and whether the
    /// middle one says pause, as painted (none yet).
    keys: Surface,
    signs: Text,
    over: bool,
    pause: Option<bool>,
    /// How much the words of the track take. They may be painted with less, in a row that has to fit.
    words: f32,
    /// An option has them say something else: they are painted again when the pills are laid out next.
    again: bool,
}

impl Music {
    pub(in crate::bar) fn new(painter: &Painter, sound: &Sound, scale: f32, menu: bool) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let bare = if menu { LOW.0 } else { SIDE };
        let side = px(bare);
        let left = Pin::new(painter, (side, side))?;
        left.visual().SetOpacity(0.0)?;
        let arts = [Surface::new(painter, side as u32, side as u32)?, Surface::new(painter, side as u32, side as u32)?];
        for art in &arts {
            left.visual().Children()?.InsertAtTop(art.visual())?;
        }
        let waves = Waves::few(painter, sound, BARS, px(THICK), px(THICK), px(HIGH), accent::now())?;
        let right = Pin::new(painter, waves.size())?;
        right.visual().Children()?.InsertAtTop(waves.visual())?;
        let keys = Surface::new(painter, (px(KEY) * 3.0) as u32, px(KEY) as u32)?;
        keys.visual().SetOpacity(0.0)?;
        keys.place(waves.size().0 + px(AFTER) - px(END) - px(KEY) * 3.0, ((waves.size().1 - px(KEY)) / 2.0).round())?;
        right.visual().Children()?.InsertAtTop(keys.visual())?;
        let signs = Text::glyphs(painter, px(SIGN), WHITE)?;
        Ok(Music { stage: Stage::Out, art: None, side: bare, round: 0.0, arts, left, waves, right, keys, signs, over: false, pause: None, words: 0.0, again: false })
    }

    /// The accent is another: the waves take it, if they have no picture to take their colour from.
    pub(in crate::bar) fn recolour(&self) -> Result<()> {
        if matches!(self.art, None | Some(Art::Note)) { self.waves.tint(accent::now()) } else { Ok(()) }
    }

    /// Stand in the pill, which is `high` px across, in the middle of that, whatever else it grows into.
    pub(in crate::bar) fn on(&self, pill: &Glass, high: f32) -> Result<()> {
        let middle = |size: (f32, f32)| ((high + pill.edge.pair(size).1) / 2.0).round();
        let side = self.arts[0].size().1 as f32;
        self.left.on(pill, middle((side, side)))?;
        self.right.on(pill, middle(self.waves.size()))
    }
}

impl Bar {
    /// The waves are there. (They never rest while it plays: not where things are to move lightly.)
    fn waves(&self) -> bool {
        self.chosen.pill_waves && !self.chosen.light_motion
    }

    /// The waves are there to be seen moving: the loop has the sound listened to while a bar's are.
    pub fn sounding(&self) -> bool {
        self.music.stage == Stage::Playing && self.waves() && !self.out()
    }

    /// The face's words, with room for the picture before them and the waves after.
    pub(in crate::bar) fn track(&mut self, title: &str, artist: &str) -> Result<()> {
        if self.stands() {
            // (There are none where a line has room for three letters: the picture and the waves say it.)
            self.faces[0].resize(self.px(self.high()) as u32, self.track_wide(0.0) as u32)?;
            return self.faces[0].paint(|_| Ok(()));
        }
        let artist = self.track_words(title, artist)?;
        let room = self.music.words - self.fitting().words;
        self.faces[0].resize(self.track_wide(room) as u32, self.px(self.high()) as u32)?;
        let (left, h) = (self.px(EDGE) + self.px(self.music.side) + self.px(NEXT), self.px(self.high()));
        let (title_w, artist_w) = self.track_line(title, artist, room, self.music.over)?;
        self.faces[0].paint(|dc| {
            let middle = |text: &Text, what: &str| -> Result<f32> { Ok(((h - text.measure(what)?.1) / 2.0).round()) };
            self.face.draw(dc, title, left, middle(&self.face, title)?, title_w)?;
            if artist_w > 0.0 {
                self.dim.draw(dc, artist, left + title_w + self.px(APART), middle(&self.dim, artist)?, artist_w)?;
            }
            Ok(())
        })
    }

    /// How much of that room the title takes, and the artist. Under the buttons there is no artist, and the title ends before
    /// them.
    fn track_line(&self, title: &str, artist: &str, room: f32, over: bool) -> Result<(f32, f32)> {
        let (title_w, artist_w) = (self.face.measure(title)?.0.ceil(), self.dim.measure(artist)?.0.ceil());
        if over {
            let buttons = self.px(CLOSE) + self.px(KEY) * 3.0 + self.px(END);
            return Ok((title_w.min(room + self.after() - buttons), 0.0));
        }
        Ok(share(title_w, artist_w, room, self.px(APART), self.px(LETTERS)))
    }

    /// How much room the words take. The artist, or nothing where the options leave them out.
    fn track_words<'a>(&mut self, title: &str, artist: &'a str) -> Result<&'a str> {
        let artist = if self.chosen.pill_artist { artist } else { "" };
        let (least, most) = (self.px(WORDS.0), self.px(WORDS.1));
        let (title_w, artist_w) = self.track_line(title, artist, most, false)?;
        let apart = if artist_w > 0.0 { self.px(APART) } else { 0.0 };
        self.music.words = (title_w + apart + artist_w).clamp(least, most);
        Ok(artist)
    }

    /// The options have the pill show the waves or the artist, or not: the pill goes to its new width, the words come through
    /// the ones there were, and the waves fade. (`say` does nothing about a track that is the same.)
    pub(in crate::bar) fn track_set(&mut self) -> Result<()> {
        if let Some(Face::Media(t)) = self.said.clone().filter(|_| !self.flat()) {
            if self.stands() {
                self.track(&t.title, &t.artist)?;
            } else {
                self.track_words(&t.title, &t.artist)?;
                self.music.again = true; // (`retrack`, once it is known what room they have)
            }
            self.lay()?;
            self.stage()?;
        }
        self.waves_seen()
    }

    /// How wide the pill is with its words in that room.
    fn track_wide(&self, room: f32) -> f32 {
        if self.stands() {
            let waves = if self.waves() { self.px(UNDER) + self.music.waves.size().1 + self.px(FOOT) } else { self.px(EDGE) };
            return self.px(EDGE) + self.px(self.music.side) + waves;
        }
        self.px(EDGE) + self.px(self.music.side) + self.px(NEXT) + room + self.after()
    }

    /// From the words to the pill's end. (Without the waves they end it, with the air the picture has at the other end.)
    fn after(&self) -> f32 {
        if self.waves() { self.px(BEFORE) + self.music.waves.size().0 + self.px(AFTER) } else { self.px(EDGE + 5.0) }
    }

    /// How wide the pill is with nothing given up, and how much of that its words could give.
    pub(in crate::bar) fn pill_wide(&self) -> (f32, f32) {
        match &self.said {
            Some(Face::Media(_)) if !self.stands() => (self.track_wide(self.music.words) + self.tail_long(true), self.music.words - self.px(WORDS.0)),
            _ => (self.pair(self.faces[0].size()).0 as f32 + self.tail_long(true), 0.0),
        }
    }

    /// The words have another room than they were painted for, or are others by an option: they are painted again, one through the other. Whether
    /// they were.
    pub(in crate::bar) fn retrack(&mut self) -> Result<bool> {
        let again = std::mem::take(&mut self.music.again);
        let Some(Face::Media(track)) = self.said.clone().filter(|_| !self.stands() && (again || self.faces[0].size().0 != self.track_wide(self.music.words - self.fit.words) as u32)) else { return Ok(false) };
        self.faces.swap(0, 1);
        self.track(&track.title, &track.artist)?;
        if self.unfaced() {
            self.faces[1].visual().SetOpacity(0.0)?;
        } else {
            self.faces[1].leave()?;
            self.faces[0].arrive()?;
        }
        Ok(true)
    }

    /// The picture of the track, or what stands for it. Another one comes through the last.
    pub(in crate::bar) fn art(&mut self, app: &str, icons: &mut Icons, picture: Option<&Arc<Icon>>) -> Result<()> {
        let (side, size) = (self.px(self.music.side), self.px(if self.is_menu() { LOW.2 } else { APP }));
        let icon = if picture.is_none() { icons.get(app, size as u32) } else { None };
        let (art, round) = (Art::of(app, picture, icon.is_some()), self.corner(if self.is_menu() { self.px(LOW.1) } else { side / 2.0 }));
        if self.music.art.as_ref() == Some(&art) && self.music.round == round {
            return Ok(());
        }
        self.music.arts.swap(0, 1);
        let [new, old] = &self.music.arts;
        new.paint(|dc| art.paint(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: round }, icon, size, &self.glyph))?;
        self.music.waves.tint(art.colour(icon).unwrap_or(accent::now()))?;
        (self.music.art, self.music.round) = (Some(art), round);
        // Out of sight there is nothing to go through.
        new.cross(old, if self.music.stage == Stage::Out { 1 } else { 260 })
    }

    /// The pointer is on the pill, or not: on it, the player's buttons take the place of the waves and of the artist. (Where
    /// they have the room of one, at a side, they are only in the panel.)
    pub(in crate::bar) fn over(&mut self, on: bool) -> Result<()> {
        let on = on && !self.stands() && self.waves() && self.music.stage != Stage::Out;
        if on == std::mem::replace(&mut self.music.over, on) {
            return Ok(());
        }
        self.music.keys.fade(if on { 1.0 } else { 0.0 })?;
        let waves = match (on, self.music.stage) {
            (true, _) | (_, Stage::Out) => 0.0,
            (_, Stage::Paused) => PAUSED,
            (_, Stage::Playing) => 1.0,
        };
        self.music.waves.fade(waves, 140)?;
        // The words through those there were: where the title stays the same, only the artist is seen to come or go.
        let Some(Face::Media(t)) = self.said.clone().filter(|_| self.music.stage != Stage::Out) else { return Ok(()) };
        let (room, artist) = (self.music.words - self.fit.words, if self.chosen.pill_artist { &t.artist[..] } else { "" });
        if self.track_line(&t.title, artist, room, true)? == self.track_line(&t.title, artist, room, false)? {
            return Ok(());
        }
        self.faces.swap(0, 1);
        self.track(&t.title, &t.artist)?;
        self.faces[0].cross(&self.faces[1], 180)
    }

    /// The player's button at `x` of the pill, while they show.
    pub(in crate::bar) fn music_key(&self, x: f32, pill: Shape) -> Option<Spot> {
        if !self.music.over {
            return None;
        }
        let key = self.px(KEY);
        let left = pill.x + pill.w - self.tail_long(false) - self.px(END) - key * 3.0;
        let i = ((x - left) / key).floor();
        (0.0..3.0).contains(&i).then(|| KEYS[i as usize])
    }

    /// The buttons' glyphs, painted when the middle one is another.
    fn keys(&mut self, playing: bool) -> Result<()> {
        if self.music.pause == Some(playing) {
            return Ok(());
        }
        self.music.pause = Some(playing);
        let (key, signs) = (self.px(KEY), &self.music.signs);
        self.music.keys.paint(|dc| {
            for (i, what) in ["\u{E892}", if playing { "\u{E769}" } else { "\u{E768}" }, "\u{E893}"].into_iter().enumerate() {
                let (w, h) = signs.measure(what)?;
                signs.draw(dc, what, key * i as f32 + ((key - w) / 2.0).round(), ((key - h) / 2.0).round(), f32::MAX)?;
            }
            Ok(())
        })
    }

    /// The picture and the waves show with the face for music and leave with it, at the ends of the pill
    /// as it is told to be now; and the waves are bright only while it plays.
    pub(in crate::bar) fn stage(&mut self) -> Result<()> {
        self.stage_loud()?;
        self.stage_resume()?;
        self.stage_pile()?;
        let now = match &self.said {
            Some(Face::Media(t)) if !self.unfaced() => if t.playing { Stage::Playing } else { Stage::Paused },
            _ => Stage::Out,
        };
        let was = std::mem::replace(&mut self.music.stage, now);
        match now {
            Stage::Out if std::mem::take(&mut self.music.over) => {
                self.music.keys.fade(0.0)?;
                self.music.again = true; // (without the buttons, once it is seen again)
            }
            Stage::Out => {}
            _ => self.keys(now == Stage::Playing)?,
        }
        let (music, wide) = (&self.music, self.pair(self.faces[0].size()).0 as f32);
        if now != Stage::Out {
            let after = self.px(if self.stands() { FOOT } else { AFTER });
            let lean = self.lean();
            let places = [(&music.left, lean + self.px(EDGE) - wide / 2.0), (&music.right, lean + wide / 2.0 - after - self.pair(music.waves.size()).0)];
            // (Waves that an option hides fade where they are: with the pill's new end they would go over the words.)
            let shown = if self.waves() || was == Stage::Out { 2 } else { 1 };
            for (pin, x) in places.into_iter().take(shown) {
                if was == Stage::Out { pin.put(x)? } else { pin.go(x, self.pill.swing())? }
            }
        }
        if was == now {
            return Ok(());
        }
        match (was, now) {
            (_, Stage::Out) => leave(music.left.visual())?,
            (Stage::Out, _) => arrive(music.left.visual())?,
            _ => {}
        }
        self.waves_seen()
    }

    /// The waves are seen as the stage and the options have them now.
    pub(in crate::bar) fn waves_seen(&self) -> Result<()> {
        let music = &self.music;
        match music.stage {
            Stage::Out => music.waves.fade(0.0, 80),
            // (The buttons are in their place.)
            _ if music.over => Ok(()),
            _ if !self.waves() => music.waves.fade(0.0, 180),
            Stage::Paused => music.waves.fade(PAUSED, 300),
            Stage::Playing => music.waves.fade(1.0, 300),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{Seen, looked_at};
    use super::*;
    use lumbak_core::settings::Look as Style;

    #[test]
    fn the_title_goes_before_the_artist() {
        let line = |title, artist| share(title, artist, 200.0, 8.0, 34.0);
        assert_eq!(line(80.0, 60.0), (80.0, 60.0));
        assert_eq!(line(80.0, 300.0), (80.0, 112.0)); // cut
        assert_eq!(line(170.0, 60.0), (170.0, 0.0)); // three letters aren't a name
        assert_eq!(line(170.0, 20.0), (170.0, 20.0)); // unless it is that short
        assert_eq!(line(300.0, 60.0), (200.0, 0.0));
        assert_eq!(line(80.0, 0.0), (80.0, 0.0));
    }

    /// Under the pointer the artist gives way to the buttons, which are where they are pressed, and nothing changes size; and
    /// what of the words stays as it was isn't painted again.
    #[test]
    fn the_buttons_take_the_artists_place() -> Result<()> {
        for (n, (title, artist, scale)) in [("A made-up song", "Nobody at all", 1.0), ("A song with a name so long that it is cut at its end", "Nobody", 1.5), ("Hi", "", 1.0), ("Short", "Somebody with a name so long that it is cut", 1.25)].into_iter().enumerate() {
            let mut t = Seen::new(Style::Islands, false, scale)?;
            let track = lumbak_core::pill::Track { app: Seen::app(n), title: title.into(), artist: artist.into(), playing: true };
            t.bar.say(&Face::Media(track), &mut t.icons, None)?;
            let (pill, face) = (t.bar.shapes()[1], t.bar.faces[0].visual().clone());
            assert!(pill.w <= t.bar.track_wide(t.bar.px(WORDS.1)));
            looked_at(&t, &format!("music-{n}"))?;
            let end = pill.x + pill.w;
            assert!(t.bar.music_key(end - t.bar.px(END) - 3.0, pill).is_none());
            t.bar.point(Some((end - t.bar.px(END) - 3.0, pill.y + pill.h / 2.0)))?;
            assert_eq!(t.bar.shapes()[1], pill);
            assert_eq!(t.bar.faces[0].visual() == &face, title == "Hi", "{title}");
            let keys = [1.0, 2.0, 3.0].map(|n| t.bar.music_key(end - t.bar.px(END) - t.bar.px(KEY) * n + 3.0, pill));
            assert_eq!(keys, [Some(Spot::Next), Some(Spot::Play), Some(Spot::Previous)]);
            // (The title ends before the first.)
            let (room, before) = (t.bar.music.words - t.bar.fit.words, end - t.bar.px(END) - t.bar.px(KEY) * 3.0);
            assert!(pill.x + t.bar.px(EDGE) + t.bar.px(t.bar.music.side) + t.bar.px(NEXT) + t.bar.track_line(title, artist, room, true)?.0 < before);
            looked_at(&t, &format!("music-{n}-over"))?;
            t.bar.point(None)?;
            assert!(t.bar.music_key(end - t.bar.px(END) - 3.0, pill).is_none());
            // With the panel over it and gone again, the artist is back.
            t.bar.point(Some((end - t.bar.px(END) - 3.0, pill.y + pill.h / 2.0)))?;
            t.bar.open(Some(Panel::Home))?;
            assert!(!t.bar.music.over && t.bar.music.again);
            t.bar.open(None)?;
            assert!(!t.bar.music.again);
        }
        Ok(())
    }

    #[test]
    fn what_an_option_hides_goes_as_the_pill_closes_in() -> Result<()> {
        let mut seen = Seen::new(Style::Islands, false, 1.0)?;
        let track = lumbak_core::pill::Track { app: "a.exe".into(), title: "A song".into(), artist: "Somebody with a long name".into(), playing: true };
        seen.bar.say(&Face::Media(track), &mut Icons::new(), None)?;
        let mut chosen = seen.bar.chosen().clone();
        for hide in [|s: &mut lumbak_core::settings::Settings| s.pill_artist = false, |s: &mut lumbak_core::settings::Settings| s.pill_waves = false] {
            let (was, face) = (seen.bar.pill.to().w, seen.bar.faces[0].size());
            hide(&mut chosen);
            seen.bar.set(&chosen)?;
            // The words there were are on their way out as they were; the pill goes to the width of the new ones.
            assert_eq!(seen.bar.faces[1].size(), face);
            assert!(seen.bar.pill.to().w < was);
            assert_eq!(seen.bar.pill.to().w, seen.bar.faces[0].size().0 as f32);
        }
        // And nothing is painted again for an option that is another's.
        let painted = seen.bar.faces[1].size();
        chosen.drag_previews ^= true;
        seen.bar.set(&chosen)?;
        assert_eq!(seen.bar.faces[1].size(), painted);
        Ok(())
    }
}
