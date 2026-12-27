//! The notifications out of the main pill, as `Settings::notifications` says. In a pill of their own, there only while there
//! are any: the icons of the apps that sent them, one over another with the newest first, and how many there are. Or with the
//! clock: a mark after the time with how many haven't been seen. Their panel, in both, is `Bar::aside`'s (`home.rs`).
use super::*;
use lumbak_core::settings::News;

const OF: Widget = Widget::Notes;
/// An app's icon, how far the next one is from it, and how many there are at most.
const ICON: f32 = 22.0;
const STEP: f32 = 13.0;
const MOST: usize = 3;
/// From the icons to the number.
const BESIDE: f32 = 7.0;
/// The mark: how high it is, its number, the air at the sides of that, and from the time to it.
const MARK: f32 = 18.0;
const SMALL: f32 = 11.0;
const AIR: f32 = 5.0;
const AFTER: f32 = 7.0;

/// The number of them, never of more than three figures.
fn figures(n: usize) -> String {
    if n > 99 { "99+".into() } else { n.to_string() }
}

/// What the pill has.
struct Pile {
    pin: Pin,
    /// Each app's icon, the newest first, and whether it is its own (or a bell, while it isn't known).
    icons: Vec<(String, Surface, bool)>,
    /// What holds the number, which goes where the icons end.
    tail: Surface,
    count: Digits,
    /// How long all of it is, and only the icons.
    long: (f32, f32),
}

/// The mark by the time.
struct Mark {
    /// What holds the rest, which comes and goes.
    on: Surface,
    _ground: Plate,
    count: Digits,
    /// The ink of the number, and how many figures it is made for: with others, another takes its place.
    is: (Color, usize),
}

pub struct Notes {
    /// The panel of their own pill.
    pub pieces: home::Pieces,
    pile: Option<Pile>,
    mark: Option<Mark>,
    /// What stands on the clock's pill: the time, and the mark after it.
    pub day: Pin,
}

impl Notes {
    /// `across`: how big the bar is across it, as a size there.
    pub fn new(painter: &Painter, scale: f32, across: (f32, f32)) -> Result<Self> {
        Ok(Notes { pieces: home::Pieces::new(painter, scale)?, pile: None, mark: None, day: Pin::new(painter, across)? })
    }
}

impl Bar {
    /// Where the notifications are. (Windows' own bars have panels of their own for them. And a clock in the status pill has no
    /// panel for them to be in: it has its mark, and they are in the main pill's.)
    pub(in crate::bar) fn news_in(&self) -> News {
        match self.chosen.notifications {
            _ if self.flat() => News::Pill,
            News::Clock if self.joined() => News::Pill,
            news => news,
        }
    }

    /// The panel they are in.
    pub fn news_panel(&self) -> Panel {
        match self.news_in() {
            _ if self.flat() => Panel::Notes,
            News::Pill => Panel::Home,
            News::Own => Panel::Widget(OF),
            News::Clock => Panel::Month,
        }
    }

    /// These apps have sent one, the newest first (an app as many times as it has), and so many haven't been seen.
    pub fn heard(&mut self, painter: &Painter, icons: &mut Icons, from: &[&str], new: usize) -> Result<()> {
        let news = self.news_in();
        self.mark_day(painter, if self.chosen.notifications == News::Clock && !self.flat() { new } else { 0 })?;
        if news == News::Own && !from.is_empty() { self.pile(painter, icons, from) } else { self.idle(OF) }
    }

    /// Something of that size goes so far along the pill, in the middle across it.
    fn along_pill(&self, along: f32, (w, h): (f32, f32)) -> (f32, f32) {
        let across = self.px(self.high());
        if self.stands() { (((across - w) / 2.0).round(), along) } else { (along, ((across - h) / 2.0).round()) }
    }

