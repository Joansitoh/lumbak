//! The mascot as Lumbi has it, on the bar and in the head of its panel: what it plays as a task goes, the red light on it while
//! the microphone is open, and where its eyes are. One to another with no cut: each motion takes it from the pose it finds.
use super::*;
use crate::lumbi::Hearing;
use lumbak_compose::{Foothold, Halo, Puppet};
use lumbak_core::alive::{self, Beat, Trick};
use lumbak_core::gesture::{self, Gesture, Key};
use lumbak_core::lumbi::Phase;
use std::time::{Duration, Instant};

pub const EYES: Color = Color { A: 255, R: 31, G: 35, B: 43 };
pub const SLEEP: &str = include_str!("../../../../../assets/brand/transparent/sleep.svg");
/// How much of the light is seen while nobody talks: enough to know at a glance that the microphone is open.
const WAITS: f32 = 0.85;
/// How big that is, in parts of the drawing.
const LAMP: f32 = 0.19;
/// How long what it plays once has the eyes, before they go back to the pointer.
const ONCE: Duration = Duration::from_millis(1250);

const fn key(at: f32, by: (f32, f32), turn: f32, size: (f32, f32)) -> Key {
    Key::new(at, by, turn, size)
}
const REST: Key = key(0.0, (0.0, 0.0), 0.0, (1.0, 1.0));

/// What it does. Each has its own motion.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    Rests,
    /// It heard its name, and what is said now is for it.
    Listens,
    /// Somebody is saying it: its line goes as a voice does.
    Hears,
    /// It answers aloud: its mouth opens and shuts.
    Speaks,
    Thinks,
    Works,
    Asks,
    Done,
    Failed,
    Stopped,
    Paused,
}

impl Pose {
    pub fn of(phase: Phase, hearing: Hearing) -> Pose {
        match (hearing, phase) {
            (Hearing::Talking, _) => Pose::Hears,
            (Hearing::Speaks, Phase::Listening | Phase::Thinking | Phase::Asking) => Pose::Speaks,
            (Hearing::Awake, _) | (_, Phase::Listening) => Pose::Listens,
            (_, Phase::Thinking) => Pose::Thinks,
            (_, Phase::Acting) => Pose::Works,
            (_, Phase::Asking) => Pose::Asks,
            (_, Phase::Paused) => Pose::Paused,
            (_, Phase::Done) => Pose::Done,
            (_, Phase::Failed) => Pose::Failed,
            (_, Phase::Stopped) => Pose::Stopped,
            (_, Phase::Idle) => Pose::Rests,
        }
    }

    /// Its eyes may be on the pointer meanwhile, `since` it began: where the motion doesn't move them itself.
    fn looks(self, since: Duration) -> bool {
        match self {
            Pose::Rests | Pose::Hears | Pose::Speaks | Pose::Listens | Pose::Asks => true,
            Pose::Thinks | Pose::Works | Pose::Paused => false,
            Pose::Done | Pose::Failed | Pose::Stopped => since > ONCE,
        }
    }
}

