//! What the pill's face for music has besides its words: the track's picture at the left end and the
//! waves of what sounds at the right one. They are the pill's own and not of a face, so that from one
//! track to the next only what is another changes: the words, and the picture through the last one.
use super::cover::Art;
use super::*;
use lumbak_compose::{Pin, Sound, Waves};

/// The picture, and from the pill's end to it and from it to the words.
const SIDE: f32 = 26.0;
const EDGE: f32 = 9.0;
const NEXT: f32 = 10.0;
/// An app's icon in its place, on a plate of its colour.
const APP: f32 = 16.0;
/// The waves: how thick a bar is (and the gap after it), how high at its strongest, and from the words
/// to them and from them to the pill's end.
const THICK: f32 = 2.0;
const HIGH: f32 = 12.0;
const BEFORE: f32 = 14.0;
const AFTER: f32 = 18.0;
/// In a pill that stands: how thick a bar is, from the picture to the waves under it, and from them to the pill's end.
const THIN: f32 = 1.0;
const UNDER: f32 = 6.0;
const FOOT: f32 = 11.0;
/// How well the waves are seen while the music is paused and they lie still.
const PAUSED: f32 = 0.35;
/// The player's buttons, which take the waves' place while the pointer is on the pill: what each takes, and
/// its glyph's size.
const KEY: f32 = 24.0;
const SIGN: f32 = 12.0;
const KEYS: [Spot; 3] = [Spot::Previous, Spot::Play, Spot::Next];
/// The words have as much room as they need within these.
const WORDS: (f32, f32) = (60.0, 190.0);

/// Whether the face for music is the one that shows, and how.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Out,
    Paused,
    Playing,
}


pub(super) struct Music {
    stage: Stage,
    /// What stands at the left end. None before the first.
    art: Option<Art>,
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
    /// It is on the pill, whatever that says.
    near: bool,
    pause: Option<bool>,
    /// How much the words of the track take. They may be painted with less, in a row that has to fit.
    words: f32,
    /// An option has them say something else: they are painted again when the pills are laid out next.
    again: bool,
}

impl Music {
    /// (`stands`: for a pill of a bar at a side, no wider than the waves.)
    pub(super) fn new(painter: &Painter, sound: &Sound, scale: f32, stands: bool) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let side = px(SIDE);
        let left = Pin::new(painter, (side, side))?;
        left.visual().SetOpacity(0.0)?;
        let arts = [Surface::new(painter, side as u32, side as u32)?, Surface::new(painter, side as u32, side as u32)?];
        for art in &arts {
            left.visual().Children()?.InsertAtTop(art.visual())?;
        }
        let thick = px(if stands { THIN } else { THICK });
        let waves = Waves::new(painter, sound, thick, thick, px(HIGH), accent::now())?;
        let right = Pin::new(painter, waves.size())?;
        right.visual().Children()?.InsertAtTop(waves.visual())?;
        let keys = Surface::new(painter, (px(KEY) * 3.0) as u32, px(KEY) as u32)?;
        keys.visual().SetOpacity(0.0)?;
        keys.place(((waves.size().0 - px(KEY) * 3.0) / 2.0).round(), ((waves.size().1 - px(KEY)) / 2.0).round())?;
        right.visual().Children()?.InsertAtTop(keys.visual())?;
        let signs = Text::glyphs(painter, px(SIGN), WHITE)?;
        Ok(Music { stage: Stage::Out, art: None, round: 0.0, arts, left, waves, right, keys, signs, over: false, near: false, pause: None, words: 0.0, again: false })
    }

    pub(super) fn recolour(&self) -> Result<()> {
        self.waves.tint(accent::now())
    }

    /// Stand in the pill, which is `high` px across, in the middle of that, whatever else it grows into.
    pub(super) fn on(&self, pill: &Glass, high: f32) -> Result<()> {
        let middle = |size: (f32, f32)| ((high + pill.edge.pair(size).1) / 2.0).round();
        let side = self.arts[0].size().1 as f32;
        self.left.on(pill, middle((side, side)))?;
        self.right.on(pill, middle(self.waves.size()))
    }
}

impl Bar {
    /// The waves are there to be seen moving: the loop has the sound listened to while a bar's are.
    pub fn sounding(&self) -> bool {
        self.music.stage == Stage::Playing && self.chosen.pill_waves && !self.out()
    }

    /// The face's words, with room for the picture before them and the waves after.
    pub(super) fn track(&mut self, title: &str, artist: &str) -> Result<()> {
        if self.stands() {
            // (There are none where a line has room for three letters: the picture and the waves say it.)
            self.faces[0].resize(self.px(self.high()) as u32, self.track_wide(0.0) as u32)?;
            return self.faces[0].paint(|_| Ok(()));
        }
        let artist = self.track_words(title, artist)?;
        let room = self.music.words - self.fitting().words;
        self.faces[0].resize(self.track_wide(room) as u32, self.px(self.high()) as u32)?;
        self.faces[0].paint(|dc| self.lines(dc, title, artist, self.px(EDGE) + self.px(SIDE) + self.px(NEXT), room))
    }

