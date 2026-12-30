//! A song's lyrics: how they are looked for on LRCLIB (free, with no key), what is kept of its answers, and what of them is
//! shown. Whoever calls does the asking: nothing here touches the network. All that comes from there is another's: it is
//! cut to a size, and what makes no sense is as if it weren't there.
use crate::line_up::LineUp;
use crate::json::Json;
use crate::store::quote;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{fs, io};

const FROM: &str = "https://lrclib.net/api";
/// As much as is taken of anybody's: lines of a song, letters of a line, and of a name that is asked for.
const LINES: usize = 1000;
const LETTERS: usize = 300;
const NAME: usize = 200;
/// Another recording of a song is as long as this one, give or take.
const SLACK: f64 = 3.0;
/// A silence as long as this has a sign of its own.
const SILENCE: Duration = Duration::from_secs(6);
/// The songs that are kept, and how long that one has none: somebody may write them.
const KEPT: usize = 300;
const NONE_FOR: Duration = Duration::from_secs(3 * 24 * 60 * 60);

#[derive(Clone, PartialEq, Debug)]
pub enum Lyrics {
    /// Each line with when it is sung, from the first to the last; never empty.
    Timed(Vec<Line>),
    Plain(Vec<String>),
    /// Nobody sings in it.
    Instrumental,
    Missing,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub at: Duration,
    pub text: String,
    /// When each word is sung and where in `text` it begins, if that is known.
    pub words: Vec<(Duration, usize)>,
}

/// What a song is looked for by.
#[derive(Clone, PartialEq, Debug)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub length: Option<Duration>,
}

impl Song {
    /// The same song told again: its player may say how long it is later, and a live one is always longer.
    pub fn is(&self, now: &Song) -> bool {
        self.title == now.title && self.artist == now.artist && (self.length.is_some() || now.length.is_none())
    }

    fn secs(&self) -> Option<u64> {
        self.length.map(|l| l.as_secs_f64().round() as u64).filter(|s| (1..=3600).contains(s))
    }
}

/// The line that is sung then.
pub fn sung(lines: &[Line], at: Duration) -> Option<usize> {
    lines.partition_point(|l| l.at <= at).checked_sub(1)
}

// ---- Looking for them

/// The lyrics of `song`: kept in `dir` from another time, or asked for and then kept there. `ask` gives what is at an address
/// (None: the server has nothing there). None: it couldn't be asked, and nothing is kept.
pub fn find(song: &Song, dir: &Path, ask: &mut dyn FnMut(&str) -> Result<Option<String>, ()>) -> Option<Lyrics> {
    if song.title.trim().is_empty() {
        return Some(Lyrics::Missing);
    }
    let path = dir.join(file_of(song));
    if let Some(kept) = kept(&path) {
        return Some(kept);
    }
    let mut found = String::from("{}");
    for (address, many) in addresses(song) {
        let Some(answer) = ask(&address).ok()? else { continue };
        let answer = Json::of(&answer)?;
        let one = if many { best(answer, song.length) } else { Some(answer).filter(|a| read(*a) != Lyrics::Missing) };
        if let Some(one) = one {
            found = brief(one);
            break;
        }
    }
    // (A disk that is full only means to ask again.)
    _ = keep(&path, &found);
    Some(Json::of(&found).map_or(Lyrics::Missing, read))
}

/// Where to ask, one after the other until one has them, and whether it answers with many: that very song first; then what
/// a search finds without what players and videos add to the names.
fn addresses(song: &Song) -> Vec<(String, bool)> {
    let mut all = Vec::new();
    if !song.artist.trim().is_empty() {
        let length = song.secs().map_or(String::new(), |s| format!("&duration={s}"));
        all.push((format!("{FROM}/get?track_name={}&artist_name={}{length}", plain(&song.title), plain(&song.artist)), false));
    }
    let (title, artist) = (clean_title(&song.title), first_artist(&song.artist));
    let mut search = |title: &str, artist: &str| {
        let by = if artist.is_empty() { String::new() } else { format!("&artist_name={}", plain(artist)) };
        all.push((format!("{FROM}/search?track_name={}{by}", plain(title)), true));
    };
    // (Of a video, "who" is whoever put it there; the one who sings is in its title.)
    if let Some((who, what)) = title.split_once(" - ") {
        search(what, &first_artist(who));
    }
    search(&title, &artist);
    all
}

