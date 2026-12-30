//! What the pills of the load and of the AI's plans tell, and what only their panels do.
use super::*;

/// How many of the AI's providers the pill has room for. (The panel has it for all.)
pub const PILL: usize = 4;

impl Settings {
    /// The load's values that go on the pill, in their order. One always does while there are any: the click that opens the history
    /// is on it; and all do with no history to tell the rest.
    pub fn load_pill(&self) -> Vec<Load> {
        let pill: Vec<Load> = self.load_values.iter().copied().filter(|load| !self.load_panel.contains(load)).collect();
        match self.load_values.first() {
            _ if !self.load_history => self.load_values.clone(),
            Some(first) if pill.is_empty() => vec![*first],
            _ => pill,
        }
    }

    /// Those go on the pill if none of them did, and off it if one did; but not the last there.
    pub fn load_turn(&mut self, of: &[Load]) {
        let mut pill = self.load_pill();
        if pill.iter().any(|load| of.contains(load)) {
            pill.retain(|load| !of.contains(load));
        } else {
            pill.extend(of);
        }
        if !pill.is_empty() {
            self.load_panel = self.load_values.iter().copied().filter(|load| !pill.contains(load)).collect();
        }
    }

    /// Those of the AI's providers that go on the pill, in their order.
    pub fn ai_pill(&self) -> Vec<Ai> {
        self.ai_providers.iter().copied().filter(|ai| !self.ai_panel.contains(ai)).take(PILL).collect()
    }

    /// Another of the AI's providers, after those there are: on the pill too, while there is room.
    pub fn ai_add(&mut self, ai: Ai) {
        if self.ai_providers.contains(&ai) {
            return;
        }
        self.ai_panel.retain(|a| *a != ai);
        if self.ai_pill().len() == PILL {
            self.ai_panel.push(ai);
        }
        self.ai_providers.push(ai);
    }

    pub fn ai_remove(&mut self, ai: Ai) {
        self.ai_providers.retain(|a| *a != ai);
        self.ai_panel.retain(|a| *a != ai);
        self.ai_names.retain(|a| a.0 != ai);
    }

    /// The name the user gave that account.
    pub fn ai_name(&self, ai: Ai) -> Option<&str> {
        self.ai_names.iter().find(|a| a.0 == ai).map(|a| &*a.1)
    }

    /// The user calls it that from now on; or by no name, with nothing in it.
    pub fn ai_call(&mut self, ai: Ai, name: &str) {
        self.ai_names.retain(|a| a.0 != ai);
        self.ai_names.extend(ai::called(name).map(|name| (ai, name)));
    }

    /// What it is told by: its provider's name, with the user's own for it; or, without one, with its number, if another of that
    /// provider's is there. (The first goes by the provider's name alone.)
    pub fn ai_told(&self, ai: Ai) -> String {
        let name = ai.source().name;
        let other = self.ai_providers.iter().any(|a| *a != ai && a.place() == ai.place());
        match self.ai_name(ai) {
            Some(own) => format!("{name} {own}"),
            None if other && ai.number() > 1 => format!("{name} {}", ai.number()),
            None => name.to_string(),
        }
    }

    /// One place up in their order. The first has none above it.
    pub fn ai_up(&mut self, ai: Ai) {
        up(&mut self.ai_providers, ai);
    }

    /// On the pill if it was not, while there is room; and off it if it was.
    pub fn ai_turn(&mut self, ai: Ai) {
        let pill = self.ai_pill();
        if pill.contains(&ai) {
            self.ai_panel.push(ai);
        } else if pill.len() < PILL {
            self.ai_panel.retain(|a| *a != ai);
        }
    }
}
