//! The buttons an app puts under the preview of its window (`ITaskbarList3::ThumbBarAddButtons`): what arrives of them, what is
//! kept, and which of a player's says something Windows can't tell of it. `platform::buttons` hears them and presses them.
//!
//! What arrives is another program's: any bytes and any number.
use crate::calls::Picture;
use std::sync::Arc;

/// The most a window can have: Windows' own limit.
pub const MOST: usize = 7;
/// What each takes in the block that comes, from a program of 32 bits as from one of 64. It is six numbers of four bytes: which of
/// them are said, its id, its picture's place in the window's list, its icon; and after 260 letters, how it is.
const ONE: usize = 0x21C;
const WORDS: std::ops::Range<usize> = 16..536;
/// Which are said: `THB_BITMAP`, `THB_ICON`, `THB_TOOLTIP`, `THB_FLAGS`.
const LISTED: u32 = 1;
const ICON: u32 = 2;
const TIP: u32 = 4;
const FLAGS: u32 = 8;
/// How it is: `THBF_DISABLED`, `THBF_DISMISSONCLICK`, `THBF_HIDDEN`, `THBF_NONINTERACTIVE`. (`THBF_NOBACKGROUND` asks for no
/// edge around it: ours have none.)
const DISABLED: u32 = 1;
const DISMISSES: u32 = 2;
const HIDDEN: u32 = 8;
const STILL: u32 = 0x10;

/// Its picture: one of the window's list, by its place there, or its own.
#[derive(Clone, PartialEq, Eq)]
enum Face {
    Listed(u32),
    Own(Arc<Picture>),
}

/// What a program says of one of its buttons. What is `None` stays as it was.
pub struct Put {
    id: u32,
    face: Option<Face>,
    tip: Option<String>,
    flags: Option<u32>,
}