/// As an address has it: all but plain letters and figures as numbers.
fn plain(text: &str) -> String {
    let text: String = text.trim().chars().take(NAME).collect();
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}

/// "Song - Remastered 2011", "Song (feat. X) [Official Video]", "Song | Lyric video": "Song".
fn clean_title(title: &str) -> String {
    let mut out = title.to_string();
    for (open, close) in [('(', ')'), ('[', ']')] {
        let mut from = 0;
        while let Some(a) = out[from..].find(open).map(|a| from + a) {
            let Some(b) = out[a..].find(close).map(|b| a + b + 1) else { break };
            if noise(&out[a..b]) {
                out.replace_range(a..b, "");
                from = a;
            } else {
                from = b;
            }
        }
    }
    for apart in [" - ", " | "] {
        while let Some(i) = out.rfind(apart).filter(|i| noise(&out[*i..])) {
            out.truncate(i);
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.is_empty() { title.trim().into() } else { out }
}

/// It says which recording it is, or of what kind, and not what is sung.
fn noise(text: &str) -> bool {
    const BEGIN: [&str; 20] = ["remaster", "live", "version", "edit", "mix", "remix", "mono", "stereo", "deluxe", "bonus", "feat", "acoustic", "demo", "instrumental", "official", "oficial", "video", "lyric", "audio", "visuali"];
    const WHOLE: [&str; 9] = ["with", "ft", "letra", "hd", "hq", "4k", "mv", "vivo", "radio"];
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|word| WHOLE.contains(&word) || BEGIN.iter().any(|b| word.starts_with(b)))
}

/// The first of several ("A, B", "A & B", "A feat. B"), without what the channel of one adds.
fn first_artist(who: &str) -> String {
    let who = who.trim();
    let who = who.strip_suffix(" - Topic").or(who.strip_suffix("VEVO")).unwrap_or(who);
    // (Plain letters made small stay as long as they were: the cut is at the same place.)
    let small = who.to_ascii_lowercase();
    let cut = [", ", " & ", " feat. ", " feat ", " ft. ", " x ", "; ", " / "].iter().filter_map(|s| small.find(s)).min();
    who[..cut.unwrap_or(who.len())].trim().into()
}

/// Of what a search found: one as long as this, those with times first.
fn best(found: Json, length: Option<Duration>) -> Option<Json> {
    let far = |one: Json| match (length, one.get("duration").and_then(Json::number)) {
        (Some(a), Some(b)) => (a.as_secs_f64() - b).abs(),
        _ => 0.0,
    };
    let rank = |one: Json| match read(one) {
        Lyrics::Timed(_) => Some(0),
        Lyrics::Plain(_) | Lyrics::Instrumental => Some(1),
        Lyrics::Missing => None,
    };
    let good = found.items().take(100).filter(|one| far(*one) <= SLACK).filter_map(|one| Some((rank(one)?, far(one), one)));
    good.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|(.., one)| one)
}

// ---- What is kept

/// A number of the song's names and length: what has been listened to can't be read in a folder.
fn file_of(song: &Song) -> PathBuf {
    let name = format!("{}\u{1}{}\u{1}{}", song.title.trim().to_lowercase(), song.artist.trim().to_lowercase(), song.secs().unwrap_or(0));
    // (FNV-1a: the same in every version, which the standard one's isn't.)
    let number = name.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
    format!("{number:016x}.json").into()
}

