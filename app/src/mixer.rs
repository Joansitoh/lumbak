//! The volume mixer in the status pill's panel, the loop's side: how loud each app is, and changing it (`bar/quick.rs`
//! shows it, under the volume's slider). Windows is followed only while it shows (`platform::sessions`), and in a trial
//! not at all: its apps are made up.
use crate::bar::{Bar, Spot};
use crate::{WM_SOUNDS, only_said, post};
use lumbak_core::sounds::Sound;
use lumbak_platform::outputs::Output;
use lumbak_platform::sessions::{App, Follow};
use lumbak_platform::wins;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How big an app's icon is there, px at 100 %.
pub const ICON: f32 = 16.0;

/// An app that has a sound. Its number is its own for as long as the mixer is open.
#[derive(Clone)]
pub struct Playing {
    pub id: isize,
    pub app: Arc<App>,
    pub sound: Sound,
}

struct Mixer {
    open: bool,
    follow: Option<Follow>,
    /// The output it is of, by Windows' id.
    output: Option<String>,
    /// None: Windows hasn't said yet.
    playing: Option<Vec<Playing>>,
}

static MIXER: Mutex<Mixer> = Mutex::new(Mixer { open: false, follow: None, output: None, playing: None });

fn mixer() -> MutexGuard<'static, Mixer> {
    MIXER.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The end of each turn of the loop: whatever opens the mixer or puts it away has nobody to tell.
pub fn look<'a>(mut bars: impl Iterator<Item = &'a Bar>, outputs: &[Output]) {
    let (mixer, bar) = (&mut *mixer(), bars.find(|bar| bar.mixing()));
    let output = outputs.iter().find(|output| output.is_default).map(|output| &output.id);
    match bar {
        None if mixer.open => (mixer.open, mixer.follow, mixer.playing) = (false, None, None),
        None => return,
        Some(bar) if !mixer.open => {
            mixer.open = true;
            if !only_said() {
                mixer.follow = Some(Follow::all((ICON * bar.screen.scale).round() as u32, || post(WM_SOUNDS)));
            } else {
                mixer.playing.get_or_insert_with(|| made_up(3));
                post(WM_SOUNDS);
            }
        }
        Some(_) if mixer.output.as_ref() != output => mixer.follow.iter().for_each(Follow::again),
        Some(_) => return,
    }
    mixer.output = output.cloned();
}

/// `WM_SOUNDS`: there may be something new to show. (One posted before the mixer went is late.)
pub fn came<'a>(bars: impl Iterator<Item = &'a Bar> + Clone) -> bool {
    let mixer = &mut *mixer();
    let Some(((sounds, _), apps)) = mixer.follow.as_ref().and_then(|follow| Some((follow.take()?, follow.apps()))) else { return mixer.open };
    let was = mixer.playing.take().unwrap_or_default();
    let mut playing: Vec<Playing> = sounds
        .into_iter()
        .filter_map(|(id, heard)| {
            // While its slider is held the pointer says how loud: what was heard is a moment old.
            let held = was.iter().find(|p| p.id == id && bars.clone().any(|bar| bar.holds(Spot::App(id))));
            Some(Playing { id, app: apps.get(id as usize)?.clone(), sound: held.map_or(heard, |p| p.sound) })
        })
        .collect();
    // Windows' own go last.
    lumbak_core::order::few(&mut playing, |p| p.app.app.is_empty());
    mixer.playing = Some(playing);
    true
}

/// What the mixer shows. None: nothing yet.
pub fn playing() -> Option<Vec<Playing>> {
    mixer().playing.clone()
}

/// That app's: its number, how loud it is and whether it is muted. None: it has no sound now, or it isn't known yet.
pub fn of(app: &str) -> Option<(isize, f32, bool)> {
    mixer().playing.iter().flatten().find(|p| wins::same_key(&p.app.app, app)).map(|p| (p.id, p.sound.level, p.sound.muted))
}

pub fn level(id: isize) -> Option<f32> {
    mixer().playing.iter().flatten().find(|p| p.id == id).map(|p| p.sound.level)
}

/// That app is so loud from now on, and no longer muted.
pub fn loud(id: isize, level: f32) {
    set(id, |_| Sound { level: level.clamp(0.0, 1.0), muted: false });
}

/// That app is muted, or no more.
pub fn hush(id: isize) {
    set(id, |was| Sound { muted: !was.muted, ..was });
}

fn set(id: isize, to: impl FnOnce(Sound) -> Sound) {
    let mixer = &mut *mixer();
    let Some(shown) = mixer.playing.iter_mut().flatten().find(|p| p.id == id).map(|p| &mut p.sound) else { return };
    let (was, new) = (*shown, to(*shown));
    if new == was {
        return;
    }
    *shown = new;
    let (level, muted) = ((new.level != was.level).then_some(new.level), (new.muted != was.muted).then_some(new.muted));
    if only_said() {
        eprintln!("would set the sound of app {id} of the mixer: volume {level:?}, muted {muted:?}");
    } else if let Some(follow) = &mixer.follow {
        follow.set(id, level, muted);
    }
}

/// For a trial: so many apps sound.
pub fn pretend(many: usize) {
    mixer().playing = Some(made_up(many));
}

/// Apps every Windows has, at made-up volumes, and one that nobody has. (Of the PC only their icons are read.)
fn made_up(many: usize) -> Vec<Playing> {
    let keys = ["MSEdge", "Microsoft.Paint_8wekyb3d8bbwe!App", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App"].map(|id| format!("shell:AppsFolder\\{id}"));
    let nobody = |app: String, name: &str| Arc::new(App { app, name: name.into(), icon: None });
    let mut apps = if cfg!(test) { keys.map(|key| nobody(key, "An app")).into() } else { App::read(keys.into(), ICON as u32) };
    apps.insert(1, nobody("made-up".into(), "A made-up player with a very long name that has no room at all"));
    apps.insert(2, nobody(String::new(), ""));
    let mut playing: Vec<Playing> = apps.into_iter().take(many).enumerate().map(|(n, app)| Playing { id: n as isize, app, sound: Sound { level: 1.0 - 0.2 * n as f32, muted: n == 1 } }).collect();
    lumbak_core::order::few(&mut playing, |p| p.app.app.is_empty());
    playing
}