    /// How much room the words take. The artist, or nothing where the options leave them out.
    fn track_words<'a>(&mut self, title: &str, artist: &'a str) -> Result<&'a str> {
        let artist = if self.chosen.pill_artist { artist } else { "" };
        let (title_w, artist_w) = (self.face.measure(title)?.0, self.dim.measure(artist)?.0);
        self.music.words = title_w.max(artist_w).clamp(self.px(WORDS.0), self.px(WORDS.1));
        Ok(artist)
    }

    /// The options have the pill show the waves or the artist, or not: the pill goes to its new width, the words come through
    /// the ones there were, and the waves fade. (`say` does nothing about a track that is the same.)
    pub(super) fn track_set(&mut self) -> Result<()> {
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
            let waves = if self.chosen.pill_waves { self.px(UNDER) + self.music.waves.size().1 + self.px(FOOT) } else { self.px(EDGE) };
            return self.px(EDGE) + self.px(SIDE) + waves;
        }
        // (Without the waves the words end the pill, with the air the picture has at the other end.)
        let waves = if self.chosen.pill_waves { self.px(BEFORE) + self.music.waves.size().0 + self.px(AFTER) } else { self.px(EDGE + 5.0) };
        self.px(EDGE) + self.px(SIDE) + self.px(NEXT) + room + waves
    }

    /// How wide the pill is with nothing given up, and how much of that its words could give.
    pub(super) fn pill_wide(&self) -> (f32, f32) {
        match &self.said {
            Some(Face::Media(_)) if !self.stands() => (self.track_wide(self.music.words), self.music.words - self.px(WORDS.0)),
            _ => (self.pair(self.faces[0].size()).0 as f32, 0.0),
        }
    }

    /// The words have another room than they were painted for, or are others by an option: they are painted again, one through the other. Whether
    /// they were.
    pub(super) fn retrack(&mut self) -> Result<bool> {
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
    pub(super) fn art(&mut self, app: &str, icons: &mut Icons, picture: Option<&Arc<Icon>>) -> Result<()> {
        let (side, size) = (self.px(SIDE), self.px(APP));
        let icon = if picture.is_none() { icons.get(app, size as u32) } else { None };
        let (art, round) = (Art::of(app, picture, icon.is_some()), self.corner(side / 2.0));
        if self.music.art.as_ref() == Some(&art) && self.music.round == round {
            return Ok(());
        }
        self.music.arts.swap(0, 1);
        let [new, old] = &self.music.arts;
        new.paint(|dc| art.paint(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: round }, icon, size, &self.glyph))?;
        (self.music.art, self.music.round) = (Some(art), round);
        // Out of sight there is nothing to go through.
        new.cross(old, if self.music.stage == Stage::Out { 1 } else { 260 })
    }

    /// The pointer is on the pill, or not: on it, the player's buttons take the waves' place. (Where they have the room of one, at
    /// a side, they are only in the panel.)
    pub(super) fn over(&mut self, on: bool) -> Result<()> {
        self.music.near = on;
        let on = on && !self.stands() && self.chosen.pill_waves && self.music.stage != Stage::Out;
        if on == std::mem::replace(&mut self.music.over, on) {
            return Ok(());
        }
        self.music.keys.fade(if on { 1.0 } else { 0.0 })?;
        let waves = match (on, self.music.stage) {
            (true, _) | (_, Stage::Out) => 0.0,
            (_, Stage::Paused) => PAUSED,
            (_, Stage::Playing) => 1.0,
        };
        self.music.waves.fade(waves, 140)
    }

    /// The pointer is on the pill, closed.
    pub fn on_pill(&self) -> bool {
        self.music.near && self.open.is_none()
    }

    /// The player's button at `x` of the pill, while they show.
    pub(super) fn music_key(&self, x: f32, pill: Shape) -> Option<Spot> {
        if !self.music.over {
            return None;
        }
        let key = self.px(KEY);
        let left = pill.x + pill.w - self.px(AFTER) - (self.music.waves.size().0 + key * 3.0) / 2.0;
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
    pub(super) fn stage(&mut self) -> Result<()> {
        let now = match &self.said {
            Some(Face::Media(t)) if !self.unfaced() => if t.playing { Stage::Playing } else { Stage::Paused },
            _ => Stage::Out,
        };
        let was = std::mem::replace(&mut self.music.stage, now);
        match now {
            Stage::Out if std::mem::take(&mut self.music.over) => self.music.keys.fade(0.0)?,
            Stage::Out => {}
            _ => self.keys(now == Stage::Playing)?,
        }
        let (music, wide) = (&self.music, self.pair(self.faces[0].size()).0 as f32);
        if now != Stage::Out {
            let after = self.px(if self.stands() { FOOT } else { AFTER });
            let places = [(&music.left, self.px(EDGE) - wide / 2.0), (&music.right, wide / 2.0 - after - self.pair(music.waves.size()).0)];
            // (Waves that an option hides fade where they are: with the pill's new end they would go over the words.)
            let shown = if self.chosen.pill_waves || was == Stage::Out { 2 } else { 1 };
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
    pub(super) fn waves_seen(&self) -> Result<()> {
        let music = &self.music;
        match music.stage {
            Stage::Out => music.waves.fade(0.0, 80),
            // (The buttons are in their place.)
            _ if music.over => Ok(()),
            _ if !self.chosen.pill_waves => music.waves.fade(0.0, 180),
            Stage::Paused => music.waves.fade(PAUSED, 300),
            Stage::Playing => music.waves.fade(1.0, 300),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::seen::Seen;
    use super::*;
    use lumbak_core::settings::Look as Style;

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