    fn pile(&mut self, painter: &Painter, icons: &mut Icons, from: &[&str]) -> Result<()> {
        let first = !std::mem::replace(&mut self.widgets[OF as usize].shows, true);
        let (across, side, step) = (self.px(self.high()), self.px(ICON), self.px(STEP));
        let mut pile = match self.news.pile.take() {
            Some(pile) => pile,
            None => {
                let pin = Pin::new(painter, self.pair((1.0, across)))?;
                let tail = Surface::new(painter, 1, 1)?;
                let count = Digits::new(painter, &self.face, "0123456789+", 3)?;
                tail.visual().Children()?.InsertAtTop(count.visual())?;
                pin.visual().Children()?.InsertAtTop(tail.visual())?;
                pin.on(&self.widgets[OF as usize].glass, across)?;
                Pile { pin, icons: Vec::new(), tail, count, long: (0.0, 0.0) }
            }
        };
        if first {
            pile.icons.clear(); // (they went under the edge with the pill)
        }
        let mut apps: Vec<&str> = Vec::new();
        for app in from {
            if apps.len() < MOST && !apps.contains(app) {
                apps.push(app);
            }
        }
        let mut old = std::mem::take(&mut pile.icons);
        let others = !old.iter().map(|icon| &icon.0[..]).eq(apps.iter().copied());
        for (n, app) in apps.iter().enumerate() {
            let (x, y) = self.along_pill(step * n as f32, (side, side));
            let (mut own, new) = match old.iter().position(|icon| icon.0 == *app) {
                Some(at) => (old.remove(at), false),
                None => ((app.to_string(), Surface::new(painter, side as u32, side as u32)?, false), true),
            };
            let picture = if own.2 { None } else { icons.get(app, side as u32) };
            if new || picture.is_some() {
                own.1.paint(|dc| match picture {
                    Some(icon) => home::image(dc, icon, 0.0, 0.0, side),
                    None => {
                        let (w, h) = self.glyph.measure("\u{EA8F}")?;
                        self.glyph.draw(dc, "\u{EA8F}", ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
                    }
                })?;
                own.2 = picture.is_some();
            }
            if new {
                own.1.place(x, y)?;
                if !first {
                    own.1.pop()?;
                }
            } else if others {
                own.1.slide(x, y)?;
            }
            pile.icons.push(own);
        }
        if others {
            // (The newest is over the others, which go under it from the first on.)
            let all = pile.pin.visual().Children()?;
            for (_, icon, _) in pile.icons.iter().rev() {
                if icon.visual().Parent().is_ok() {
                    all.Remove(icon.visual())?;
                }
                all.InsertAtTop(icon.visual())?;
            }
        }
        for (_, icon, _) in old {
            icon.shrink()?;
            self.bin(icon);
        }
        // The number, after them, or under them where the bar stands.
        let (text, stands) = (figures(from.len()), self.stands());
        let icons_long = side + step * (apps.len() - 1) as f32;
        let number = (pile.count.wide(&text), pile.count.high());
        let (along, across) = if stands { (icons_long, self.along_pill(0.0, number).0) } else { (icons_long + self.px(BESIDE), self.along_pill(0.0, number).1) };
        let ((x, y), (dx, dy)) = (self.pair((along, 0.0)), self.pair((0.0, across)));
        pile.count.place(dx, dy)?;
        pile.count.show(&text)?;
        let long = (along + self.pair(number).0, icons_long);
        let was = std::mem::replace(&mut pile.long, long);
        let turns = was != long || first;
        if first {
            pile.tail.place(x, y)?;
        } else if was.1 != icons_long {
            pile.tail.slide(x, y)?;
        }
        self.news.pile = Some(pile);
        self.widgets[OF as usize].own = Some(long);
        if turns {
            self.lay()?;
            self.spread_notes(first)?;
        }
        Ok(())
    }

    /// What is on the pill is in the middle of it, with its number or, told the short way, without. `there`: at once.
    pub(super) fn spread_notes(&self, there: bool) -> Result<()> {
        let Some(pile) = &self.news.pile else { return Ok(()) };
        let from = -self.widget_wide(OF) / 2.0;
        pile.tail.fade(if self.fit.narrow[OF as usize] { 0.0 } else { 1.0 })?;
        if there { pile.pin.put(from) } else { pile.pin.go(from, self.widgets[OF as usize].glass.swing()) }
    }

    /// The pill grows into its panel, or is back.
    pub(super) fn turn_notes(&self, open: bool) -> Result<()> {
        self.news.pile.as_ref().map_or(Ok(()), |pile| if open { leave(pile.pin.visual()) } else { arrive(pile.pin.visual()) })
    }

    /// What of its panel is at that point of it.
    pub(in crate::bar) fn note_at(&self, x: f32, y: f32) -> Hit {
        home::spot_at(&self.spots, x, y).map_or(Hit::Widget(OF), |(spot, _)| Hit::Home(spot))
    }

    // ---- By the time

    /// How long what the clock's pill says is: the time, and the mark after it.
    pub(in crate::bar) fn day_long(&self) -> f32 {
        let time = self.pair(self.time.size()).0 as f32;
        self.news.mark.as_ref().map_or(time, |mark| time + self.px(if self.stands() { AIR } else { AFTER }) + self.pair(mark.on.size()).0 as f32)
    }

    /// The time and its mark are in the middle of their pill, the mark after the time as long as that is now. `there`: at once.
    pub(in crate::bar) fn set_day(&self, there: bool) -> Result<()> {
        if self.flat() {
            return Ok(());
        }
        let long = self.day_long();
        if let Some(mark) = &self.news.mark {
            let (w, h) = mark.on.size();
            let (x, y) = self.along_pill(long - self.pair((w, h)).0 as f32, (w as f32, h as f32));
            mark.on.place(x, y)?;
        }
        if there { self.news.day.put(-long / 2.0) } else { self.news.day.go(-long / 2.0, self.clock.swing()) }
    }

    /// So many haven't been seen: the mark says it, and with none there is no mark.
    fn mark_day(&mut self, painter: &Painter, new: usize) -> Result<()> {
        let (text, accent) = (figures(new), self.accent(false));
        let is = (accent::ink(accent, accent::WORDS), text.len());
        if self.news.mark.as_ref().map(|mark| mark.is) != (new > 0).then_some(is) {
            let old = self.news.mark.take();
            if new > 0 {
                let mark = self.new_mark(painter, is)?;
                self.news.day.visual().Children()?.InsertAtTop(mark.on.visual())?;
                mark.on.pop()?;
                self.news.mark = Some(mark);
            }
            self.lay()?;
            self.set_day(false)?;
            if let Some(old) = old {
                old.on.shrink()?;
                self.bin(old);
            }
        }
        let Some(mark) = &self.news.mark else { return Ok(()) };
        let (w, h) = mark.on.size();
        mark.count.place(((w as f32 - mark.count.wide(&text)) / 2.0).round(), ((h as f32 - mark.count.high()) / 2.0).round())?;
        mark.count.show(&text)
    }

    fn new_mark(&self, painter: &Painter, is: (Color, usize)) -> Result<Mark> {
        let count = Digits::new(painter, &Text::new(painter, SMALL * self.screen.scale, 600, is.0)?, "0123456789+", 3)?;
        let h = self.px(MARK);
        let w = (count.wide(["", "0", "00", "00+"][is.1.min(3)]) + 2.0 * self.px(AIR)).ceil().max(h);
        let on = Surface::new(painter, w as u32, h as u32)?;
        let ground = Plate::new(painter, Shape { x: 0.0, y: 0.0, w, h, r: h / 2.0 }, self.lit(false))?;
        let inside = on.visual().Children()?;
        inside.InsertAtTop(ground.visual())?;
        inside.InsertAtTop(count.visual())?;
        Ok(Mark { on, _ground: ground, count, is })
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::seen::{SIZE, Seen, looked_at};
    use super::*;
    use lumbak_core::month::Date;
    use lumbak_core::settings::{Look, Settings};
    use lumbak_core::toast::{Button, Extra, Go, Reply, Tone};

    fn extra(n: usize) -> Extra {
        match n {
            0 => Extra { reply: Some(Reply { input: "box".into(), hint: "Type a reply".into(), go: Go::App("answer".into()) }), ..Extra::default() },
            1 => Extra { buttons: vec![Button { label: "Mark as read".into(), go: Go::App("read".into()), tone: Tone::Plain }], ..Extra::default() },
            _ => Extra::default(),
        }
    }

    /// So many made-up notifications, each app's in turn, are what there is: on the pills, and in that panel.
    fn hold(t: &mut Seen, many: usize, new: usize, panel: Option<Panel>) -> Result<()> {
        let apps: Vec<String> = (0..many).map(|n| Seen::app(n % 5)).collect();
        let extras: Vec<Extra> = (0..many).map(extra).collect();
        let notes: Vec<_> = (0..many).map(|n| (n as u32 + 1, &apps[n][..], "Somebody", "This is a made-up message, long enough to be cut before its end by the cross of its card", &extras[n], &apps[n][..])).collect();
        let from: Vec<&str> = apps.iter().map(|app| &app[..]).collect();
        t.bar.heard(&t.painter, &mut t.icons, &from, new)?;
        let home = Home { greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &notes, quiet: None, off: None, volume: None };
        match panel {
            Some(Panel::Home) => t.bar.head(&t.painter, &home, &mut t.icons),
            Some(panel) => t.bar.aside(&t.painter, panel, &home, &mut t.icons),
            None => Ok(()),
        }
    }

    fn trial(look: Look, position: Edge, notifications: News, calendar_on_clock: bool) -> Result<Seen> {
        let mut t = Seen::with(Settings { look, position, notifications, calendar_on_clock, ..Settings::default() }, 1.0)?;
        t.bar.say(&Face::Idle(lumbak_core::pill::Greeting::Morning), &mut t.icons, None)?;
        t.painter.recolour(accent::follow(lumbak_core::accent::Accent::Own, true))?;
        Ok(t)
    }

    fn all() -> impl Iterator<Item = (Look, Edge)> {
        [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge)))
    }

