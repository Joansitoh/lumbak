//! Several programs with something to play: what is read of them all, and going from one to another. Which one shows is a rule's
//! (`lumbak_core::sources`), and all that shows what plays shows that one. The one before it and the one after it are read whole too, but only
//! while the card is seen: to go to one is then to have it at once.
use crate::bar::{Among, Bar, Song, player};
use crate::{Icon, Icons, LARGE, MEDIA, Mind, Painter, WM_MEDIA, WM_MEDIA_READ, media, pill, post};
use lumbak_core::played::Played;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use windows::core::Result;

/// How big a cover is read, for a card on any monitor.
const COVER: u32 = 192;

/// What was read last of all of them.
static READ: Mutex<Among> = Mutex::new(Among { ids: Vec::new(), at: 0, sides: [None, None] });
/// The card is seen, and there are several.
static SEEN: AtomicBool = AtomicBool::new(false);

type One = (media::Track, Option<Arc<Icon>>);
/// In a made-up run, all there are and which one shows.
static MADE_UP: Mutex<Option<(Vec<One>, usize)>> = Mutex::new(None);

/// Which it is of them all, and what turning to another has gathered.
#[derive(Default)]
pub struct Sources {
    pub among: Among,
    /// The one last asked for, which may be on its way; and how much of a notch the wheel has turned since.
    aim: usize,
    rolled: f32,
}

fn song((track, cover): One) -> Song {
    Song {
        played: track.position.zip(track.length).and_then(|(at, length)| Played::new(at, track.read, length, if track.playing { track.rate } else { 0.0 }, track.can_seek)),
        more: player::Now { cover: None, previous: track.can_previous, next: track.can_next, shuffle: track.shuffle, repeat: track.repeat, sound: None, lyrics: None },
        track: pill::Track { title: track.title, artist: track.artist, app: track.app, playing: track.playing },
        cover,
    }
}

/// Read what plays, for the loop to be told. It blocks: on a thread of its own.
pub fn read() {
    let (ids, at) = media::sources();
    let of = |n: usize| ids.get(n).copied();
    let one = |id: u32| media::now(id).map(|track| (track, media::cover(id, COVER)));
    let shown = of(at).unwrap_or(media::SHOWN);
    let (track, cover) = one(shown).unzip();
    let large = track.as_ref().filter(|_| player::SHOWS.load(Relaxed)).and_then(|_| media::cover(shown, player::PICTURE));
    let sides = if SEEN.load(Relaxed) { [at.checked_sub(1).and_then(of), of(at + 1)] } else { [None; 2] };
    media::keep(&[Some(shown), sides[0], sides[1]].into_iter().flatten().collect::<Vec<_>>());
    let sides = sides.map(|id| id.and_then(one).map(song));
    *LARGE.lock().unwrap() = large;
    *READ.lock().unwrap() = Among { ids, at, sides };
    *MEDIA.lock().unwrap() = (track, cover.flatten());
}

/// These play, made up, and that one of them shows.
pub fn made_up(all: Vec<One>, at: usize) {
    let side = |n: Option<usize>| n.and_then(|n| all.get(n)).cloned().map(song);
    *READ.lock().unwrap() = Among { ids: (1..=all.len() as u32).collect(), at, sides: [side(at.checked_sub(1)), side(Some(at + 1))] };
    *MEDIA.lock().unwrap() = all.get(at).cloned().map_or((None, None), |(track, cover)| (Some(track), cover));
    *MADE_UP.lock().unwrap() = Some((all, at));
    post(WM_MEDIA_READ);
}

/// No more of those.
pub fn no_more() {
    (*READ.lock().unwrap(), *MADE_UP.lock().unwrap()) = Default::default();
}

/// They are to be read again, with that one shown, if any was asked for.
fn again(to: Option<usize>) {
    let made = MADE_UP.lock().unwrap().take();
    match made {
        Some((all, at)) => made_up(all, to.unwrap_or(at)),
        None => post(WM_MEDIA),
    }
}

