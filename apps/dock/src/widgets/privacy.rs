//! Privacy (options/privacy.json): which apps are using the microphone and the camera, as macOS's
//! dot or Windows' own "X is using your microphone". The card takes no room while nothing uses
//! either (or, with `always`, shows both dimmed); while in use, a microphone (slashed while muted)
//! and / or a camera. Its click mutes or unmutes the microphone in use, the same way as the tray's
//! microphone icon and the volume panel's switch (`volume::sound_set(Target::Mic)`: every
//! microphone an app captures from, else the default one). The panel: the apps using the microphone
//! (with the mute switch), the apps using the camera, a link to Windows' privacy settings; each part
//! can be hidden. Its view is ui/widgets/privacy.slint.
//! The microphone's users and mute come with `Event::Sound` (lumbak_core::media::volume, pushed on
//! Windows' audio notifications; a first reading on a worker when made). The camera's come from
//! lumbak_core::sources::privacy `watch_camera` (Windows' records of camera use, watched in the
//! registry; less certain, see its notes: nothing here ever says the camera is off, only that no app
//! was detected), through an `Inbox`. Nothing is polled.
//! Those records are only kept on some Windows versions (25H2 moved them where only administrators
//! read). The microphone tells: once an app has used it for [`PROBE`], if no microphone record says
//! so too (`privacy::records_kept`), Windows doesn't keep them here, and until lumbak restarts the
//! camera leaves the card and its section says Windows doesn't tell ([`PrivacyW::blind`]).
use super::schema::Schema;
use super::{Inbox, PopView, WIn, Widget, data, scale};
use crate::lang::{is_es, tr};
use crate::platform::Button;
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::media::volume::{self, Sound};
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::sources::privacy::{self, CameraWatch};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

/// This type's options (Settings reads the same file).
static OPTS: LazyLock<Schema> = LazyLock::new(|| Schema::parse(include_str!("options/privacy.json")));

/// This type's icon (SVG path commands, 24×24): its menu, Settings' gallery and the editors.
pub const ICON: &str = "M12 3a3 3 0 0 1 3 3v5a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3z M5.5 11a6.5 6.5 0 0 0 13 0 M12 17.5V21";

/// This type's options.json (the quick editor checks its edits against it).
pub(crate) fn schema() -> &'static Schema {
    &OPTS
}

/// Windows' privacy settings for the microphone and for the camera (the footer's link).
const MIC_SETTINGS: &str = "ms-settings:privacy-microphone";
const CAM_SETTINGS: &str = "ms-settings:privacy-webcam";

/// The card: its glyphs' padding at both ends and the gap between them, logical px.
const PAD: f32 = 8.0;
const SPACE: f32 = 8.0;

/// Panel layout, logical px (the Bluetooth panel's width): a section's title row, an app's row,
/// the gap between sections.
const POP_W: f32 = 252.0;
const HEAD_H: f32 = 32.0;
const ROW_H: f32 = 24.0;
const GAP: f32 = 10.0;

/// The pointer coming onto the card or the panel reads the camera's records again (a record left
/// "in use" by an app that crashed goes), unless it did this recently.
const FRESH: Duration = Duration::from_secs(5);
/// How long an app must have used the microphone before Windows' records are checked against it
/// (Windows writes its record when the use starts; this leaves it time).
const PROBE: Duration = Duration::from_secs(5);

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    Some(Box::new(PrivacyW::make(false)))
}

/// Settings' preview: invented apps ([`sample`]), in the UI's language. No sound reading, no
/// camera watch: only `configure` runs, and a click changes nothing but the preview.
pub fn demo(_inst: &WidgetInstance) -> Box<dyn Widget> {
    Box::new(PrivacyW::make(true))
}

/// Settings' preview's state: a video call on the microphone and the camera, a recorder on the
/// microphone.
fn sample(es: bool) -> Now {
    let t = tr(es);
    let call = t("Video call", "Videollamada").to_string();
    Now { mic_apps: vec![t("Recorder", "Grabadora").into(), call.clone()], mic_muted: Some(false), cam_apps: vec![call] }
}

/// Options (options/privacy.json): the card's at the top level, the panel's in `hover`. A missing
/// key or a wrong type keeps its default.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Opts {
    /// Watch the microphone / the camera (on the card and in the panel).
    mic: bool,
    camera: bool,
    /// On the card while nothing is in use too, dimmed.
    always: bool,
    /// The panel's parts.
    h_mic: bool,
    h_camera: bool,
    link: bool,
}

fn parse(opts: &serde_json::Value) -> Opts {
    let o = OPTS.read(opts);
    let h = o.obj("hover");
    Opts { mic: o.flag("mic"), camera: o.flag("camera"), always: o.flag("always"), h_mic: h.flag("mic"), h_camera: h.flag("camera"), link: h.flag("link") }
}

