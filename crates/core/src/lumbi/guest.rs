//! What is said with a program that thinks for Lumbi: a line of JSON at a time, both ways. The program is run as it is, by
//! the way in its makers gave it, and Lumbi's tools reach it as a tool server's (MCP) that goes to this program and no
//! other. **Whatever it asks leave for that isn't one of our tools is refused**, and doing something of its own ends it.
use super::{Speaks, skills, tools::SKILLS, wire::{Outcome, model}};
use crate::{json::Json, store::quote};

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

/// `config`: a file with [`config`] in it, for the one that wants a file.
pub fn launch(speaks: Speaks, own: &[&str], server: &Server, config: &str, name: &str, brief: &str, order: &str) -> Launch {
    let mut args: Vec<String> = own.iter().map(|s| (*s).into()).collect();
    let mut say = |all: &[&str]| args.extend(all.iter().map(|s| (*s).into()));
    match speaks {
        Speaks::Claude => {
            // (None of its own tools, nobody's settings, hooks nor servers but ours, and nothing kept of what was said.)
            say(&["-p", "--output-format", "stream-json", "--verbose", "--include-partial-messages", "--no-session-persistence", "--tools", "", "--strict-mcp-config", "--mcp-config", config]);
            say(&["--allowedTools", "mcp__lumbi", "--permission-mode", "dontAsk", "--setting-sources", "project", "--disable-slash-commands", "--max-turns", "30"]);
            if !name.is_empty() { say(&["--model", name]); }
            Launch { args, input: format!("{brief}\n\nThe person says: {order}\n"), closes: true }
        }
        Speaks::Codex => {
            // (The same: its own shell off, and what is left of it can only read.)
            say(&["exec", "--json", "--ephemeral", "--skip-git-repo-check", "--ignore-user-config", "--ignore-rules", "--sandbox", "read-only"]);
            // (In single quotes, nothing in a path means anything to it.)
            let command = format!("mcp_servers.lumbi.command='{}'", server.exe);
            let with = format!("mcp_servers.lumbi.args=['{}','{}']", server.args[0], server.args[1]);
            for set in [&*command, &with, "mcp_servers.lumbi.required=true", "mcp_servers.lumbi.tool_timeout_sec=300", "mcp_servers.lumbi.default_tools_approval_mode='approve'",
                "features.shell_tool=false", "features.unified_exec=false", "features.apps=false", "features.multi_agent=false", "features.view_image=false", "web_search='disabled'", "model_reasoning_effort='low'"] {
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
    /// Those it can think with, and the one it does.
    Models(Vec<(String, String)>),
    Over(Result<(), Why>),
}

/// What it says, as it comes.
pub struct Guest {
    speaks: Speaks,
    /// The tool server and the folder it is given, what it is asked, and with which model. No order: only its models are wanted.
    session: String,
    order: Option<String>,
    name: String,
    id: String,
    /// It has told some words since it was last heard: the whole answer that comes after is the same again.
    said: bool,
}

/// What is asked of it, by the number of the question.
const SIGN: f64 = 1.0;
const NEW: f64 = 2.0;
const SET: f64 = 3.0;
const ASK: f64 = 4.0;

impl Guest {
    pub fn new(speaks: Speaks, server: Option<&Server>, folder: &str, name: &str, brief: &str, order: Option<&str>) -> Self {
        let with = server.map_or(String::new(), |s| format!(r#"{{"name":"{SERVER}","command":{},"args":[{},{}],"env":[]}}"#, quote(s.exe), quote(s.args[0]), quote(s.args[1])));
        Self {
            speaks, session: format!(r#"{{"cwd":{},"mcpServers":[{with}]}}"#, quote(folder)), name: name.into(), id: String::new(), said: false,
            order: order.map(|o| format!("{brief}\n\nThe person says: {o}")),
        }
    }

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
            // (Its shell is off. If one version has it all the same, that is the end of it.)
            "item.started" if item().is_some_and(|i| matches!(&*i.0, "command_execution" | "file_change")) => vec![Word::Over(Err(Why::Itself))],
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
        let tell = |id: f64, method: &str, params: &str| Word::Tell(format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#));
        let method = text(j, "method");
        if !method.is_empty() {
            let params = j.get("params");
            let id = j.get("id").map(Json::raw);
            return match (&*method, id) {
                ("session/request_permission", Some(id)) => {
                    let call = params.and_then(|p| p.get("toolCall"));
                    let ours = call.is_some_and(ours);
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
                        "agent_message_chunk" => up.at(&["content", "text"]).and_then(Json::text).map(Word::Text).into_iter().collect(),
                        // (To run, write or fetch something of its own isn't what it is here for.)
                        "tool_call" | "tool_call_update" if matches!(&*text(up, "kind"), "execute" | "edit" | "delete" | "move" | "fetch") && !ours(up) => vec![Word::Over(Err(Why::Itself))],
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
            return vec![Word::Over(Err(if out || id == SIGN { Why::SignedOut } else if id == SET { Why::NoModel } else { Why::Broken }))]
        };
        let ask = |me: &Self| tell(ASK, "session/prompt", &format!(r#"{{"sessionId":{},"prompt":[{{"type":"text","text":{}}}]}}"#, quote(&me.id), quote(me.order.as_deref().unwrap_or_default())));
        if id == 0.0 {
            // (One of them wants to be told to use the sign-in it has. Never to make another.)
            let kept = got.get("authMethods").into_iter().flat_map(Json::items).any(|m| text(m, "id") == "cached_token");
            vec![if kept { tell(SIGN, "authenticate", r#"{"methodId":"cached_token","_meta":{"headless":true}}"#) } else { tell(NEW, "session/new", &self.session) }]
        } else if id == SIGN {
            vec![tell(NEW, "session/new", &self.session)]
        } else if id == NEW {
            self.id = text(got, "sessionId");
            let option = got.get("configOptions").into_iter().flat_map(Json::items).find(|o| text(*o, "category") == "model" || text(*o, "id") == "model");
            // (In one list, or in several with a name each.)
            let all = option.and_then(|o| o.get("options")).into_iter().flat_map(Json::items).flat_map(|o| match o.get("options") { Some(more) => more.items().collect(), None => vec![o] });
            let models: Vec<(String, String)> = all.map(|o| (text(o, "value"), text(o, "name"))).filter(|m| model(&m.0)).take(300).collect();
            if self.order.is_none() { return vec![Word::Models(models), Word::Over(Ok(()))] }
            match option {
                Some(o) if !self.name.is_empty() => vec![tell(SET, "session/set_config_option", &format!(r#"{{"sessionId":{},"configId":{},"value":{}}}"#, quote(&self.id), quote(&text(o, "id")), quote(&self.name)))],
                _ => vec![ask(self)],
            }
        } else if id == SET {
            vec![ask(self)]
        } else if id == ASK {
            vec![Word::Over(if text(got, "stopReason") == "end_turn" { Ok(()) } else { Err(Why::Broken) })]
        } else { Vec::new() }
    }
}

/// That tool the program speaks of is one of ours, by its name or, if it says none, by all of its title: a title is the
/// model's words too, so one that has anything else in it isn't.
fn ours(call: Json) -> bool {
    let name = text(call, "name");
    let title = if name.is_empty() { text(call, "title") } else { name };
    let words: Vec<String> = title.to_lowercase().split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    let tool = |w: &String| SKILLS.iter().any(|s| s.name == w);
    // (Nothing that could be a command's: only what is between two words of a name.)
    let plain = title.chars().all(|c| c.is_ascii_alphanumeric() || " _-/:.()`\"'".contains(c));
    plain && words.iter().filter(|w| tool(w)).count() == 1 && words.iter().all(|w| tool(w) || matches!(&**w, "mcp" | "lumbi" | "server" | "tool")) && (words.len() == 1 || words.iter().any(|w| w == SERVER))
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
        assert_eq!(tools, ["order", "wait", "ask", "done"], "nothing of the screen, that wasn't let see");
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
        let mut g = Guest::new(Speaks::Acp, Some(&US), r"C:\t", "fast", "BRIEF", Some("open paint"));
        let mut tell = |line: &str| match g.heard(line).pop() { Some(Word::Tell(t)) => { assert!(Json::of(&t).is_some(), "{t}"); t } _ => panic!("{line}") };
        assert!(tell(r#"{"id":0,"result":{"authMethods":[{"id":"cached_token"}]}}"#).contains("authenticate"));
        let new = tell(r#"{"id":1,"result":{}}"#);
        assert!(new.contains("session/new") && new.contains("--lumbi-tools") && new.contains(r"C:\\a b\\lumbak.exe"));
        let set = tell(r#"{"id":2,"result":{"sessionId":"s","configOptions":[{"id":"m","category":"model","options":[{"group":"g","options":[{"value":"fast","name":"Fast"}]}]}]}}"#);
        assert!(set.contains("set_config_option") && set.contains("\"fast\""));
        assert!(tell(r#"{"id":3,"result":{}}"#).contains("open paint"));
        let leave = |call: &str| format!(r#"{{"id":9,"method":"session/request_permission","params":{{"toolCall":{call},"options":[{{"optionId":"y","kind":"allow_once"}},{{"optionId":"z","kind":"allow_always"}},{{"optionId":"n","kind":"reject_once"}}]}}}}"#);
        for call in [r#"{"title":"order (lumbi MCP Server)"}"#, r#"{"name":"mcp__lumbi__press","title":"rm"}"#, r#"{"title":"lumbi-look"}"#, r#"{"title":"ask"}"#] {
            assert!(tell(&leave(call)).contains(r#""optionId":"y""#), "{call}");
        }
        for call in [r#"{"title":"del C:\\x & lumbi order"}"#, r#"{"title":"order; dir","name":""}"#, r#"{"name":"run_command","title":"lumbi order"}"#, r#"{"title":"open lumbi order"}"#, "{}"] {
            assert!(tell(&leave(call)).contains(r#""optionId":"n""#), "{call}");
        }
        assert!(tell(r#"{"id":10,"method":"fs/write_text_file","params":{}}"#).contains("-32601"));
        let up = |what: &str| format!(r#"{{"method":"session/update","params":{{"update":{what}}}}}"#);
        assert!(matches!(&g.heard(&up(r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"Hecho"}}"#))[..], [Word::Text(t)] if t == "Hecho"));
        assert!(g.heard(&up(r#"{"sessionUpdate":"tool_call","kind":"execute","title":"lumbi-order"}"#)).is_empty());
        assert!(matches!(g.heard(&up(r#"{"sessionUpdate":"tool_call","kind":"execute","title":"dir"}"#))[..], [Word::Over(Err(Why::Itself))]));
        assert!(matches!(g.heard(r#"{"id":4,"result":{"stopReason":"end_turn"}}"#)[..], [Word::Over(Ok(()))]));
        assert!(matches!(g.heard(r#"{"id":2,"error":{"code":-32000}}"#)[..], [Word::Over(Err(Why::SignedOut))]));
        assert!(g.heard("Welcome!").is_empty());
        let mut g = Guest::new(Speaks::Acp, None, "", "", "", None);
        assert!(matches!(&g.heard(r#"{"id":2,"result":{"sessionId":"s","configOptions":[{"id":"model","options":[{"value":"a","name":"A"},{"value":"b c","name":"B"}]}]}}"#)[..], [Word::Models(m), Word::Over(Ok(()))] if m.len() == 1));
    }

    #[test]
    fn the_two_with_their_own_way() {
        let c = launch(Speaks::Claude, &[], &US, "f.json", "haiku", "BRIEF", "open \"paint\"");
        let after = |flag: &str| c.args.iter().position(|a| a == flag).map(|n| c.args[n + 1].clone());
        assert!(after("--tools").is_some_and(|t| t.is_empty()) && after("--mcp-config").as_deref() == Some("f.json") && after("--model").as_deref() == Some("haiku") && c.closes);
        assert!(c.args.iter().all(|a| !a.contains("paint")) && c.input.contains("open \"paint\""), "what is said isn't on the command line, that others can see");
        assert_eq!(Json::of(&config(&US)).unwrap().at(&["mcpServers", "lumbi", "command"]).and_then(Json::text).as_deref(), Some(US.exe));
        let x = launch(Speaks::Codex, &[], &US, "", "", "BRIEF", "paint");
        assert!(x.args.iter().any(|a| a == "features.shell_tool=false") && x.args.last().is_some_and(|a| a == "-") && x.args.iter().all(|a| !a.contains('"')));

        let mut g = Guest::new(Speaks::Claude, None, "", "", "", None);
        assert!(matches!(&g.heard(r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Ya"}}}"#)[..], [Word::Text(t)] if t == "Ya"));
        assert!(matches!(g.heard(r#"{"type":"result","subtype":"success","is_error":false,"result":"Ya"}"#)[..], [Word::Over(Ok(()))]), "not said twice");
        assert!(matches!(g.heard(r#"{"type":"result","is_error":true,"result":"Please run /login"}"#)[..], [Word::Over(Err(Why::SignedOut))]));
        let mut g = Guest::new(Speaks::Codex, None, "", "", "", None);
        assert!(matches!(&g.heard(r#"{"type":"item.completed","item":{"type":"agent_message","text":"Ya"}}"#)[..], [Word::Text(t)] if t == "Ya"));
        assert!(matches!(g.heard(r#"{"type":"item.started","item":{"type":"command_execution","command":"dir"}}"#)[..], [Word::Over(Err(Why::Itself))]));
        assert!(matches!(g.heard(r#"{"type":"turn.completed"}"#)[..], [Word::Over(Ok(()))]));
    }
}
