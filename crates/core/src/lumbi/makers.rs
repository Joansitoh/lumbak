//! Who can think for Lumbi: the same providers as the AI widget's, each in the way it officially lets others in. One with an
//! API is asked with the key the person pasted. One that signs in through its own program has that program run, as it is, and
//! given Lumbi's tools: of its sign-in only whether there is one is looked at.
use crate::ai::{Ai, Sign};

/// The three ways APIs are asked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form { Chat, Messages, Responses }

/// How a program is talked to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Speaks {
    /// The protocol editors talk to agents with: the same for all but two.
    Acp,
    Claude, Codex,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// With what comes before `/models` and the rest.
    Api(Form, &'static str),
    /// By its name on the `PATH`, and what it is told.
    Program(Speaks, &'static str, &'static [&'static str]),
}

pub struct Maker {
    /// The AI widget's own, where it is there: it names its key too. The settings keep it.
    pub id: &'static str,
    /// The one of the AI widget's whose name and logo it has.
    like: &'static str,
    /// What it is called, if not as that one.
    name: Option<&'static str>,
    /// Where a key is made, if not where that one's is.
    page: Option<&'static str>,
    pub way: Way,
}

use Form::{Chat, Messages, Responses};
use Speaks::{Acp, Claude, Codex};
use Way::{Api, Program};

const fn same(id: &'static str, way: Way) -> Maker { Maker { id, like: id, name: None, page: None, way } }
const fn chat(id: &'static str, base: &'static str) -> Maker { same(id, Api(Chat, base)) }

/// Plans first, then APIs, and those that run on the PC. Another one is a line here.
pub static MAKERS: [Maker; 35] = [
    same("claude_cli", Program(Claude, "claude", &[])),
    same("codex_local", Program(Codex, "codex", &[])),
    // (Each session in its own process: a stop ends it whole.)
    same("antigravity", Program(Acp, "agy", &["acp", "--process-per-session"])),
    Maker { name: Some("OpenCode"), ..same("opencode_go", Program(Acp, "opencode", &["acp"])) },
    same("gemini", Program(Acp, "gemini", &["--acp"])),
    same("copilot", Program(Acp, "copilot", &["--acp", "--stdio", "--disable-builtin-mcps"])),
    same("cursor", Program(Acp, "cursor-agent", &["acp"])),
    same("grok", Program(Acp, "grok", &["--no-auto-update", "agent", "stdio"])),
    same("kimi", Program(Acp, "kimi", &["acp"])),
    // (With an ordinary key: the AI widget's are an administrator's, which run no model.)
    Maker { id: "anthropic", like: "anthropic_admin", name: None, page: Some("https://platform.claude.com/settings/keys"), way: Api(Messages, "https://api.anthropic.com/v1") },
    Maker { id: "openai", like: "openai_admin", name: None, page: Some("https://platform.openai.com/api-keys"), way: Api(Responses, "https://api.openai.com/v1") },
    Maker { id: "google", like: "gemini", name: Some("Gemini API"), page: Some("https://aistudio.google.com/apikey"), way: Api(Chat, "https://generativelanguage.googleapis.com/v1beta/openai") },
    Maker { id: "xai", like: "grok", name: Some("xAI API"), page: Some("https://console.x.ai"), way: Api(Responses, "https://api.x.ai/v1") },
    chat("openrouter", "https://openrouter.ai/api/v1"),
    chat("deepseek", "https://api.deepseek.com"),
    chat("zai", "https://api.z.ai/api/paas/v4"),
    chat("zhipu", "https://open.bigmodel.cn/api/paas/v4"),
    chat("minimax", "https://api.minimax.io/v1"),
    chat("minimax_cn", "https://api.minimaxi.com/v1"),
    chat("moonshot", "https://api.moonshot.ai/v1"),
    chat("moonshot_cn", "https://api.moonshot.cn/v1"),
    chat("huggingface", "https://router.huggingface.co/v1"),
    chat("vercel", "https://ai-gateway.vercel.sh/v1"),
    chat("deepinfra", "https://api.deepinfra.com/v1/openai"),
    chat("venice", "https://api.venice.ai/api/v1"),
    chat("poe", "https://api.poe.com/v1"),
    chat("cline", "https://api.cline.bot/api/v1"),
    chat("synthetic", "https://api.synthetic.new/openai/v1"),
    chat("chutes", "https://llm.chutes.ai/v1"),
    chat("devpass", "https://api.llmgateway.io/v1"),
    chat("zenmux", "https://zenmux.ai/api/v1"),
    chat("neuralwatt", "https://api.neuralwatt.com/v1"),
    chat("atlascloud", "https://api.atlascloud.ai/v1"),
    // (On this PC: no key, and nothing leaves it.)
    Maker { id: "ollama", like: "", name: Some("Ollama"), page: None, way: Api(Chat, "http://localhost:11434/v1") },
    Maker { id: "lmstudio", like: "", name: Some("LM Studio"), page: None, way: Api(Chat, "http://localhost:1234/v1") },
];

/// Those of the AI widget's that run models too, and that Lumbi can't use yet. (The rest have none to talk with.)
pub static SOON: [&str; 9] = ["windsurf", "jetbrains", "kiro", "zed", "amp", "factory", "kilo", "warp", "commandcode"];

impl Maker {
    pub fn of(id: &str) -> Option<&'static Maker> { MAKERS.iter().find(|m| m.id == id) }

    /// The AI widget's it is like: its logo. None: it runs on this PC.
    pub fn ai(&self) -> Option<Ai> { Ai::of(self.like) }

    pub fn name(&self) -> &'static str { self.name.or(self.ai().map(|ai| ai.source().name)).unwrap_or(self.id) }

    pub fn local(&self) -> bool { self.like.is_empty() }

    pub fn program(&self) -> bool { matches!(self.way, Program(..)) }

    /// The AI widget's whose sign-in is that of this very program, which says whether it is signed in. (Of the rest the widget goes by
    /// another app's, or by a key: only the program itself knows, when it is asked.)
    pub fn signs(&self) -> Option<Ai> {
        self.ai().filter(|_| matches!(self.id, "claude_cli" | "codex_local" | "antigravity" | "gemini" | "grok"))
    }

    /// Where its key is made, if it takes one.
    pub fn page(&self) -> Option<&'static str> {
        if self.program() || self.local() { return None }
        self.page.or(self.ai().and_then(|ai| match ai.source().sign { Sign::Key { page, .. } => Some(page), Sign::App { .. } => None }))
    }

    /// The models its program is known to take, where it doesn't list them itself.
    pub fn models(&self) -> &'static [&'static str] {
        if self.way == Program(Claude, "claude", &[]) { &["haiku", "sonnet", "opus", "fable"] } else { &[] }
    }

    /// How much that model can be told to think, least first, as its provider's documents have it. None: it can't, or it says so
    /// itself when it is asked for its models. (One that doesn't take it all the same is asked again without it.)
    pub fn levels(&self, model: &str) -> &'static [&'static str] {
        static ALL: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
        let version = |of: &str| {
            let mut figures = model.strip_prefix(of)?.split(|c: char| !c.is_ascii_digit() && c != '.').next()?.split('.').map(|n| n.parse::<u8>().unwrap_or(0));
            Some((figures.next()?, figures.next().unwrap_or(0)))
        };
        match (self.id, self.way) {
            ("claude_cli" | "copilot", _) => &ALL,
            ("codex_local", _) => &ALL[..4],
            (_, Program(..)) => &[],
            _ if model.is_empty() => &[],
            ("anthropic", _) => &ALL,
            ("openai", _) => match version("gpt-") {
                _ if model.contains("chat") => &[],
                Some((6.., _)) => &ALL,
                Some((5, 2..)) => &ALL[..4],
                None if !model.starts_with('o') => &[],
                Some((..5, _)) => &[],
                _ => &ALL[..3],
            },
            ("xai", _) => if version("grok-").is_some_and(|v| v >= (4, 6)) { &ALL[..4] } else { &ALL[..3] },
            ("deepseek", _) => &["low", "high", "max"],
            _ => &ALL[..3],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_is_there_once_and_is_asked_over_https() {
        for (i, m) in MAKERS.iter().enumerate() {
            assert!(MAKERS[..i].iter().all(|o| o.id != m.id && o.name() != m.name()), "{}", m.id);
            assert!(m.ai().is_some() || m.local(), "{}", m.id);
            match m.way {
                Api(_, base) => assert!(!base.ends_with('/') && if m.local() { base.starts_with("http://localhost:") } else { base.starts_with("https://") && m.page().is_some_and(|p| p.starts_with("https://")) }, "{}", m.id),
                Program(_, exe, _) => assert!(m.page().is_none() && exe.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')),
            }
        }
        assert!(SOON.iter().all(|id| Ai::of(id).is_some() && Maker::of(id).is_none()));
    }

    #[test]
    fn how_much_it_thinks_is_only_offered_where_it_can_be_told() {
        let last = |id, model| Maker::of(id).unwrap().levels(model).last().copied();
        assert_eq!((last("claude_cli", ""), last("codex_local", ""), last("copilot", "")), (Some("max"), Some("xhigh"), Some("max")));
        assert_eq!(["gpt-6.1-sol", "gpt-5.2", "gpt-5-mini", "o3", "gpt-4o", "gpt-4.1", "gpt-5-chat-latest", ""].map(|m| last("openai", m)), [Some("max"), Some("xhigh"), Some("high"), Some("high"), None, None, None, None]);
        assert_eq!((last("xai", "grok-4.6"), last("xai", "grok-4"), last("deepseek", "deepseek-flash"), last("antigravity", "x"), last("ollama", "qwen")), (Some("xhigh"), Some("high"), Some("max"), None, Some("high")));
    }
}