/// What is read of an answer, as it was written there.
fn brief(answer: Json) -> String {
    let words = answer.get("hasWordSync").and_then(Json::flag) == Some(true);
    let texts = ["syncedLyrics", "plainLyrics", "lyricsfile"].into_iter().filter(|name| *name != "lyricsfile" || words);
    let texts: String = texts.filter_map(|name| Some(format!(",{}:{}", quote(name), quote(&answer.get(name)?.text()?)))).collect();
    format!("{{\"instrumental\":{}{texts}}}", answer.get("instrumental").and_then(Json::flag) == Some(true))
}

fn kept(path: &Path) -> Option<Lyrics> {
    let since = fs::metadata(path).ok()?.modified().ok()?;
    let lyrics = read(Json::of(&fs::read_to_string(path).ok()?)?);
    let old = SystemTime::now().duration_since(since).is_ok_and(|d| d > NONE_FOR);
    (lyrics != Lyrics::Missing || !old).then_some(lyrics)
}

/// Written down, and the oldest ones go if there are too many.
fn keep(path: &Path, text: &str) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(dir)?;
    fs::write(path, text)?;
    let mut all: Vec<_> = fs::read_dir(dir)?.flatten().filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path()))).collect();
    all.line_up();
    let many = all.len().saturating_sub(KEPT);
    all.into_iter().take(many).try_for_each(|(_, old)| fs::remove_file(old))
}

// ---- What they say

fn read(answer: Json) -> Lyrics {
    if answer.get("instrumental").and_then(Json::flag) == Some(true) {
        return Lyrics::Instrumental;
    }
    let text = |name| answer.get(name).and_then(Json::text).unwrap_or_default();
    let words = Some(by_word(&text("lyricsfile"))).filter(|lines| lines.iter().any(|l| !l.words.is_empty()));
    let lines = in_order(words.unwrap_or_else(|| by_line(&text("syncedLyrics"))));
    if !lines.is_empty() {
        return Lyrics::Timed(lines);
    }
    let plain: Vec<String> = text("plainLyrics").trim().lines().take(LINES).map(clean).collect();
    if plain.is_empty() { Lyrics::Missing } else { Lyrics::Plain(plain) }
}

/// A line of somebody's: no longer than that, and with nothing in it that isn't seen.
fn clean(text: &str) -> String {
    text.trim().chars().filter(|c| !c.is_control()).take(LETTERS).collect()
}

/// From the first to the last. One with no text says that nobody sings from then on: if that is long it has a sign.
fn in_order(mut lines: Vec<Line>) -> Vec<Line> {
    lines.line_up_by_key(|l| l.at);
    let next: Vec<Option<Duration>> = lines.iter().skip(1).map(|l| Some(l.at)).chain([None]).collect();
    let mut next = next.into_iter();
    lines.retain_mut(|line| {
        let until = next.next().flatten();
        if line.text.is_empty() && until.is_some_and(|until| until - line.at >= SILENCE) {
            line.text = "\u{266A}".into();
        }
        !line.text.is_empty()
    });
    if lines.iter().all(|l| l.text == "\u{266A}") {
        lines.clear();
    }
    lines
}

/// "mm:ss.xx" (or "mm:ss:xx", or with no hundredths).
fn stamp(text: &str) -> Option<Duration> {
    let (minutes, rest) = text.trim().split_once(':')?;
    let secs: f64 = rest.replacen(':', ".", 1).parse().ok()?;
    let (minutes, whole): (u32, bool) = (minutes.parse().ok()?, (0.0..600.0).contains(&secs));
    (whole && minutes < 6000).then(|| Duration::from_secs_f64(f64::from(minutes) * 60.0 + secs))
}

/// LRC: `[mm:ss.xx]text`, several stamps for one that is sung again, `[offset:ms]` for all to come sooner, and before a word
/// `<mm:ss.xx>` if its own is known.
fn by_line(text: &str) -> Vec<Line> {
    let (mut out, mut sooner) = (Vec::new(), 0i64);
    for raw in text.lines() {
        let (mut rest, mut times) = (raw.trim(), Vec::new());
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            match tag.strip_prefix("offset:") {
                Some(ms) => sooner = ms.trim().trim_start_matches('+').parse().unwrap_or(0),
                None => times.extend(stamp(tag)),
            }
            rest = after;
        }
        if times.is_empty() || out.len() + times.len() > LINES {
            continue;
        }
        let (text, words) = split_words(&clean(rest));
        out.extend(times.into_iter().map(|at| Line { at, text: text.clone(), words: words.clone() }));
    }
    let moved = |at: Duration| if sooner < 0 { at.saturating_add(Duration::from_millis(sooner.unsigned_abs())) } else { at.saturating_sub(Duration::from_millis(sooner as u64)) };
    for line in &mut out {
        line.at = moved(line.at);
        line.words.iter_mut().for_each(|w| w.0 = moved(w.0));
    }
    out
}