impl Mind {
    /// What was read is what plays now. False: it is of one that was left meanwhile, and another read is on its way.
    pub fn hears(&mut self) -> bool {
        let (among, (track, cover)) = (READ.lock().unwrap().clone(), MEDIA.lock().unwrap().clone());
        let shown = media::shown();
        if shown != media::SHOWN && among.id() != 0 && among.id() != shown {
            return false;
        }
        (self.sources.aim, self.sources.among) = (among.at, among);
        self.plays(track.map(|track| song((track, cover))));
        self.more.cover = self.state.media.as_ref().and_then(|_| LARGE.lock().unwrap().clone());
        true
    }

    fn plays(&mut self, song: Option<Song>) {
        let song = song.map(|s| (s.track, s.cover, s.played, s.more));
        (self.state.media, self.cover, self.played, self.more) = song.map_or_else(Default::default, |(track, cover, played, more)| (Some(track), cover, played, more));
    }

    /// Its number, for its buttons: they are that one's, whichever shows by the time it hears.
    pub fn source(&self) -> u32 {
        self.sources.among.id()
    }

    pub fn has_sources(&self) -> bool {
        self.sources.among.ids.len() > 1
    }

    /// The wheel turned so much over the card, on being more: to which one that goes, once it is a notch.
    pub fn rolls(&mut self, notches: f32) -> Option<usize> {
        let s = &mut self.sources;
        s.rolled = if s.rolled * notches < 0.0 { notches } else { s.rolled + notches };
        if s.rolled.abs() < 1.0 {
            return None;
        }
        let by = if std::mem::take(&mut s.rolled) > 0.0 { 1 } else { -1 };
        s.aim.checked_add_signed(by).filter(|n| *n < s.among.ids.len())
    }

    /// The user goes to that one of them: at once if it was read already, and it is read again. `dragged` says how many from this one.
    pub fn goes_to(&mut self, to: usize, bars: &mut [Bar], painter: &Painter, icons: &mut Icons) -> Result<()> {
        let s = &mut self.sources;
        let Some(id) = s.among.ids.get(to).copied().filter(|_| to != s.aim) else { return Ok(()) };
        s.aim = to;
        media::choose(id);
        let (at, by) = (s.among.at, to as isize - s.among.at as isize);
        let ready = if by.abs() == 1 { s.among.sides[usize::from(by > 0)].take() } else { None };
        if let Some(song) = ready {
            let last = self.state.media.take().map(|track| Song { track, cover: self.cover.take(), played: self.played, more: self.more.clone() });
            debug_assert_ne!(at, to);
            self.sources.among.at = to;
            self.sources.among.sides = if by > 0 { [last, None] } else { [None, last] };
            self.plays(Some(song));
            bars.iter_mut().for_each(Bar::stale);
            self.speak(painter, bars, icons)?;
        }
        again(Some(to));
        Ok(())
    }
}

/// The end of each turn of the loop: the ones beside it are read when the card comes to be seen, and dropped when it no longer is.
pub fn look(bars: &mut [Bar], mind: &mut Mind) {
    let seen = mind.has_sources() && bars.iter().any(Bar::has_card);
    if SEEN.swap(seen, Relaxed) == seen {
        return;
    }
    if seen {
        again(None);
    } else {
        media::keep(&[mind.source()]);
        mind.sources.among.sides = [None, None];
        bars.iter_mut().for_each(Bar::card_alone);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notch_of_the_wheel_goes_to_the_next_and_not_past_the_ends() {
        let mut mind = Mind::new();
        mind.sources.among = Among { ids: vec![4, 7, 9], at: 1, sides: [None, None] };
        mind.sources.aim = 1;
        // (A touchpad's come in parts; and one that turns back begins again.)
        assert_eq!([0.4, 0.4, 0.4, 0.9, -0.5, -0.5].map(|n| mind.rolls(n)), [None, None, Some(2), None, None, Some(0)]);
        mind.sources.aim = 2;
        assert_eq!([mind.rolls(1.0), mind.rolls(-1.0)], [None, Some(1)]);
    }
}