/// None: it is left as it stands.
pub fn motion(pose: Pose) -> Option<Gesture<'static>> {
    match pose {
        Pose::Rests => None,
        Pose::Done => gesture::read(include_str!("../../../../../assets/brand/transparent/success.svg")),
        Pose::Failed => gesture::read(include_str!("../../../../../assets/brand/transparent/error.svg")),
        Pose::Stopped => gesture::read(include_str!("../../../../../assets/brand/transparent/click.svg")),
        Pose::Thinks => gesture::read(include_str!("../../../../../assets/brand/transparent/loading.svg")),
        // Two quick taps and a breath, its eyes down on what it does.
        Pose::Works => Some(Gesture::made(1150, true, &[
            ("face", &[key(0.0, (0.0, 0.0), -2.0, (1.0, 1.0)), key(0.12, (0.0, 1.1), 0.0, (1.06, 0.82)), key(0.25, (0.0, -1.0), 1.5, (0.98, 1.07)), key(0.38, (0.0, 1.1), 2.0, (1.06, 0.82)), key(0.55, (0.0, -0.8), 1.0, (0.98, 1.05)), key(0.75, (0.0, 0.0), -1.0, (1.0, 1.0)), key(1.0, (0.0, 0.0), -2.0, (1.0, 1.0))]),
            ("eyes", &[key(0.0, (-5.0, 1.2), 0.0, (1.0, 1.0)), key(0.4, (-3.0, 1.2), 0.0, (1.0, 1.0)), key(0.8, (-5.0, 1.2), 0.0, (1.0, 1.0)), key(1.0, (-5.0, 1.2), 0.0, (1.0, 1.0))]),
            ("lids", &[key(0.0, (0.0, 0.0), 0.0, (1.05, 0.72)), key(1.0, (0.0, 0.0), 0.0, (1.05, 0.72))]),
            ("line", &[key(0.0, (-4.0, 0.0), 0.0, (1.0, 1.0)), key(0.12, (-4.0, 0.0), 0.0, (1.8, 1.0)), key(0.25, (-4.0, 0.0), 0.0, (0.8, 1.0)), key(0.38, (-4.0, 0.0), 0.0, (1.8, 1.0)), key(0.6, (-4.0, 0.0), 0.0, (1.0, 1.0)), key(1.0, (-4.0, 0.0), 0.0, (1.0, 1.0))]),
        ])),
        // Up it comes, wide awake, and there it stays.
        Pose::Listens => Some(Gesture::made(620, false, &[
            ("face", &[REST, key(0.18, (0.0, 1.0), 0.0, (1.06, 0.78)), key(0.5, (0.0, -2.2), 0.0, (0.94, 1.2)), key(0.75, (0.0, -0.5), 0.0, (1.01, 1.04)), key(1.0, (0.0, -0.9), 0.0, (0.99, 1.1))]),
            ("lids", &[REST, key(0.18, (0.0, 0.0), 0.0, (1.1, 0.3)), key(0.5, (0.0, 0.0), 0.0, (1.15, 1.35)), key(1.0, (0.0, 0.0), 0.0, (1.12, 1.22))]),
            ("line", &[REST, key(0.3, (0.0, 0.0), 0.0, (0.5, 1.0)), key(0.6, (0.0, 0.0), 0.0, (1.5, 1.0)), key(1.0, (0.0, 0.0), 0.0, (1.15, 1.0))]),
        ])),
        Pose::Hears => Some(Gesture::made(1300, true, &[
            ("face", &[key(0.0, (0.0, -0.5), 0.0, (0.99, 1.06)), key(0.5, (0.0, -0.8), 0.0, (0.985, 1.09)), key(1.0, (0.0, -0.5), 0.0, (0.99, 1.06))]),
            ("lids", &[key(0.0, (0.0, 0.0), 0.0, (1.06, 1.12)), key(1.0, (0.0, 0.0), 0.0, (1.06, 1.12))]),
            ("line", &[key(0.0, (0.0, 0.0), 0.0, (0.8, 1.0)), key(0.15, (0.0, 0.0), 0.0, (1.6, 1.0)), key(0.3, (0.0, 0.0), 0.0, (0.9, 1.0)), key(0.48, (0.0, 0.0), 0.0, (1.45, 1.0)), key(0.62, (0.0, 0.0), 0.0, (0.6, 1.0)), key(0.8, (0.0, 0.0), 0.0, (1.3, 1.0)), key(1.0, (0.0, 0.0), 0.0, (0.8, 1.0))]),
        ])),
        Pose::Speaks => Some(Gesture::made(1700, true, &[
            ("face", &[key(0.0, (0.0, 0.0), -1.5, (1.0, 1.0)), key(0.25, (0.0, -0.7), 0.0, (0.99, 1.04)), key(0.5, (0.0, 0.0), 1.5, (1.0, 1.0)), key(0.75, (0.0, -0.7), 0.0, (0.99, 1.04)), key(1.0, (0.0, 0.0), -1.5, (1.0, 1.0))]),
            ("line", &[key(0.0, (0.0, 0.0), 0.0, (0.8, 1.0)), key(0.1, (0.0, 0.2), 0.0, (0.75, 3.2)), key(0.2, (0.0, 0.0), 0.0, (1.0, 1.2)), key(0.33, (0.0, 0.2), 0.0, (0.6, 3.6)), key(0.46, (0.0, 0.0), 0.0, (1.1, 1.0)), key(0.58, (0.0, 0.2), 0.0, (0.8, 2.6)), key(0.7, (0.0, 0.0), 0.0, (0.9, 1.0)), key(0.84, (0.0, 0.2), 0.0, (0.65, 3.4)), key(1.0, (0.0, 0.0), 0.0, (0.8, 1.0))]),
        ])),
        // Two hops for somebody to look, and then its head to a side until there is an answer.
        Pose::Asks => Some(Gesture::made(1150, false, &[
            ("face", &[REST, key(0.12, (0.0, 0.5), 0.0, (1.05, 0.9)), key(0.27, (0.0, -1.9), 6.0, (0.96, 1.12)), key(0.43, (0.0, 0.45), 0.0, (1.03, 0.9)), key(0.56, (0.0, -1.4), -5.0, (0.98, 1.09)), key(0.73, (0.0, 0.2), 1.0, (1.03, 0.95)), key(1.0, (0.0, -0.5), 5.0, (1.0, 1.0))]),
            ("lids", &[REST, key(0.25, (0.0, 0.0), 0.0, (1.1, 1.24)), key(1.0, (0.0, 0.0), 0.0, (1.06, 1.12))]),
            ("line", &[REST, key(0.25, (0.0, 0.0), 0.0, (0.4, 1.0)), key(0.43, (0.0, 0.0), 0.0, (1.0, 1.0)), key(0.57, (0.0, 0.0), 0.0, (0.4, 1.0)), key(1.0, (0.0, 0.0), 0.0, (0.6, 1.0))]),
        ])),
        Pose::Paused => Some(Gesture::made(420, false, &[
            ("face", &[REST, key(1.0, (0.0, 0.7), 0.0, (1.02, 0.9))]),
            ("lids", &[REST, key(1.0, (0.0, 0.0), 0.0, (1.15, 0.45))]),
            ("line", &[REST, key(1.0, (0.0, 0.0), 0.0, (0.6, 1.0))]),
        ])),
    }
}