/// The text without the stamps in it, and what they say.
fn split_words(line: &str) -> (String, Vec<(Duration, usize)>) {
    let (mut text, mut words) = (String::new(), Vec::new());
    for (n, part) in line.split('<').enumerate() {
        // (What only looks like one stays as it was.)
        let after = match part.split_once('>').and_then(|(tag, after)| Some((stamp(tag)?, after))) {
            Some((at, after)) if n > 0 => {
                words.push((at, text.len()));
                after
            }
            _ => {
                text.extend((n > 0).then_some('<'));
                part
            }
        };
        text += if text.is_empty() { after.trim_start() } else { after };
    }
    text.truncate(text.trim_end().len());
    words.retain(|w| w.1 < text.len());
    (text, words)
}

/// The file with the time of each word that some songs have there. It is YAML, of which this is read: under `lines:`, items
/// with `text`, `start_ms` and `words:`, which are items with the first two.
fn by_word(yaml: &str) -> Vec<Line> {
    type Said = (Option<Duration>, String);
    let mut all: Vec<(Said, Vec<Said>)> = Vec::new();
    // How far in the items of `lines:` are, and that of a word while in it.
    let (mut first, mut word) = (None, None);
    for raw in yaml.lines().skip_while(|l| l.trim_end() != "lines:").skip(1) {
        let (far, text) = (raw.len() - raw.trim_start_matches(' ').len(), raw.trim());
        if far == 0 && !text.is_empty() && !text.starts_with('-') {
            break;
        }
        let item = text.strip_prefix("- ");
        if item.is_some() && far <= *first.get_or_insert(far) {
            if all.len() == LINES {
                break;
            }
            all.push(Default::default());
            word = None;
        } else if item.is_some() {
            word = Some(far);
            all.last_mut().filter(|l| l.1.len() < LETTERS).into_iter().for_each(|l| l.1.push(Default::default()));
        } else if word.is_some_and(|w| far <= w) {
            word = None; // (back to the line's own)
        }
        let (Some((key, value)), Some(line)) = (item.unwrap_or(text).split_once(':'), all.last_mut()) else { continue };
        let Some(said) = (if word.is_some() { line.1.last_mut() } else { Some(&mut line.0) }) else { continue };
        match key.trim() {
            "text" => said.1 = clean(&scalar(value)),
            "start_ms" => said.0 = value.trim().parse().ok().filter(|ms| *ms < 360_000_000).map(Duration::from_millis),
            _ => {}
        }
    }
    let line = |((at, text), words): (Said, Vec<Said>)| {
        let (mut from, mut found) = (0, Vec::new());
        for (at, word) in words {
            let place = from + text[from..].find(&word)?;
            found.extend(at.filter(|_| !word.is_empty()).map(|at| (at, place)));
            from = place + word.len();
        }
        Some(Line { at: at?, text, words: found })
    };
    all.into_iter().filter_map(line).collect()
}

