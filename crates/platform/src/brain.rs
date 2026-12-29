//! Who thinks for Lumbi, on a worker of its own: by a provider's API with the person's key, or by the program of the
//! provider's that is signed in on this PC, run as its makers let others run it. The key goes to that provider alone, and of the
//! sign-in of a program only whether there is one is looked at. Antigravity's is run only for an account that was signed in to
//! from here, in its own home (`crate::antigravity`). **Letting go of a [`Brain`] ends it**: what was being asked is dropped, and the
//! program and all it started are gone.
use crate::{ai, antigravity, http::Fail, stream, vault};
use lumbak_core::ai::{Ai, Fail as Not};
use lumbak_core::lumbi::guest::{self, Guest, Request, Server, Why};
use lumbak_core::lumbi::wire::{self, Outcome, Talk};
use lumbak_core::lumbi::{Form, Maker, Speaks, Way};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::{io::{AsRawHandle, FromRawHandle}, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, channel, sync_channel};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows::Win32::System::JobObjects::*;
use windows::Win32::System::Pipes::*;
use windows::Win32::System::Threading::{CREATE_NO_WINDOW, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::core::{BOOL, HSTRING, Owned, PCWSTR};

/// Why it didn't go on. (Nothing of what the provider said: only what the person can do about it.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trouble { NoKey, BadKey, NoCredit, NoModel, Busy, Offline, NoProgram, SignedOut, Itself, Broken }

impl From<Why> for Trouble {
    fn from(why: Why) -> Self {
        match why { Why::SignedOut => Self::SignedOut, Why::NoModel => Self::NoModel, Why::Itself => Self::Itself, Why::Broken => Self::Broken }
    }
}

impl From<Fail> for Trouble {
    fn from(fail: Fail) -> Self {
        match fail {
            Fail::Answer(401 | 403) => Self::BadKey,
            Fail::Answer(402) => Self::NoCredit,
            Fail::Answer(404) => Self::NoModel,
            Fail::Answer(429 | 503 | 529) => Self::Busy,
            Fail::Unreachable => Self::Offline,
            _ => Self::Broken,
        }
    }
}

pub enum Word {
    Text(String),
    /// A tool it asks for, by its name and with what it takes, unchecked; and where what came of it goes.
    Tool(String, String, SyncSender<Outcome>),
    /// Those it can think with, and how much the one it has can, least first: what they are asked by, and called.
    Models(Vec<(String, String)>, Vec<(String, String)>),
    Over(Result<(), Trouble>),
}

/// What there is to end, from any thread.
pub(crate) struct Halt { over: AtomicBool, pub(crate) job: Owned<HANDLE> }
unsafe impl Send for Halt {}
unsafe impl Sync for Halt {}

impl Halt {
    /// Whatever is in the job ends with its last handle: also if we are gone.
    pub(crate) fn new() -> windows::core::Result<Self> {
        unsafe {
            let job = Owned::new(CreateJobObjectW(None, PCWSTR::null())?);
            let mut how = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            how.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(*job, JobObjectExtendedLimitInformation, (&raw const how).cast(), size_of_val(&how) as u32)?;
            Ok(Self { over: AtomicBool::new(false), job })
        }
    }

    pub(crate) fn live(&self) -> bool { !self.over.load(Ordering::Acquire) }

    /// Nothing more is started in it.
    pub(crate) fn close(&self) { self.over.store(true, Ordering::Release); }

    pub(crate) fn stop(&self) {
        self.close();
        unsafe { _ = TerminateJobObject(*self.job, 1) };
    }

    pub(crate) fn has(&self, process: HANDLE) -> bool {
        let mut is = BOOL(0);
        unsafe { IsProcessInJob(process, Some(*self.job), &mut is) }.is_ok() && is.as_bool()
    }
}

pub struct Brain { halt: Arc<Halt>, words: Receiver<Word> }

impl Drop for Brain {
    fn drop(&mut self) { self.halt.stop(); }
}

impl Brain {
    /// What it left word of.
    pub fn heard(&self) -> Option<Word> { self.words.try_recv().ok() }

    /// `effort`: how much it is to think, in its own word; none, as is best for what is quick. `order`: none, to know its models
    /// alone. `tell` is called from its worker whenever there is something to hear.
    pub fn new(maker: &'static Maker, model: &str, effort: &str, brief: String, sees: bool, order: Option<String>, tell: fn()) -> Option<Self> {
        let halt = Arc::new(Halt::new().ok()?);
        let (send, words) = channel();
        let (model, effort, own) = (model.to_string(), effort.to_string(), halt.clone());
        let began = Arc::new(AtomicBool::new(false));
        let begins = began.clone();
        let say = move |word| {
            begins.store(true, Ordering::Release);
            if send.send(word).is_ok() { tell(); }
        };
        std::thread::Builder::new().spawn(move || {
            let tool = asks(say.clone());
            let came = match maker.way {
                Way::Api(..) => api(maker, &model, &effort, brief, sees, order, &own, &say, &tool, &stream::ask, || vault::key(maker.id)),
                Way::Program(speaks, exe, args) => match (find(exe), std::env::current_exe()) {
                    (Some(exe), Ok(us)) => signed(maker).and_then(|home| {
                        let run = |effort: &str| {
                            // (One of the protocol's is told as it starts, and not by it.)
                            let level = format!("--effort={effort}");
                            let mut args = args.to_vec();
                            if maker.id == "copilot" && !effort.is_empty() { args.push(&level); }
                            program(speaks, (&exe, home.as_deref()), &args, &us, &model, effort, &brief, sees, order.as_deref(), &own, &say, tool.clone())
                        };
                        match run(&effort) {
                            // (Before a word of it: it may not take that much thinking, with that model.)
                            Err(Trouble::Broken | Trouble::NoModel) if !effort.is_empty() && own.live() && !began.load(Ordering::Acquire) => run(""),
                            came => came,
                        }
                    }),
                    _ => Err(Trouble::NoProgram),
                },
            };
            if own.live() { say(Word::Over(came)); }
        }).ok()?;
        Some(Self { halt, words })
    }
}

/// Asks for a tool and waits for what came of it: none, if it isn't wanted any more.
fn asks(say: impl Fn(Word) + Clone) -> impl Fn(String, String) -> Option<Outcome> + Clone {
    move |name, args| {
        let (send, receive) = sync_channel(1);
        say(Word::Tool(name, args, send));
        receive.recv().ok()
    }
}

// ---- By an API

type Ask<'a> = &'a dyn Fn(&str, &[(&str, &str)], Option<&str>, &dyn Fn() -> bool, &mut dyn FnMut(&[u8]) -> bool) -> Result<(), Fail>;

#[expect(clippy::too_many_arguments, reason = "one call, and what its test makes up")]
fn api(maker: &Maker, model: &str, effort: &str, brief: String, sees: bool, order: Option<String>, halt: &Halt, say: &dyn Fn(Word), tool: &dyn Fn(String, String) -> Option<Outcome>, ask: Ask, key: impl Fn() -> Option<String>) -> Result<(), Trouble> {
    let Way::Api(form, _) = maker.way else { return Err(Trouble::Broken) };
    let key = if maker.local() { None } else { Some(key().ok_or(Trouble::NoKey)?) };
    let bearer = key.as_ref().map(|k| format!("Bearer {k}"));
    let mut headers = vec![("Content-Type", "application/json")];
    match (&key, &bearer) {
        (Some(key), _) if form == Form::Messages => headers.extend([("x-api-key", &**key), ("anthropic-version", "2026-10-21")]),
        (_, Some(bearer)) => headers.push(("Authorization", bearer)),
        _ => {}
    }
    let live = || halt.live();
    let Some(order) = order else {
        let mut all = Vec::new();
        ask(&wire::list(maker.way).ok_or(Trouble::Broken)?, &headers[1..], None, &live, &mut |piece| { all.extend_from_slice(piece); all.len() < 8 << 20 })?;
        let all = String::from_utf8_lossy(&all);
        let names = wire::listed(&all);
        if names.is_empty() { return Err(Trouble::Broken) }
        let levels = wire::levels(&all, model).unwrap_or_else(|| maker.levels(model).to_vec());
        say(Word::Models(names.into_iter().map(|n| (n.clone(), n)).collect(), levels.into_iter().map(|l| (l.into(), l.into())).collect()));
        return Ok(())
    };
    let mut talk = Talk::new(maker.way, model, effort, brief, sees, &order).ok_or(Trouble::Broken)?;
    // (The task has its own limit of steps, that ends this first.)
    for _ in 0..120 {
        let (mut hearing, mut bad, mut over) = (talk.hear(), false, false);
        let came = ask(&talk.url(), &headers, Some(&talk.body()), &live, &mut |piece| {
            match hearing.feed(piece, &mut |t| say(Word::Text(t.into()))) { Ok(o) => over = o, Err(_) => bad = true }
            !bad && !over
        });
        match came {
            // (Not all models let themselves be told how much to think.)
            Err(Fail::Answer(400 | 422)) if !talk.effort.is_empty() => { talk.effort.clear(); continue }
            came => came?,
        }
        if bad { return Err(Trouble::Broken) }
        let heard = hearing.end().map_err(|_| Trouble::Broken)?;
        if heard.calls.is_empty() { return Ok(()) }
        let mut outs = Vec::new();
        for call in &heard.calls { outs.push(tool(call.name.clone(), call.args.clone()).ok_or(Trouble::Broken)?); }
        talk.went(&heard, &outs);
    }
    Err(Trouble::Broken)
}

// ---- By a program

/// That program, where the person's `PATH` has it. (Not where we are run from: only there.)
pub fn find(exe: &str) -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    // (Where some put themselves, and a `PATH` read before they were installed doesn't say.)
    let more = home.iter().flat_map(|h| [h.join(r".local\bin"), h.join(r"AppData\Roaming\npm"), h.join(r"AppData\Local\agy\bin")]);
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).chain(more).filter(|d| d.is_absolute()).flat_map(|d| [d.join(format!("{exe}.exe")), d.join(format!("{exe}.cmd"))]).find(|p| p.is_file())
}

