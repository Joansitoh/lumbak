//! The bar's apps in sections. Those in the middle are in the pill they always had, with Start's tile;
//! those at the left and those at the right have one each, made when the first app goes there. (On one bar it is a box over its
//! glass, as the other parts are.) Which app is where is `lumbak_core::sections`'; the loop says it here ([`split`])
//! before any bar shows them, and a bar has them as [`Seats`] over the one list of its apps.
//!
//! A section with no apps is no longer than a point, in its place and faded out: it grows from there, and goes back.
use super::*;
use lumbak_core::sections::{self, Seats, Section};
use lumbak_core::state::State;
use std::cell::{Cell, RefCell};
use std::ops::Range;

/// The places of the two pills at the sides in a [`Row`], after the parts'; and how many it has.
pub(super) const LEFT: usize = Part::ALL.len();
pub(super) const RIGHT: usize = LEFT + 1;
pub(super) const PLACES: usize = RIGHT + 1;

thread_local! {
    /// The buttons at the sides, all of them pins but for what is being dragged in.
    static SIDES: RefCell<Vec<(String, Section)>> = const { RefCell::new(Vec::new()) };
}

/// The bars' apps go section by section, each in the order it had: where `pins` says and, for what is being dragged in,
/// `coming`. None: they are not in sections.
pub fn split(list: &mut [Button], by: Option<(&State, Section)>) {
    let place = |app: &str| match by {
        Some((_, coming)) if app == COMING => coming,
        Some((pins, _)) => sections::of(pins, app),
        None => Section::Centre,
    };
    SIDES.set(list.iter().map(|b| (b.app.clone(), place(&b.app))).filter(|side| side.1 != Section::Centre).collect());
    sort(list);
}

/// The same, after some have changed places.
pub fn sort(list: &mut [Button]) {
    list.sort_by_key(|b| place(&b.app));
}

fn place(app: &str) -> Section {
    SIDES.with_borrow(|sides| sides.iter().find(|side| side.0 == app).map_or(Section::Centre, |side| side.1))
}

/// Where the pill of a section is in a [`Row`].
pub(super) fn pill_of(section: Section) -> usize {
    match section {
        Section::Left => LEFT,
        Section::Centre => Part::Apps as usize,
        Section::Right => RIGHT,
    }
}

/// Whether that place of a [`Row`] is a section's.
pub(super) fn is_section(place: usize) -> bool {
    Section::ALL.into_iter().any(|section| pill_of(section) == place)
}

/// Where a tile is: in which pill, and its corner there.
pub(super) type Home = (Section, (f32, f32));

/// The pill at a side, and the light under the pointer in it.
struct Wing {
    glass: Glass,
    light: Surface,
}

pub(super) struct Sections {
    seats: Seats,
    /// The two at the sides, once any app has been there.
    // ponytail: kept from then on, with nothing in them once the apps are back in the middle: two glasses that nobody sees.
    wings: Option<[Wing; 2]>,
    /// Which are faded out.
    out: Cell<[bool; 3]>,
    /// The marks of the three, while an app is taken from one to another (`zones.rs`).
    pub(super) zones: Option<[super::zones::Zone; 3]>,
}

impl Default for Sections {
    fn default() -> Self {
        Sections { seats: Seats::default(), wings: None, out: Cell::new([true, false, true]), zones: None }
    }
}

impl Bar {
    /// Whether any app is at a side.
    fn is_split(&self) -> bool {
        !self.flat() && self.parted.seats != Seats::default()
    }

    /// The seats there are to be for those apps, which come section by section.
    pub(super) fn seats_for(&self, apps: &[Button]) -> Seats {
        if self.flat() { Seats::default() } else { Seats::of(apps.iter().map(|b| place(&b.app))) }
    }

    pub(super) fn section_of(&self, n: usize) -> Section {
        self.parted.seats.seat(n).0
    }

