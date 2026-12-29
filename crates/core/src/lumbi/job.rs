//! What a job has been, for the person to see: what they asked, the plan if there was one, each step with how it went, and how
//! it ended. **Only in memory**, a few of them, and gone with the program. And when a model goes round in circles.
use super::{Phase, Tool};
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign { Waits, Goes, Asks, Done, Failed }

/// (With no `Debug`, as the job: they have the person's own words.)
#[derive(Clone, PartialEq)]
pub struct Line {
    pub words: String,
    pub sign: Sign,
    /// Why it couldn't be done.
    pub why: String,
}

/// The most steps kept of one, and jobs.
const LINES: usize = 90;
pub const JOBS: usize = 8;

#[derive(Clone, Default)]
pub struct Job {
    /// One after another: no two have the same.
    pub id: usize,
    pub order: String,
    pub plan: Vec<Line>,
    pub steps: Vec<Line>,
    pub end: Option<Phase>,
    /// When it ended, as it is told; and what was answered then.
    pub when: String,
    pub answer: String,
    /// Somebody thinks of its steps: an order that is done at once has none to tell.
    pub led: bool,
    /// It has said which part of the plan a step was of.
    parted: bool,
}

impl Job {
    pub fn new(id: usize, order: &str) -> Self { Self { id, order: order.split_whitespace().collect::<Vec<_>>().join(" "), ..Self::default() } }

    /// What it is going to do. (Another in the middle of it is what is left.)
    pub fn plans(&mut self, parts: Vec<String>) {
        self.plan.retain(|l| l.sign == Sign::Done);
        self.plan.extend(parts.into_iter().map(|words| Line { words, sign: Sign::Waits, why: String::new() }));
        self.parted = false;
        self.part(None);
    }

    /// That part goes on, and what was before it is done; with none said, the first there is to do.
    fn part(&mut self, part: Option<u8>) {
        let done = self.plan.iter().take_while(|l| l.sign == Sign::Done).count();
        let at = part.map_or(done, usize::from);
        if self.plan.get(at).is_none() { return }
        if part.is_none() && self.plan.iter().any(|l| l.sign == Sign::Goes || l.sign == Sign::Asks) { return }
        self.parted |= part.is_some();
        for (n, line) in self.plan.iter_mut().enumerate() {
            if n == at { line.sign = Sign::Goes; } else if n < at { (line.sign, line.why) = (Sign::Done, String::new()); } else if line.sign != Sign::Done { line.sign = Sign::Waits; }
        }
    }

    /// That step begins, or is asked about first.
    pub fn begins(&mut self, words: &str, part: Option<u8>, asks: bool) {
        self.part(part);
        let sign = if asks { Sign::Asks } else { Sign::Goes };
        if let Some(line) = self.plan.iter_mut().find(|l| matches!(l.sign, Sign::Goes | Sign::Asks)) { line.sign = sign; }
        // (Looking at the same thing time after time is one line.)
        if let Some(last) = self.steps.last_mut().filter(|l| l.words == words) { (last.sign, last.why) = (sign, String::new()); return }
        if self.steps.len() < LINES { self.steps.push(Line { words: words.into(), sign, why: String::new() }); }
    }

    /// The person said something more.
    pub fn adds(&mut self, words: String) { if self.steps.len() < LINES { self.steps.push(Line { words, sign: Sign::Done, why: String::new() }); } }

    /// It was said yes to.
    pub fn goes(&mut self) { for line in self.plan.iter_mut().chain(&mut self.steps).filter(|l| l.sign == Sign::Asks) { line.sign = Sign::Goes; } }

    /// The step is over: well or, with why, not. (The part of the plan it was of goes on, with that said: there may be another way.)
    pub fn went(&mut self, why: Option<&str>) {
        self.goes();
        if let Some(line) = self.plan.iter_mut().find(|l| l.sign == Sign::Goes) { line.why = why.unwrap_or_default().into(); }
        if let Some(line) = self.steps.last_mut().filter(|l| l.sign == Sign::Goes) {
            line.sign = if why.is_some() { Sign::Failed } else { Sign::Done };
            line.why = why.unwrap_or_default().into();
        }
    }