    fn has(t: &Seen, is: impl Fn(Spot) -> bool) -> usize {
        t.bar.spots.iter().filter(|(_, spot)| is(*spot)).count()
    }

    fn whole(at: Shape) -> bool {
        at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32
    }

    /// Each option has them in one place, and no other shows them or says how many there are.
    #[test]
    fn they_are_in_one_place() -> Result<()> {
        for (news, place) in [(News::Pill, Panel::Home), (News::Own, Panel::Widget(OF)), (News::Clock, Panel::Month)] {
            let mut t = trial(Look::Islands, Edge::Bottom, news, true)?;
            assert!(t.bar.news_panel() == place);
            for panel in [Panel::Home, Panel::Month] {
                hold(&mut t, 2, 2, Some(panel))?;
                assert_eq!(has(&t, |spot| matches!(spot, Spot::Note(_))), if panel == place { 2 } else { 0 }, "{news:?}");
            }
            assert_eq!((t.bar.has(Part::Notes), t.bar.news.mark.is_some()), (news == News::Own, news == News::Clock), "{news:?}");
        }
        // Windows' own bars have panels of theirs, whatever is chosen.
        let mut t = trial(Look::Windows10, Edge::Bottom, News::Own, true)?;
        hold(&mut t, 2, 2, None)?;
        assert!(t.bar.news_panel() == Panel::Notes && !t.bar.has(Part::Notes) && t.bar.news.mark.is_none());
        Ok(())
    }

