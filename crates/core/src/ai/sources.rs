//! The table of the providers: who they are, how the user is signed in to each, and how each is asked. The pill, the panel
//! and the settings know them by this and nothing else.
//!
//! **Another one** is a line here, what reads its answer in `readers.rs` with a made-up one in its tests, and its logo in
//! `logos.rs`. Its id is kept in the user's settings, and names its key in Windows' vault: it never changes.
use super::readers::*;
use super::{Account, Fail, Got, Key, Limit, Net, Unit, logos};

/// One of the user's accounts with a provider: whose, by its place in [`SOURCES`], and which of theirs, from 1. (The settings
/// keep its id: "openrouter" is the first, and "openrouter:2" the second.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ai {
    place: u8,
    number: u8,
}

/// As many accounts as there may be with one provider.
pub const ACCOUNTS: u8 = 9;

pub struct Source {
    pub id: &'static str,
    pub name: &'static str,
    /// A plan, or what an app may use; else what an API has cost, or has left.
    pub plan: bool,
    pub logo: &'static str,
    /// The logo's colour, if it has its own; else it is the text's.
    pub tint: Option<u32>,
    pub sign: Sign,
    /// It isn't asked again before these seconds.
    pub every: u32,
    pub(super) how: How,
}

/// How the user is signed in.
pub enum Sign {
    /// In a program that keeps its sign-in on this PC: what it is called, where it keeps it, and what that says. Each place's
    /// text comes in the same order; one that isn't there is none.
    App { app: &'static str, places: &'static [Place], read: Read },
    /// By a key they paste, made at this page. One program keeps the same key where it says: that one does until there is
    /// another.
    Key { page: &'static str, kept: Option<(Place, [&'static str; 2])> },
}

pub type Read = fn(&[Option<String>], i64) -> (Account, Result<Key, Fail>);