    /// The places of a section's apps.
    pub(super) fn those_in(&self, section: Section) -> Range<usize> {
        self.parted.seats.run(section, self.shown.len())
    }

    /// The pill with the app in place `n`, by its place in a [`Row`].
    pub(super) fn pill_with(&self, n: usize) -> usize {
        pill_of(self.section_of(n))
    }

    /// The middle has nothing to show: no app, nor Start's tile.
    pub(super) fn hollow(&self) -> bool {
        self.is_split() && self.start_in_pill() && self.those_in(Section::Centre).is_empty()
    }

    /// From the side of a section's pill to its first app, logical px.
    fn lead(&self, section: Section) -> f32 {
        if section == Section::Centre { self.first() } else { PAD }
    }

    /// The left of the tile in place `n` as if it were as wide as at first, in its pill.
    pub(super) fn seat_at(&self, n: usize) -> f32 {
        let (section, k) = self.parted.seats.seat(n);
        self.px(self.lead(section)) + self.step() * (k % self.each()) as f32
    }

    /// Where the tile in place `n` belongs.
    pub(super) fn home(&self, n: usize) -> Home {
        (self.section_of(n), self.tile_to(n))
    }

    /// How long the pills of the three are, from the left.
    pub(super) fn sections_wide(&self) -> [f32; 3] {
        Section::ALL.map(|section| {
            let apps = self.those_in(section).len();
            let empty = if section == Section::Centre { self.hollow() } else { apps == 0 };
            if empty { 0.0 } else { self.px(self.lead(section)) + self.step() * apps as f32 + self.px(PAD) }
        })
    }

    /// Where each of a row `wide` px long starts, at its place in a [`Row`], if it isn't one run in the middle of the monitor:
    /// on one bar, or with the apps in sections.
    pub(super) fn parted_row(&self, widths: [f32; PLACES], wide: f32, gap: f32, air: f32) -> Option<[f32; PLACES]> {
        if self.base.is_none() && !self.is_split() {
            return None;
        }
        // Islands have the two sections at the very ends of the monitor. On one bar the parts have those, and the sections come next
        // to them.
        let order = self.order().map(|part| part as usize);
        let apps = order.iter().position(|part| *part == Part::Apps as usize).unwrap_or(0);
        let (left, right) = if self.base.is_some() { (apps, apps + 2) } else { (0, PLACES - 1) };
        let mut parts = order.into_iter();
        let row: [usize; PLACES] = std::array::from_fn(|n| match n {
            _ if n == left => LEFT,
            _ if n == right => RIGHT,
            _ => parts.next().unwrap_or(LEFT),
        });
        let mut starts = [0.0; PLACES];
        let widths = row.map(|part| widths[part]);
        let at = if self.base.is_some() { lumbak_core::base::places(widths, apps + 1, wide, gap, air) } else { sections::places(widths, wide, gap, air) };
        for (part, x) in row.into_iter().zip(at) {
            starts[part] = x;
        }
        Some(starts)
    }

    /// The stretch of the bar of each of the three; one that is empty is a point where it would be.
    pub(super) fn runs(&self) -> [(f32, f32); 3] {
        let row = self.shapes();
        Section::ALL.map(|section| self.run(row[pill_of(section)]))
    }

    /// The section whose pill is that far along the bar; anywhere else, the middle.
    pub fn section_on(&self, along: f32) -> Section {
        let on = |section: &Section| {
            let (from, long) = self.runs()[*section as usize];
            along >= from && along < from + long
        };
        Section::ALL.into_iter().find(|section| !self.flat() && on(section)).unwrap_or_default()
    }

