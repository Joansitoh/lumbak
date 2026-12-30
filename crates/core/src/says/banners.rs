//! Which apps' Windows banners are turned off while the pill tells of the notifications, and what is given
//! back after. Only decides: `lumbak_platform::banners` reads and writes Windows' switches.
//!
//! **Whose is a switch?** One we turned off is written down as ours. Every other one that is off is the
//! user's. One of ours found on was turned on by hand: from then on it is the user's too. The user's are
//! written down as well, and left alone whatever they say later, until the option goes off.
//!
//! What can't be told: one of ours that the user turned on and off again between two looks. It is given back
//! as it was before us, on.

use crate::store::{self, Value};
use std::io::{self, ErrorKind};
use std::path::Path;

const FILE: &str = "banners.toml";

/// Whether the settings of the app with that id are one key, right under Windows' own, and nothing else: the id is data, which came with a
/// notification. (A key's name has 255 letters at most, and no backslash: that would be a key inside another, as a program's path is.)
pub fn one_key(id: &str) -> bool {
    !id.trim().is_empty() && id.encode_utf16().count() <= 255 && !id.chars().any(|c| c == '\\' || c.is_control())
}

/// An app's "Show notification banners", as Windows keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    /// Never touched: Windows shows them.
    Unset,
    On,
    Off,
}

/// An app Windows has notification settings for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub switch: Switch,
    /// Its notifications reach the notification center, so the pill hears of them. The banner of one that
    /// doesn't is the only thing the user sees of it.
    pub told: bool,
}

/// What is written down, on disk before any switch is touched.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    /// The process that turns them off. 0: they were given back.
    pub owner: u32,
    /// Turned off by us, and what each switch said before (never `Off`).
    pub ours: Vec<(String, Switch)>,
    /// The user's: left alone.
    pub theirs: Vec<String>,
}

/// In this order, so that dying in between never loses a switch of ours: `back` is put as it was, `record` is
/// written down, `off` is turned off.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub back: Vec<(String, Switch)>,
    pub record: Record,
    pub off: Vec<String>,
}

impl Record {
    fn was(&self, id: &str) -> Option<Switch> {
        self.ours.iter().find(|(a, _)| a == id).map(|(_, was)| *was)
    }

    /// The option is on: what to do, given all the `apps` Windows has settings for. One that is written down and
    /// isn't among them was uninstalled: it is forgotten.
    pub fn take(&self, owner: u32, apps: &[App]) -> Plan {
        let mut plan = Plan { record: Record { owner, ..Record::default() }, ..Plan::default() };
        for App { id, switch, told } in apps {
            match (self.was(id), switch) {
                (Some(was), Switch::Off) if *told => plan.record.ours.push((id.clone(), was)),
                (Some(was), Switch::Off) => plan.back.push((id.clone(), was)),
                (Some(_), _) | (None, Switch::Off) => plan.record.theirs.push(id.clone()),
                (None, _) if self.theirs.contains(id) => plan.record.theirs.push(id.clone()),
                (None, was) if *told => {
                    plan.record.ours.push((id.clone(), *was));
                    plan.off.push(id.clone());
                }
                (None, _) => {}
            }
        }
        plan
    }

    /// We stop, or the option goes off (`forget`: then what was the user's isn't kept either). `now` says a
    /// switch as it is, None for an app that is gone.
    pub fn give_back(&self, forget: bool, now: impl Fn(&str) -> Option<Switch>) -> Plan {
        let mut plan = Plan::default();
        plan.record.theirs.clone_from(&self.theirs);
        for (id, was) in &self.ours {
            match now(id) {
                Some(Switch::Off) => plan.back.push((id.clone(), *was)),
                Some(_) => plan.record.theirs.push(id.clone()),
                None => {}
            }
        }
        if forget {
            plan.record.theirs.clear();
        }
        plan
    }

    /// None: nothing is written down. `Err`: something is, and it can't be read.
    pub fn load(dir: &Path) -> io::Result<Option<Record>> {
        if !dir.join(FILE).try_exists()? {
            return Ok(None);
        }
        let t = store::load(dir, FILE);
        let list = |key| t.list(key).map(<[String]>::to_vec).ok_or(ErrorKind::InvalidData);
        let owner = t.int("owner").and_then(|n| n.try_into().ok()).ok_or(ErrorKind::InvalidData)?;
        let as_was = |was| move |id| (id, was);
        let ours = list("off_were_unset")?.into_iter().map(as_was(Switch::Unset)).chain(list("off_were_on")?.into_iter().map(as_was(Switch::On)));
        Ok(Some(Record { owner, ours: ours.collect(), theirs: list("left_to_the_user")? }))
    }