/// What it does by itself now and then.
fn trick(which: Trick) -> Gesture<'static> {
    match which {
        Trick::Blink => Gesture::made(210, false, &[("lids", &[REST, key(0.4, (0.0, 0.0), 0.0, (1.15, 0.12)), key(0.55, (0.0, 0.0), 0.0, (1.15, 0.12)), key(1.0, (0.0, 0.0), 0.0, (1.0, 1.0))])]),
        Trick::Glance => Gesture::made(1700, false, &[
            ("eyes", &[REST, key(0.12, (-8.0, 0.0), 0.0, (1.0, 1.0)), key(0.5, (-8.0, 0.0), 0.0, (1.0, 1.0)), key(0.62, (0.0, -1.0), 0.0, (1.0, 1.0)), key(0.88, (0.0, -1.0), 0.0, (1.0, 1.0)), key(1.0, (0.0, 0.0), 0.0, (1.0, 1.0))]),
            ("line", &[REST, key(0.2, (-7.0, 0.0), 0.0, (1.0, 1.0)), key(0.55, (-7.0, 0.0), 0.0, (1.0, 1.0)), key(0.7, (0.0, 0.0), 0.0, (1.0, 1.0)), key(1.0, (0.0, 0.0), 0.0, (1.0, 1.0))]),
        ]),
        Trick::Stretch => Gesture::made(1500, false, &[
            ("face", &[REST, key(0.25, (0.0, 0.9), 0.0, (1.05, 0.84)), key(0.55, (0.0, -1.6), 0.0, (0.95, 1.18)), key(0.7, (0.0, -1.6), 0.0, (0.95, 1.18)), key(0.86, (0.0, 0.3), 0.0, (1.02, 0.95)), key(1.0, (0.0, 0.0), 0.0, (1.0, 1.0))]),
            ("lids", &[REST, key(0.35, (0.0, 0.0), 0.0, (1.2, 0.2)), key(0.7, (0.0, 0.0), 0.0, (1.2, 0.2)), key(0.86, (0.0, 0.0), 0.0, (1.0, 1.0)), key(1.0, (0.0, 0.0), 0.0, (1.0, 1.0))]),
            ("line", &[REST, key(0.55, (0.0, 0.0), 0.0, (1.5, 1.0)), key(1.0, (0.0, 0.0), 0.0, (1.0, 1.0))]),
        ]),
    }
}

