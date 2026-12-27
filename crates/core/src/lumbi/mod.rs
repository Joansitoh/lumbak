//! A task owns one revocable ticket. Nothing a worker sends back can start a task or approve a step.
mod orders;
pub use orders::{Action, App, Level, Page, Switch, parse};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};

pub const STEPS: u8 = 12;
const LIMIT: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Phase {
    #[default]
    Idle, Listening, Thinking, Acting, Asking, Paused, Done, Failed, Stopped,
}

impl Phase {
    pub fn busy(self) -> bool {
        matches!(self, Self::Listening | Self::Thinking | Self::Acting | Self::Asking)
    }
}

/// Clones go to workers. Check again after each blocking read and just before a write.
#[derive(Clone)]
pub struct Ticket {
    revoked: Arc<AtomicBool>,
    until: Instant,
    acting: bool,
    action: Option<Arc<Action>>,
}

impl Ticket {
    pub fn allows(&self, action: &Action) -> bool { self.acting && self.action.as_deref() == Some(action) && self.live() }

    pub fn live(&self) -> bool {
        !self.revoked.load(Ordering::Acquire) && Instant::now() < self.until
    }
}

#[derive(Default)]
pub struct Task {
    phase: Phase,
    step: u8,
    ticket: Option<Ticket>,
}

impl Drop for Task {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Task {
    pub fn phase(&self) -> Phase { self.phase }
    pub fn step(&self) -> u8 { self.step }

    pub fn start(&mut self, listen: bool) -> Ticket {
        self.stop();
        self.step = 0;
        self.phase = if listen { Phase::Listening } else { Phase::Thinking };
        self.issue(Instant::now() + LIMIT, None)
    }

    fn issue(&mut self, until: Instant, action: Option<Arc<Action>>) -> Ticket {
        let ticket = Ticket { revoked: Arc::new(AtomicBool::new(false)), until, action, acting: self.phase == Phase::Acting };
        self.ticket = Some(ticket.clone());
        ticket
    }

    fn end(&mut self, phase: Phase) {
        if let Some(t) = self.ticket.take() {
            t.revoked.store(true, Ordering::Release);
        }
        self.phase = phase;
    }

    pub fn stop(&mut self) { self.end(Phase::Stopped); }

    pub fn interrupt(&mut self) {
        if matches!(self.phase, Phase::Thinking | Phase::Acting) { self.end(Phase::Paused); }
    }

    pub fn accepts(&self, t: &Ticket) -> bool {
        self.ticket.as_ref().is_some_and(|own| Arc::ptr_eq(&own.revoked, &t.revoked)) && t.live()
    }

    pub fn expire(&mut self) {
        if self.ticket.as_ref().is_some_and(|t| !t.live()) { self.stop(); }
    }

    /// Revoke the planner's ticket even when waiting for the person.
    pub fn propose(&mut self, t: &Ticket, tool: &Tool) -> Option<Ticket> {
        if !self.accepts(t) || self.phase != Phase::Thinking { return None }
        if self.step >= STEPS || !tool.allowed() {
            self.stop();
            return None;
        }
        self.step += 1;
        self.end(if tool.asks() { Phase::Asking } else { Phase::Acting });
        let action = if let Tool::Local(a) = tool { Some(Arc::new(a.clone())) } else { None };
        Some(self.issue(t.until, action))
    }

    /// Called only from the panel's own confirmation button. The asking ticket cannot be reused.
    pub fn approve(&mut self, t: &Ticket) -> Option<Ticket> {
        if self.phase != Phase::Asking || !self.accepts(t) { return None }
        self.end(Phase::Acting);
        Some(self.issue(t.until, t.action.clone()))
    }

    pub fn finish(&mut self, t: &Ticket, ok: bool) {
        if self.accepts(t) && matches!(self.phase, Phase::Acting | Phase::Thinking) {
            self.end(if ok { Phase::Done } else { Phase::Failed });
        }
    }
}

/// No shell, file, URL, credentials or approval in the vocabulary. Screen tools stay closed until
/// a trusted target can be bound. No decoder or executor may treat an unknown tool as local text.
pub enum Tool {
    Local(Action), Look, Controls, Press(u32), Click(u32, u32), Type(String), Key(Key),
    Scroll(i8), Wait(Duration), Ask(String), Done(String),
}

pub enum Key { Tab, Enter, Escape, Up, Down, Left, Right }

impl Tool {
    pub fn allowed(&self) -> bool {
        match self {
            Self::Local(action) => action.valid(),
            Self::Wait(d) => !d.is_zero() && *d <= Duration::from_secs(2),
            Self::Ask(s) | Self::Done(s) => !s.is_empty() && s.len() <= 512 && !s.chars().any(char::is_control),
            _ => false,
        }
    }

    fn asks(&self) -> bool {
        matches!(self, Self::Ask(_) | Self::Local(Action::App(App::Close, _) | Action::Web(_) | Action::Lock))
    }
}

#[cfg(test)]
mod tests;
