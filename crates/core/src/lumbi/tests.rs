use super::*;

fn understood(orders: &[&str], want: Action) {
    for s in orders { assert!(parse(s).as_ref() == Some(&want)); }
}

#[test]
fn accented_polite_and_misspelt() {
    understood(&["¿Podrías subir el volumen, por favor?", "Volume up!", "please turn up the voluem", "sube el volmen"], Action::Volume(Level::Up));
    understood(&["baja el brilo", "decrease brightness", "brightness down"], Action::Brightness(Level::Down));
    understood(&["Lumbi, pon el volumen al 45%", "set volume to 45", "vol 45"], Action::Volume(Level::Set(45)));
    understood(&["brillo 0", "set brightness to 0%"], Action::Brightness(Level::Set(0)));
    assert_eq!(Level::Up.from(99), 100);
    assert_eq!(Level::Down.from(3), 0);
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
    for s in ["don't mute", "no abras nada", "vol 101", "volume -1", "mute and lock", "delete", "timer 0", "open https://example.org", "open x.exe", "abre c:/a", "open a --x; b", "search 123456", "wifi", ""] {
        assert!(parse(s).is_none());
    }
    assert!(parse(&"🗿".repeat(900)).is_none());
}

#[test]
fn play_and_pause_are_distinct() {
    understood(&["play", "reanuda"], Action::Play(true));
    understood(&["pause music", "pausa"], Action::Play(false));
    understood(&["next track", "siguiente canción"], Action::Next);
    understood(&["previous", "anterior"], Action::Previous);
}

#[test]
fn apps_and_pages() {
    understood(&["abre paint", "opne Paint"], Action::App(App::Open, "paint".into()));
    understood(&["cierra paint", "close paint"], Action::App(App::Close, "paint".into()));
    understood(&["cambia a paint", "switch to paint"], Action::App(App::Switch, "paint".into()));
    understood(&["open sound settings", "abre configuración de sonido"], Action::Page(Page::Sound));
}

#[test]
fn small_jobs() {
    understood(&["set a timer for 2 minutes", "pon un temporizador de 2 minutos", "timer 2:00"], Action::Timer(Duration::from_secs(120)));
    understood(&["busca gatos", "search for gatos"], Action::Web("gatos".into()));
    understood(&["show desktop", "muestra el escritorio"], Action::Desktop);
    understood(&["lock pc", "bloquea el PC"], Action::Lock);
    understood(&["take a screenshot", "haz una captura"], Action::Screenshot);
}

#[test]
fn stop_wins() {
    understood(&["para", "nono para", "stop!", "cancel", "no, no, para, abre paint", "detente"], Action::Stop);
    understood(&["no no para, vamos a hacer otra cosa", "stop, let's do something else"], Action::Listen);
    let mut task = Task::default();
    let a = task.start(false);
    let b = task.propose(&a, &Tool::Local(Action::Lock)).unwrap();
    task.finish(&b, true);
    assert_eq!(task.phase(), Phase::Asking);
    assert!(!b.allows(&Action::Lock));
    let c = task.approve(&b).unwrap();
    assert!(c.allows(&Action::Lock));
    assert!(!c.allows(&Action::Next));
    assert!(task.approve(&b).is_none());
    let d = task.start(true);
    for old in [a, b, c] {
        assert!(!old.live());
        task.finish(&old, true);
        assert!(task.approve(&old).is_none());
    }
    assert!(task.accepts(&d));
    drop(task);
    assert!(!d.live());
}

#[test]
fn every_short_interleaving_of_old_and_new_work() {
    for mut events in 0..7usize.pow(5) {
        let mut task = Task::default();
        let old = task.start(false);
        let mut worker = old.clone();
        let mut revoked = false;
        for _ in 0..5 {
            match events % 7 {
                0 => task.stop(),
                1 => { task.start(false); }
                2 => task.interrupt(),
                3 => task.finish(&worker, true),
                4 => if let Some(t) = task.approve(&worker) { worker = t },
                n => if let Some(t) = task.propose(&worker, &Tool::Local(if n == 5 { Action::Lock } else { Action::Next })) { worker = t },
            }
            events /= 7;
            if revoked { assert!(!worker.live()); }
            revoked |= !worker.live();
            assert_eq!(task.accepts(&worker), worker.live());
        }
    }
}

#[test]
fn closed_tools_and_expired_tasks_do_nothing() {
    for tool in [Tool::Click(0,0), Tool::Type("x".into()), Tool::Controls, Tool::Look, Tool::Press(1), Tool::Key(Key::Enter), Tool::Scroll(1), Tool::Wait(LIMIT), Tool::Local(Action::Volume(Level::Set(150)))] {
        assert!(!tool.allowed());
    }
    let mut task = Task::default();
    task.start(false);
    let t = task.ticket.as_mut().unwrap();
    t.until = Instant::now();
    task.expire();
    assert_eq!(task.phase(), Phase::Stopped);
}

#[test]
fn local_cost() {
    use std::hint::black_box;
    for stop in [false, true] {
        let mut task = Task::default();
        let start = Instant::now();
        for _ in 0..10000 {
            let t = task.start(false);
            if stop { task.stop(); black_box(t.live()); }
            else { black_box(task.propose(&t, &Tool::Local(parse(black_box("Lumbi, pon el volumen al 45%")).unwrap()))); }
        }
        println!("{} per order: {:?}", if stop { "start and stop" } else { "parse and propose" }, start.elapsed()/10000);
    }
}