    /// Their own pill is there only with them, beside the status one, and nothing else moves for good; its panel comes out of
    /// it whole on the screen, with all its cards do; and with the last of them both go.
    #[test]
    fn their_own_pill_comes_opens_and_goes() -> Result<()> {
        for (look, edge) in all() {
            let mut t = trial(look, edge, News::Own, false)?;
            hold(&mut t, 0, 0, None)?;
            let none = t.bar.shapes();
            assert!(!t.bar.has(Part::Notes));
            hold(&mut t, 7, 7, None)?;
            let row = t.bar.shapes();
            let (at, status) = (t.bar.run(row[Part::Notes as usize]), t.bar.run(row[Part::Status as usize]));
            assert!(whole(row[Part::Notes as usize]) && at.0 + at.1 <= status.0, "{look:?} {edge:?} {at:?}");
            let pile = t.bar.news.pile.as_ref().unwrap();
            assert_eq!((pile.icons.len(), at.1), (MOST, pile.long.0 + 2.0 * t.bar.ends()));
            assert!(t.bar.flyout_of(Hit::Widget(OF)) == Some(Panel::Widget(OF)));
            let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
            let on = middle(row[Part::Notes as usize]);
            assert!(t.bar.beneath(on.0, on.1) == Some(Hit::Widget(OF)));
            looked_at(&t, &format!("notes-pill-{look:?}-{edge:?}"))?;

            hold(&mut t, 7, 7, Some(Panel::Widget(OF)))?;
            t.bar.open(Some(Panel::Widget(OF)))?;
            hold(&mut t, 7, 0, Some(Panel::Widget(OF)))?;
            assert!(t.bar.news.pieces.parts.iter().all(|part| !part.new), "{look:?} {edge:?}: nothing is painted for what is there");
            let panel = t.bar.panel_at(Panel::Widget(OF));
            assert!(whole(panel) && t.bar.glass_of(Panel::Widget(OF)).to() == panel, "{look:?} {edge:?} {panel:?}");
            assert!(has(&t, |spot| matches!(spot, Spot::Note(_))) >= 5 && has(&t, |spot| matches!(spot, Spot::Clear | Spot::Answer(1) | Spot::Send(1) | Spot::Act(2, 0))) == 4);
            // (The first and the sixth are of one app: a stack, and its cross is for both.)
            for wanted in [Spot::Clear, Spot::Forget(1), Spot::Group(1), Spot::Dismiss(3), Spot::Act(2, 0)] {
                let (x, y) = t.bar.spots.iter().find(|s| s.1 == wanted).map(|s| middle(s.0)).unwrap();
                assert!(t.bar.beneath(panel.x + x, panel.y + y) == Some(Hit::Home(wanted)), "{look:?} {edge:?} {wanted:?}");
            }
            t.bar.answer(&t.painter, 1)?;
            t.bar.answer_typed(&t.painter, "Hi".encode_utf16())?;
            assert!(t.bar.answer_sent(&t.painter, 1)?.as_deref() == Some("Hi"));
            looked_at(&t, &format!("notes-panel-{look:?}-{edge:?}"))?;
            // One goes: the panel is lower, and the rest are the same cards.
            hold(&mut t, 2, 0, Some(Panel::Widget(OF)))?;
            assert!(t.bar.panel_at(Panel::Widget(OF)).h < panel.h && t.bar.news.pieces.parts.iter().all(|part| !part.new));
            hold(&mut t, 0, 0, None)?;
            assert!(t.bar.opened().is_none() && !t.bar.has(Part::Notes) && t.bar.shapes() == none, "{look:?} {edge:?}");
        }
        Ok(())
    }