/// Somebody is signed in to it, as far as can be known without running it; and the home it must have, if it isn't the person's own.
fn signed(maker: &Maker) -> Result<Option<PathBuf>, Trouble> {
    match maker.signs() {
        Some(Ai::ANTIGRAVITY) => antigravity::for_lumbi().map(Some).ok_or(Trouble::SignedOut),
        // (To know it of Claude's it would have to be run, and it says it itself.)
        Some(of) if !of.is_claude() && ai::signed(of).1 == Some(Not::SignedOut) => Err(Trouble::SignedOut),
        _ => Ok(None),
    }
}

/// The longest line heard of it.
const LINE: u64 = 8 << 20;

fn line(from: &mut impl BufRead) -> Option<String> {
    let mut all = Vec::new();
    from.take(LINE).read_until(b'\n', &mut all).ok().filter(|n| *n > 0 && (*n as u64) < LINE)?;
    Some(String::from_utf8_lossy(&all).trim().to_string())
}

pub(crate) fn start(command: &mut Command, halt: &Halt) -> Option<Child> {
    let child = command.spawn().ok()?;
    // ponytail: in the job right after it starts, not from birth; by STARTUPINFOEX if one ever gets to start another before.
    let kept = unsafe { AssignProcessToJobObject(*halt.job, HANDLE(child.as_raw_handle())) }.is_ok();
    if !kept || !halt.live() {
        let mut child = child;
        _ = child.kill();
        return None
    }
    Some(child)
}