/// What is in use now.
#[derive(Clone, PartialEq, Debug, Default)]
struct Now {
    /// The apps capturing from a microphone (`Sound::mic_apps`).
    mic_apps: Vec<String>,
    /// The microphone in use (else the default one) is muted; None: no microphone.
    mic_muted: Option<bool>,
    /// The apps detected using the camera.
    cam_apps: Vec<String>,
}

/// The card's items: (kind 0 microphone / 1 camera, x, muted 0/1, idle 0/1: dimmed), and the
/// width it needs (0: nothing to show). `sz`: a glyph's size.
fn card(now: &Now, o: Opts, sz: f32) -> (Vec<[f32; 4]>, f32) {
    let b = |v: bool| f32::from(u8::from(v));
    let (mic, cam) = (!now.mic_apps.is_empty(), !now.cam_apps.is_empty());
    let mut items = Vec::new();
    let mut x = PAD;
    if o.mic && (mic || o.always) {
        items.push([0.0, x, b(now.mic_muted == Some(true)), b(!mic)]);
        x += sz + SPACE;
    }
    if o.camera && (cam || o.always) {
        items.push([1.0, x, 0.0, b(!cam)]);
        x += sz + SPACE;
    }
    let w = if items.is_empty() { 0.0 } else { x - SPACE + PAD };
    (items, w)
}

/// The panel's sections' y (-1: not shown) and its height (0: no panel).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Geo {
    mic: f32,
    cam: f32,
    /// The rule between the two sections.
    rule: f32,
    foot: f32,
    h: f32,
}

/// `mic` / `cam`: that section is shown, with this many apps (none: a line says so).
fn layout(mic: Option<usize>, cam: Option<usize>, link: bool) -> Geo {
    let part = |rows: usize| HEAD_H + rows.max(1) as f32 * ROW_H;
    let mut y = 0.0;
    let mut sec = |on: bool, hgt: f32| {
        if !on {
            return -1.0;
        }
        let at = y;
        y += hgt + GAP;
        at
    };
    let m = sec(mic.is_some(), mic.map_or(0.0, part));
    let c = sec(cam.is_some(), cam.map_or(0.0, part));
    let foot = sec(link, super::FOOT_H);
    let rule = if m >= 0.0 && c >= 0.0 { c - GAP / 2.0 } else { -1.0 };
    Geo { mic: m, cam: c, rule, foot, h: (y - GAP).max(0.0) }
}

struct PrivacyW {
    o: Opts,
    es: bool,
    /// The card's glyph size.
    sz: f32,
    now: Now,
    /// The first reading of the sound was asked for (`first`).
    asked: bool,
    /// An `Event::Sound` came: `first`, older, is dropped.
    heard: bool,
    first: Inbox<Sound>,
    cams: Inbox<Vec<String>>,
    /// Following the camera's users (while `camera` is on).
    cam: Option<CameraWatch>,
    /// When the camera's records were last read again for the pointer.
    poked: Option<Instant>,
    /// When to check that Windows records the microphone's use now going on (None: not waiting).
    probe_at: Option<Instant>,
    /// That check's answer, from a worker.
    probe: Inbox<bool>,
    /// The check passed: Windows keeps the records here (no more checks).
    kept: bool,
    /// The check failed: Windows doesn't keep them here, so the camera can't be told.
    blind: bool,
    view: WData,
    /// Settings' preview ([`demo`]): its state is `sample`'s.
    demo: bool,
}

impl PrivacyW {
    fn make(demo: bool) -> PrivacyW {
        PrivacyW {
            o: Opts::default(),
            es: false,
            sz: 16.0,
            now: Now::default(),
            asked: false,
            heard: false,
            first: Inbox::new(),
            cams: Inbox::new(),
            cam: None,
            poked: None,
            probe_at: None,
            probe: Inbox::new(),
            kept: false,
            blind: false,
            view: data(0.0, &[], &[]),
            demo,
        }
    }

    /// The options as the card and panel use them: no camera where Windows doesn't tell.
    fn shown(&self) -> Opts {
        Opts { camera: self.o.camera && !self.blind, ..self.o }
    }

    /// The microphone's users changed: wait to check Windows' records while it's in use, if they
    /// still need checking (the camera is watched and nothing is known yet).
    fn mic_changed(&mut self) {
        if self.now.mic_apps.is_empty() {
            self.probe_at = None;
        } else if self.probe_at.is_none() && self.cam.is_some() && !self.kept && !self.blind {
            self.probe_at = Some(Instant::now() + PROBE);
        }
    }

    fn build(&mut self) {
        let (items, w) = card(&self.now, self.shown(), self.sz);
        let mut n = vec![self.sz, items.len() as f32];
        for it in &items {
            n.extend_from_slice(it);
        }
        self.view = data(w, &[], &n);
    }