    /// The clock takes its mark in, wide enough for its number, and is as it was without it; its panel has them over the
    /// month if that is there too, and fits; with none it says so.
    #[test]
    fn the_clock_tells_those_not_seen() -> Result<()> {
        for (look, edge) in all() {
            let mut t = trial(look, edge, News::Clock, true)?;
            let clock = |t: &Seen| t.bar.run(t.bar.shapes()[Part::Clock as usize]).1;
            let alone = clock(&t);
            hold(&mut t, 2, 2, None)?;
            let two = clock(&t);
            assert!(two > alone, "{look:?} {edge:?}");
            looked_at(&t, &format!("notes-mark-{look:?}-{edge:?}"))?;
            hold(&mut t, 12, 12, None)?;
            assert!(clock(&t) >= two && t.bar.news.mark.as_ref().is_some_and(|mark| mark.is.1 == 2));
            t.bar.tell("26 Dec   12:35")?;
            assert!(whole(t.bar.shapes()[Part::Clock as usize]));
            t.bar.tell("12:34")?;
            hold(&mut t, 2, 2, Some(Panel::Month))?;
            t.bar.open(Some(Panel::Month))?;
            hold(&mut t, 2, 0, Some(Panel::Month))?;
            let panel = t.bar.panel_at(Panel::Month);
            assert!(t.bar.news.mark.is_none() && whole(panel), "{look:?} {edge:?} {panel:?}");
            let top = |is: Spot| t.bar.spots.iter().find(|s| s.1 == is).map(|s| s.0.y);
            assert!(top(Spot::Note(2)) < top(Spot::Earlier) || top(Spot::Earlier).is_none(), "{look:?} {edge:?}");
            looked_at(&t, &format!("notes-clock-{look:?}-{edge:?}"))?;
            t.bar.open(None)?;
            assert_eq!(clock(&t), alone, "{look:?} {edge:?}");
        }
        let mut t = trial(Look::Islands, Edge::Bottom, News::Clock, false)?;
        assert!(t.bar.flyout_of(Hit::Clock) == Some(Panel::Month));
        hold(&mut t, 0, 0, Some(Panel::Month))?;
        assert!(t.bar.spots.is_empty() && t.bar.dates.parts.len() == 1);
        Ok(())
    }

    /// At twice the size they are as far from each other as twice; and with no room for all, the number goes and the icons
    /// stay in the middle of a pill as wide as they are.
    #[test]
    fn they_are_told_the_short_way_and_at_any_scale() -> Result<()> {
        let long = |scale: f32, pins: usize| -> Result<(f32, f32, bool)> {
            let mut t = Seen::on(Settings { notifications: News::Own, ..Settings::default() }, scale, (1000, 640))?;
            let apps: Vec<_> = (0..pins).map(|n| lumbak_platform::wins::Button { app: Seen::app(n % 5) + &n.to_string(), windows: Vec::new(), recent: 0 }).collect();
            t.bar.show(&t.painter, &mut t.icons, &apps, 0)?;
            hold(&mut t, 12, 0, None)?;
            looked_at(&t, &format!("notes-scale-{scale}-{pins}"))?;
            let pile = t.bar.news.pile.as_ref().unwrap();
            Ok((t.bar.widget_wide(OF), pile.long.1, t.bar.fit.narrow[OF as usize]))
        };
        let ((one, icons, narrow), (two, twice, _)) = (long(1.0, 3)?, long(2.0, 1)?);
        assert!(!narrow && one > icons && twice == 2.0 * icons && two >= twice);
        let (wide, icons, narrow) = long(1.0, 18)?;
        assert!(narrow && wide == icons, "{wide} {icons}");
        Ok(())
    }

    #[test]
    fn a_number_is_never_of_more_than_three_figures() {
        assert_eq!([1, 9, 10, 99, 100, 12000].map(figures), ["1", "9", "10", "99", "99+", "99+"]);
    }
}