#[expect(clippy::too_many_arguments, reason = "one call, and what its test makes up")]
fn program(speaks: Speaks, (exe, home): (&Path, Option<&Path>), own: &[&str], us: &Path, model: &str, effort: &str, brief: &str, sees: bool, order: Option<&str>, halt: &Arc<Halt>, say: &dyn Fn(Word), tool: impl Fn(String, String) -> Option<Outcome> + Send + 'static) -> Result<(), Trouble> {
    // (An empty folder: what these read of the one they are in isn't anybody's.)
    let folder = std::env::temp_dir().join("lumbak-lumbi");
    std::fs::create_dir_all(&folder).map_err(|_| Trouble::Broken)?;
    // (A name nobody can tell beforehand; and what counts is who comes by it.)
    let pipe = format!(r"\\.\pipe\lumbak-lumbi-{:016x}{:016x}", random(), random());
    let us = us.to_str().ok_or(Trouble::Broken)?;
    let server = Server { exe: us, args: [TOOLS, &pipe] };
    let serves = order.is_some().then(|| serve(&pipe, sees, halt.clone(), tool)).flatten();
    if order.is_some() && serves.is_none() { return Err(Trouble::Broken) }
    let file = folder.join("tools.json");
    if speaks == Speaks::Claude { std::fs::write(&file, guest::config(&server)).map_err(|_| Trouble::Broken)?; }
    let launch = guest::launch(speaks, own, &server, file.to_str().ok_or(Trouble::Broken)?, model, effort, brief, order.unwrap_or_default());
    let talk = || {
        let mut command = Command::new(exe);
        command.args(&launch.args).current_dir(&folder).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0);
        if home.is_some_and(|home| !antigravity::dress(&mut command, home)) { return Err(Trouble::Broken) }
        let mut child = start(&mut command, halt).ok_or(Trouble::NoProgram)?;
        let (mut to, from) = (child.stdin.take(), child.stdout.take().ok_or(Trouble::Broken)?);
        let mut tell = |text: &str, last: bool| {
            _ = to.as_mut().map(|to| to.write_all(text.as_bytes()).and_then(|()| to.flush()));
            if last { to = None; }
        };
        tell(&launch.input, launch.closes);
        let mut guest = Guest::new(speaks, order.is_some().then_some(&server), &folder.to_string_lossy(), model, effort, brief, order);
        // (Read apart: what it does by itself is waited for so long and no more. It ends with the program.)
        let (send, lines) = sync_channel(64);
        std::thread::Builder::new().spawn(move || {
            let mut from = BufReader::new(from);
            while let Some(line) = line(&mut from) { if send.send(line).is_err() { return } }
        }).map_err(|_| Trouble::Broken)?;
        loop {
            let line = match guest.until().map(|until| lines.recv_timeout(until.saturating_duration_since(Instant::now()))) {
                None => lines.recv().map_err(|_| RecvTimeoutError::Disconnected),
                Some(came) => came,
            };
            let line = match line { Ok(line) => line, Err(RecvTimeoutError::Timeout) => return Err(Trouble::Itself), Err(RecvTimeoutError::Disconnected) => break };
            for word in guest.heard(&line) {
                match word {
                    guest::Word::Tell(text) => tell(&(text + "\n"), false),
                    guest::Word::Text(text) => say(Word::Text(text)),
                    guest::Word::Models(all, levels) => say(Word::Models(all, levels)),
                    guest::Word::Over(how) => return how.map_err(Trouble::from),
                }
            }
        }
        // (It went without a word of how it ended.)
        Err(Trouble::Broken)
    };
    let came = talk();
    if halt.live() {
        // (Before the word that it is over, which is the last.)
        unsafe { _ = TerminateJobObject(*halt.job, 0) };
    }
    if let Some(done) = serves {
        done.store(true, Ordering::Release);
        // (Who waits for somebody to come by the pipe is told by coming.)
        drop(std::fs::File::open(&pipe));
    }
    came
}

