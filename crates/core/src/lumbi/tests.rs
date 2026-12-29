use super::*;

fn understood(orders: &[&str], want: Action) {
    for s in orders { assert!(parse(s).as_ref() == Some(&want), "{s}"); }
}

#[test]
fn accented_polite_and_misspelt() {
    understood(&["¿Podrías subir el volumen, por favor?", "Volume up!", "turn volume up", "please turn up the voluem", "sube el volmen", "más volumen", "sube el volumen un poco"], Action::Volume(Level::By(10)));
    understood(&["baja el brilo", "decrease brightness", "brightness down"], Action::Brightness(Level::By(-10)));
    understood(&["Lumbi, pon el volumen al 45%", "set volume to 45", "vol 45", "volumen cuarenta y cinco", "sube el volumen a 45", "volume forty five percent"], Action::Volume(Level::Set(45)));
    understood(&["brillo 0", "set brightness to 0%", "brillo al mínimo"], Action::Brightness(Level::Set(0)));
}

/// "Lower the volume 10" is ten less, never down to ten; and up never goes down.
#[test]
fn so_much_more_is_not_so_much() {
    understood(&["baja el volumen 20", "lower the volume by 20", "baja el volumen un 20%"], Action::Volume(Level::By(-20)));
    understood(&["sube el volumen veinte", "turn up the volume by 20"], Action::Volume(Level::By(20)));
    assert_eq!([Level::By(10).from(99), Level::By(-10).from(3), Level::By(-100).from(100), Level::Set(200).from(1)], [100, 0, 0, 100]);
}

#[test]
fn switches_are_explicit() {
    understood(&["turn off wi-fi", "apaga el wifi", "wifi off"], Action::Switch(Switch::Wifi, false));
    understood(&["turn bluetooth on", "activa el bluetooth"], Action::Switch(Switch::Bluetooth, true));
    understood(&["do not disturb on", "activa el modo no molestar"], Action::Switch(Switch::Quiet, true));
    understood(&["silencia", "mute"], Action::Switch(Switch::Mute, true));
    understood(&["unmute", "quita el silencio"], Action::Switch(Switch::Mute, false));
    understood(&["turn on night light", "abre luz nocturna"], Action::Page(Page::Night));
}

#[test]
fn only_whole_commands() {
    for s in [
        "don't mute", "no abras nada", "no subas el volumen", "vol 101", "volume -1", "mute and lock", "delete", "timer 0", "open https://example.org", "open x.exe", "abre c:/a",
        "open a --x; b", "search 1234 5678", "wifi", "bloquea", "bloquea a Juan", "volume", "", "sube a la planta 3", "open", "busca", "pon spotify", "cierra", "calla a cien",
    ] {
        assert!(parse(s).is_none(), "{s}");
    }
    assert!(parse(&"🗿".repeat(900)).is_none());
}

#[test]
fn play_and_pause_are_distinct() {
    understood(&["play", "reanuda"], Action::Play(true));
    understood(&["pause music", "pausa", "para la música", "stop the music"], Action::Play(false));
    understood(&["next track", "siguiente canción", "salta la canción"], Action::Next);
    understood(&["previous", "anterior"], Action::Previous);
}

#[test]
fn apps_and_pages() {
    understood(&["abre paint", "opne Paint", "ábreme el Paint porfa", "open the paint please, thanks"], Action::App(App::Open, "paint".into()));
    understood(&["abre el bloc de notas"], Action::App(App::Open, "bloc de notas".into()));
    understood(&["cierra paint", "close paint"], Action::App(App::Close, "paint".into()));
    understood(&["cambia a paint", "switch to paint"], Action::App(App::Switch, "paint".into()));
    understood(&["open sound settings", "abre configuración de sonido", "abre los ajustes del sonido", "abre la configuración de sonido"], Action::Page(Page::Sound));
}

#[test]
fn small_jobs() {
    understood(&["set a timer for 2 minutes", "pon un temporizador de 2 minutos", "timer 2:00", "ponme un temporizador de dos minutos", "avísame en dos minutos"], Action::Timer(Duration::from_secs(120)));
    understood(&["pon un temporizador de un minuto", "timer one minute", "set a timer for a minute"], Action::Timer(Duration::from_secs(60)));
    understood(&["temporizador de media hora", "timer half an hour", "timer thirty minutes"], Action::Timer(Duration::from_secs(1800)));
    understood(&["show desktop", "muestra el escritorio"], Action::Desktop);
    understood(&["lock pc", "bloquea el PC"], Action::Lock);
    understood(&["take a screenshot", "haz una captura"], Action::Screenshot);
}

#[test]
fn what_it_can_do_is_asked_in_many_ways() {
    understood(&["¿Qué puedes hacer?", "oye lumbi, qué sabes hacer", "¿para qué sirves?", "what can you do?", "Lumbi, what can you do for me", "help"], Action::Help);
    assert!(!Action::Help.valid(), "nothing is done on the PC for it");
}

/// What is searched goes as it was written: "año" is no "ano", and a figure said as a word stays one.
#[test]
fn a_search_keeps_its_letters() {
    understood(&["busca ¿Cuántos años tiene el Niño?, por favor", "search for Cuántos años tiene el Niño"], Action::Web("Cuántos años tiene el Niño".into()));
    understood(&["busca los cinco mejores"], Action::Web("los cinco mejores".into()));
}

