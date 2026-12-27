//! The windows the switcher offers and the one chosen among them: which the options leave in, what the search
//! finds, one app's by themselves. The keys that ask and the panel's layout are `crate::switch`.
use crate::search::fold;
use crate::settings::Settings;
use crate::switch::{Ask, step};

/// Whether the options leave a window in: `monitor` is the one it is on, and `pointer` the pointer's.
pub fn takes(chosen: &Settings, minimized: bool, monitor: isize, pointer: isize) -> bool {
    (chosen.alt_tab_minimized || !minimized) && (!chosen.alt_tab_here || monitor == pointer)
}

/// A window to choose.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub window: isize,
    pub app: String,
    pub title: String,
    /// What people call its app. Empty until somebody needs it ([`List::name`]): it may have to be asked for.
    pub name: String,
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// The windows there are, those of them that show, and the one chosen.
#[derive(Debug, Default)]
pub struct List {
    /// All, the last used first.
    all: Vec<Card>,
    /// The one of them that was in front when it opened.
    here: Option<isize>,
    /// One for each app: its last used.
    apps: bool,
    /// Only this app's, each window.
    only: Option<String>,
    typed: String,
    /// Those that show, by their place in `all`; and the one chosen, by its place among these.
    shown: Vec<usize>,
    at: usize,
}

impl List {
    /// As `ask` opens it. `front`: the window in front and its app, whether the options left it in `all` (the first
    /// then) or not.
    pub fn open(ask: Ask, all: Vec<Card>, front: Option<(isize, &str)>, apps: bool) -> List {
        let here = front.map(|f| f.0).filter(|f| all.first().is_some_and(|c| c.window == *f));
        let only = matches!(ask, Ask::Same | Ask::SameBack).then(|| front.map(|f| f.1).or(all.first().map(|c| &c.app[..])).map(str::to_string)).flatten();
        // (With none of that app's there is nothing to open: not the others instead.)
        let none = only.as_ref().is_some_and(|app| !all.iter().any(|c| same(&c.app, app)));
        let mut list = List { all: if none { Vec::new() } else { all }, here, apps, only, ..List::default() };
        list.filter(None);
        list.at = match ask {
            Ask::Back | Ask::SameBack => list.shown.len().saturating_sub(1),
            // The one before. (With the desktop in front the first one is already another window.)
            _ => list.past_front(),
        };
        list
    }

    /// The place of the first that isn't the window in front already.
    fn past_front(&self) -> usize {
        let front = self.here.is_some() && self.shown.first().map(|&n| self.all[n].window) == self.here;
        (front && self.shown.len() > 1) as usize
    }

    /// Which show now. `was` stays the one chosen while it does.
    fn filter(&mut self, was: Option<isize>) {
        let typed = fold(&self.typed);
        let words: Vec<&str> = typed.split_whitespace().collect();
        self.shown.clear();
        for (n, card) in self.all.iter().enumerate() {
            let there = match &self.only {
                Some(app) => same(app, &card.app),
                None => !self.apps || !self.shown.iter().any(|&k| same(&self.all[k].app, &card.app)),
            };
            if there && (words.is_empty() || { let said = fold(&format!("{} {}", card.title, card.name)); words.iter().all(|w| said.contains(w)) }) {
                self.shown.push(n);
            }
        }
        // (The last window of the one app closed: the rest are back.)
        if self.shown.is_empty() && self.typed.is_empty() && self.only.take().is_some() {
            return self.filter(was);
        }
        self.at = self.shown.iter().position(|&n| Some(self.all[n].window) == was).unwrap_or(self.at.min(self.shown.len().saturating_sub(1)));
    }

    /// No window at all, whatever is typed.
    pub fn is_over(&self) -> bool {
        self.all.is_empty()
    }

    /// Those that show.
    pub fn cards(&self) -> impl ExactSizeIterator<Item = &Card> {
        self.shown.iter().map(|&n| &self.all[n])
    }

    pub fn at(&self) -> usize {
        self.at
    }

    pub fn chosen(&self) -> Option<&Card> {
        self.shown.get(self.at).map(|&n| &self.all[n])
    }

    /// What is written of it: its title or, where it stands for others of its app, the app and how many.
    pub fn title(&self, card: &Card) -> String {
        let many = if self.apps && self.only.is_none() { self.all.iter().filter(|c| same(&c.app, &card.app)).count() } else { 1 };
        if many > 1 { format!("{} ({many})", card.name) } else { card.title.clone() }
    }

    /// Give each app its name, if it has none yet.
    pub fn name(&mut self, say: impl Fn(&Card) -> String) {
        self.all.iter_mut().filter(|c| c.name.is_empty()).for_each(|c| c.name = say(c));
    }

    pub fn typed(&self) -> &str {
        &self.typed
    }

    pub fn choose(&mut self, n: usize) {
        self.at = n.min(self.shown.len().saturating_sub(1));
    }

    pub fn step(&mut self, by: i32) {
        self.at = step(self.at, by, self.shown.len());
    }

    /// Only the windows of the chosen one's app, and on to the next.
    pub fn same(&mut self, by: i32) {
        if self.only.is_none() {
            let Some(card) = self.chosen().cloned() else { return };
            self.only = Some(card.app);
            self.filter(Some(card.window));
        }
        self.step(by);
    }

    /// A letter more, or the last one off: on to the first it finds that isn't in front already.
    pub fn write(&mut self, letter: Option<char>) {
        match letter {
            Some(c) => self.typed.extend(c.to_lowercase()),
            None => _ = self.typed.pop(),
        }
        self.filter(None);
        self.at = self.past_front();
    }

