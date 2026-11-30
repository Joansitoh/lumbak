//! The media widget's options: index.ts' defaults and `migrate`, key by key.
use crate::widgets::opts::{flag, num, st};
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Format {
    Cover,
    Compact,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Place {
    Beside,
    Below,
    Replace,
    Behind,
    None,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Style {
    Bars,
    Classic,
    Wave,
    Line,
    Dots,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Col {
    Accent,
    Cover,
    Text,
    Rainbow,
    Custom,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Click {
    None,
    PlayPause,
    Next,
    Previous,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum HPlace {
    Middle,
    Bottom,
    Behind,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Layout {
    Row,
    Stack,
}

/// One visualizer's settings: the card's (`viz`) or the hover card's (`hover.viz`). `place` and
/// `width` are the card's only; `height` is % of the bar in the card and px in the hover card.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Viz {
    pub(super) on: bool,
    pub(super) place: Place,
    pub(super) style: Style,
    pub(super) color: Col,
    pub(super) custom: [u8; 3],
    pub(super) bands: usize,
    pub(super) gain: f32,
    pub(super) smooth: f32,
    pub(super) fps: u32,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) opacity: f32,
}

impl Viz {
    pub(super) fn card() -> Viz {
        Viz { on: true, place: Place::Beside, style: Style::Wave, color: Col::Accent, custom: [0xff, 0x5f, 0xa2], bands: 24, gain: 1.0, smooth: 0.5, fps: 30, width: 90.0, height: 70.0, opacity: 100.0 }
    }

    pub(super) fn hover() -> Viz {
        Viz { height: 28.0, opacity: 85.0, ..Viz::card() }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Hover {
    pub(super) layout: Layout,
    pub(super) width: f32,
    pub(super) cover: bool,
    pub(super) cover_size: f32,
    pub(super) cover_radius: f32,
    pub(super) title: bool,
    pub(super) title_lines: usize,
    pub(super) artist: bool,
    pub(super) album: bool,
    pub(super) app: bool,
    pub(super) progress: bool,
    pub(super) time: bool,
    pub(super) buttons: [bool; 3],
    pub(super) btn_size: f32,
    pub(super) backdrop: bool,
    pub(super) backdrop_op: f32,
    pub(super) viz_place: HPlace,
    pub(super) viz: Viz,
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Opts {
    pub(super) format: Format,
    pub(super) max_width: f32,
    pub(super) progress: bool,
    pub(super) show_app: bool,
    pub(super) idle_hide: bool,
    pub(super) show_title: bool,
    pub(super) show_artist: bool,
    pub(super) show_cover: bool,
    /// % of the cover's size; `None` = automatic.
    pub(super) cover_radius: Option<f32>,
    pub(super) scroll: bool,
    /// Master switch of the card's transport buttons (any format); `buttons` is which of them.
    pub(super) btn_on: bool,
    pub(super) buttons: [bool; 3],
    pub(super) click: Click,
    /// The popover is on (`opts.pop`, handled by the dock): no levels are captured for it otherwise.
    pub(super) pop: bool,
    pub(super) viz: Viz,
    pub(super) hover: Hover,
}

pub(super) fn btns(v: Option<&Value>) -> [bool; 3] {
    let z = Value::Null;
    let v = v.unwrap_or(&z);
    [flag(v, "prev", true), flag(v, "play", true), flag(v, "next", true)]
}

/// A visualizer's keys over `d`, key by key: a wrong type keeps the default.
pub(super) fn parse_viz(vz: &Value, d: &Viz) -> Viz {
    Viz {
        on: flag(vz, "on", d.on),
        place: match st(vz, "place") {
            Some("beside") => Place::Beside,
            Some("below") => Place::Below,
            Some("replace") => Place::Replace,
            Some("behind") => Place::Behind,
            Some("none") => Place::None,
            _ => d.place,
        },
        style: style_of(st(vz, "style"), d.style),
        color: match st(vz, "color") {
            Some("accent") => Col::Accent,
            Some("cover") => Col::Cover,
            Some("text") => Col::Text,
            Some("rainbow") => Col::Rainbow,
            Some("custom") => Col::Custom,
            _ => d.color,
        },
        custom: st(vz, "custom").and_then(crate::apps::hex).map_or(d.custom, |c| [c.red(), c.green(), c.blue()]),
        bands: num(vz, "bands", d.bands as f32, 1.0, 128.0) as usize,
        gain: num(vz, "gain", d.gain, 0.5, 2.5),
        smooth: num(vz, "smooth", d.smooth, 0.0, 1.0),
        fps: num(vz, "fps", d.fps as f32, 1.0, 60.0) as u32, // the backend pushes 60 at most
        width: num(vz, "width", d.width, 1.0, 2000.0),
        height: num(vz, "height", d.height, 1.0, 400.0),
        opacity: num(vz, "opacity", d.opacity, 0.0, 100.0),
    }
}

/// The saved options over the defaults, key by key (`migrate`): a wrong type keeps the default.
/// Old shapes: the card's `viz.popover` and the hover card sharing the card's waves (the hover's
/// own `hover.viz` starts from them), and the first "waves" format.
pub(super) fn parse(o: &Value) -> Opts {
    let z = Value::Null;
    let mut v = parse_viz(o.get("viz").unwrap_or(&z), &Viz::card());
    let mut format = match st(o, "format") {
        Some("cover") => Format::Cover,
        _ => Format::Compact,
    };
    // The first visualizer was a "waves" format with only a style switch.
    if st(o, "format") == Some("waves") {
        format = Format::Compact;
        v.place = Place::Replace;
        v.style = style_of(st(o, "waveStyle"), Style::Wave);
    }
    let hz = o.get("hover").unwrap_or(&z);
    let hvz = hz.get("viz");
    let mut hd = Viz::hover();
    if hvz.is_none() {
        let popover = flag(o.get("viz").unwrap_or(&z), "popover", true);
        hd = Viz { on: v.on && popover, style: v.style, color: v.color, custom: v.custom, bands: v.bands, gain: v.gain, smooth: v.smooth, fps: v.fps, ..hd };
    }
    let hover = Hover {
        layout: if st(hz, "layout") == Some("stack") { Layout::Stack } else { Layout::Row },
        width: num(hz, "width", 276.0, 180.0, 600.0),
        cover: flag(hz, "cover", true),
        cover_size: num(hz, "coverSize", 72.0, 24.0, 300.0),
        cover_radius: num(hz, "coverRadius", 10.0, 0.0, 150.0),
        title: flag(hz, "title", true),
        title_lines: num(hz, "titleLines", 2.0, 1.0, 3.0).round() as usize,
        artist: flag(hz, "artist", true),
        album: flag(hz, "album", true),
        app: flag(hz, "app", true),
        progress: flag(hz, "progress", true),
        time: flag(hz, "time", true),
        buttons: btns(hz.get("buttons")),
        btn_size: num(hz, "btnSize", 20.0, 10.0, 48.0),
        backdrop: flag(hz, "backdrop", true),
        backdrop_op: num(hz, "backdropOpacity", 35.0, 0.0, 100.0) / 100.0,
        viz_place: match hvz.and_then(|h| st(h, "place")) {
            Some("bottom") => HPlace::Bottom,
            Some("behind") => HPlace::Behind,
            _ => HPlace::Middle,
        },
        viz: parse_viz(hvz.unwrap_or(&z), &hd),
    };
    Opts {
        format,
        max_width: num(o, "maxWidth", 180.0, 40.0, 1000.0),
        progress: flag(o, "progress", true),
        show_app: flag(o, "showApp", false),
        idle_hide: st(o, "idle") == Some("hide"),
        show_title: flag(o, "showTitle", true),
        show_artist: flag(o, "showArtist", true),
        show_cover: flag(o, "showCover", true),
        cover_radius: o.get("coverRadius").and_then(Value::as_f64).map(|x| (x as f32).clamp(0.0, 50.0)),
        scroll: st(o, "textOverflow") == Some("scroll"),
        // Old saves had no `on`: the buttons were the Controls format's.
        // ("controls" is compact now: the buttons switch does it in every format.)
        btn_on: { let ctl = st(o, "format") == Some("controls"); o.get("buttons").map_or(ctl, |b| flag(b, "on", ctl)) },
        buttons: btns(o.get("buttons")),
        click: match st(o, "click") {
            Some("playpause") => Click::PlayPause,
            Some("next") => Click::Next,
            Some("previous") => Click::Previous,
            _ => Click::None,
        },
        pop: flag(o, "pop", true),
        viz: v,
        hover,
    }
}

pub(super) fn style_of(s: Option<&str>, d: Style) -> Style {
    match s {
        Some("bars") => Style::Bars,
        Some("classic") => Style::Classic,
        Some("wave") => Style::Wave,
        Some("line") => Style::Line,
        Some("dots") => Style::Dots,
        _ => d,
    }
}

/// Only the cover is shown on the card (Cover style, or no text line is on): the cover layout.
pub(super) fn cover_like(o: &Opts) -> bool {
    o.format == Format::Cover || !(o.show_title || o.show_artist || o.show_app)
}

/// `vizPlace`: where the waves really go; "below"/"replace" have no text to sit by in the cover layout.
pub(super) fn vplace(o: &Opts) -> Option<Place> {
    match o.viz.place {
        _ if !o.viz.on => None,
        Place::None => None,
        Place::Below | Place::Replace if cover_like(o) => Some(Place::Beside),
        p => Some(p),
    }
}