    /// The microphone is on the card: its click mutes / unmutes it.
    fn mic_on_card(&self) -> bool {
        self.o.mic && (self.o.always || !self.now.mic_apps.is_empty()) && self.now.mic_muted.is_some()
    }

    /// Mute or unmute the microphone in use (else the default), as the tray's microphone icon does:
    /// off the UI thread (COM); `Event::Sound` then confirms it. Shown at once.
    fn toggle_mic(&mut self) -> bool {
        let Some(m) = self.now.mic_muted else { return false };
        let on = !m;
        self.now.mic_muted = Some(on);
        if !self.demo {
            std::thread::spawn(move || volume::sound_set(volume::Target::Mic, None, None, Some(on)));
        }
        self.build();
        true
    }

    /// The pointer came onto the card or the panel: read the camera's records again, unless just done.
    fn pointed(&mut self) {
        if let Some(c) = &self.cam
            && self.poked.is_none_or(|t| t.elapsed() >= FRESH)
        {
            c.refresh();
            self.poked = Some(Instant::now());
        }
    }

    /// The panel's microphone and camera sections are shown.
    fn parts(&self) -> (bool, bool) {
        // The camera's section stays where Windows doesn't tell, to say so.
        (self.o.mic && self.o.h_mic, self.o.camera && self.o.h_camera)
    }

    /// The footer's link opens the microphone's privacy page: its section is shown, or only it is
    /// watched; else the camera's.
    fn mic_page(&self) -> bool {
        let (mic, cam) = self.parts();
        mic || (!cam && self.o.mic)
    }
}