fn random() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish()
}

/// What lumbak is run with to hand the tools over: by a program that thinks for Lumbi, and nobody else.
pub const TOOLS: &str = "--lumbi-tools";

/// Our tools, for whoever comes by that pipe and was started by this job. True, in what it gives: it is done with.
fn serve(name: &str, sees: bool, halt: Arc<Halt>, tool: impl Fn(String, String) -> Option<Outcome> + Send + 'static) -> Option<Arc<AtomicBool>> {
    let wide = HSTRING::from(name);
    let pipe = unsafe { CreateNamedPipeW(&wide, PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_TYPE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, 1, 64 << 10, 64 << 10, 0, None) };
    if pipe.is_invalid() { return None }
    let mut to = unsafe { std::fs::File::from_raw_handle(pipe.0) };
    let done = Arc::new(AtomicBool::new(false));
    let over = done.clone();
    std::thread::Builder::new().spawn(move || {
        while !over.load(Ordering::Acquire) && halt.live() {
            let pipe = HANDLE(to.as_raw_handle());
            unsafe {
                // (An error too if somebody came before it was waited for: who they are is looked at next, not that.)
                _ = ConnectNamedPipe(pipe, None);
                let mut pid = 0;
                let ours = GetNamedPipeClientProcessId(pipe, &mut pid).is_ok()
                    && OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).is_ok_and(|p| halt.has(*Owned::new(p)));
                if ours {
                    let Ok(from) = to.try_clone() else { return };
                    let mut from = BufReader::new(from);
                    // (Each line of theirs has one of ours, that may say nothing: so neither waits for what never comes.)
                    while let Some(line) = line(&mut from) {
                        let say = match guest::request(&line, sees) {
                            Request::Answer(answer) => answer,
                            Request::Call(id, name, args) => match tool(name, args) { Some(out) => guest::answer(&id, &out), None => return },
                            Request::None => String::new(),
                        };
                        if writeln!(to, "{say}").is_err() { break }
                    }
                }
                _ = DisconnectNamedPipe(pipe);
            }
        }
    }).ok()?;
    Some(done)
}