impl Put {
    /// A whole one, made up: a trial's.
    pub fn new(id: u32, tip: &str, picture: Arc<Picture>, flags: u32) -> Self {
        Put { id, face: Some(Face::Own(picture)), tip: Some(tip.into()), flags: Some(flags) }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
struct Kept {
    id: u32,
    face: Option<Face>,
    tip: String,
    flags: u32,
}

/// A button, for whoever shows it.
#[derive(Clone, PartialEq, Eq)]
pub struct Button {
    pub id: u32,
    pub tip: String,
    pub picture: Option<Arc<Picture>>,
    /// It is as the app wants it seen; false: it can't be used now.
    pub on: bool,
    /// A click on it does something. (One may only tell how something is.)
    pub answers: bool,
    /// The previews go with the click.
    pub dismisses: bool,
    /// It is a player's like ([`beside`]), and whether what plays is liked: a heart tells it better than each player's own picture.
    pub like: Option<bool>,
}

/// Those of one window.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Buttons {
    all: Vec<Kept>,
    list: Vec<Option<Arc<Picture>>>,
    /// They were all told, and there will be no others; else only what changed since we listen is known.
    whole: bool,
}

/// How long a block of so many is.
pub fn size(count: u32) -> Option<usize> {
    let count = usize::try_from(count).ok().filter(|n| (1..=MOST).contains(n))?;
    Some(size_of::<u32>() + count * ONE)
}

/// What a block says: how many, and each. `icon` reads the picture of an icon by its number. None: it isn't one.
pub fn read(block: &[u8], mut icon: impl FnMut(u32) -> Option<Arc<Picture>>) -> Option<Vec<Put>> {
    let (count, rest) = block.split_first_chunk().map(|(n, rest)| (u32::from_le_bytes(*n), rest))?;
    let all = rest.get(..size(count)? - size_of::<u32>())?;
    let one = |b: &[u8; ONE]| {
        let number = |at: usize| u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
        let said = |what: u32| number(0) & what != 0;
        // (As Explorer: an icon that can't be read leaves the picture there is.)
        let own = said(ICON).then(|| icon(number(12))).flatten().map(Face::Own);
        Put { id: number(4), face: own.or(said(LISTED).then(|| Face::Listed(number(8)))), tip: said(TIP).then(|| words(&b[WORDS])), flags: said(FLAGS).then(|| number(WORDS.end)) }
    };
    Some(all.as_chunks().0.iter().map(one).collect())
}

/// A window's list of pictures as today's Windows writes one (`ImageList_Write` of its common controls 6, which those of before,
/// ours, can't read): its header, and a bitmap with all of them side by side in rows. None: it isn't such a list, or not of 32 bits.
// ponytail: the pictures of one of fewer bits, or with a mask, are not read, and those buttons have none. No player sends any.
pub fn listed(written: &[u8], most: usize, side: u32) -> Option<Vec<Option<Arc<Picture>>>> {
    let short = |at: usize| Some(u32::from(u16::from_le_bytes(*written.get(at..)?.first_chunk()?)));
    let long = |at: usize| Some(u32::from_le_bytes(*written.get(at..)?.first_chunk()?));
    // "IL", its version, how many there are and there is room for, by how many it grows, how wide and high each is.
    let (count, w, h) = (short(4)? as usize, short(10)?, short(12)?);
    if short(0)? != 0x4C49 || short(2)? != 0x0620 || !(1..=side).contains(&w) || !(1..=side).contains(&h) {
        return None;
    }
    // "BM", where its dots are; how wide and high all of it is, from its foot up, 32 bits a dot and as they are.
    const MAP: usize = 28;
    let (wide, high) = (long(MAP + 18)?, long(MAP + 22)?);
    if short(MAP)? != 0x4D42 || short(MAP + 28)? != 32 || long(MAP + 30)? != 0 || wide < w || high > i32::MAX as u32 {
        return None;
    }
    let dots = written.get(MAP.checked_add(long(MAP + 10)? as usize)?..)?.get(..(wide as usize).checked_mul(high as usize)?.checked_mul(4)?)?;
    let across = wide / w;
    let one = |n: u32| {
        let (left, top) = (n % across * w, n / across * h);
        if top + h > high {
            return None;
        }
        let rows = (top..top + h).flat_map(|y| dots[(((high - 1 - y) * wide + left) * 4) as usize..][..(w * 4) as usize].as_chunks::<4>().0);
        let mut bgra: Vec<[u8; 4]> = rows.copied().collect();
        // (Some are written with their colours as they are, and some as much of them as is seen: ours are the last.)
        if bgra.iter().any(|p| p[..3].iter().any(|c| *c > p[3])) {
            bgra.iter_mut().for_each(|[b, g, r, a]| [b, g, r].into_iter().for_each(|c| *c = (u32::from(*c) * u32::from(*a) / 255) as u8));
        }
        bgra.iter().any(|p| p[3] != 0).then(|| Arc::new(Picture { w, h, bgra: bgra.into_flattened() }))
    };
    Some((0..count.min(most) as u32).map(one).collect())
}

/// Up to the end of what is written, on one line.
fn words(letters: &[u8]) -> String {
    let letters = letters.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0);
    let text: String = char::decode_utf16(letters).map(|c| c.ok().filter(|c| !c.is_control()).unwrap_or(' ')).collect();
    text.trim().to_string()
}

impl Kept {
    fn hear(&mut self, put: Put) {
        self.face = put.face.or(self.face.take());
        if let Some(tip) = put.tip {
            self.tip = tip;
        }
        self.flags = put.flags.unwrap_or(self.flags);
    }
}

impl Buttons {
    /// These are all it has: what it says at first, and again when it is told that the taskbar is new.
    pub fn add(&mut self, all: Vec<Put>) {
        self.all = Vec::new();
        self.whole = false;
        self.update(all);
        self.whole = true;
    }

    /// Some are otherwise. Of a window whose first word was before us, one not known yet is one more: most programs tell all
    /// of theirs each time.
    pub fn update(&mut self, some: Vec<Put>) {
        for put in some {
            match self.all.iter().position(|k| k.id == put.id) {
                Some(n) => self.all[n].hear(put),
                None if !self.whole && self.all.len() < MOST => {
                    let mut kept = Kept { id: put.id, ..Kept::default() };
                    kept.hear(put);
                    self.all.push(kept);
                }
                None => {}
            }
        }
    }

