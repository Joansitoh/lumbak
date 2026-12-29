//! The trials of Lumbi: a whole job of a made-up AI (`--fake-lumbi-job`), and all that is seen of it (`--fake-lumbi-alive`): a made-up pointer for its eyes, a made-up voice, and its own
//! pointer over made-up places of the trial's monitor. Nothing is listened to, moved, clicked nor typed.
use super::*;
use lumbak_core::lumbi::judge::Kind;
use lumbak_platform::brain::Word;
use lumbak_platform::hands::{About, Shown};

pub(super) struct Pretends {
    pub hearing: Hearing,
    pub dozes: bool,
    since: Instant,
    /// The made-up pointer goes around the bar's middle; else it is still.
    moves: bool,
}

impl Pretends {
    pub fn pointer(&self, bars: &[Bar]) -> Option<(i32, i32)> {
        let home = bars.first()?.lumbi_home();
        let turn = if self.moves { self.since.elapsed().as_secs_f32() * 2.2 } else { 0.0 };
        Some(((home.mid + 520.0 * turn.cos()) as i32, (home.foot - 260.0 - 300.0 * turn.sin()) as i32))
    }
}

impl Lumbi {
    pub fn pretend(&mut self) {
        self.pretends = Some(Pretends { hearing: Hearing::Off, dozes: false, since: Instant::now(), moves: true });
    }