    pub fn ends(&mut self, how: Phase, when: String) {
        (self.end, self.when) = (Some(how), when);
        let well = how == Phase::Done;
        for line in self.steps.iter_mut().filter(|l| matches!(l.sign, Sign::Goes | Sign::Asks)) { line.sign = if well { Sign::Done } else { Sign::Failed }; }
        // (One that never said where it was: all of it is what it did. Else what it didn't come to stays as it was.)
        for line in &mut self.plan {
            line.sign = match line.sign {
                Sign::Goes | Sign::Asks => if well { Sign::Done } else { Sign::Failed },
                Sign::Waits if well && !self.parted => Sign::Done,
                sign => sign,
            };
            if line.sign == Sign::Done { line.why.clear(); }
        }
    }

    /// What there is to follow: the plan, or the steps if it has none.
    pub fn lines(&self) -> &[Line] { if !self.led { &[] } else if self.plan.is_empty() { &self.steps } else { &self.plan } }
}

/// The last steps with what came of each: the same few over and over, with the same coming of them, go nowhere.
#[derive(Default)]
pub struct Rounds(Vec<(Tool, u64)>);

const LAST: usize = 12;
const FEW: usize = 3;

impl Rounds {
    /// That came of that one. True: it is going round in circles.
    pub fn went(&mut self, tool: Tool, came: &str) -> bool {
        let mut hash = DefaultHasher::new();
        came.hash(&mut hash);
        if self.0.len() == LAST { self.0.remove(0); }
        self.0.push((tool, hash.finish()));
        let kinds = self.0.iter().enumerate().filter(|(n, one)| !self.0[..*n].contains(one)).count();
        self.0.len() == LAST && kinds <= FEW
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lumbi::{Act, At, How, Key};
    use Sign::*;

    fn signs(lines: &[Line]) -> Vec<Sign> { lines.iter().map(|l| l.sign).collect() }

    #[test]
    fn the_plan_is_filled_in_by_what_each_step_is_of() {
        let mut job = Job::new(1, " pon  Discord\nahí ");
        assert_eq!(job.order, "pon Discord ahí");
        job.plans(["Abrir", "Mover", "Escribir"].map(String::from).to_vec());
        assert_eq!(signs(&job.plan), [Goes, Waits, Waits]);
        job.begins("Abro Discord", Some(0), false);
        job.went(None);
        job.begins("Lo llevo al monitor 2", Some(1), false);
        job.went(Some("no hay"));
        assert_eq!((signs(&job.plan), signs(&job.steps)), (vec![Done, Goes, Waits], vec![Done, Failed]));
        assert_eq!((&*job.plan[1].why, &*job.steps[1].why), ("no hay", "no hay"));
        job.begins("Escribo", Some(2), true);
        assert_eq!((signs(&job.plan), job.steps[2].sign), (vec![Done, Done, Asks], Asks));
        job.goes();
        job.ends(Phase::Stopped, "14:05".into());
        assert_eq!((signs(&job.plan), signs(&job.steps)), (vec![Done, Done, Failed], vec![Done, Failed, Failed]));
    }

    #[test]
    fn with_no_parts_said_all_of_it_is_done_at_the_end_and_with_no_plan_the_steps_are_told() {
        let mut job = Job { led: true, ..Job::new(1, "a") };
        job.begins("Miro Edge", None, false);
        job.went(None);
        job.begins("Miro Edge", None, false);
        assert!(job.lines().len() == 1 && job.lines()[0].sign == Goes, "the same again is the same line");
        job.plans(vec!["a".into(), "b".into()]);
        job.ends(Phase::Done, String::new());
        assert_eq!((signs(job.lines()), signs(&job.steps)), (vec![Done, Done], vec![Done]));
        // (It said where it was, and never came to the last.)
        let mut job = Job::new(1, "a");
        job.plans(vec!["a".into(), "b".into()]);
        job.begins("x", Some(0), false);
        job.ends(Phase::Done, String::new());
        assert_eq!(signs(&job.plan), [Done, Waits]);
    }

    #[test]
    fn it_is_known_when_it_goes_round_in_circles() {
        let press = |n| Tool::In(None, Act::Touch(At::Control(n), How::Once, String::new()));
        let mut rounds = Rounds::default();
        assert!((0..LAST - 1).all(|n| !rounds.went(press(n as u32 % 2), "nothing")) && rounds.went(press(0), "nothing"));
        // (Down a page that goes on, each time there is something else.)
        let mut rounds = Rounds::default();
        assert!((0..60).all(|n| !rounds.went(Tool::In(None, Act::Key(Key::PageDown)), &n.to_string())));
    }
}