#[test]
fn stop_wins() {
    understood(&["para", "nono para", "no no no para", "espera, para", "stop!", "cancel", "no, no, para, abre paint", "detente", "para para para", "stop\0"], Action::Stop);
    understood(&["no no para, vamos a hacer otra cosa", "stop, let's do something else"], Action::Listen);
    let mut task = Task::default();
    let lock = || Tool::Local(Action::Lock);
    let a = task.start(false);
    let b = task.propose(&a, lock(), true).unwrap();
    task.finish(&b, true);
    assert_eq!(task.phase(), Phase::Asking);
    assert!(!b.allows(&lock()));
    let c = task.approve(&b).unwrap();
    assert!(c.allows(&lock()));
    assert!(!c.allows(&Tool::Local(Action::Next)));
    assert!(task.approve(&b).is_none());
    let d = task.start(true);
    for old in [a, b, c] {
        assert!(!old.live());
        task.finish(&old, true);
        assert!(task.approve(&old).is_none() && task.again(&old).is_none() && task.lengthen(&old).is_none());
    }
    assert!(task.accepts(&d));
    drop(task);
    assert!(!d.live());
}

/// Every order of ten things that can happen, five long: a ticket that ended never lives again, only one ever lives, nothing is allowed
/// unless it is being done, and what asks is never done but by an approval.
#[test]
fn every_short_interleaving_of_old_and_new_work() {
    const HAPPENS: usize = 10;
    for mut events in 0..HAPPENS.pow(5) {
        let mut task = Task::default();
        let (lock, next) = (Tool::Local(Action::Lock), Tool::Local(Action::Next));
        let mut all = vec![task.start(false)];
        let mut ended = 0;
        for _ in 0..5 {
            let worker = all.last().unwrap().clone();
            let (event, was) = (events % HAPPENS, task.phase());
            let new = match event {
                0 => { task.stop(); None }
                1 => Some(task.start(false)),
                2 => { task.interrupt(); None }
                3 => { task.finish(&worker, true); None }
                4 => task.approve(&worker),
                5 => task.propose(&worker, lock.clone(), true),
                6 => task.propose(&worker, next.clone(), false),
                7 => task.again(&worker),
                8 => task.resume(),
                _ => { worker.revoke(); task.expire(); None }
            };
            all.extend(new);
            events /= HAPPENS;
            assert!(all[..ended].iter().all(|t| !t.live()));
            ended = all.iter().rposition(|t| !t.live()).map_or(0, |n| n + 1);
            assert!(all.iter().filter(|t| t.live()).count() <= 1);
            let now = all.last().unwrap();
            assert_eq!(task.accepts(now), now.live());
            if event == 0 || event == 2 && was != Phase::Asking { assert!(!now.live()); }
            if now.allows(&lock) { assert!(task.phase() == Phase::Acting && (event == 4 || was == Phase::Acting)); }
            if now.allows(&lock) || now.allows(&next) { assert_eq!(task.phase(), Phase::Acting); }
        }
    }
}

#[test]
fn what_is_out_of_bounds_is_refused_and_ends_the_task() {
    let (long, act) = ("x".repeat(TYPED + 1), |act| Tool::In(None, act));
    for tool in [act(Act::Touch(At::Point(1001, 0), How::Once, String::new())), act(Act::Type("a\tb".into(), None)), act(Act::Type(long, None)), act(Act::Type(" \n".into(), None)), act(Act::Scroll(0, None)), act(Act::Scroll(-11, None)), Tool::Open("a.exe".into(), None), Tool::Wait(LIMIT), Tool::Ask(String::new()), Tool::Local(Action::Volume(Level::Set(150))), Tool::Local(Action::Stop)] {
        assert!(!tool.allowed());
        let mut task = Task::default();
        let t = task.start(false);
        assert!(task.propose(&t, tool, false).is_none() && task.phase() == Phase::Stopped && !t.live());
    }
}

#[test]
fn a_task_ends_by_its_steps_and_by_its_time() {
    let mut task = Task::default();
    let mut t = task.start(false);
    t = task.lengthen(&t).unwrap();
    for _ in 0..STEPS {
        t = task.propose(&t, Tool::Windows, false).unwrap();
        t = task.again(&t).unwrap();
    }
    assert!(task.propose(&t, Tool::Windows, false).is_none() && task.phase() == Phase::Stopped);
    task.start(false);
    task.ticket.as_mut().unwrap().until = Instant::now();
    task.expire();
    assert_eq!(task.phase(), Phase::Stopped);
}

#[test]
fn a_paused_task_goes_on_with_the_steps_it_had() {
    let mut task = Task::default();
    let t = task.start(false);
    let t = task.propose(&t, Tool::Windows, false).unwrap();
    task.interrupt();
    assert!(!t.live() && task.phase() == Phase::Paused);
    let t = task.resume().unwrap();
    assert!(t.live() && !t.allows(&Tool::Windows) && task.step() == 1);
    task.stop();
    assert!(task.resume().is_none());
}

#[test]
fn the_persons_word_is_enough_and_a_models_is_not() {
    let close = Action::App(App::Close, "paint".into());
    let web = Action::Web("gatos".into());
    assert_eq!([&close, &web, &Action::Lock, &Action::Next].map(|a| (Tool::asks(a, false), Tool::asks(a, true))), [(true, true), (false, true), (false, true), (false, false)]);
}

/// `cargo test -p lumbak-core --release -- --nocapture lumbi::tests::local_cost`
#[test]
fn local_cost() {
    use std::hint::black_box;
    for stop in [false, true] {
        let mut task = Task::default();
        let start = Instant::now();
        for _ in 0..10000 {
            let t = task.start(false);
            if stop { task.stop(); black_box(t.live()); }
            else { black_box(task.propose(&t, Tool::Local(parse(black_box("Lumbi, pon el volumen al 45%")).unwrap()), false)); }
        }
        println!("{} per order: {:?}", if stop { "start and stop" } else { "parse and propose" }, start.elapsed()/10000);
    }
}