pub struct Mascot {
    puppet: Puppet,
    /// A red light, there while the microphone is open.
    lamp: Halo,
    hearing: Hearing,
    pose: (Pose, Instant),
    /// Where it stands, in what holds it.
    seat: Foothold,
    gaze: Option<(i8, i8)>,
    asleep: bool,
}

impl Mascot {
    /// Painted for the biggest it will be, `side` px across.
    pub fn new(painter: &Painter, side: f32, scale: f32, seat: Foothold, phase: Phase, hearing: Hearing) -> Result<Self> {
        let sleep = gesture::read(SLEEP).expect("our own drawing");
        let puppet = Puppet::tended(painter, side, EYES, seat, &sleep)?;
        let lamp = puppet.lamp(painter, (LAMP * side).max(6.0 * scale), super::OPEN.into())?;
        let mut it = Self { puppet, lamp, hearing: Hearing::Off, pose: (Pose::Rests, Instant::now()), seat, gaze: None, asleep: false };
        it.be(phase, hearing)?;
        Ok(it)
    }

    pub fn puppet(&self) -> &Puppet {
        &self.puppet
    }

    /// As Lumbi is now. Nothing is told to the compositor but what is another than before.
    pub fn be(&mut self, phase: Phase, hearing: Hearing) -> Result<()> {
        let pose = Pose::of(phase, hearing);
        // (With Windows' animations off nothing moves by itself: the light comes and goes, brighter when it is for us.)
        let moves = lumbak_compose::idles();
        if self.hearing != hearing {
            let was = std::mem::replace(&mut self.hearing, hearing);
            self.lamp.show(match hearing {
                Hearing::Off => 0.0,
                Hearing::Waiting | Hearing::Speaks => WAITS,
                Hearing::Talking | Hearing::Awake => 1.0,
            })?;
            if moves {
                self.lamp.swell(match hearing {
                    Hearing::Off | Hearing::Waiting | Hearing::Speaks => None,
                    Hearing::Talking => Some((1.3, 620)),
                    Hearing::Awake => Some((1.18, 1500)),
                })?;
                if hearing == Hearing::Awake && was != Hearing::Talking {
                    self.lamp.ripple((1.0, 2.8), 700)?;
                }
            }
        }
        if self.pose.0 != pose {
            self.pose = (pose, Instant::now());
            if self.asleep || !pose.looks(Duration::ZERO) {
                self.look(None)?;
            }
            if std::mem::take(&mut self.asleep) {
                self.puppet.doze(false)?;
            }
            if moves {
                self.puppet.play(motion(pose).as_ref())?;
            }
        }
        Ok(())
    }

    /// What it does by itself: `at` is the pointer, in px at 100 % from it.
    pub fn lives(&mut self, beat: Beat, at: (f32, f32)) -> Result<()> {
        let settled = self.pose.0.looks(self.pose.1.elapsed());
        self.look((beat.looks && !beat.asleep && settled).then(|| alive::gaze(at)))?;
        if std::mem::replace(&mut self.asleep, beat.asleep) != beat.asleep {
            self.puppet.doze(beat.asleep)?;
        }
        match beat.trick.filter(|_| settled) {
            Some(which) => self.puppet.react(&trick(which), 0),
            None => Ok(()),
        }
    }

    fn look(&mut self, to: Option<(i8, i8)>) -> Result<()> {
        if std::mem::replace(&mut self.gaze, to) == to {
            return Ok(());
        }
        self.puppet.look(to.map(|(x, y)| (f32::from(x) / f32::from(alive::ACROSS), f32::from(y) / f32::from(alive::UP))))
    }

    /// It stands there from now on, and goes as what it stands on does.
    pub fn sits(&mut self, seat: Foothold, swing: Swing) -> Result<()> {
        if std::mem::replace(&mut self.seat, seat) == seat { Ok(()) } else { self.puppet.ride(seat, swing) }
    }
}