/// Where another program keeps something. It is only ever read.
pub enum Place {
    /// A file, in the folder this variable of the user's says or, without it, in this one of theirs.
    File(&'static str, &'static str, &'static str),
    /// What a program made from VS Code keeps by a name, in its folder of the user's `AppData`.
    Vscode(&'static str, &'static str),
    /// Windows' vault: the name and the secret, with a space between.
    Vault(&'static str),
    /// The newest of a file that each folder of these ones of `AppData` may have.
    Newest(&'static [&'static str], &'static str),
}

pub(super) enum How {
    /// At this address, with the key as nearly all of them take it; and what reads the answer.
    Bearer(&'static str, Reader),
    /// Its own way.
    Own(fn(&Key, &Net) -> Got),
    /// By its own program, which is run and asked: nobody has a key to ask with (`lumbak_platform::claude`).
    Program,
}

const USER: &str = "USERPROFILE";

const fn keyed(id: &'static str, name: &'static str, plan: bool, logo: &'static str, tint: Option<u32>, page: &'static str, how: How) -> Source {
    Source { id, name, plan, logo, tint, sign: Sign::Key { page, kept: None }, every: 60, how }
}

#[expect(clippy::too_many_arguments, reason = "a row of the table below, and nobody else's")]
const fn app(id: &'static str, name: &'static str, logo: &'static str, tint: Option<u32>, app: &'static str, places: &'static [Place], read: Read, how: How) -> Source {
    Source { id, name, plan: true, logo, tint, sign: Sign::App { app, places, read }, every: 60, how }
}

use How::{Bearer, Own};
use Place::{File, Newest, Vault, Vscode};

/// In the order they are offered: plans and apps, then APIs, the best known first.
pub static SOURCES: [Source; 45] = [
    // (Its program is some seconds at it, and so it is asked seldom. Of what it keeps nothing is read.)
    Source { every: 900, ..app("claude_cli", "Claude", logos::CLAUDE, Some(0xd97757), "Claude Code", &[], kept, How::Program) },
    app("codex_local", "Codex", logos::OPENAI, None, "Codex", &[File("CODEX_HOME", ".codex", "auth.json")], codex, Own(ask_codex)),
    app("cursor", "Cursor", logos::CURSOR, None, "Cursor", &[Vscode("Cursor", "cursorAuth/accessToken"), Vscode("Cursor", "cursorAuth/cachedEmail"), Vscode("Cursor", "cursorAuth/stripeMembershipType")], cursor, Own(ask_cursor)),
    app("copilot", "Copilot", logos::COPILOT, None, "GitHub Copilot", &[File("LOCALAPPDATA", "AppData/Local", "github-copilot/apps.json"), File("LOCALAPPDATA", "AppData/Local", "github-copilot/hosts.json")], copilot, Own(ask_copilot)),
    // (Its command line keeps its sign-in in the file, and its app in the vault.)
    Source { every: 300, ..app("antigravity", "Antigravity", logos::ANTIGRAVITY, Some(0x3186ff), "Antigravity", &[File(USER, "", ".gemini/antigravity-cli/antigravity-oauth-token"), Vault("gemini:antigravity")], antigravity, Own(ask_antigravity)) },
    app("gemini", "Gemini", logos::GEMINI, Some(0x4285f4), "Gemini CLI", &[File(USER, "", ".gemini/oauth_creds.json")], gemini, Own(ask_gemini)),
    app("grok", "Grok", logos::GROK, None, "Grok Build", &[File("GROK_HOME", ".grok", "auth.json")], grok, Own(ask_grok)),
    app("windsurf", "Windsurf", logos::WINDSURF, Some(0x09b6a2), "Windsurf", &[Vscode("Windsurf", "windsurf.settings.cachedPlanInfo")], kept, Own(|key, net| net.read(&key.token, windsurf))),
    app("zed", "Zed", logos::ZED, None, "Zed", &[Vault("zed:url=https://zed.dev")], kept, Own(ask_zed)),
    app("jetbrains", "JetBrains AI", logos::JETBRAINS, None, "JetBrains AI Assistant", &[Newest(&["JetBrains", "Google"], "options/AIAssistantQuotaManager2.xml")], kept, Own(|key, _| jetbrains(&key.token))),
    app("kiro", "Kiro", logos::KIRO, Some(0x9046ff), "Kiro", &[File(USER, "", ".aws/sso/cache/kiro-auth-token.json")], kiro, Own(ask_kiro)),
    Source {
        sign: Sign::Key { page: "https://opencode.ai/auth", kept: Some((File(USER, "", ".local/share/opencode/auth.json"), ["opencode-go", "key"])) },
        ..keyed("opencode_go", "OpenCode Go", true, logos::OPENCODE, None, "", Bearer("https://opencode.ai/zen/go/v1/usage", opencode))
    },
    keyed("zai", "Z.ai", true, logos::ZAI, None, "https://z.ai/manage-apikey/apikey-list", Bearer("https://api.z.ai/api/monitor/usage/quota/limit", zai)),
    keyed("zhipu", "Zhipu GLM", true, logos::ZHIPU, None, "https://bigmodel.cn/usercenter/proj-mgmt/apikeys", Bearer("https://open.bigmodel.cn/api/monitor/usage/quota/limit", zai)),
    keyed("kimi", "Kimi", true, logos::KIMI, None, "https://www.kimi.com/code/console", Bearer("https://api.kimi.com/coding/v1/usages", kimi)),
    keyed("minimax", "MiniMax", true, logos::MINIMAX, Some(0xf23f5d), "https://platform.minimax.io/console/keys", Bearer("https://api.minimax.io/v1/token_plan/remains", minimax)),
    keyed("minimax_cn", "MiniMax (China)", true, logos::MINIMAX, Some(0xf23f5d), "https://platform.minimax.cn/console/keys", Bearer("https://api.minimaxi.com/v1/token_plan/remains", minimax)),
    keyed("amp", "Amp", true, logos::AMP, Some(0xf34e3f), "https://ampcode.com/settings", Own(ask_amp)),
    keyed("factory", "Factory Droid", true, logos::FACTORY, None, "https://app.factory.ai/settings/api-keys", Bearer("https://api.factory.ai/api/billing/limits", factory)),
    Source {
        sign: Sign::Key { page: "https://app.kilo.ai/profile", kept: Some((File(USER, "", ".local/share/kilo/auth.json"), ["kilo", "access"])) },
        // (What is asked, twice {"json":null}, goes in the address.)
        ..keyed("kilo", "Kilo Code", true, logos::KILO, Some(0xf8d774), "", Bearer("https://app.kilo.ai/api/trpc/user.getCreditBlocks,kiloPass.getState?batch=1&input=%7B%220%22%3A%7B%22json%22%3Anull%7D%2C%221%22%3A%7B%22json%22%3Anull%7D%7D", kilo))
    },
    keyed("cline", "Cline", true, logos::CLINE, None, "https://app.cline.bot/dashboard/account?tab=api-keys", Bearer("https://api.cline.bot/api/v1/users/me/plan/usage-limits", cline)),
    keyed("warp", "Warp", true, logos::WARP, None, "https://app.warp.dev/settings", Own(ask_warp)),
    keyed("synthetic", "Synthetic", true, logos::SYNTHETIC, None, "https://synthetic.new/user-settings/api", Bearer("https://api.synthetic.new/v2/quotas", synthetic)),
    keyed("chutes", "Chutes", true, logos::CHUTES, None, "https://chutes.ai/app/api", Bearer("https://api.chutes.ai/users/me/subscription_usage", chutes)),
    keyed("commandcode", "Command Code", true, logos::COMMANDCODE, None, "https://commandcode.ai/settings", Bearer("https://api.commandcode.ai/alpha/billing/credits", commandcode)),
    keyed("devpass", "DevPass", true, logos::DEVPASS, None, "https://llmgateway.io/dashboard", Bearer("https://api.llmgateway.io/v1/key", devpass)),
    keyed("zenmux", "ZenMux", true, logos::ZENMUX, None, "https://zenmux.ai/platform/management", Bearer("https://zenmux.ai/api/v1/management/subscription/detail", zenmux)),
    keyed("neuralwatt", "Neuralwatt", true, logos::NEURALWATT, Some(0xfacc15), "https://portal.neuralwatt.com", Bearer("https://api.neuralwatt.com/v1/quota", neuralwatt)),
    keyed("anthropic_admin", "Anthropic API", false, logos::ANTHROPIC, None, "https://platform.claude.com/settings/admin-keys", Own(ask_anthropic)),
    keyed("openai_admin", "OpenAI API", false, logos::OPENAI, None, "https://platform.openai.com/settings/organization/admin-keys", Own(ask_openai)),
    keyed("openrouter", "OpenRouter", false, logos::OPENROUTER, None, "https://openrouter.ai/settings/keys", Own(ask_openrouter)),
    keyed("deepseek", "DeepSeek", false, logos::DEEPSEEK, Some(0x4d6bfe), "https://platform.deepseek.com/api_keys", Bearer("https://api.deepseek.com/user/balance", deepseek)),
    keyed("moonshot", "Moonshot", false, logos::MOONSHOT, None, "https://platform.kimi.ai/console/api-keys", Bearer("https://api.moonshot.ai/v1/users/me/balance", |all, _| moonshot(all, Unit::Usd))),
    keyed("moonshot_cn", "Moonshot (China)", false, logos::MOONSHOT, None, "https://platform.kimi.com/console/api-keys", Bearer("https://api.moonshot.cn/v1/users/me/balance", |all, _| moonshot(all, Unit::Cny))),
    keyed("huggingface", "Hugging Face", false, logos::HUGGINGFACE, Some(0xff9d0b), "https://huggingface.co/settings/tokens", Own(ask_huggingface)),
    keyed("vercel", "Vercel AI Gateway", false, logos::VERCEL, None, "https://vercel.com/d?to=%2F%5Bteam%5D%2F%7E%2Fai%2Fapi-keys", Bearer("https://ai-gateway.vercel.sh/v1/credits", vercel)),
    keyed("elevenlabs", "ElevenLabs", false, logos::ELEVENLABS, None, "https://elevenlabs.io/app/settings/api-keys", Own(ask_elevenlabs)),
    keyed("deepgram", "Deepgram", false, logos::DEEPGRAM, None, "https://console.deepgram.com", Own(ask_deepgram)),
    keyed("fal", "fal", false, logos::FAL, None, "https://fal.ai/dashboard/keys", Own(ask_fal)),
    keyed("deepinfra", "DeepInfra", false, logos::DEEPINFRA, None, "https://deepinfra.com/dash/keys", Bearer("https://api.deepinfra.com/payment/checklist?compute_owed=true", deepinfra)),
    keyed("venice", "Venice", false, logos::VENICE, None, "https://venice.ai/settings/api", Bearer("https://api.venice.ai/api/v1/billing/balance", venice)),
    keyed("poe", "Poe", false, logos::POE, None, "https://poe.com/api/keys", Bearer("https://api.poe.com/usage/current_balance", poe)),
    keyed("tavily", "Tavily", false, logos::TAVILY, None, "https://app.tavily.com/home", Bearer("https://api.tavily.com/usage", tavily)),
    keyed("linkup", "Linkup", false, logos::LINKUP, None, "https://app.linkup.so", Bearer("https://api.linkup.so/v1/credits/balance", linkup)),
    keyed("atlascloud", "Atlas Cloud", false, logos::ATLASCLOUD, None, "https://www.atlascloud.ai/console/api-keys", Bearer("https://api.atlascloud.ai/public/v1/balance", atlascloud)),
];

impl Ai {
    pub const CLAUDE: Ai = Ai { place: 0, number: 1 };
    pub const CODEX: Ai = Ai { place: 1, number: 1 };
    pub const ANTIGRAVITY: Ai = Ai { place: 4, number: 1 };

    /// The first account of every provider.
    pub fn all() -> impl Iterator<Item = Ai> {
        (0..SOURCES.len() as u8).map(|place| Ai { place, number: 1 })
    }

    /// The one with that id, or with the name its provider had in the settings of the first copies.
    pub fn of(id: &str) -> Option<Ai> {
        let (id, number) = match id.split_once(':') {
            None => (id, 1),
            Some((id, number)) => match number.as_bytes() {
                [n @ b'1'..=b'9'] => (id, n - b'0'),
                _ => return None,
            },
        };
        let id = match id {
            "claude" => "claude_cli",
            "codex" => "codex_local",
            id => id,
        };
        let first = Ai::all().find(|ai| ai.source().id == id)?;
        (number == 1 || first.several()).then_some(Ai { number, ..first })
    }

    /// What the settings know it by, and Windows' vault its key.
    pub fn id(self) -> String {
        let id = self.source().id;
        if self.number == 1 { id.to_string() } else { format!("{id}:{}", self.number) }
    }

    /// Its provider's place in the table.
    pub fn place(self) -> usize {
        usize::from(self.place)
    }

    /// Which of the user's accounts with that provider it is, from 1.
    pub fn number(self) -> u8 {
        self.number
    }

    /// The user may have more than one account with its provider: not where another program has the only sign-in there is.
    pub fn several(self) -> bool {
        self.by_key() || self.signs_in()
    }

    /// Its program can be signed in to other accounts than its own from here, each apart in a folder of lumbak's.
    pub fn signs_in(self) -> bool {
        self.is_claude() || self.place == Ai::ANTIGRAVITY.place
    }

    /// One of those: lumbak's, and not the program's own.
    pub fn ours(self) -> bool {
        self.signs_in() && self.number > 1
    }

    /// The first account of its provider: the program's own, where one has it.
    pub fn first(self) -> Ai {
        Ai { number: 1, ..self }
    }

    /// The first account of its provider, from that number on, that isn't among those. (Another Claude is looked for from 2: the
    /// first is Claude Code's own; and so with Antigravity.) None: there may be no more.
    pub fn free(self, from: u8, taken: &[Ai]) -> Option<Ai> {
        let last = if self.several() { ACCOUNTS } else { 1 };
        (from.max(1)..=last).map(|number| Ai { number, ..self }).find(|ai| !taken.contains(ai))
    }

    /// Any of the Claudes: it is asked by its own program.
    pub fn is_claude(self) -> bool {
        self.place == Ai::CLAUDE.place
    }

    pub fn source(self) -> &'static Source {
        &SOURCES[self.place()]
    }

    /// The user gives its key.
    pub fn by_key(self) -> bool {
        matches!(self.source().sign, Sign::Key { .. })
    }

    /// Its limits, as its provider says them now.
    pub fn ask(self, key: &Key, net: &Net) -> Got {
        let mut limits = match self.source().how {
            Bearer(url, read) => net.read(&net.bearer(url, &key.token)?, read),
            Own(ask) => ask(key, net),
            How::Program => Err(Fail::SignedOut),
        }?;
        bounded(&mut limits);
        if limits.is_empty() { Err(Fail::Empty) } else { Ok(limits) }
    }
}

/// Nobody has so many. (What a provider says is not trusted to be short.)
pub(super) fn bounded(limits: &mut Vec<Limit>) {
    limits.truncate(MOST);
    limits.iter_mut().filter_map(|l| l.model.as_mut()).for_each(|model| *model = plain(model));
}

const MOST: usize = 8;

/// A name from outside, as it is written: no longer than a line, with nothing in it that isn't seen.
pub(super) fn plain(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(40).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg;

    #[test]
    fn each_is_there_once_with_its_page_on_https() {
        for (i, s) in SOURCES.iter().enumerate() {
            assert!(SOURCES[..i].iter().all(|o| o.id != s.id && o.name != s.name), "{}", s.id);
            assert!(s.every >= 60 && s.id.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'), "{}", s.id);
            match &s.sign {
                Sign::Key { page, .. } => assert!(page.starts_with("https://"), "{}", s.id),
                Sign::App { places, .. } => assert!(s.plan && places.is_empty() == matches!(s.how, How::Program), "{}", s.id),
            }
            // (Their keys are in Windows' vault beside these.)
            assert!(!["mail", "vault"].contains(&s.id));
        }
        assert!(SOURCES.is_sorted_by_key(|s| !s.plan));
    }

    #[test]
    fn the_ids_of_v1_and_of_the_first_copies_are_known() {
        assert_eq!((Ai::of("claude"), Ai::of("claude_cli")), (Some(Ai::CLAUDE), Some(Ai::CLAUDE)));
        assert_eq!((Ai::of("codex"), Ai::of("codex_local"), Ai::of("nobody")), (Some(Ai::CODEX), Some(Ai::CODEX), None));
        assert!(Ai::all().all(|ai| Ai::of(ai.source().id) == Some(ai) && ai.id() == ai.source().id));
    }

    #[test]
    fn an_account_is_its_provider_and_its_number() {
        let id = |id: &str| Ai::of(id).map(Ai::id);
        assert_eq!([id("openrouter"), id("openrouter:1"), id("openrouter:2"), id("claude:9")].map(Option::unwrap), ["openrouter", "openrouter", "openrouter:2", "claude_cli:9"]);
        for odd in ["openrouter:0", "openrouter:10", "openrouter:+2", "openrouter:", "openrouter:2:2", ":2", "nobody:2", "codex_local:2", "codex_local:"] {
            assert_eq!(Ai::of(odd), None, "{odd}");
        }
        let (first, second) = (Ai::of("openrouter").unwrap(), Ai::of("openrouter:2").unwrap());
        assert!(first != second && first.place() == second.place() && first.source().name == second.source().name && second.number() == 2);
        // Those by a key, and the two whose program is signed in to from here: of these the first is never lumbak's.
        assert!(Ai::all().all(|ai| ai.several() == (ai.by_key() || [Ai::CLAUDE, Ai::ANTIGRAVITY].contains(&ai))));
        assert!(Ai::ANTIGRAVITY.id() == "antigravity" && [("antigravity", false), ("antigravity:2", true), ("claude_cli:9", true), ("openrouter:2", false)].iter().all(|(id, ours)| Ai::of(id).unwrap().ours() == *ours));
    }

    #[test]
    fn the_first_number_that_is_free_is_found() {
        let of = |id: &str| Ai::of(id).unwrap();
        let first = of("openrouter");
        assert_eq!((first.free(1, &[Ai::CLAUDE]), first.free(1, &[first, of("openrouter:3")])), (Some(first), Some(of("openrouter:2"))));
        assert_eq!((Ai::CLAUDE.free(2, &[]), Ai::CLAUDE.free(2, &[of("claude_cli:2")])), (Some(of("claude_cli:2")), Some(of("claude_cli:3"))));
        assert_eq!((Ai::CODEX.free(1, &[]), Ai::CODEX.free(1, &[Ai::CODEX])), (Some(Ai::CODEX), None));
        let all: Vec<Ai> = (1..=ACCOUNTS).map(|n| of(&format!("openrouter:{n}"))).collect();
        assert_eq!(first.free(1, &all), None);
    }

    #[test]
    fn every_logo_is_read_and_stays_in_its_drawing() {
        for s in &SOURCES {
            let steps = svg::path(s.logo).unwrap_or_else(|| panic!("{}", s.id));
            assert!(matches!(steps[0], svg::Step::Move(_)), "{}", s.id);
            for step in steps {
                let (svg::Step::Move(to) | svg::Step::Line(to) | svg::Step::Curve(_, _, to) | svg::Step::Arc { to, .. }) = step else { continue };
                assert!([to.0, to.1].iter().all(|n| (-0.2..=24.2).contains(n)), "{}: {to:?}", s.id);
            }
        }
    }

    #[test]
    fn what_a_provider_says_has_an_end() {
        let mut limits = vec![Limit { model: Some("x\n".repeat(200)), ..Limit::new(60, 1.0, None) }; 50];
        bounded(&mut limits);
        assert!(limits.len() == MOST && limits.iter().all(|l| l.model.as_ref().is_some_and(|m| m.chars().count() == 40 && !m.contains('\n'))));
    }
}