    /// What it does at that second.
    pub(super) fn act_alive(&mut self, second: usize) {
        let step = |l: &mut Self, name: &str, args: &str, kind, on: &str| {
            l.word(Word::Tool(name.into(), args.into(), mpsc::sync_channel(1).0), &Apps::default());
            l.weighed(Weighed::Go(About { kind, name: on.into(), app: "Edge".into(), ..About::default() }));
        };
        // (Parts of the monitor whose bar it came out of, for whoever reads this: a button, and a box to type in.)
        let to = |l: &Self, x: f32, y: f32| if let Some(at) = l.owner.map(monitor) {
            _ = ghost::ask(Shown::To((at.left + ((at.right - at.left) as f32 * x) as i32, at.top + ((at.bottom - at.top) as f32 * y) as i32)));
        };
        let Some(pretends) = &mut self.pretends else { return };
        match second {
            4 => pretends.moves = false,
            5 => pretends.dozes = true,
            7 => (pretends.dozes, pretends.moves, pretends.hearing) = (false, true, Hearing::Waiting),
            9 => {
                (pretends.moves, pretends.hearing) = (false, Hearing::Awake);
                self.listen();
                self.called = true;
            }
            11 => pretends.hearing = Hearing::Talking,
            13 => {
                pretends.hearing = Hearing::Waiting;
                self.fresh(say("look for flights to Rome", "busca vuelos a Roma"));
                self.minds("", None);
            }
            15 => {
                step(self, "press", r#"{"number":3}"#, Kind::Link, say("Flights", "Vuelos"));
                to(self, 0.3, 0.3);
            }
            16 => _ = ghost::ask(Shown::Click),
            17 => {
                self.step_went(Done::Yes, &Apps::default());
                step(self, "type", r#"{"text":"rome"}"#, Kind::Edit, say("Where to?", "¿A dónde?"));
                to(self, 0.62, 0.42);
            }
            18 => _ = ghost::ask(Shown::Types),
            20 => {
                self.step_went(Done::Yes, &Apps::default());
                self.word(Word::Tool("ask".into(), format!(r#"{{"question":"{}"}}"#, say("For which day?", "¿Para qué día?")), mpsc::sync_channel(1).0), &Apps::default());
            }
            22 => {
                self.went(Ok("Friday".into()), &Apps::default());
                self.word(Word::Over(Ok(())), &Apps::default());
            }
            // Its panel goes, and the mascot with it back to its place on the bar.
            24 => self.alone = Instant::now().checked_sub(Duration::from_secs(60)),
            _ => return,
        }
        self.revision += 1;
    }
}

impl Lumbi {
    /// What the made-up AI does at that second, and the made-up person.
    pub fn act_job(&mut self, second: usize) {
        let apps = Apps::default();
        let call = |l: &mut Self, name: &str, args: &str| l.word(Word::Tool(name.into(), args.into(), mpsc::sync_channel(1).0), &apps);
        let about = |kind, name: &str, holds: &str, to: &str| About { kind, name: name.into(), app: "Discord".into(), holds: holds.into(), to: to.into() };
        let goes = |l: &mut Self, kind, name: &str| l.weighed(Weighed::Go(about(kind, name, "", "")));
        let done = |l: &mut Self| l.went(Ok("Done.".into()), &apps);
        let (message, to, friends) = (say("I'll be there in 5 minutes", "llego en 5 minutos"), say("Message @Ana", "Mensaje a @Ana"), say("Friends", "Amigos"));
        let order = say(format!("open Discord on monitor 2, find Ana and tell her: {message}"), format!("abre Discord en el monitor 2, busca a Ana y dile: {message}"));
        match second {
            // (A chat of before, and what was said in this one.)
            1 => {
                self.fresh(say("timer 5 min", "temporizador 5 min"));
                self.finish(Done::Yes);
                self.tells();
                self.chats.all.anew();
                self.fresh(say("what can you do?", "¿qué sabes hacer?"));
                self.finish(Done::Yes);
                self.answer = mind::abilities(Some("Claude"));
                self.tells();
                self.field.paste(&order);
            }
            2 => {
                self.field.clear();
                self.fresh(&order);
                self.minds(&order, None);
            }
            3 => {
                let parts = [say("Open Discord", "Abrir Discord"), say("Take it to monitor 2", "Llevarlo al monitor 2"), say("Find Ana", "Buscar a Ana"), say("Write the message", "Escribir el mensaje")];
                call(self, "plan", &format!(r#"{{"parts":["{}"]}}"#, parts.join(r#"",""#)));
            }
            4 => {
                call(self, "steps", &format!(r#"{{"list":[{{"tool":"open","args":{{"app":"Discord","part":1}},"expect":"{friends}"}},{{"tool":"window","args":{{"window":1,"to":"move","monitor":2,"part":2}}}},
                    {{"tool":"keys","args":{{"do":"search","part":3}}}},{{"tool":"press","args":{{"name":"Ana","part":3}}}}]}}"#));
                goes(self, Kind::Other, "");
            }
            6 | 7 | 9 | 14 => { done(self); goes(self, Kind::Other, ""); }
            10 | 13 => { done(self); goes(self, Kind::Item, "Ana"); }
            11 => self.went(Err("There is no such control.".into()), &apps),
            12 => {
                call(self, "steps", &format!(r#"{{"list":[{{"tool":"type","args":{{"text":"Ana","part":3}}}},{{"tool":"press","args":{{"number":4,"part":3}},"expect":"{to}"}},{{"tool":"type","args":{{"text":"{message}","part":4}}}},{{"tool":"key","args":{{"key":"enter","part":4}}}}]}}"#));
                goes(self, Kind::Edit, "");
            }
            15 => { done(self); goes(self, Kind::Edit, to); }
            17 => { done(self); self.weighed(Weighed::Ask(about(Kind::Edit, to, message, "Ana"))); }
            // (The yes of a person who isn't there, to something that isn't done.)
            19 => if let Some(t) = self.ticket.take().and_then(|t| self.task.approve(&t)) { self.approved(t); },
            20 => done(self),
            21 => call(self, "done", &format!(r#"{{"text":"{}"}}"#, say("Discord is on monitor 2, and I've told Ana.", "Discord está en el monitor 2, y ya se lo he dicho a Ana."))),
            22 => if let Some(id) = self.chats.all.turns().last().map(|t| t.id) { self.turns_chats(Button::Steps(id)); },
            23 | 24 => self.turns_chats(Button::Chats),
            _ => return,
        }
        self.tells();
        self.revision += 1;
    }
}

fn monitor(of: HWND) -> windows::Win32::Foundation::RECT {
    let mut at = Default::default();
    _ = unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowRect(of, &mut at) };
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All there is to see of it comes, in its order, before the trial ends; and each hearing is told in words.
    #[test]
    fn the_trial_goes_through_it_all() {
        let mut l = Lumbi::new(false, true);
        l.pretend();
        (l.sees, l.wake) = (true, true);
        let (mut phases, mut hearings, mut words) = (Vec::new(), Vec::new(), Vec::new());
        for second in 1..=super::TRIAL as usize {
            l.act_alive(second);
            phases.push(l.task.phase());
            hearings.push(l.hearing());
            words.push(Bar::lumbi_says(&l));
        }
        phases.dedup();
        hearings.dedup();
        assert_eq!(phases, [Phase::Idle, Phase::Listening, Phase::Thinking, Phase::Acting, Phase::Asking, Phase::Done]);
        assert_eq!(hearings, [Hearing::Off, Hearing::Waiting, Hearing::Awake, Hearing::Talking, Hearing::Waiting]);
        assert_eq!(words[0], "Lumbi");
        assert!(words[6].starts_with("Lumbi · ") && words[6].contains("Lumbi»") | words[6].contains("Lumbi”"), "{}", words[6]);
        assert_eq!(words[10].matches(" · ").count(), 1, "{}", words[10]);
    }
}
