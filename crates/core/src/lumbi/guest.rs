//! What is said with a program that thinks for Lumbi: a line of JSON at a time, both ways. The program is run as it is, by
//! the way in its makers gave it, and Lumbi's tools reach it as a tool server's (MCP) that goes to this program and no
//! other. **Whatever it asks leave for that isn't one of our tools is refused**, and doing something of its own ends it.
//! To want to isn't to do: a program says what it is about to do before it asks for leave, and once it is told no it may go
//! on with our tools.
use super::{Speaks, skills, tools::{SKILLS, Skill}, wire::{Outcome, model}};
use crate::{json::Json, store::quote};
use std::time::{Duration, Instant};

/// What our tools are called by, for the program.
pub const SERVER: &str = "lumbi";

// ---- Our tools, as a tool server's

pub enum Request {
    Answer(String),
    /// A tool of ours: what to answer with, its name and what it takes.
    Call(String, String, String),
    /// It only told us something.
    None,
}

fn result(id: &str, what: &str) -> String { format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{what}}}"#) }

fn text(j: Json, name: &str) -> String { j.get(name).and_then(Json::text).unwrap_or_default() }

pub fn request(line: &str, sees: bool) -> Request {
    let Some(j) = Json::of(line) else { return Request::None };
    let Some(id) = j.get("id").filter(|id| id.text().is_some() || id.number().is_some()).map(Json::raw) else { return Request::None };
    Request::Answer(match &*text(j, "method") {
        "initialize" => {
            let asked = j.at(&["params", "protocolVersion"]).and_then(Json::text).unwrap_or_default();
            let version = ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"].into_iter().find(|v| *v == asked).unwrap_or("2025-11-25");
            result(id, &format!(r#"{{"protocolVersion":"{version}","capabilities":{{"tools":{{}}}},"serverInfo":{{"name":"{SERVER}","version":"1"}}}}"#))
        }
        "ping" => result(id, "{}"),
        "tools/list" => {
            let all: Vec<String> = skills(sees).map(|s| format!(r#"{{"name":"{}","description":{},"inputSchema":{}}}"#, s.name, quote(s.what), s.schema())).collect();
            result(id, &format!(r#"{{"tools":[{}]}}"#, all.join(",")))
        }
        "tools/call" => {
            let Some(p) = j.get("params") else { return Request::Answer(refused(id)) };
            return Request::Call(id.into(), text(p, "name"), p.get("arguments").map_or("{}", Json::raw).into())
        }
        _ => refused(id),
    })
}

fn refused(id: &str) -> String { format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":-32601,"message":"There is no such thing here."}}}}"#) }

/// What a tool of ours gave back.
pub fn answer(id: &str, out: &Outcome) -> String {
    let picture = out.picture.as_deref().map_or(String::new(), |b| format!(r#",{{"type":"image","data":"{b}","mimeType":"image/jpeg"}}"#));
    result(id, &format!(r#"{{"content":[{{"type":"text","text":{}}}{picture}]}}"#, quote(&out.text)))
}

// ---- The program

/// How it is run, for it to think of that: what it is told besides what its line in the table says.
pub struct Launch { pub args: Vec<String>, /// What it is told first, by its input. If it has nothing more to be told, that is closed.
    pub input: String, pub closes: bool }

/// Our tool server, as these programs are told of one: who to run, and with what.
pub struct Server<'a> { pub exe: &'a str, pub args: [&'a str; 2] }

/// `config`: a file with [`config`] in it, for the one that wants a file. `effort`: how much it is to think, in its own word;
/// none, as it is for what is quick.
#[expect(clippy::too_many_arguments, reason = "all that a command line says")]
pub fn launch(speaks: Speaks, own: &[&str], server: &Server, config: &str, name: &str, effort: &str, brief: &str, order: &str) -> Launch {
    let mut args: Vec<String> = own.iter().map(|s| (*s).into()).collect();
    let mut say = |all: &[&str]| args.extend(all.iter().map(|s| (*s).into()));
    match speaks {
        Speaks::Claude => {
            // (None of its own tools, nobody's settings, hooks nor servers but ours, and nothing kept of what was said.)
            say(&["-p", "--output-format", "stream-json", "--verbose", "--include-partial-messages", "--no-session-persistence", "--tools", "", "--strict-mcp-config", "--mcp-config", config]);
            say(&["--allowedTools", "mcp__lumbi", "--permission-mode", "dontAsk", "--setting-sources", "project", "--disable-slash-commands", "--max-turns", "100"]);
            if !name.is_empty() { say(&["--model", name]); }
            if !effort.is_empty() { say(&["--effort", effort]); }
            Launch { args, input: format!("{brief}\n\nThe person says: {order}\n"), closes: true }
        }
        Speaks::Codex => {
            // (The same: its own shell off, and what is left of it can only read.)
            say(&["exec", "--json", "--ephemeral", "--skip-git-repo-check", "--ignore-user-config", "--ignore-rules", "--sandbox", "read-only"]);
            // (In single quotes, nothing in a path means anything to it.)
            let command = format!("mcp_servers.lumbi.command='{}'", server.exe);
            let with = format!("mcp_servers.lumbi.args=['{}','{}']", server.args[0], server.args[1]);
            let thinks = format!("model_reasoning_effort='{}'", if effort.is_empty() { "low" } else { effort });
            for set in [&*command, &with, "mcp_servers.lumbi.required=true", "mcp_servers.lumbi.tool_timeout_sec=900", "mcp_servers.lumbi.default_tools_approval_mode='approve'",
                "features.shell_tool=false", "features.unified_exec=false", "features.apps=false", "features.multi_agent=false", "features.view_image=false", "web_search='disabled'", &thinks] {
                say(&["-c", set]);
            }
            if !name.is_empty() { say(&["-m", name]); }
            say(&["-"]);
            Launch { args, input: format!("{brief}\n\nThe person says: {order}\n"), closes: true }
        }
        Speaks::Acp => Launch { args, input: hello(), closes: false },
    }
}

/// What the file of the one that wants a file says.
pub fn config(server: &Server) -> String {
    format!(r#"{{"mcpServers":{{"{SERVER}":{{"command":{},"args":[{},{}]}}}}}}"#, quote(server.exe), quote(server.args[0]), quote(server.args[1]))
}

fn hello() -> String {
    r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":1,"clientCapabilities":{"fs":{"readTextFile":false,"writeTextFile":false},"terminal":false},"clientInfo":{"name":"lumbak","title":"lumbak","version":"2"}}}"#.to_string() + "\n"
}

/// Why it is no use.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why { SignedOut, NoModel, Itself, Broken }

pub enum Word {
    /// To be told to it.
    Tell(String),
    Text(String),
    /// Those it can think with, and how much the one it has can: what they are asked by, and called.
    Models(Vec<(String, String)>, Vec<(String, String)>),
    Over(Result<(), Why>),
}

/// How long something of its own may be going on with no leave asked. (One of them says that it runs, and asks right after.)
pub const PATIENCE: Duration = Duration::from_millis(1500);
/// The most things of its own that are kept account of.
const CALLS: usize = 256;

/// What the program said of something it does, in all that it said of it.
#[derive(Default)]
struct Call {
    id: String,
    name: String,
    title: String,
    kind: String,
    /// What it is given, as it was written.
    input: String,
    /// The tool server it says it is of, and the tool: not in the model's words.
    of: Option<(String, String)>,
    /// It was told no.
    refused: bool,
    /// Since when it goes on, with no leave.
    runs: Option<Instant>,
}

/// What it says, as it comes.
pub struct Guest {
    speaks: Speaks,
    /// The tool server and the folder it is given, what it is asked, and with which model and how much it thinks. No order:
    /// only its models are wanted.
    session: String,
    order: Option<String>,
    name: String,
    effort: String,
    id: String,
    /// It has told some words since it was last heard: the whole answer that comes after is the same again.
    said: bool,
    /// What can be set in it, as it last said; what is still to be, the last first; and what is being set.
    options: String,
    sets: Vec<Set>,
    setting: Set,
    calls: Vec<Call>,
    /// It was told no and hasn't said a word since; and it was asked once more after that.
    mute: bool,
    again: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Set { Model, Effort, Mode }

impl Set {
    /// It is this option.
    fn is(self, option: Json) -> bool {
        let names: &[&str] = match self { Self::Model => &["model"], Self::Effort => &["thought_level", "effort", "reasoning_effort"], Self::Mode => &["mode"] };
        [text(option, "category"), text(option, "id")].iter().any(|n| names.contains(&&**n))
    }
}

/// What is asked of it, by the number of the question.
const SIGN: f64 = 1.0;
const NEW: f64 = 2.0;
const SET: f64 = 3.0;
const ASK: f64 = 4.0;

/// Told once to the one that wanted to do something of its own, was told no, and gave up.
const ONLY: &str = "That isn't allowed here. Do what was asked with the tools of the server `lumbi` alone (`look` for what is on the screen), or answer in words.";

/// All that can be chosen in an option, in one list or in several with a name each.
fn choices(option: Json) -> Vec<(String, String)> {
    let all = option.get("options").into_iter().flat_map(Json::items).flat_map(|o| match o.get("options") { Some(more) => more.items().collect(), None => vec![o] });
    all.map(|o| (text(o, "value"), text(o, "name"))).filter(|m| model(&m.0)).take(300).collect()
}

impl Guest {
    pub fn new(speaks: Speaks, server: Option<&Server>, folder: &str, name: &str, effort: &str, brief: &str, order: Option<&str>) -> Self {
        let with = server.map_or(String::new(), |s| format!(r#"{{"name":"{SERVER}","command":{},"args":[{},{}],"env":[]}}"#, quote(s.exe), quote(s.args[0]), quote(s.args[1])));
        Self {
            speaks, session: format!(r#"{{"cwd":{},"mcpServers":[{with}]}}"#, quote(folder)), name: name.into(), effort: effort.into(), id: String::new(), said: false,
            order: order.map(|o| format!("{brief}\n\nThe person says: {o}")),
            // (The model before how much it thinks: each has its own levels.)
            options: String::new(), sets: if order.is_some() { vec![Set::Effort, Set::Model, Set::Mode] } else { vec![Set::Model] }, setting: Set::Model, calls: Vec::new(), mute: false, again: false,
        }
    }

    /// Until when it is waited for before what it does by itself, with no leave asked, ends it.
    pub fn until(&self) -> Option<Instant> { self.calls.iter().filter_map(|c| c.runs).min().map(|since| since + PATIENCE) }
    pub fn heard(&mut self, line: &str) -> Vec<Word> {
        // (Some greet in plain words first.)
        let Some(j) = Json::of(line) else { return Vec::new() };
        match self.speaks { Speaks::Claude => self.claude(j), Speaks::Codex => self.codex(j), Speaks::Acp => self.acp(j) }
    }

    fn claude(&mut self, j: Json) -> Vec<Word> {
        match &*text(j, "type") {
            "stream_event" => {
                let words = j.at(&["event", "delta", "text"]).and_then(Json::text).unwrap_or_default();
                if words.is_empty() { Vec::new() } else { self.said = true; vec![Word::Text(words)] }
            }
            "result" => {
                let (words, bad) = (text(j, "result"), j.get("is_error").and_then(Json::flag).unwrap_or(false));
                if bad {
                    let words = words.to_lowercase();
                    let why = if ["login", "log in", "api key", "oauth", "authenticat"].iter().any(|w| words.contains(w)) { Why::SignedOut } else if words.contains("model") { Why::NoModel } else { Why::Broken };
                    return vec![Word::Over(Err(why))]
                }
                let over = Word::Over(Ok(()));
                if self.said || words.is_empty() { vec![over] } else { vec![Word::Text(words), over] }
            }
            _ => Vec::new(),
        }
    }

    fn codex(&mut self, j: Json) -> Vec<Word> {
        let item = || j.get("item").map(|i| (text(i, "type"), text(i, "text")));
        match &*text(j, "type") {
            // (Its shell is off. If one version has it all the same, that is the end of it: it says that one starts as it runs, and
            // that a file changed once it did. One that was turned down, or went wrong, did nothing.)
            "item.started" if item().is_some_and(|i| i.0 == "command_execution") => vec![Word::Over(Err(Why::Itself))],
            "item.completed" if item().is_some_and(|i| matches!(&*i.0, "command_execution" | "file_change")) => {
                if j.at(&["item", "status"]).and_then(Json::text).is_some_and(|s| matches!(&*s, "failed" | "declined")) { Vec::new() } else { vec![Word::Over(Err(Why::Itself))] }
            }
            "item.completed" => item().filter(|i| i.0 == "agent_message" && !i.1.is_empty()).map(|i| Word::Text(i.1)).into_iter().collect(),
            "turn.completed" => vec![Word::Over(Ok(()))],
            "turn.failed" => {
                let words = j.at(&["error", "message"]).and_then(Json::text).unwrap_or_default().to_lowercase();
                vec![Word::Over(Err(if words.contains("401") || words.contains("log in") || words.contains("login") { Why::SignedOut } else if words.contains("model") { Why::NoModel } else { Why::Broken }))]
            }
            _ => Vec::new(),
        }
    }

    fn acp(&mut self, j: Json) -> Vec<Word> {
        let method = text(j, "method");
        if !method.is_empty() {
            let params = j.get("params");
            let id = j.get("id").map(Json::raw);
            return match (&*method, id) {
                ("session/request_permission", Some(id)) => {
                    let ours = params.and_then(|p| p.get("toolCall")).is_some_and(|call| {
                        let call = self.call(call);
                        call.runs = None;
                        call.refused = !call.ours();
                        !call.refused
                    });
                    self.mute |= !ours;
                    // (Only this time, never for good: what is remembered is the program's, and would outlive the task.)
                    let kind = if ours { "allow_once" } else { "reject_once" };
                    let way = params.and_then(|p| p.get("options")).into_iter().flat_map(Json::items).find(|o| text(*o, "kind") == kind).map(|o| text(o, "optionId"));
                    let outcome = way.map_or(r#"{"outcome":"cancelled"}"#.into(), |o| format!(r#"{{"outcome":"selected","optionId":{}}}"#, quote(&o)));
                    vec![Word::Tell(result(id, &format!(r#"{{"outcome":{outcome}}}"#)))]
                }
                (_, Some(id)) => vec![Word::Tell(refused(id))],
                ("session/update", None) => {
                    let Some(up) = params.and_then(|p| p.get("update")) else { return Vec::new() };
                    match &*text(up, "sessionUpdate") {
                        "agent_message_chunk" => up.at(&["content", "text"]).and_then(Json::text).filter(|t| !t.is_empty()).map(|t| { self.mute &= t.trim().is_empty(); Word::Text(t) }).into_iter().collect(),
                        "tool_call" | "tool_call_update" if self.itself(up) => vec![Word::Over(Err(Why::Itself))],
                        _ => Vec::new(),
                    }
                }
                _ => Vec::new(),
            };
        }
        let Some(id) = j.get("id").and_then(Json::number) else { return Vec::new() };
        let Some(got) = j.get("result") else {
            // (Said by the protocol for "not signed in".)
            let out = j.at(&["error", "code"]).and_then(Json::number) == Some(-32000.0);
            // (That it can't be told how much to think, or how to ask, ends nothing; nor a model that went, when only the list is wanted.)
            if !out && id == SET && (self.setting != Set::Model || self.order.is_none()) { return vec![self.set()] }
            return vec![Word::Over(Err(if out || id == SIGN { Why::SignedOut } else if id == SET { Why::NoModel } else { Why::Broken }))]
        };
        if id == 0.0 {
            // (One of them wants to be told to use the sign-in it has. Never to make another.)
            let kept = got.get("authMethods").into_iter().flat_map(Json::items).any(|m| text(m, "id") == "cached_token");
            vec![if kept { tell(SIGN, "authenticate", r#"{"methodId":"cached_token","_meta":{"headless":true}}"#) } else { tell(NEW, "session/new", &self.session) }]
        } else if id == SIGN {
            vec![tell(NEW, "session/new", &self.session)]
        } else if id == NEW || id == SET {
            if id == NEW { self.id = text(got, "sessionId"); }
            // (Whole each time: another model may have other levels.)
            if let Some(options) = got.get("configOptions") { self.options = options.raw().into(); }
            let next = self.set();
            if matches!(next, Word::Models(..)) { vec![next, Word::Over(Ok(()))] } else { vec![next] }
        } else if id == ASK {
            let why = text(got, "stopReason");
            if self.calls.iter().any(|c| c.runs.is_some()) { return vec![Word::Over(Err(Why::Itself))] }
            // (Told no, some end there with nothing said: it is asked once more, for our tools.)
            if self.mute && matches!(&*why, "end_turn" | "cancelled" | "refusal") {
                if std::mem::replace(&mut self.again, true) { return vec![Word::Over(Err(Why::Itself))] }
                self.mute = false;
                return vec![self.ask(ONLY)]
            }
            vec![Word::Over(if why == "end_turn" { Ok(()) } else { Err(Why::Broken) })]
        } else { Vec::new() }
    }

    fn ask(&self, what: &str) -> Word { tell(ASK, "session/prompt", &format!(r#"{{"sessionId":{},"prompt":[{{"type":"text","text":{}}}]}}"#, quote(&self.id), quote(what))) }

    /// The next thing to set in it. With none left it is asked what it is for, or what it has is told.
    fn set(&mut self) -> Word {
        let find = |what: Set| Json::of(&self.options).into_iter().flat_map(Json::items).find(|o| what.is(*o));
        while let Some(what) = self.sets.pop() {
            let Some(option) = find(what) else { continue };
            let has = |to: &str| choices(option).iter().any(|c| c.0 == to);
            let to = match what {
                Set::Model => &*self.name,
                Set::Effort if has(&self.effort) => &self.effort,
                // (The one that asks before it does things, where it was set to another.)
                Set::Mode => ["default", "ask"].into_iter().find(|m| has(m)).unwrap_or_default(),
                Set::Effort => "",
            };
            if to.is_empty() || text(option, "currentValue") == to { continue }
            self.setting = what;
            return tell(SET, "session/set_config_option", &format!(r#"{{"sessionId":{},"configId":{},"value":{}}}"#, quote(&self.id), quote(&text(option, "id")), quote(to)))
        }
        match &self.order {
            Some(order) => self.ask(order),
            // (Its own "default" is what it is without being told.)
            None => Word::Models(find(Set::Model).map_or(Vec::new(), choices), find(Set::Effort).map_or(Vec::new(), choices).into_iter().filter(|l| l.0 != "default").collect()),
        }
    }

    /// What was said of that before, with what is said now.
    fn call(&mut self, j: Json) -> &mut Call {
        let id = text(j, "toolCallId");
        let n = self.calls.iter().position(|c| c.id == id && !id.is_empty()).unwrap_or_else(|| {
            // (Those that did nothing wrong are the ones forgotten.)
            if self.calls.len() >= CALLS { let n = self.calls.iter().position(|c| !c.refused && c.runs.is_none()).unwrap_or(0); self.calls.remove(n); }
            self.calls.push(Call { id, ..Call::default() });
            self.calls.len() - 1
        });
        let call = &mut self.calls[n];
        for (kept, name) in [(&mut call.name, "name"), (&mut call.title, "title"), (&mut call.kind, "kind")] {
            let said = text(j, name);
            if !said.is_empty() { *kept = said; }
        }
        if let Some(input) = j.get("rawInput").filter(|i| i.entries().next().is_some()) { call.input = input.raw().into(); }
        // (Under each program's own name, what it adds to the protocol.)
        for more in j.get("_meta").into_iter().flat_map(Json::entries).map(|e| e.1) {
            if let Some(mcp) = more.get("mcp").filter(|m| m.get("server_name").is_some()) { call.of = Some((text(mcp, "server_name"), text(mcp, "tool_name"))); }
            if let Some(name) = more.get("toolName").and_then(Json::text) { call.name = name; }
        }
        call
    }

    /// How something it does goes. True: it did it by itself.
    fn itself(&mut self, up: Json) -> bool {
        let how = text(up, "status");
        let call = self.call(up);
        if call.ours() { call.runs = None; self.mute = false; return false }
        // (To run, write or fetch something of its own isn't what it is here for.)
        let does = matches!(&*call.kind, "execute" | "edit" | "delete" | "move" | "fetch") || call.refused;
        match &*how {
            "completed" => return does,
            // (It goes on: with leave asked right after, it is that which counts.)
            "in_progress" if does => _ = call.runs.get_or_insert_with(Instant::now),
            "failed" => call.runs = None,
            _ => {}
        }
        false
    }
}

fn tell(id: f64, method: &str, params: &str) -> Word { Word::Tell(format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#)) }

/// The tool of ours that is, if all of it says so: its name, and what goes between two words of one.
fn named(words: &str) -> Option<&'static Skill> {
    let low = words.to_lowercase();
    let all: Vec<&str> = low.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect();
    // (Nothing that could be a command's.)
    let plain = words.chars().all(|c| c.is_ascii_alphanumeric() || " _-/:.()`\"'".contains(c));
    let mut tools = all.iter().filter_map(|w| SKILLS.iter().find(|s| s.name == *w));
    let tool = tools.next().filter(|_| plain && tools.next().is_none())?;
    (all.iter().all(|w| *w == tool.name || matches!(*w, "mcp" | "lumbi" | "server" | "tool")) && (all.len() == 1 || all.contains(&SERVER))).then_some(tool)
}

/// What is given to a tool is what that one takes, and nothing else.
fn takes(tool: &Skill, args: Json) -> bool { args.raw().starts_with('{') && args.entries().all(|(name, _)| tool.takes(&name)) }

impl Call {
    /// It is one of our tools: by what the program says of it, if it says it; else by its name; and only if it says neither by
    /// all of its title. A title is the model's words too, so one that has anything else in it isn't.
    fn ours(&self) -> bool {
        if let Some((server, tool)) = &self.of { return server == SERVER && SKILLS.iter().any(|s| s.name == tool || named(tool).is_some()) }
        let input = Json::of(&self.input);
        // (One of them has a tool to call the tools of servers with.)
        let either = |names: [&str; 2]| input.and_then(|i| names.into_iter().find_map(|n| i.get(n))).and_then(Json::text);
        if let (Some(server), Some(tool)) = (either(["ServerName", "server_name"]), either(["ToolName", "tool_name"])) {
            let only = input.is_some_and(|i| i.entries().all(|e| matches!(&*e.0, "ServerName" | "server_name" | "ToolName" | "tool_name" | "Arguments" | "arguments" | "toolAction" | "toolSummary")));
            return only && server == SERVER && SKILLS.iter().any(|s| s.name == tool)
        }
        if !self.name.is_empty() { return named(&self.name).is_some() }
        // (What it is given is for that tool, if it is told.)
        let fits = |tool: &Skill| input.is_none_or(|i| takes(tool, i));
        if let Some(tool) = named(&self.title) { return fits(tool) }
        // After its whole name, what it is given: as JSON, or as `(text: …)`.
        let Some(at) = self.title.find(['{', '(']) else { return false };
        let (name, args) = self.title.split_at(at);
        let Some(tool) = named(name).filter(|t| fits(t) && name.to_lowercase().contains(SERVER)) else { return false };
        if args.starts_with('{') { return Json::of(args).is_some_and(|a| takes(tool, a)) }
        let inside = args.strip_prefix('(').and_then(|a| a.strip_suffix(')'));
        inside.is_some_and(|a| a.split_once(':').is_some_and(|(first, _)| tool.takes(first.trim())) && !a.contains(['&', '|', '<', '>', '^', '%', '`', '$', ';', '\\', '(', ')', '\n']))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    const US: Server = Server { exe: r"C:\a b\lumbak.exe", args: ["--lumbi-tools", r"\\.\pipe\x"] };

    #[test]
    fn our_tools_are_a_tool_server() {
        let said = |line| match request(line, false) { Request::Answer(a) => a, _ => panic!("{line}") };
        let hi = said(r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#);
        assert!(hi.contains("2025-06-18") && Json::of(&hi).is_some());
        let list = said(r#"{"jsonrpc":"2.0","id":"a","method":"tools/list"}"#);
        let tools: Vec<String> = Json::of(&list).unwrap().at(&["result", "tools"]).unwrap().items().map(|t| text(t, "name")).collect();
        assert_eq!(tools, ["order", "wait", "plan", "ask", "done"], "nothing of the screen, that wasn't let see");
        let Request::Call(id, name, args) = request(r#"{"id":7,"method":"tools/call","params":{"name":"order","arguments":{"text":"mute"}}}"#, false) else { panic!() };
        assert_eq!((&*id, &*name, &*args), ("7", "order", r#"{"text":"mute"}"#));
        assert!(Json::of(&answer(&id, &Outcome { text: "ñ\"".into(), picture: Some("AA".into()) })).is_some());
        assert!(matches!(request(r#"{"method":"notifications/initialized"}"#, false), Request::None) && matches!(request("junk", false), Request::None));
        assert!(said(r#"{"id":1,"method":"resources/list"}"#).contains("-32601"));
    }

    /// What a task is over the editors' protocol: signed in as it was, our tools given, the model set, the order told and the
    /// words heard; and leave given to our tools alone.
    #[test]
    fn a_task_with_a_program_of_the_protocol() {
        let mut g = Guest::new(Speaks::Acp, Some(&US), r"C:\t", "fast", "high", "BRIEF", Some("open paint"));
        let mut tell = |line: &str| match g.heard(line).pop() { Some(Word::Tell(t)) => { assert!(Json::of(&t).is_some(), "{t}"); t } _ => panic!("{line}") };
        assert!(tell(r#"{"id":0,"result":{"authMethods":[{"id":"cached_token"}]}}"#).contains("authenticate"));
        let new = tell(r#"{"id":1,"result":{}}"#);
        assert!(new.contains("session/new") && new.contains("--lumbi-tools") && new.contains(r"C:\\a b\\lumbak.exe"));
        let set = tell(r#"{"id":2,"result":{"sessionId":"s","configOptions":[{"id":"mode","currentValue":"auto","options":[{"value":"auto"},{"value":"default"}]},{"id":"m","category":"model","options":[{"group":"g","options":[{"value":"fast","name":"Fast"}]}]}]}}"#);
        assert!(set.contains("set_config_option") && set.contains("\"default\""), "it is to ask before it does anything");
        assert!(tell(r#"{"id":3,"error":{"code":-32602}}"#).contains("\"fast\""));
        // (How much it can think is known once it has that model.)
        let set = tell(r#"{"id":3,"result":{"configOptions":[{"id":"t","category":"thought_level","currentValue":"low","options":[{"value":"low"},{"value":"high"}]}]}}"#);
        assert!(set.contains(r#""configId":"t""#) && set.contains("\"high\""));
        assert!(tell(r#"{"id":3,"error":{"code":-32602}}"#).contains("open paint"), "one that won't be told how much to think does the task all the same");
        for call in [r#"{"title":"order (lumbi MCP Server)"}"#, r#"{"name":"mcp__lumbi__press","title":"rm"}"#, r#"{"title":"lumbi-look"}"#, r#"{"title":"ask"}"#, r#"{"name":"mcp_lumbi_look"}"#,
            r#"{"title":"x","_meta":{"gemini-cli":{"mcp":{"server_name":"lumbi","tool_name":"order"}}}}"#, r#"{"title":"mcp_lumbi_order {\"text\":\"open a & b\"}"}"#, r#"{"title":"lumbi-order(text: volume 40)"}"#,
            r#"{"name":"call_mcp_tool","rawInput":{"ServerName":"lumbi","ToolName":"look","Arguments":{}}}"#, r#"{"title":"lumbi: order","rawInput":{"text":"mute"}}"#] {
            assert!(tell(&leave(call)).contains(r#""optionId":"y""#), "{call}");
        }
        for call in [r#"{"title":"del C:\\x & lumbi order"}"#, r#"{"title":"order; dir","name":""}"#, r#"{"name":"run_command","title":"lumbi order"}"#, r#"{"title":"open lumbi order"}"#, "{}",
            r#"{"title":"lumbi order","_meta":{"a":{"mcp":{"server_name":"other","tool_name":"order"}}}}"#, r#"{"title":"lumbi-order","rawInput":{"command":"dir"}}"#, r#"{"title":"lumbi-order {\"command\":\"dir\"}"}"#,
            r#"{"title":"lumbi-order(text: a) & del (b)"}"#, r#"{"title":"order {\"text\":\"a\"}"}"#, r#"{"name":"call_mcp_tool","rawInput":{"ServerName":"other","ToolName":"look"}}"#,
            r#"{"name":"bash","title":"lumbi look","rawInput":{"ServerName":"lumbi","ToolName":"look","command":"dir"}}"#] {
            assert!(tell(&leave(call)).contains(r#""optionId":"n""#), "{call}");
        }
        assert!(tell(r#"{"id":10,"method":"fs/write_text_file","params":{}}"#).contains("-32601"));
        assert!(matches!(&g.heard(&up(r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"Hecho"}}"#))[..], [Word::Text(t)] if t == "Hecho"));
        assert!(g.heard(&up(r#"{"sessionUpdate":"tool_call","kind":"execute","title":"lumbi-order","status":"completed"}"#)).is_empty());
        assert!(matches!(g.heard(r#"{"id":4,"result":{"stopReason":"end_turn"}}"#)[..], [Word::Over(Ok(()))]));
        assert!(matches!(g.heard(r#"{"id":2,"error":{"code":-32000}}"#)[..], [Word::Over(Err(Why::SignedOut))]));
        assert!(g.heard("Welcome!").is_empty());
        let mut g = Guest::new(Speaks::Acp, None, "", "a", "", "", None);
        let options = |now: &str| format!(r#"[{{"id":"model","currentValue":"{now}","options":[{{"value":"a","name":"A"}},{{"value":"b c","name":"B"}}]}},{{"id":"effort","options":[{{"value":"default"}},{{"value":"high"}}]}}]"#);
        assert!(matches!(&g.heard(&format!(r#"{{"id":2,"result":{{"sessionId":"s","configOptions":{}}}}}"#, options("x")))[..], [Word::Tell(t)] if t.contains("\"a\"")), "its levels are those of its model");
        assert!(matches!(&g.heard(&format!(r#"{{"id":3,"result":{{"configOptions":{}}}}}"#, options("a")))[..], [Word::Models(m, l), Word::Over(Ok(()))] if m.len() == 1 && l.len() == 1));
    }

    fn leave(call: &str) -> String {
        format!(r#"{{"id":9,"method":"session/request_permission","params":{{"toolCall":{call},"options":[{{"optionId":"y","kind":"allow_once"}},{{"optionId":"z","kind":"allow_always"}},{{"optionId":"n","kind":"reject_once"}}]}}}}"#)
    }

    fn up(what: &str) -> String { format!(r#"{{"method":"session/update","params":{{"update":{what}}}}}"#) }

    /// To say that it is about to do something of its own ends nothing: it is told no, and goes on with our tools. To do it does,
    /// whether it was told no or never asked. (In the order that each of those there are says it.)
    #[test]
    fn what_it_does_by_itself_ends_it_and_what_it_only_wants_to_does_not() {
        let guest = || Guest::new(Speaks::Acp, Some(&US), "", "", "", "", Some("what is on my screen?"));
        let call = |how: &str| up(&format!(r#"{{"sessionUpdate":"tool_call_update","toolCallId":"c","status":"{how}"}}"#));
        let own = |how: &str| up(&format!(r#"{{"sessionUpdate":"tool_call","toolCallId":"c","title":"screenshot.exe","kind":"execute","status":"{how}"}}"#));
        let ends = |words: Vec<Word>| matches!(words[..], [Word::Over(Err(Why::Itself))]);
        // It says so, asks, is told no, and it comes to nothing.
        for first in ["pending", "in_progress"] {
            let mut g = guest();
            assert!(g.heard(&own(first)).is_empty() && g.until().is_some() == (first == "in_progress"), "{first}");
            assert!(matches!(&g.heard(&leave(r#"{"toolCallId":"c"}"#))[..], [Word::Tell(t)] if t.contains(r#""optionId":"n""#)) && g.until().is_none());
            assert!(g.heard(&call("failed")).is_empty() && g.until().is_none());
            // With nothing said after that, it is asked once more; with something, that is the answer.
            assert!(matches!(&g.heard(r#"{"id":4,"result":{"stopReason":"end_turn"}}"#)[..], [Word::Tell(t)] if t.contains("session/prompt") && t.contains("`look`")));
            assert!(g.heard(&up(r#"{"sessionUpdate":"agent_message_chunk","content":{"text":"Paint"}}"#)).len() == 1);
            assert!(matches!(g.heard(r#"{"id":4,"result":{"stopReason":"end_turn"}}"#)[..], [Word::Over(Ok(()))]));
        }
        // It gives up twice.
        let mut g = guest();
        g.heard(&leave(r#"{"toolCallId":"c"}"#));
        assert!(matches!(g.heard(r#"{"id":4,"result":{"stopReason":"cancelled"}}"#)[..], [Word::Tell(_)]));
        g.heard(&leave(r#"{"toolCallId":"d"}"#));
        assert!(ends(g.heard(r#"{"id":4,"result":{"stopReason":"end_turn"}}"#)));
        // It did it, with nobody asked; or told no, also if it never says of what kind it is.
        let mut g = guest();
        assert!(g.heard(&own("pending")).is_empty() && ends(g.heard(&call("completed"))));
        let mut g = guest();
        g.heard(&leave(r#"{"toolCallId":"c","title":"Shell: dir"}"#));
        assert!(ends(g.heard(&call("completed"))));
        // It goes on with no leave: so long, and no more; and not past the end of the turn.
        let mut g = guest();
        g.heard(&own("in_progress"));
        assert!(g.until().is_some_and(|u| u <= Instant::now() + PATIENCE) && ends(g.heard(r#"{"id":4,"result":{"stopReason":"end_turn"}}"#)));
        // What only reads or thinks ends nothing.
        assert!(guest().heard(&up(r#"{"sessionUpdate":"tool_call","toolCallId":"r","kind":"think","status":"completed"}"#)).is_empty());
        // However many it says it does, they are kept account of within a limit.
        let mut g = guest();
        for n in 0..CALLS + 50 { g.heard(&up(&format!(r#"{{"sessionUpdate":"tool_call","toolCallId":"{n}","kind":"read"}}"#))); }
        assert_eq!(g.calls.len(), CALLS);
    }

    #[test]
    fn the_two_with_their_own_way() {
        let c = launch(Speaks::Claude, &[], &US, "f.json", "haiku", "high", "BRIEF", "open \"paint\"");
        let after = |flag: &str| c.args.iter().position(|a| a == flag).map(|n| c.args[n + 1].clone());
        assert!(after("--tools").is_some_and(|t| t.is_empty()) && after("--mcp-config").as_deref() == Some("f.json") && after("--model").as_deref() == Some("haiku") && after("--effort").as_deref() == Some("high") && c.closes);
        assert!(launch(Speaks::Claude, &[], &US, "f.json", "", "", "", "").args.iter().all(|a| a != "--effort"));
        assert!(c.args.iter().all(|a| !a.contains("paint")) && c.input.contains("open \"paint\""), "what is said isn't on the command line, that others can see");
        assert_eq!(Json::of(&config(&US)).unwrap().at(&["mcpServers", "lumbi", "command"]).and_then(Json::text).as_deref(), Some(US.exe));
        let x = launch(Speaks::Codex, &[], &US, "", "", "", "BRIEF", "paint");
        assert!(x.args.iter().any(|a| a == "model_reasoning_effort='low'") && launch(Speaks::Codex, &[], &US, "", "", "high", "", "").args.iter().any(|a| a == "model_reasoning_effort='high'"));
        assert!(x.args.iter().any(|a| a == "features.shell_tool=false") && x.args.last().is_some_and(|a| a == "-") && x.args.iter().all(|a| !a.contains('"')));

        let mut g = Guest::new(Speaks::Claude, None, "", "", "", "", None);
        assert!(matches!(&g.heard(r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Ya"}}}"#)[..], [Word::Text(t)] if t == "Ya"));
        assert!(matches!(g.heard(r#"{"type":"result","subtype":"success","is_error":false,"result":"Ya"}"#)[..], [Word::Over(Ok(()))]), "not said twice");
        assert!(matches!(g.heard(r#"{"type":"result","is_error":true,"result":"Please run /login"}"#)[..], [Word::Over(Err(Why::SignedOut))]));
        let mut g = Guest::new(Speaks::Codex, None, "", "", "", "", None);
        assert!(matches!(&g.heard(r#"{"type":"item.completed","item":{"type":"agent_message","text":"Ya"}}"#)[..], [Word::Text(t)] if t == "Ya"));
        assert!(matches!(g.heard(r#"{"type":"item.started","item":{"type":"command_execution","command":"dir"}}"#)[..], [Word::Over(Err(Why::Itself))]));
        let changed = |how: &str| format!(r#"{{"type":"item.completed","item":{{"type":"file_change","status":"{how}"}}}}"#);
        assert!(matches!(g.heard(&changed("completed"))[..], [Word::Over(Err(Why::Itself))]) && g.heard(&changed("failed")).is_empty());
        assert!(matches!(g.heard(r#"{"type":"turn.completed"}"#)[..], [Word::Over(Ok(()))]));
    }
}