    /// The pictures the window's buttons can have, by their place. (One that can't be read keeps it.)
    pub fn pictures(&mut self, list: Vec<Option<Arc<Picture>>>) {
        self.list = list;
    }

    /// Those to be seen, in their order.
    pub fn shown(&self) -> Vec<Button> {
        let shown = |k: &Kept| Button {
            id: k.id,
            tip: k.tip.clone(),
            picture: match &k.face {
                Some(Face::Own(picture)) => Some(picture.clone()),
                Some(Face::Listed(n)) => self.list.get(*n as usize).cloned().flatten(),
                None => None,
            },
            on: k.flags & DISABLED == 0,
            answers: k.flags & (DISABLED | STILL) == 0,
            dismisses: k.flags & DISMISSES != 0,
            like: None,
        };
        self.all.iter().filter(|k| k.flags & HIDDEN == 0).map(shown).collect()
    }
}

/// The players one of whose buttons says something more than previous, play and next, and how many of theirs, at the end, are
/// those. By how their app's key begins, past its folder.
// ponytail: known by its place, as nothing else tells one button from another but words in the user's language. A player whose
// buttons change places shows another, and one that isn't here shows none: its line here is all it takes.
const PLAYERS: [(&str, usize); 1] = [("spotify", 3)];

fn player(app: &str) -> Option<&'static (&'static str, usize)> {
    let name = app.rsplit(['\\', '/']).next().unwrap_or(app).to_ascii_lowercase();
    PLAYERS.iter().find(|(begins, _)| name.starts_with(begins))
}

/// Whether that is a player with such a button, and `other` another key of the same one (its session and its window may not
/// have the same).
pub fn same_player(app: &str, other: &str) -> bool {
    player(app).is_some_and(|p| player(other) == Some(p))
}

/// The one of `app`'s buttons that goes beside its song: the like. None unless it is the only one more. Liked, its picture has
/// colours; else it has the one of the rest.
pub fn beside(app: &str, shown: &[Button]) -> Option<Button> {
    let (_, own) = player(app)?;
    let first = shown.first().filter(|_| shown.len() == own + 1)?;
    let liked = !one_colour(&first.picture.as_ref()?.bgra);
    Some(Button { like: Some(liked), ..first.clone() })
}

/// A picture as our own signs are, for one drawn in a single colour: in that `ink`, however dark it came. One of several colours says
/// something with them, and keeps them. Both as faint as the ink is.
pub fn inked(picture: &Picture, ink: [u8; 4]) -> Vec<u8> {
    let [r, g, b, a] = ink.map(u32::from);
    let plain = one_colour(&picture.bgra);
    let of = |p: &[u8; 4]| {
        let alpha = u32::from(p[3]) * a / 255;
        if plain { [b, g, r].map(|c| (c * alpha / 255) as u8).into_iter().chain([alpha as u8]).collect::<Vec<u8>>() } else { p.iter().map(|c| (u32::from(*c) * a / 255) as u8).collect() }
    };
    picture.bgra.as_chunks().0.iter().flat_map(of).collect()
}