/// What lumbak does when it is run with [`TOOLS`]: from who ran it to the pipe, a line there and a line back. It opens nothing
/// else, and knows nothing.
pub fn relay(pipe: &str) {
    if !pipe.starts_with(r"\\.\pipe\lumbak-lumbi-") { return }
    let since = Instant::now();
    let mut to = loop {
        match std::fs::OpenOptions::new().read(true).write(true).open(pipe) {
            Ok(file) => break file,
            // (One of ours may still be on it.)
            Err(_) if since.elapsed() < Duration::from_secs(5) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return,
        }
    };
    let Ok(from) = to.try_clone() else { return };
    let (mut from, mut asked, mut out) = (BufReader::new(from), std::io::stdin().lock(), std::io::stdout().lock());
    while let Some(said) = line(&mut asked) {
        if said.is_empty() { continue }
        if writeln!(to, "{said}").is_err() { return }
        let Some(answer) = line(&mut from) else { return };
        if !answer.is_empty() && (writeln!(out, "{answer}").is_err() || out.flush().is_err()) { return }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, PoisonError};

    fn words() -> (Arc<Mutex<Vec<String>>>, impl Fn(Word) + Clone) {
        let all = Arc::new(Mutex::new(Vec::new()));
        let to = all.clone();
        (all, move |word| to.lock().unwrap_or_else(PoisonError::into_inner).push(match word {
            Word::Text(t) => t,
            Word::Tool(name, args, out) => { _ = out.send("Done.".into()); format!("{name} {args}") }
            Word::Models(all, _) => all.into_iter().map(|m| m.0).collect::<Vec<_>>().join(" "),
            Word::Over(how) => format!("{how:?}"),
        }))
    }

    /// With a made-up provider: turned down once for how much it was told to think, a step asked for and done, what came of it
    /// told, and the last word; the key goes in the header and nowhere else.
    #[test]
    fn an_api_is_asked_until_it_has_no_more_to_do() {
        let maker = Maker::of("openrouter").unwrap();
        let asked = Mutex::new(Vec::new());
        let ask = |url: &str, headers: &[(&str, &str)], body: Option<&str>, _: &dyn Fn() -> bool, sink: &mut dyn FnMut(&[u8]) -> bool| {
            assert!(url == "https://openrouter.ai/api/v1/chat/completions" && headers.contains(&("Authorization", "Bearer made-up")) && !body.unwrap().contains("made-up"));
            let mut asked = asked.lock().unwrap();
            asked.push(body.unwrap().to_string());
            match asked.len() {
                1 => return Err(Fail::Answer(400)),
                2 => _ = sink(b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"a\",\"function\":{\"name\":\"order\",\"arguments\":\"{\\\"text\\\":\\\"mute\\\"}\"}}]}}]}\n\ndata: [DONE]\n"),
                _ => _ = sink(b"data: {\"choices\":[{\"delta\":{\"content\":\"Hecho\"}}]}\n\ndata: [DONE]\n"),
            }
            Ok(())
        };
        let (all, say) = words();
        let halt = Halt::new().unwrap();
        api(maker, "m", "high", String::new(), false, Some("silencio".into()), &halt, &say, &asks(say.clone()), &ask, || Some("made-up".into())).unwrap();
        assert_eq!(*all.lock().unwrap(), [r#"order {"text":"mute"}"#, "Hecho"]);
        assert_eq!(api(maker, "m", "", String::new(), false, Some("a".into()), &halt, &say, &asks(say.clone()), &ask, || None), Err(Trouble::NoKey));
        let asked = asked.into_inner().unwrap();
        assert!(asked[0].contains(r#""reasoning_effort":"high""#) && !asked[1].contains("effort") && asked[2].contains("Done."));
    }

    /// A made-up program of the protocol, that is a script: it is told the order, comes for our tools by the pipe it was
    /// given, uses one and ends. Another that never ends is gone as soon as it isn't wanted.
    #[test]
    fn a_program_uses_our_tools_and_is_gone_when_told() {
        const FAKE: &str = r#"
$in = [Console]::In; function Say($s) { [Console]::Out.WriteLine($s); [Console]::Out.Flush() }
$null = $in.ReadLine(); Say '{"id":0,"result":{}}'
$new = $in.ReadLine() | ConvertFrom-Json; $name = $new.params.mcpServers[0].args[1] -replace '^\\\\\.\\pipe\\', ''
Say '{"id":2,"result":{"sessionId":"s"}}'
$ask = $in.ReadLine() | ConvertFrom-Json; $order = $ask.params.prompt[0].text
if ($order -match 'itself') { Say '{"method":"session/update","params":{"update":{"sessionUpdate":"tool_call","toolCallId":"c","kind":"execute","title":"dir","status":"in_progress"}}}'; Start-Sleep 60 }
if ($order -match 'forever') { Say '{"method":"session/update","params":{"update":{"sessionUpdate":"agent_message_chunk","content":{"text":"here"}}}}'; Start-Sleep 60 }
$pipe = [IO.Pipes.NamedPipeClientStream]::new('.', $name, 'InOut'); $pipe.Connect(5000)
$r = [IO.StreamReader]::new($pipe); $w = [IO.StreamWriter]::new($pipe); $w.AutoFlush = $true
$w.WriteLine('{"id":1,"method":"tools/call","params":{"name":"order","arguments":{"text":"mute"}}}')
$got = ($r.ReadLine() | ConvertFrom-Json).result.content[0].text
Say ('{"method":"session/update","params":{"update":{"sessionUpdate":"agent_message_chunk","content":{"text":"' + $got + '"}}}}')
Say '{"id":4,"result":{"stopReason":"end_turn"}}'
Start-Sleep 60
"#;
        let script = std::env::temp_dir().join(format!("lumbak-made-up-{}.ps1", std::process::id()));
        std::fs::write(&script, FAKE).unwrap();
        let shell = Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
        let args = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script.to_str().unwrap()];
        let us = std::env::current_exe().unwrap();
        let halt = Arc::new(Halt::new().unwrap());
        let (all, say) = words();
        let came = program(Speaks::Acp, (shell, None), &args, &us, "", "", "BRIEF", false, Some("mute"), &halt, &say, asks(say.clone()));
        assert_eq!((came, all.lock().unwrap().join("|")), (Ok(()), r#"order {"text":"mute"}|Done."#.to_string()));

        // One that goes on with something of its own, and asks for no leave.
        let halt = Arc::new(Halt::new().unwrap());
        assert_eq!(program(Speaks::Acp, (shell, None), &args, &us, "", "", "", false, Some("itself"), &halt, &|_| {}, |_, _| None), Err(Trouble::Itself));

        let halt = Arc::new(Halt::new().unwrap());
        let (all, say) = words();
        let stopper = halt.clone();
        let stopped = Arc::new(Mutex::new(None));
        let at = stopped.clone();
        let stop = move |word: Word| {
            say(word);
            *at.lock().unwrap() = Some(Instant::now());
            stopper.stop();
        };
        let came = program(Speaks::Acp, (shell, None), &args, &us, "", "", "", false, Some("forever"), &halt, &stop, |_, _| None);
        let took = stopped.lock().unwrap().unwrap().elapsed();
        _ = std::fs::remove_file(&script);
        assert!(came.is_err() && *all.lock().unwrap() == ["here"] && took < Duration::from_millis(100), "{took:?}");
    }

    /// With no account of lumbak's to go by, Antigravity's program isn't run: it would be by the person's own.
    #[test]
    fn antigravity_goes_only_by_an_account_of_lumbaks() {
        assert_eq!(signed(Maker::of("antigravity").unwrap()), Err(Trouble::SignedOut));
        assert_eq!(["claude_cli", "copilot", "opencode_go"].map(|id| signed(Maker::of(id).unwrap())), [const { Ok(None) }; 3]);
    }

    /// Who wasn't started by the job gets nothing by the pipe, whatever name they come by.
    #[test]
    fn a_stranger_gets_no_tools() {
        let halt = Arc::new(Halt::new().unwrap());
        let name = format!(r"\\.\pipe\lumbak-lumbi-test-{}", std::process::id());
        let done = serve(&name, false, halt.clone(), |_, _| panic!("a stranger's")).unwrap();
        let mut to = std::fs::OpenOptions::new().read(true).write(true).open(&name).unwrap();
        _ = writeln!(to, r#"{{"id":1,"method":"tools/call","params":{{"name":"order","arguments":{{"text":"mute"}}}}}}"#);
        let mut got = String::new();
        _ = to.read_to_string(&mut got);
        assert!(got.is_empty(), "{got}");
        done.store(true, Ordering::Release);
        drop(std::fs::File::open(&name));
    }
}