    /// On the disk for real when it returns. With nothing to remember there is no file.
    pub fn save(&self, dir: &Path) -> io::Result<()> {
        if *self == Record::default() {
            return std::fs::remove_file(dir.join(FILE)).or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) });
        }
        let were = |was| Value::List(self.ours.iter().filter(|(_, w)| *w == was).map(|(id, _)| id.clone()).collect());
        store::save(
            dir,
            FILE,
            &[
                ("owner", Value::Int(self.owner.into())),
                ("off_were_unset", were(Switch::Unset)),
                ("off_were_on", were(Switch::On)),
                ("left_to_the_user", Value::List(self.theirs.clone())),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Switch::{Off, On, Unset};

    #[test]
    fn only_the_id_of_an_app_is_one_key() {
        assert!(["Acme.Chat_abc123xyz!App", "MSEdge", "com.acme.mail", "Acme mail/2"].into_iter().all(one_key));
        assert!(["", "  ", r"C:\Acme\a.exe", r"..\Run", r"\a", "a\0b", "a\nb"].into_iter().all(|id| !one_key(id)));
        assert_eq!([255, 256].map(|n| one_key(&"é".repeat(n))), [true, false]);
    }

    fn app(id: &str, switch: Switch) -> App {
        App { id: id.into(), switch, told: true }
    }

    fn ours(all: &[(&str, Switch)]) -> Vec<(String, Switch)> {
        all.iter().map(|(id, was)| (id.to_string(), *was)).collect()
    }

    fn record(owner: u32, off: &[(&str, Switch)], theirs: &[&str]) -> Record {
        Record { owner, ours: ours(off), theirs: theirs.iter().map(|t| t.to_string()).collect() }
    }

    #[test]
    fn the_first_run_turns_off_what_shows() {
        let plan = Record::default().take(7, &[app("a", Unset), app("b", On)]);
        assert_eq!(plan, Plan { back: vec![], record: record(7, &[("a", Unset), ("b", On)], &[]), off: vec!["a".into(), "b".into()] });
    }

    #[test]
    fn a_second_look_changes_nothing() {
        let r = record(7, &[("a", Unset)], &["b"]);
        assert_eq!(r.take(7, &[app("a", Off), app("b", Off)]), Plan { record: r, ..Plan::default() });
    }

    #[test]
    fn one_the_user_had_off_is_theirs() {
        let plan = Record::default().take(7, &[app("a", Off)]);
        assert_eq!(plan, Plan { record: record(7, &[], &["a"]), ..Plan::default() });
        assert_eq!(plan.record.give_back(false, |_| Some(Off)).back, []);
    }

    #[test]
    fn one_the_user_had_off_and_turns_on_stays_on() {
        let r = record(7, &[], &["a"]);
        assert_eq!(r.take(7, &[app("a", On)]), Plan { record: r, ..Plan::default() });
    }

    #[test]
    fn one_of_ours_turned_on_by_hand_is_theirs_from_then_on() {
        let plan = record(7, &[("a", Unset)], &[]).take(7, &[app("a", On)]);
        assert_eq!(plan, Plan { record: record(7, &[], &["a"]), ..Plan::default() });
    }

    #[test]
    fn one_turned_on_by_hand_is_not_touched_when_we_stop() {
        let plan = record(7, &[("a", Unset)], &[]).give_back(false, |_| Some(On));
        assert_eq!(plan, Plan { record: record(0, &[], &["a"]), ..Plan::default() });
    }

    #[test]
    fn an_app_the_pill_does_not_hear_keeps_its_banner() {
        let mute = |switch| [App { told: false, ..app("a", switch) }];
        assert_eq!(Record::default().take(7, &mute(Unset)), Plan { record: record(7, &[], &[]), ..Plan::default() });
        // It was ours when the user took it out of the notification center.
        let plan = record(7, &[("a", On)], &[]).take(7, &mute(Off));
        assert_eq!(plan, Plan { back: ours(&[("a", On)]), record: record(7, &[], &[]), off: vec![] });
    }

    #[test]
    fn the_option_off_gives_all_back_and_forgets() {
        let plan = record(7, &[("a", Unset), ("b", On)], &["c"]).give_back(true, |_| Some(Off));
        assert_eq!(plan, Plan { back: ours(&[("a", Unset), ("b", On)]), ..Plan::default() });
    }

    #[test]
    fn stopping_remembers_what_is_the_users() {
        let plan = record(7, &[("a", Unset)], &["c"]).give_back(false, |_| Some(Off));
        assert_eq!(plan, Plan { back: ours(&[("a", Unset)]), record: record(0, &[], &["c"]), off: vec![] });
    }

    #[test]
    fn started_again_after_a_crash_they_are_still_ours() {
        let r = record(7, &[("a", On)], &[]);
        assert_eq!(r.take(8, &[app("a", Off)]), Plan { record: Record { owner: 8, ..r }, ..Plan::default() });
    }

    #[test]
    fn an_app_uninstalled_meanwhile_is_forgotten() {
        let r = record(7, &[("a", Unset)], &["b"]);
        assert_eq!(r.take(7, &[]), Plan { record: record(7, &[], &[]), ..Plan::default() });
        assert_eq!(r.give_back(true, |_| None), Plan::default());
    }

    #[test]
    fn what_is_written_down_is_read_back() {
        let dir = store::default_dir().join("banners");
        _ = std::fs::remove_dir_all(&dir);
        assert_eq!(Record::load(&dir).unwrap(), None);
        let r = record(7, &[(r"{1}\b c\d.exe", Unset), ("b", On)], &["c!App"]);
        r.save(&dir).unwrap();
        assert_eq!(Record::load(&dir).unwrap(), Some(r));
        Record::default().save(&dir).unwrap();
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    }

    #[test]
    fn a_damaged_file_is_not_an_empty_one() {
        let dir = store::default_dir().join("banners-damaged");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(FILE), "owner = 7\noff_were_unset = [\"a").unwrap();
        assert!(Record::load(&dir).is_err());
    }
}