    /// The app in the hand, with the pointer that far `along`, if it is for another section now, and which. An app of the bar
    /// goes to the nearest, which may be empty, if the bar is loose; what is being dragged in, to the one it is on.
    pub fn crosses(&self, along: f32) -> Option<(String, Section)> {
        let n = self.carried().filter(|_| !self.flat())?;
        let (app, now) = (&self.shown[n].0, self.section_of(n));
        if app != COMING && self.open != Some(Panel::Arrange) {
            return None;
        }
        // (On the mark of an empty one it is for that one, though another be as near.)
        let marked = || Section::ALL.into_iter().zip(self.empty_zones()).find(|(_, zone)| zone.is_some_and(|(from, long)| along >= from && along < from + long)).map(|z| z.0);
        let to = if app == COMING { self.section_on(along) } else { marked().unwrap_or_else(|| sections::nearest(self.runs(), now, along)) };
        (to != now).then(|| (app.clone(), to))
    }

    pub(super) fn wing_glasses(&self) -> impl Iterator<Item = &Glass> {
        self.parted.wings.iter().flatten().map(|wing| &wing.glass)
    }

    fn wing(&self, section: Section) -> Option<&Wing> {
        let wings = self.parted.wings.as_ref()?;
        match section {
            Section::Left => Some(&wings[0]),
            Section::Centre => None,
            Section::Right => Some(&wings[1]),
        }
    }

    pub(super) fn glass_in(&self, section: Section) -> &Glass {
        self.wing(section).map_or(&self.apps, |wing| &wing.glass)
    }

    pub(super) fn light_in(&self, section: Section) -> &Surface {
        self.wing(section).map_or(&self.light, |wing| &wing.light)
    }

    /// The section of that tile, as the light counts them: Start's is 0, and the apps' follow.
    pub(super) fn lit_in(&self, tile: usize) -> Section {
        tile.checked_sub(1).map_or(Section::Centre, |n| self.section_of(n))
    }

    pub(super) fn sits(&self, seats: Seats) -> bool {
        self.parted.seats == seats
    }

    /// From where a tile that was at `from` goes to be the one in place `n`; none if it stays. (The one in the hand is where the
    /// pointer has it, unless it is in another pill now.)
    pub(super) fn leaves(&self, tile: &Surface, from: Home, n: usize, carried: bool) -> Result<Option<Home>> {
        let to = self.home(n);
        if from == to || carried && from.0 == to.0 {
            return Ok(None);
        }
        let there = tile.visual().Offset()?;
        Ok(Some(if carried { (from.0, (there.X, there.Y)) } else { from }))
    }

    /// The room the three take besides their tiles, and how many of them are seen.
    pub(super) fn apps_room(&self) -> (f32, usize) {
        let seen = Section::ALL.into_iter().zip(self.sections_wide()).filter(|(_, wide)| *wide > 0.0);
        seen.fold((0.0, 0), |(room, many), (section, _)| (room + self.px(self.lead(section)) + self.px(PAD), many + 1))
    }

    /// The apps in `now` are to be shown, with those seats: the pills they need are there. (Before their tiles go to them.)
    pub(super) fn seat_apps(&mut self, seats: Seats, now: &[(String, Marks)]) -> Result<()> {
        if self.sits(seats) {
            return Ok(());
        }
        // The marks of an app that goes to another pill stay in this one, and go: it has others there. (`reseat` takes them along
        // with their app if the apps are the same; if not they are by their places.)
        let to: Option<Vec<usize>> = self.shown.iter().map(|(app, _)| now.iter().position(|n| n.0 == *app)).collect();
        let to = to.filter(|to| to.len() == now.len());
        for n in 0..self.marks.len() {
            let next = to.as_ref().and_then(|to| to.get(n)).copied().unwrap_or(n);
            if self.section_of(n) != seats.seat(next).0 {
                let gone = std::mem::take(&mut self.marks[n]);
                self.unmark(gone)?;
            }
        }
        let was = self.hot.map(|hot| self.lit_in(hot));
        let before = std::mem::replace(&mut self.parted.seats, seats);
        if was != self.hot.map(|hot| self.lit_in(hot)) {
            // (Out, in the pill where it is.)
            self.parted.seats = before;
            self.shine(None)?;
            self.parted.seats = seats;
        }
        if self.parted.wings.is_some() || seats == Seats::default() {
            return Ok(());
        }
        let row = self.shapes();
        let wing = |place: usize| -> Result<Wing> {
            let (from, long) = self.run(row[place]);
            let at = self.with_run(row[place], (if place == RIGHT { from + long } else { from }, 0.0));
            let glass = if self.base.is_some() { self.apps.another_bare(&self.screen, at)? } else { self.apps.another_new(&self.screen, at, TINT)? };
            if let Some(slide) = &self.slide {
                glass.ride(slide)?;
            }
            glass.fade(0.0)?;
            let light = self.light.twin()?;
            light.visual().SetOpacity(0.0)?;
            glass.hold(light.visual())?;
            Ok(Wing { glass, light })
        };
        self.parted.wings = Some([wing(LEFT)?, wing(RIGHT)?]);
        Ok(())
    }