impl Widget for PrivacyW {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        self.o = parse(&inst.opts);
        self.es = is_es(&s.lang);
        self.sz = (scale(s) * 0.5).round();
        if self.demo {
            self.now = sample(self.es);
        } else {
            // The microphone: `Event::Sound` from here on (the tray may have started its thread
            // long ago: its first state went out then), and the state now, read on a worker.
            if self.o.mic && !self.asked {
                self.asked = true;
                let first = self.first.clone();
                std::thread::spawn(move || {
                    if let Some(s) = volume::sound_state(false) {
                        first.put(s);
                    }
                });
            }
            if !self.o.camera || self.blind {
                self.cam = None;
                self.now.cam_apps.clear();
            } else if self.cam.is_none() {
                let cams = self.cams.clone();
                self.cam = privacy::watch_camera(move |apps| cams.put(apps));
            }
        }
        self.build();
    }

    fn view(&self) -> WData {
        self.view.clone()
    }

    fn on_event(&mut self, ev: &Event) -> bool {
        let Event::Sound(n) = ev else { return false };
        if self.demo {
            return false;
        }
        self.heard = true;
        if n.mic_apps == self.now.mic_apps && n.mic_muted == self.now.mic_muted {
            return false;
        }
        self.now.mic_apps = n.mic_apps.clone();
        self.now.mic_muted = n.mic_muted;
        self.mic_changed();
        self.build();
        true
    }

    fn next_wake(&self) -> Option<Instant> {
        [self.first.due(), self.cams.due(), self.probe.due(), self.probe_at].into_iter().flatten().min()
    }

    fn on_wake(&mut self) -> bool {
        let mut changed = false;
        if let Some(s) = self.first.take()
            && !self.heard
            && (s.mic_apps != self.now.mic_apps || s.mic_muted != self.now.mic_muted)
        {
            self.now.mic_apps = s.mic_apps;
            self.now.mic_muted = s.mic_muted;
            self.mic_changed();
            changed = true;
        }
        // An app has used the microphone long enough: does Windows record it?
        if self.probe_at.is_some_and(|t| t <= Instant::now()) {
            self.probe_at = None;
            if !self.now.mic_apps.is_empty() && self.cam.is_some() {
                let probe = self.probe.clone();
                std::thread::spawn(move || probe.put(privacy::records_kept()));
            }
        }
        if let Some(kept) = self.probe.take() {
            if kept {
                self.kept = true;
            } else if !self.blind {
                self.blind = true;
                self.cam = None;
                self.now.cam_apps.clear();
                changed = true;
            }
        }
        // A late one from a watch since dropped (camera turned off) is ignored.
        if let Some(apps) = self.cams.take()
            && self.cam.is_some()
            && apps != self.now.cam_apps
        {
            self.now.cam_apps = apps;
            changed = true;
        }
        if changed {
            self.build();
        }
        changed
    }

    fn input(&mut self, ev: WIn) -> bool {
        match ev {
            WIn::Move(..) => {
                self.pointed();
                false
            }
            WIn::Up(Button::Left, ..) if self.mic_on_card() => self.toggle_mic(),
            _ => false,
        }
    }

    fn pop(&self, _room: &super::Room) -> Option<PopView> {
        let (mic, cam) = self.parts();
        let none: &[String] = &[];
        let mic_apps = if mic { self.now.mic_apps.as_slice() } else { none };
        let cam_apps = if cam { self.now.cam_apps.as_slice() } else { none };
        let link = self.o.link && (self.o.mic || self.o.camera);
        let g = layout(mic.then_some(mic_apps.len()), cam.then_some(cam_apps.len()), link);
        if g.h <= 0.0 {
            return None;
        }
        let t = tr(self.es);
        let page = if self.mic_page() { t("Microphone privacy settings", "Configuración de privacidad del micrófono") } else { t("Camera privacy settings", "Configuración de privacidad de la cámara") };
        let mut s: Vec<&str> = vec![
            t("Microphone", "Micrófono"),
            t("Camera", "Cámara"),
            page,
            t("No app is using the microphone", "Ninguna app está usando el micrófono"),
            // Never "the camera is off": what Windows records can miss an app (sources::privacy).
            if self.blind {
                t("Windows doesn't tell which apps use the camera on this PC", "Windows no indica qué apps usan la cámara en este equipo")
            } else {
                t("No app detected using the camera", "No se ha detectado ninguna app usando la cámara")
            },
        ];
        s.extend(mic_apps.iter().map(String::as_str));
        s.extend(cam_apps.iter().map(String::as_str));
        let state = match self.now.mic_muted {
            None => -1.0,
            Some(true) => 0.0,
            Some(false) => 1.0,
        };
        let n = [g.mic, g.cam, g.rule, g.foot, mic_apps.len() as f32, cam_apps.len() as f32, state];
        Some(PopView { d: data(POP_W, &s, &n), w: POP_W, h: g.h })
    }

    fn pop_input(&mut self, ev: WIn) -> bool {
        if let WIn::Move(..) = ev {
            self.pointed();
        }
        false
    }

    fn pop_action(&mut self, id: &str, _v: f32) -> bool {
        match id {
            "mic" => self.toggle_mic(),
            "settings" => {
                let uri = if self.mic_page() { MIC_SETTINGS } else { CAM_SETTINGS };
                if !self.demo {
                    lumbak_core::shell::apps::launch(uri.into());
                }
                false
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now(mic: &[&str], muted: Option<bool>, cam: &[&str]) -> Now {
        Now { mic_apps: mic.iter().map(|s| s.to_string()).collect(), mic_muted: muted, cam_apps: cam.iter().map(|s| s.to_string()).collect() }
    }

    #[test]
    fn schema_defaults() {
        let o = parse(&serde_json::Value::Null);
        assert_eq!(o, Opts { mic: true, camera: true, always: false, h_mic: true, h_camera: true, link: true });
    }

    #[test]
    fn card_layout() {
        let o = parse(&serde_json::Value::Null);
        // Nothing in use: no room, as Windows' own indicator.
        assert_eq!(card(&now(&[], Some(false), &[]), o, 16.0), (Vec::<[f32; 4]>::new(), 0.0));
        // The microphone in use, muted: 8 + 16 + 8.
        assert_eq!(card(&now(&["Video call"], Some(true), &[]), o, 16.0), (vec![[0.0, 8.0, 1.0, 0.0]], 32.0));
        // Both: the camera 8 px past the microphone.
        let both = now(&["Video call"], Some(false), &["Video call"]);
        assert_eq!(card(&both, o, 16.0), (vec![[0.0, 8.0, 0.0, 0.0], [1.0, 32.0, 0.0, 0.0]], 56.0));
        // The camera not watched: only the microphone.
        assert_eq!(card(&both, Opts { camera: false, ..o }, 16.0).1, 32.0);
        // Always shown: both, dimmed while idle; the default microphone's mute still shows.
        let always = Opts { always: true, ..o };
        assert_eq!(card(&now(&[], Some(true), &[]), always, 16.0), (vec![[0.0, 8.0, 1.0, 1.0], [1.0, 32.0, 0.0, 1.0]], 56.0));
        // Nothing watched: nothing, even always.
        assert_eq!(card(&both, Opts { mic: false, camera: false, ..always }, 16.0).1, 0.0);
    }

    #[test]
    fn panel_layout() {
        // Microphone with two apps (32 + 48), camera with none (32 + 24, its line), the footer.
        let g = layout(Some(2), Some(0), true);
        assert_eq!(g, Geo { mic: 0.0, cam: 90.0, rule: 85.0, foot: 156.0, h: 186.0 });
        // The camera hidden: no rule.
        let g = layout(Some(1), None, true);
        assert_eq!((g.cam, g.rule, g.foot, g.h), (-1.0, -1.0, 66.0, 96.0));
        // Everything hidden: no panel.
        assert_eq!(layout(None, None, false).h, 0.0);
    }
}