    /// Only those that are still `there`. False if none has gone.
    pub fn keep(&mut self, there: impl Fn(isize) -> bool) -> bool {
        if self.all.iter().all(|c| there(c.window)) {
            return false;
        }
        let was = self.chosen().map(|c| c.window);
        self.all.retain(|c| there(c.window));
        self.filter(was);
        true
    }

    /// Only the first `n` fit. (What is typed may still find the others.)
    pub fn cut(&mut self, n: usize) {
        self.shown.truncate(n);
        self.choose(self.at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cards(all: &[(isize, &str, &str)]) -> Vec<Card> {
        all.iter().map(|&(window, app, title)| Card { window, app: app.into(), title: title.into(), name: app.into() }).collect()
    }

    /// Two apps with windows between each other's, `web` 1 in front.
    fn open(ask: Ask, apps: bool) -> List {
        List::open(ask, cards(&[(1, "Web", "Lisbon"), (2, "Notes", "Shopping list"), (3, "web", "Música"), (4, "Notes", "Lisbon trip")]), Some((1, "Web")), apps)
    }

    fn shown(list: &List) -> Vec<isize> {
        list.cards().map(|c| c.window).collect()
    }

    fn chosen(list: &List) -> Option<isize> {
        list.chosen().map(|c| c.window)
    }

    #[test]
    fn the_options_say_which_windows() {
        let all = Settings::default();
        assert!(takes(&all, true, 1, 2), "all of them, unless told");
        let seen = Settings { alt_tab_minimized: false, ..Settings::default() };
        assert!(!takes(&seen, true, 1, 1) && takes(&seen, false, 1, 2));
        let here = Settings { alt_tab_here: true, ..Settings::default() };
        assert!(takes(&here, true, 1, 1) && !takes(&here, false, 1, 2));
    }

    #[test]
    fn it_opens_on_the_one_before() {
        assert_eq!((chosen(&open(Ask::Next, false)), chosen(&open(Ask::Back, false))), (Some(2), Some(4)));
        let desktop = List::open(Ask::Next, cards(&[(1, "Web", ""), (2, "Notes", "")]), None, false);
        assert_eq!(chosen(&desktop), Some(1), "the desktop in front: the first is another already");
        let alone = List::open(Ask::Next, cards(&[(1, "Web", "")]), Some((1, "Web")), false);
        assert_eq!(chosen(&alone), Some(1));
    }

    #[test]
    fn one_for_each_app_is_its_last_used() {
        let list = open(Ask::Next, true);
        assert_eq!((shown(&list), chosen(&list)), (vec![1, 2], Some(2)));
        assert_eq!(list.cards().map(|c| list.title(c)).collect::<Vec<_>>(), ["Web (2)", "Notes (2)"]);
    }

    #[test]
    fn the_key_over_tab_goes_through_one_app() {
        let list = open(Ask::Same, false);
        assert_eq!((shown(&list), chosen(&list)), (vec![1, 3], Some(3)));
        // Also with one for each app, and there they have their own titles.
        let mut list = open(Ask::Next, true);
        list.same(1);
        assert_eq!((shown(&list), chosen(&list)), (vec![2, 4], Some(4)));
        assert_eq!(list.title(list.chosen().unwrap()), "Lisbon trip");
        list.same(1);
        assert_eq!(chosen(&list), Some(2), "round the end");
    }

    #[test]
    fn the_app_in_front_counts_though_its_window_is_left_out() {
        let others = || cards(&[(2, "Notes", ""), (3, "Web", "")]);
        assert_eq!(shown(&List::open(Ask::Same, others(), Some((1, "Web")), false)), [3]);
        assert!(List::open(Ask::Same, others(), Some((1, "Paint")), false).is_over(), "and with none of its own, nothing");
    }

    #[test]
    fn typing_finds_by_title_or_app() {
        let mut list = open(Ask::Next, false);
        let write = |list: &mut List, text: &str| text.chars().for_each(|c| list.write(Some(c)));
        write(&mut list, "LIS");
        assert_eq!((shown(&list), chosen(&list)), (vec![1, 2, 4], Some(2)), "past the one in front; \"list\" too");
        write(&mut list, "b no");
        assert_eq!((shown(&list), list.typed()), (vec![4], "lisb no"), "each word, in the title or the app");
        write(&mut list, "x");
        assert_eq!((shown(&list), chosen(&list), list.is_over()), (vec![], None, false));
        (0..8).for_each(|_| list.write(None));
        assert_eq!((shown(&list), chosen(&list)), (vec![1, 2, 3, 4], Some(2)));
        write(&mut list, "musica");
        assert_eq!(shown(&list), [3], "accents or not");
    }

    #[test]
    fn a_window_that_closes_leaves_the_choice_alone() {
        let mut list = open(Ask::Back, false);
        assert!(!list.keep(|_| true));
        assert!(list.keep(|w| w != 2));
        assert_eq!((shown(&list), chosen(&list)), (vec![1, 3, 4], Some(4)));
        list.keep(|w| w != 4);
        assert_eq!(chosen(&list), Some(3), "the chosen one closed: the last there is");
        let mut one = open(Ask::Same, false);
        one.keep(|w| w == 2);
        assert_eq!(shown(&one), [2], "none of that app left: the rest");
        one.keep(|_| false);
        assert!(one.is_over());
    }

    #[test]
    fn what_does_not_fit_can_still_be_found() {
        let mut list = open(Ask::Back, false);
        list.cut(2);
        assert_eq!((shown(&list), chosen(&list)), (vec![1, 2], Some(2)));
        "trip".chars().for_each(|c| list.write(Some(c)));
        assert_eq!(shown(&list), [4]);
    }
}