    /// A section that has its first app now is seen, and one that has lost its last isn't.
    pub(super) fn lay_sections(&self) -> Result<()> {
        let mut out = self.parted.out.get();
        for (section, wide) in Section::ALL.into_iter().zip(self.sections_wide()) {
            let was = &mut out[section as usize];
            if self.flat() || *was == (wide == 0.0) {
                continue;
            }
            *was = wide == 0.0;
            let glass = self.glass_in(section);
            glass.fade(if *was { 0.0 } else { 1.0 })?;
            if self.base.is_none() {
                glass.look(&self.screen, self.look)?;
            }
        }
        self.parted.out.set(out);
        Ok(())
    }

    /// The app at that point of the row, `along` it; or Start's tile. (The end of the pill is the tile's too; with no tile, the
    /// first app's.)
    pub(super) fn app_at(&self, row: &Row, along: f32, within: impl Fn(Shape) -> bool) -> Option<Hit> {
        let section = Section::ALL.into_iter().find(|section| within(row[pill_of(*section)]))?;
        let i = ((along - self.run(row[pill_of(section)]).0 - self.px(self.lead(section))) / self.step()).floor();
        if section == Section::Centre && i < 0.0 && !self.start_in_pill() {
            return Some(Hit::Start);
        }
        self.those_in(section).nth(i as usize).map(Hit::App)
    }

    /// That point is on the pill of any of them, or as near as `near`.
    pub(super) fn by_apps(&self, x: f32, y: f32, near: f32) -> bool {
        let row = self.shapes();
        Section::ALL.into_iter().map(|section| row[pill_of(section)]).filter(|s| self.run(*s).1 > 0.0).any(|s| x >= s.x - near && x < s.x + s.w + near && y >= s.y - near && y < s.y + s.h + near)
    }
}

#[cfg(test)]
mod tests {
    use super::super::fit::tests::Trial;
    use super::super::seen::Seen;
    use super::*;
    use lumbak_core::settings::{Look, Settings, StartMenu};
    use lumbak_platform::wins::Win;

    fn trial(look: Look, position: Edge) -> Result<Trial> {
        Trial::with(Settings { look, position, ..Settings::default() })
    }

    /// The bar shows these apps, a letter each, all pins with a window: with a capital at the left, with a figure at the right.
    fn show(trial: &mut Trial, apps: &str) -> Result<()> {
        // (To the pins a capital is the same letter.)
        let key = |c: char| if c.is_ascii_uppercase() { format!("at the left {c}") } else { c.to_string() };
        let keys = |of: fn(&char) -> bool| apps.chars().filter(of).map(key).collect::<Vec<_>>();
        let pins = State { pins: keys(|_| true), pins_left: keys(char::is_ascii_uppercase), pins_right: keys(char::is_ascii_digit), ..State::default() };
        let button = |app: &String| {
            let hwnd = app.as_bytes()[app.len() - 1] as isize;
            Button { app: app.clone(), windows: vec![Win { hwnd, title: String::new(), app: app.clone(), minimized: false }], recent: hwnd }
        };
        let mut list: Vec<Button> = pins.pins.iter().map(button).collect();
        split(&mut list, Some((&pins, Section::Centre)));
        trial.bar.show(&trial.painter, &mut trial.icons, &list, 0)
    }