/// A text of YAML: 'so' ('' is '), "so" (as JSON has them), or as it is.
fn scalar(text: &str) -> String {
    let text = text.trim();
    match text.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')) {
        Some(inside) => inside.replace("''", "'"),
        None => Json::of(text).and_then(Json::text).unwrap_or_else(|| text.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::default_dir;

    fn song(title: &str, artist: &str, secs: u64) -> Song {
        Song { title: title.into(), artist: artist.into(), length: Some(Duration::from_secs(secs)) }
    }

    fn told(lines: &[Line]) -> Vec<(u128, &str)> {
        lines.iter().map(|l| (l.at.as_millis(), l.text.as_str())).collect()
    }

    fn words(line: &Line) -> Vec<(u128, &str)> {
        line.words.iter().map(|(at, from)| (at.as_millis(), &line.text[*from..])).collect()
    }

    #[test]
    fn lines_come_in_order_and_a_long_silence_has_a_sign() {
        let lines = in_order(by_line("[ti:Example]\n[00:12.50]Hello  world\n[00:05.00][01:00.0]Again we go\n[00:20.00]\n[01:03:50]\n[01:04.00]end"));
        assert_eq!(told(&lines), [(5000, "Again we go"), (12500, "Hello  world"), (20000, "\u{266A}"), (60000, "Again we go"), (64000, "end")]);
        let at = |s| sung(&lines, Duration::from_secs(s));
        assert_eq!([at(4), at(5), at(13), at(900)], [None, Some(0), Some(1), Some(4)]);
        assert_eq!(told(&by_line("[offset:+500]\n[00:01.50]a")), [(1000, "a")]);
        assert_eq!(told(&by_line("[offset:-500]\n[00:01.50]a")), [(2000, "a")]);
    }

    #[test]
    fn the_time_of_each_word_is_known_where_they_say_it() {
        let lines = by_line("[00:10.00]<00:10.00>One <00:10.80>two<00:11.20> three\n[00:12.00]a < b <3");
        assert_eq!((lines[0].text.as_str(), words(&lines[0])), ("One two three", vec![(10000, "One two three"), (10800, "two three"), (11200, " three")]));
        assert_eq!((lines[1].text.as_str(), lines[1].words.len()), ("a < b <3", 0));
        let file = "version: '1.0'\nlines:\n- text: Hello there world\n  start_ms: 1200\n  words:\n  - text: 'Hello '\n    start_ms: 1200\n  - text: \"there \"\n    start_ms: 1500\n  - text: world\n    start_ms: 1900\n  end_ms: 2800\n- text: 'It''s plain'\n  start_ms: 4000\nplain: |-\n  Hello\n";
        let lines = by_word(file);
        assert_eq!(told(&lines), [(1200, "Hello there world"), (4000, "It's plain")]);
        assert_eq!((words(&lines[0]), lines[1].words.len()), (vec![(1200, "Hello there world"), (1500, "there world"), (1900, "world")], 0));
        // Written further in, it is the same.
        let lines = by_word("lines:\n  - text: a b\n    words:\n      - text: a\n        start_ms: 0\n      - text: b\n        start_ms: 500\n    start_ms: 0\n");
        assert_eq!((told(&lines), words(&lines[0])), (vec![(0, "a b")], vec![(0, "a b"), (500, "b")]));
    }

    /// None of this is a reason to stop, or to go on for long.
    #[test]
    fn what_makes_no_sense_is_not_there() {
        for text in ["", "[", "[]", "[00:", "[99999999999:00.00]a", "[00:nan]a", "[00:-5]a", "[00:1e300]a", "[offset:9223372036854775807]\n[00:01.00]a", "[offset:-9223372036854775808]\n[00:01.00]a", "[00:01.00]<<<>>ñ<00:01.00>", "[00:01.00]<00:02.00>\u{2003}ñ"] {
            assert!(in_order(by_line(text)).len() <= 1, "{text:?}");
        }
        for text in ["lines:", "lines:\n  text: a\n- ", "lines:\n- text: 'ñ\n  words:\n  - text: x\n    start_ms: -1", "lines:\n- a\n  - b\n  - c: d"] {
            assert!(by_word(text).is_empty(), "{text:?}");
        }
        let many = "[00:01.00]ñ".to_string() + &"ñ".repeat(5000);
        assert_eq!(by_line(&many)[0].text.chars().count(), LETTERS);
        assert_eq!(by_line(&"[00:01.00]a\n".repeat(5000)).len(), LINES);
    }

    #[test]
    fn what_players_and_videos_add_to_a_name_goes() {
        for (title, clean) in [
            ("Song Name - Remastered 2011", "Song Name"),
            ("Song (feat. Someone) [Live]", "Song"),
            ("Somebody - Song (Part 2) (Official Video) [4K]", "Somebody - Song (Part 2)"),
            ("Song | Official Lyric Video", "Song"),
            ("Rock - Paper (Scissors)", "Rock - Paper (Scissors)"),
            ("(Live)", "(Live)"),
            ("Broken (feat", "Broken (feat"),
        ] {
            assert_eq!(clean_title(title), clean);
        }
        assert_eq!(["ACME, The Others & Jane", "Somebody - Topic", "SomebodyVEVO", "İ feat. B"].map(first_artist), ["ACME", "Somebody", "Somebody", "İ"]);
        let asked: Vec<String> = addresses(&song("Some & Body - A song (Official Video)", "A channel", 200)).into_iter().map(|a| a.0).collect();
        assert_eq!(asked, [
            "https://lrclib.net/api/get?track_name=Some%20%26%20Body%20-%20A%20song%20%28Official%20Video%29&artist_name=A%20channel&duration=200",
            "https://lrclib.net/api/search?track_name=A%20song&artist_name=Some",
            "https://lrclib.net/api/search?track_name=Some%20%26%20Body%20-%20A%20song&artist_name=A%20channel",
        ]);
    }

    /// It is asked once for each song, that it has none too; and not when it couldn't be asked.
    #[test]
    fn what_was_found_is_kept_and_the_oldest_go() {
        let dir = default_dir().join("lyrics-kept");
        _ = fs::remove_dir_all(&dir);
        let one = song("A song", "Somebody", 200);
        assert_eq!(find(&one, &dir, &mut |_| Err(())), None);
        let mut asked = 0;
        let mut found = |song: &Song, answer: &dyn Fn(&str) -> Option<String>| {
            let was = asked;
            let lyrics = find(song, &dir, &mut |address| {
                asked += 1;
                Ok(answer(address))
            });
            (lyrics.unwrap(), asked - was)
        };
        // The very one isn't there; of the others, one as long as this, with times.
        let list = |address: &str| {
            address.contains("/search").then(|| r#"[{"duration": 200, "plainLyrics": "x"}, {"duration": 202.0, "syncedLyrics": "[00:01.00]\"La\" la"}, {"duration": 260, "syncedLyrics": "[00:01.00]y"}]"#.to_string())
        };
        let there = Lyrics::Timed(vec![Line { at: Duration::from_secs(1), text: "\"La\" la".into(), words: Vec::new() }]);
        assert_eq!(found(&one, &list), (there.clone(), 2));
        assert_eq!(found(&one, &list), (there, 0));
        let none = song("Another", "Somebody", 200);
        assert_eq!((found(&none, &|_| None), found(&none, &|_| None)), ((Lyrics::Missing, 2), (Lyrics::Missing, 0)));
        assert_eq!(found(&song("Third", "Somebody", 9), &|_| Some(r#"{"instrumental": true}"#.into())), (Lyrics::Instrumental, 1));
        assert_eq!(found(&song("Fourth", "Somebody", 9), &|_| Some(r#"{"plainLyrics": "a\n\n b "}"#.into())), (Lyrics::Plain(vec!["a".into(), String::new(), "b".into()]), 1));
        for n in 0..KEPT {
            fs::write(dir.join(format!("{n}.json")), "{}").unwrap();
        }
        found(&song("Last", "Somebody", 9), &|_| None);
        assert!(fs::read_dir(&dir).unwrap().count() == KEPT && dir.join(file_of(&song("Last", "Somebody", 9))).exists());
    }

    #[test]
    fn a_song_told_again_is_the_same_one() {
        let (long, none) = (song("A", "B", 200), Song { length: None, ..song("A", "B", 0) });
        assert!(long.is(&none) && long.is(&song("A", "B", 260)) && !none.is(&long) && !long.is(&song("C", "B", 200)));
    }
}