/// (Its edges are seen through: only what is mostly there counts, by what it was before that.)
fn one_colour(bgra: &[u8]) -> bool {
    let (mut least, mut most) = ([255; 3], [0; 3]);
    for p in bgra.as_chunks::<4>().0.iter().filter(|p| p[3] >= 128) {
        for n in 0..3 {
            let c = (u32::from(p[n]) * 255 / u32::from(p[3])).min(255);
            (least[n], most[n]) = (c.min(least[n]), c.max(most[n]));
        }
    }
    (0..3).all(|n| most[n] <= least[n] + 40)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One as a program writes it: which are said, id, place in the list, icon, words and flags.
    fn one(said: u32, id: u32, listed: u32, icon: u32, tip: &str, flags: u32) -> Vec<u8> {
        let mut b: Vec<u8> = [said, id, listed, icon].iter().flat_map(|n| n.to_le_bytes()).collect();
        b.extend(tip.encode_utf16().flat_map(u16::to_le_bytes));
        b.resize(WORDS.end, 0);
        b.extend(flags.to_le_bytes());
        b
    }

    fn block(all: &[Vec<u8>]) -> Vec<u8> {
        (all.len() as u32).to_le_bytes().into_iter().chain(all.concat()).collect()
    }

    fn drawn(v: u8) -> Arc<Picture> {
        Arc::new(Picture { w: 1, h: 1, bgra: vec![v; 4] })
    }

    /// (Icon 9 is one that is gone.)
    fn puts(all: &[Vec<u8>]) -> Vec<Put> {
        read(&block(all), |icon| (icon != 9).then(|| drawn(icon as u8))).unwrap()
    }

    fn four(names: [&str; 4]) -> Vec<Vec<u8>> {
        names.iter().zip(1..).map(|(name, n)| one(ICON | TIP | FLAGS, n, 0, n, name, 0)).collect()
    }

    #[test]
    fn a_window_has_the_buttons_it_puts() {
        let mut all = Buttons::default();
        all.add(puts(&[one(ICON | TIP | FLAGS, 40, 0, 7, "Me gusta", DISMISSES), one(ICON | FLAGS, 41, 0, 8, "not said", DISABLED), one(ICON | FLAGS, 42, 0, 8, "", STILL), one(FLAGS, 43, 0, 0, "", HIDDEN)]));
        let shown = all.shown();
        assert_eq!(shown.iter().map(|b| (b.id, &*b.tip, b.on, b.answers, b.dismisses)).collect::<Vec<_>>(), [(40, "Me gusta", true, true, true), (41, "", false, false, false), (42, "", true, false, false)]);
        assert!(shown[0].picture == Some(drawn(7)));
    }

    #[test]
    fn an_update_changes_only_what_it_says() {
        let mut all = Buttons::default();
        all.add(puts(&four(["Like", "Previous", "Play", "Next"])));
        all.update(puts(&[one(ICON, 1, 0, 5, "not said", 1), one(ICON, 2, 0, 9, "", 0), one(FLAGS, 4, 0, 0, "", DISABLED), one(ICON, 80, 0, 5, "", 0)]));
        let shown = all.shown();
        assert_eq!(shown.len(), 4, "no more come after the first");
        assert!(shown[0].picture == Some(drawn(5)) && shown[0].tip == "Like" && shown[0].on);
        assert!(shown[1].picture == Some(drawn(2)), "an icon that is gone changes nothing");
        assert!(!shown[3].on);
    }

    #[test]
    fn what_was_put_before_us_is_learnt_from_what_changes() {
        let mut all = Buttons::default();
        all.update(puts(&four(["Like", "Previous", "Play", "Next"])));
        assert_eq!(all.shown().len(), 4);
        for n in 10..30 {
            all.update(puts(&[one(ICON, n, 0, 1, "", 0)]));
        }
        assert_eq!(all.shown().len(), MOST);
        all.add(puts(&four(["Like", "Previous", "Play", "Next"])));
        assert_eq!(all.shown().len(), 4, "told again, those are all");
    }

    #[test]
    fn a_list_of_pictures_may_come_before_or_after() {
        let mut all = Buttons::default();
        all.add(puts(&[one(LISTED, 1, 1, 0, "", 0), one(LISTED, 2, u32::MAX, 0, "", 0), one(LISTED | ICON, 3, 0, 9, "", 0)]));
        assert!(all.shown()[0].picture.is_none());
        all.pictures(vec![Some(drawn(1)), Some(drawn(2)), None]);
        let is = |n: usize| all.shown()[n].picture.as_ref().map(|p| p.bgra[0]);
        assert_eq!([is(0), is(1), is(2)], [Some(2), None, Some(1)]);
    }

    #[test]
    fn whatever_comes_that_is_no_block_is_nothing() {
        let good = block(&four(["a", "b", "c", "d"]));
        let count = |n: u32| n.to_le_bytes().into_iter().chain(good[4..].iter().copied()).collect::<Vec<u8>>();
        for bad in [vec![], vec![1, 0], count(0), count(5), count(8), count(u32::MAX), good[..good.len() - 1].to_vec()] {
            assert!(read(&bad, |_| None).is_none());
        }
        assert_eq!([size(0), size(8), size(u32::MAX)], [None; 3]);
        assert!(read(&vec![0xFF; 4 + 7 * ONE], |_| None).is_none());
    }

    #[test]
    fn words_with_no_end_nor_sense_are_cut_and_cleaned() {
        let mut b = one(TIP, 1, 0, 0, &"x".repeat(260), 0);
        assert_eq!(puts(&[b.clone()])[0].tip.as_ref().map(String::len), Some(260));
        // (Half of a letter, a new line, and past the end what isn't written.)
        for (n, c) in [0xD800u16, 0x41, 0x0A, 0x42, 0, 0x43].into_iter().enumerate() {
            b[16 + 2 * n..][..2].copy_from_slice(&c.to_le_bytes());
        }
        assert_eq!(puts(&[b])[0].tip.as_deref(), Some("A B"));
    }

    #[test]
    fn the_like_is_the_one_before_a_players_own() {
        let shown = |names: &[&str]| -> Vec<Button> { names.iter().zip(1..).map(|(n, id)| Button { id, tip: n.to_string(), picture: Some(drawn(1)), on: true, answers: true, dismisses: false, like: None }).collect() };
        let four = shown(&["Quitar de Tus me gusta", "Anterior", "Pausar", "Siguiente"]);
        for app in [r"C:\Made up\Spotify\Spotify.exe", r"shell:AppsFolder\SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"] {
            assert_eq!(beside(app, &four).map(|b| (b.id, b.like)), Some((1, Some(false))), "{app}");
            assert!(beside(app, &four[1..]).is_none() && beside(app, &shown(&["a", "b", "c", "d", "e"])).is_none());
            assert!(same_player(app, r"D:\Spotify.exe"));
        }
        assert!(beside(r"C:\Spotify\other.exe", &four).is_none(), "its folder's name says nothing");
        assert!(!same_player(r"C:\a.exe", r"C:\a.exe"));
    }

    /// Two of 2 by 1 dots, one over the other, as Windows writes them.
    #[test]
    fn todays_list_of_pictures_is_read_and_nothing_else_is() {
        let mut list = vec![0x49, 0x4C, 0x20, 6, 2, 0, 2, 0, 4, 0, 2, 0, 1, 0];
        list.resize(28, 0xFF);
        list.extend([0x42, 0x4D, 0, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0, 40, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0, 1, 0, 32, 0]);
        list.resize(28 + 54, 0);
        // (The last row is the first.) Half of a white, as it is; and green, as much as is seen.
        list.extend([0, 0, 0, 0, 0, 100, 0, 100, 255, 255, 255, 128, 0, 0, 0, 0]);
        let read = |list: &[u8]| listed(list, 32, 64).map(|all| all.into_iter().map(|p| p.map(|p| (p.w, p.h, p.bgra.clone()))).collect::<Vec<_>>());
        let both = vec![Some((2, 1, vec![128, 128, 128, 128, 0, 0, 0, 0])), Some((2, 1, vec![0, 0, 0, 0, 0, 100, 0, 100]))];
        assert_eq!(read(&list), Some(both));
        // More said than there are, and cut or changed anywhere: none, or nothing worse.
        let mut more = list.clone();
        more[4] = 3;
        assert_eq!(read(&more).map(|all| (all.len(), all[2].is_none())), Some((3, true)));
        assert!((0..list.len()).all(|n| read(&list[..n]).is_none()));
        for n in 0..28 + 54 {
            for v in [0, 1, 0x7F, 0xFF] {
                let mut other = list.clone();
                other[n] = v;
                _ = read(&other);
            }
        }
        assert!(listed(&list, 32, 1).is_none(), "too big");
    }

    #[test]
    fn a_picture_of_one_colour_takes_ours() {
        let of = |bgra: &[u8]| Picture { w: bgra.len() as u32 / 4, h: 1, bgra: bgra.to_vec() };
        // Black with a soft edge: white, half as strong.
        assert_eq!(inked(&of(&[0, 0, 0, 255, 0, 0, 0, 100]), [255, 255, 255, 128]), [128, 128, 128, 128, 50, 50, 50, 50]);
        // White on green says something with both.
        let two = [80, 200, 30, 255, 255, 255, 255, 255];
        assert_eq!(inked(&of(&two), [255; 4]), two);
    }
}