    /// Nothing is over anything else; every app is under the pointer where its tile is, and in the glass that is there, with
    /// its marks.
    fn holds(bar: &Trial, what: &str) -> Result<()> {
        bar.agrees();
        let bar = &bar.bar;
        // (A widget with nothing to tell is past the edge.)
        let mut row: Vec<(f32, f32)> = bar.shapes().into_iter().filter(|s| bar.screen.lay(*s).y < bar.screen.deep()).map(|s| bar.run(s)).filter(|s| s.1 > 0.0).collect();
        row.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(row.windows(2).all(|two| two[0].0 + two[0].1 <= two[1].0), "{what}: {row:?}");
        for (n, tile) in bar.tiles.iter().enumerate() {
            let glass = bar.light_in(bar.section_of(n)).visual().Parent()?;
            assert!(tile.visual().Parent()? == glass && bar.marks[n].iter().all(|mark| mark.visual().Parent() == Ok(glass.clone())), "{what}: {n}");
        }
        Ok(())
    }

    #[test]
    fn each_section_has_its_place_whatever_is_in_the_others() -> Result<()> {
        for (look, edge) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let mut t = trial(look, edge)?;
            let long = t.bar.screen.long();
            // (With all that the load can tell, the middle would be pushed off it.)
            t.bar.busy(&t.painter, &Default::default(), &[])?;
            for apps in ["ab", "Aab", "AB1a", "12a", "AB12", "a", "A", ""] {
                let what = format!("{look:?} {edge:?} {apps}");
                show(&mut t, apps)?;
                holds(&t, &what)?;
                let [left, centre, right] = t.bar.runs();
                let many = |of: fn(&char) -> bool| apps.chars().filter(of).count() as f32;
                assert_eq!([left.1 > 0.0, right.1 > 0.0], [many(char::is_ascii_uppercase) > 0.0, many(char::is_ascii_digit) > 0.0], "{what}");
                // (Start's tile isn't there, so an empty middle is nothing.)
                let own = many(char::is_ascii_lowercase);
                assert_eq!(centre.1, if own == 0.0 && !apps.is_empty() { 0.0 } else { 2.0 * PAD + t.bar.step() * own }, "{what}");
                if look == Look::Islands {
                    assert_eq!((left.0, right.0 + right.1), (8.0, long - 8.0), "{what}");
                }
                if look == Look::Base && !t.bar.stands() {
                    assert!((centre.0 + centre.1 / 2.0 - long / 2.0).abs() <= 1.0, "{what}: {centre:?}");
                }
            }
        }
        Ok(())
    }

    /// The apps count from the left as they are seen, whatever order the pins are in.
    #[test]
    fn they_count_from_the_left() -> Result<()> {
        let mut t = trial(Look::Islands, Edge::Bottom)?;
        show(&mut t, "a1Bb2A")?;
        assert_eq!(t.bar.shown.iter().filter_map(|s| s.0.chars().last()).collect::<String>(), "BAab12");
        let middles: Vec<f32> = (0..6).map(|n| t.bar.middle(Hit::App(n))).collect();
        assert!(middles.is_sorted(), "{middles:?}");
        Ok(())
    }

    /// From one to another, all of an app goes, whether that changes the order of them all (`a` to the right) or not.
    #[test]
    fn an_app_goes_to_another_section_with_its_marks() -> Result<()> {
        for look in [Look::Islands, Look::Base] {
            let mut t = trial(look, Edge::Bottom)?;
            show(&mut t, "abc")?;
            // (The same three all along, by hand: what is told is which are at the sides.)
            for (left, right) in [("a", ""), ("", ""), ("", "a"), ("b", "ac"), ("abc", ""), ("", "cba"), ("", "")] {
                let keys = |list: &str| list.chars().map(String::from).collect::<Vec<_>>();
                let pins = State { pins: keys("abc"), pins_left: keys(left), pins_right: keys(right), ..State::default() };
                let mut list: Vec<Button> = pins.pins.iter().map(|app| Button { app: app.clone(), windows: Vec::new(), recent: 0 }).collect();
                split(&mut list, Some((&pins, Section::Centre)));
                t.bar.show(&t.painter, &mut t.icons, &list, 0)?;
                holds(&t, &format!("{left}|{right}"))?;
                assert_eq!([left, right].map(str::len), [Section::Left, Section::Right].map(|section| t.bar.those_in(section).len()));
            }
        }
        Ok(())
    }

    #[test]
    fn with_more_apps_than_room_they_come_closer_and_then_scroll() -> Result<()> {
        for (look, edge) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Bottom), (Look::Islands, Edge::Left)] {
            let mut t = trial(look, edge)?;
            let all = "ABCDEFGHIJKLMNabcdefghijklmnopqrstuvwxyz0123456789";
            for (left, centre, right) in [(3, 6, 3), (10, 3, 4), (2, 3, 10), (12, 12, 8), (14, 26, 10)] {
                let apps = format!("{}{}{}", &all[..left], &all[14..14 + centre], &all[40..40 + right]);
                show(&mut t, &apps)?;
                holds(&t, &apps)?;
                if t.bar.laid().1 == 0.0 {
                    assert!(t.bar.shapes().into_iter().filter(|s| t.bar.run(*s).1 > 0.0).all(|s| t.seen(s)), "{look:?} {apps}");
                } else {
                    assert_eq!(t.bar.step(), 32.0, "{look:?} {apps}: nothing is left to give");
                }
            }
            assert!(t.bar.laid().1 > 0.0);
            // One at the right end is brought into sight, and there it is dragged among its own.
            t.bar.bring(49);
            t.bar.lay()?;
            holds(&t, "at the end")?;
            assert!((0.0..t.bar.screen.long()).contains(&t.bar.middle(Hit::App(49))));
        }
        Ok(())
    }

    /// With no apps in the middle nor Start's tile there is no pill there, and it takes no room; and it comes back.
    #[test]
    fn an_empty_middle_is_not_seen() -> Result<()> {
        for look in [Look::Islands, Look::Base] {
            let mut t = Trial::with(Settings { look, start_menu: StartMenu::Pill, ..Settings::default() })?;
            show(&mut t, "AB1")?;
            holds(&t, "none")?;
            assert_eq!((t.bar.runs()[1].1, t.bar.has(Part::Apps), t.bar.parted.out.get()), (0.0, false, [false, true, false]));
            show(&mut t, "Ab1")?;
            holds(&t, "one")?;
            assert_eq!((t.bar.has(Part::Apps), t.bar.parted.out.get()), (true, [false; 3]));
        }
        Ok(())
    }

    /// The compositor's own picture, also for somebody to look at (`LUMBAK_SHOTS`): each section has its glass, with the desktop
    /// between them, or is on the one bar; with the pointer on an app of the left one.
    #[test]
    fn each_section_is_drawn_where_it_is() -> Result<()> {
        for (look, position) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Bottom), (Look::Islands, Edge::Left), (Look::Base, Edge::Top)] {
            let mut t = Seen::with(Settings { look, position, ..Settings::default() }, 1.0)?;
            let pins = State { pins: (0..5).map(Seen::app).collect(), pins_left: (0..2).map(Seen::app).collect(), pins_right: vec![Seen::app(4)], ..State::default() };
            split(&mut pins.pins.iter().map(|app| Button { app: app.clone(), windows: Vec::new(), recent: 0 }).collect::<Vec<_>>(), Some((&pins, Section::Centre)));
            t.show(3)?;
            t.bar.point(Some(t.bar.tile(1)))?;
            let shot = t.seen(&format!("sections-{look:?}-{position:?}"))?;
            for n in 0..5 {
                let (x, y) = t.bar.tile(n);
                let [b, g, r, _] = shot.at(x as i32, y as i32);
                assert!(b.max(g).max(r) - b.min(g).min(r) > 60, "{look:?} {position:?}: the icon of {n} is there");
            }
        }
        Ok(())
    }

    /// An app at a side is dragged among those of its section, and no further.
    #[test]
    fn a_drag_goes_among_its_own() -> Result<()> {
        let mut t = trial(Look::Islands, Edge::Bottom)?;
        show(&mut t, "Aab123")?;
        let (from, y) = t.bar.tile(3);
        let last = t.bar.middle(Hit::App(5));
        t.bar.grasp(from, y);
        for (x, to) in [(from + 60.0, Some((3, 4))), (last + 300.0, Some((3, 5)))] {
            assert_eq!(t.bar.haul(&t.painter, x)?, to);
        }
        let (left, long) = t.bar.run(t.bar.shapes()[RIGHT]);
        let held = left + t.bar.tiles[3].visual().Offset()?.X;
        assert!(held + SLOT <= left + long, "it is in its pill");
        Ok(())
    }

    /// Only a loose bar has the three marked, and only with an app in the hand; there it goes to the one it is nearest to.
    #[test]
    fn a_loose_bar_marks_where_an_app_can_go() -> Result<()> {
        for (look, edge) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Bottom), (Look::Islands, Edge::Left)] {
            let mut t = trial(look, edge)?;
            show(&mut t, "abc")?;
            let (x, y) = t.bar.tile(1);
            let carry = |t: &mut Trial, x: f32, y: f32| -> Result<Option<(String, Section)>> {
                let along = t.bar.along_at(x, y);
                t.bar.grasp(x, y);
                t.bar.haul(&t.painter, along - 40.0)?;
                t.bar.zones(&t.painter)?;
                Ok(t.bar.crosses(0.0))
            };
            assert!(carry(&mut t, x, y)?.is_none() && t.bar.parted.zones.is_none(), "{look:?} {edge:?}");
            t.bar.let_go()?;
            t.bar.arrange(&t.painter)?;
            assert!(t.bar.parted.zones.is_none());
            // (With all that the load can tell there is no room for them on Base.)
            t.bar.busy(&t.painter, &Default::default(), &[])?;
            let (x, y) = t.bar.tile(1);
            assert_eq!(carry(&mut t, x, y)?.map(|to| to.1), Some(Section::Left), "{look:?} {edge:?}");
            let zones = t.bar.parted.zones.as_ref().expect("marked");
            assert!(zones.iter().all(|zone| t.seen(zone.at())), "{look:?} {edge:?}");
            t.bar.let_go()?;
            t.bar.zones(&t.painter)?;
            assert!(t.bar.parted.zones.is_none());
            // Its pill is taken by what is not an app: the grip.
            let grip = t.bar.grip_of_apps();
            t.bar.grasp(grip.0, grip.1);
            t.bar.haul(&t.painter, t.bar.along_at(grip.0, grip.1) + 60.0)?;
            assert_eq!(t.bar.held_part(), Some(Part::Apps), "{look:?} {edge:?}");
        }
        Ok(())
    }

    /// The light under the pointer is the one of the pill that it is on.
    #[test]
    fn what_the_pointer_is_on_is_lit_in_its_own_pill() -> Result<()> {
        let mut t = trial(Look::Islands, Edge::Bottom)?;
        show(&mut t, "Aa1")?;
        for n in [0, 2, 1] {
            t.bar.point(Some(t.bar.tile(n)))?;
            assert_eq!((t.bar.hot, t.bar.light_in(t.bar.section_of(n)).visual().Offset()?.X), (Some(n + 1), t.bar.tile_at(n) + 2.0));
        }
        // (That app goes to another: nothing is lit until the pointer says.)
        show(&mut t, "AB1")?;
        assert_eq!(t.bar.hot, None);
        Ok(())
    }
}
