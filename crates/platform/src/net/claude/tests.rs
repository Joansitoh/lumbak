use super::*;
use std::time::Instant;

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let at = std::env::temp_dir().join(format!("lumbak2-claude-{}-{name}", std::process::id()));
        _ = fs::remove_dir_all(&at);
        fs::create_dir_all(&at).unwrap();
        Temp(at)
    }

    fn with(self, file: &str, text: &str) -> Temp {
        let file = self.0.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
        self
    }

    /// A program that says that it is a new one, and does `rest` with anything else.
    fn code(&self, rest: &str) -> Code {
        self.of("2.1.355 (Claude Code)", rest)
    }

    fn of(&self, version: &str, rest: &str) -> Code {
        let exe = self.0.join("claude.cmd");
        fs::write(&exe, format!("@echo off\r\nif \"%~1\"==\"--version\" (echo {version}& exit /b 0)\r\necho %*>>\"%~dp0asked\"\r\n{rest}\r\n").replace("\r\r", "\r")).unwrap();
        Code { exe, ours: self.0.join("claude") }
    }

    fn asked(&self) -> String {
        fs::read_to_string(self.0.join("asked")).unwrap_or_default()
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        _ = fs::remove_dir_all(&self.0);
    }
}

const IN: &str = r#"{"loggedIn":true,"authMethod":"claude.ai","email":"someone@example.com","subscriptionType":"max"}"#;
const REPORT: &str = "{\"type\":\"system\"}\n{\"type\":\"assistant\",\"usage_report\":{\"rate_limits\":{\"limits\":[{\"kind\":\"session\",\"group\":\"session\",\"percent\":14,\"resets_at\":null,\"scope\":null}]}}}\n";
/// What is in `in` is who is signed in, and in `report` how much is used.
const GOOD: &str = "if \"%~1\"==\"auth\" (type \"%~dp0in\"& exit /b 0)\r\ntype \"%~dp0report\"";
/// It waits for longer than any of these does. (Not for much longer: what a sign-in lets live is still there after them.)
const FOREVER: &str = "ping -n 15 127.0.0.1 >nul";

#[test]
fn it_is_asked_who_is_signed_in_and_then_how_much_is_used() {
    let temp = Temp::new("good").with("in", IN).with("report", REPORT);
    let usage = temp.code(GOOD).ask(1);
    assert!(usage.fail.is_none() && usage.limits.len() == 1 && usage.limits[0].used == 14.0);
    assert!(usage.account.name == "someone@example.com" && usage.account.plan == "Max");
    let asked = temp.asked();
    assert_eq!(asked.lines().map(str::trim).collect::<Vec<_>>(), ["auth status", r#"--safe-mode --strict-mcp-config --setting-sources "" --no-session-persistence -p /usage --output-format stream-json --verbose"#]);
    assert!(fs::read_dir(temp.0.join("claude/empty")).unwrap().next().is_none());
}

#[test]
fn what_goes_wrong_is_said_by_its_kind_and_no_more_is_asked() {
    let temp = Temp::new("wrong").with("in", r#"{"loggedIn":false}"#).with("report", REPORT);
    let out = temp.code(&GOOD.replacen("/b 0", "/b 1", 1)).ask(1);
    assert!(out.fail == Some(Fail::SignedOut) && temp.asked().lines().count() == 1);
    // An old one is asked for nothing: it could take it for something to think about.
    let temp = Temp::new("old").with("in", IN).with("report", REPORT);
    assert!(temp.of("2.1.20 (Claude Code)", GOOD).ask(1).fail == Some(Fail::Old) && temp.asked().is_empty());
    assert!(temp.of("what", GOOD).ask(1).fail == Some(Fail::Unexpected) && temp.asked().is_empty());
    // One that doesn't know how to tell it; and what makes no sense.
    let temp = temp.with("report", "{\"type\":\"assistant\",\"message\":{}}");
    assert_eq!(temp.code(GOOD).ask(1).fail, Some(Fail::Old));
    let temp = temp.with("report", "<html>");
    assert_eq!(temp.code(GOOD).ask(1).fail, Some(Fail::Unexpected));
    // Another account, that nobody signed in: no program is run for it.
    let before = temp.asked().len();
    assert!(temp.code(GOOD).ask(2).fail == Some(Fail::SignedOut) && temp.asked().len() == before);
}

#[test]
fn it_is_not_heard_without_end_nor_waited_for() {
    let temp = Temp::new("long").with("in", &"x".repeat(SAID as usize + 1)).with("report", "");
    let code = temp.code(&format!("type \"%~dp0in\"\r\n{FOREVER}"));
    let since = Instant::now();
    assert_eq!(code.says(1, &["a"], Duration::from_secs(20)), Err(Fail::Unexpected));
    assert!(since.elapsed() < Duration::from_secs(12));
    // One that never ends, with what it started.
    let code = temp.code(&format!("echo here\r\n{FOREVER}"));
    let mut command = code.command(1).unwrap();
    command.arg("a").stdin(Stdio::null()).stdout(Stdio::piped());
    let since = Instant::now();
    assert_eq!(said(&mut command, Duration::from_millis(700)), None);
    assert!(since.elapsed() < Duration::from_secs(10));
}

#[test]
fn only_what_is_to_be_known_of_the_users_goes_with_it() {
    let out = |name: &str| [true, false].map(|first| theirs(OsStr::new(name), first));
    assert_eq!([out("CLAUDECODE"), out("claude_code_entrypoint"), out("CLAUDE_CODE_OAUTH_TOKEN")], [[true; 2]; 3]);
    assert_eq!([out("CLAUDE_CONFIG_DIR"), out("ANTHROPIC_API_KEY"), out("Anthropic_Base_Url")], [[false, true]; 3]);
    assert_eq!([out("PATH"), out("USERPROFILE"), out("XCLAUDE_CODE_A"), out("CLAUDE_CODE_GIT_BASH_PATH")], [[false; 2]; 4]);
    // And an account of lumbak's is told its folder; the first is told of none.
    let temp = Temp::new("told");
    let code = temp.code("echo [%CLAUDE_CONFIG_DIR%] [%DISABLE_AUTOUPDATER%] [%CD%]");
    let own = code.says(3, &["a"], SOON).unwrap();
    assert!(own.trim().eq_ignore_ascii_case(&format!("[{0}\\3] [1] [{0}\\empty]", temp.0.join("claude").display())), "{own}");
    let first = code.command(1).unwrap();
    assert!(first.get_envs().all(|(name, value)| name != "CLAUDE_CONFIG_DIR" || value.is_none()));
    assert!(code.command(0).is_none() && code.command(10).is_none());
}

#[test]
fn who_signs_in_is_known_and_a_folder_is_kept_only_for_them() {
    let temp = Temp::new("in").with("in", IN);
    let at = temp.0.join("claude/2");
    let login = |then: &str| format!("if \"%~2\"==\"status\" (type \"%~dp0in\"& exit /b 0)\r\nif \"%~2\"==\"login\" ({then})");
    let sign = |code: &Code, within| code.sign_in(2, &Stop::new().unwrap(), Duration::from_millis(within));
    assert!(sign(&temp.code(&login("exit /b 0")), 20_000).is_ok_and(|account| account.name == "someone@example.com") && at.is_dir());
    // The one there was stays, however another try ends.
    assert!(sign(&temp.code(&login("exit /b 1")), 20_000).err() == Some(Ended::Closed) && at.is_dir());
    fs::remove_dir(&at).unwrap();
    assert!(sign(&temp.code(&login("exit /b 1")), 20_000).err() == Some(Ended::Closed) && !at.exists());
    assert!(sign(&temp.code(&login(FOREVER)), 500).err() == Some(Ended::Late) && !at.exists());
    // It ends well and nobody is in; and an old one can't.
    let temp = temp.with("in", r#"{"loggedIn":false}"#);
    assert!(sign(&temp.code(&login("exit /b 0")), 20_000).err() == Some(Ended::Closed) && !at.exists());
    assert!(sign(&temp.of("1.0.0", ""), 20_000).err() == Some(Ended::Failed) && !at.exists());
    // The first is never signed in from here.
    assert_eq!(temp.code("").sign_in(1, &Stop::new().unwrap(), SOON).err(), Some(Ended::Failed));
}

/// Its script ends, and what isn't its own (here `ping`, for the browser) goes on.
#[test]
fn a_sign_in_is_cancelled_and_the_browser_stays() {
    let temp = Temp::new("cancel");
    let code = temp.code(&format!("echo.>\"%~dp0began\"\r\n{FOREVER}"));
    let stop = Stop::new().unwrap();
    let named = |stop: &Stop| -> Vec<String> {
        running(&stop.0).into_iter().filter_map(|id| unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) }.ok().and_then(|process| image(*unsafe { Owned::new(process) }))).collect()
    };
    let came = std::thread::scope(|all| {
        let signs = all.spawn(|| code.sign_in(4, &stop, Duration::from_secs(30)));
        let since = Instant::now();
        while !named(&stop).iter().any(|name| name == "ping.exe") && since.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let before = named(&stop);
        assert!(before.iter().any(|name| name == "cmd.exe") && before.iter().any(|name| name == "ping.exe"), "{before:?}");
        // (It is seen before it has begun, and one still beginning ends with the console of who began it. A browser has none.)
        std::thread::sleep(Duration::from_millis(500));
        stop.stop();
        signs.join().unwrap()
    });
    assert!(came.err() == Some(Ended::Cancelled) && stop.stopped() && !temp.0.join("claude/4").exists());
    let after = named(&stop);
    stop.0.stop();
    assert!(after.iter().any(|name| name == "ping.exe") && !after.iter().any(|name| name == "cmd.exe"), "{after:?}");
    // One that was cancelled before it began doesn't.
    assert_eq!(code.sign_in(4, &stop, SOON).err(), Some(Ended::Cancelled));
}

#[test]
fn an_account_that_goes_takes_its_folder_and_nothing_a_link_leads_to() {
    let temp = Temp::new("out").with("claude/2/a/b", "x").with("claude/3/a", "x").with("elsewhere/precious", "x");
    let (ours, elsewhere) = (temp.0.join("claude"), temp.0.join("elsewhere"));
    let link = |at: &Path| assert!(Command::new("cmd").args(["/d", "/c", "mklink", "/J"]).arg(at).arg(&elsewhere).stdout(Stdio::null()).status().unwrap().success());
    link(&ours.join(r"2\a\link"));
    link(&ours.join("5"));
    let code = temp.code("echo [%CLAUDE_CONFIG_DIR%]>>\"%~dp0asked\"");
    code.sign_out(2);
    assert!(temp.asked().starts_with("auth logout") && temp.asked().to_lowercase().contains(r"claude\2]"));
    assert!(delete(&ours, 2) && !ours.join("2").exists() && ours.join("3").exists());
    assert!(folder(&ours, 5).is_none() && delete(&ours, 5) && fs::symlink_metadata(ours.join("5")).is_err());
    assert!(elsewhere.join("precious").exists() && delete(&ours, 7));
    // Nor the first's, nor where there is no account, nor through a folder that is really elsewhere.
    let away = temp.0.join("away");
    link(&away);
    fs::create_dir(elsewhere.join("2")).unwrap();
    assert!(!delete(&ours, 1) && !delete(&ours, 0) && !delete(&away, 2) && !delete(Path::new("claude"), 3) && elsewhere.join("2").exists());
    let before = temp.asked().len();
    code.sign_out(1);
    assert_eq!(temp.asked().len(), before);
    // (Its links go before it: what empties it is the library's too, but this one is a test's own.)
    fs::remove_dir(&away).unwrap();
}

#[test]
fn the_newest_file_of_the_desktop_app_is_read_and_no_other() {
    const NAME: &str = "plan-usage-history.json";
    let temp = Temp::new("desktop");
    let find = |temp: &Temp| written(Some(temp.0.join("r")), Some(temp.0.join("l")));
    assert_eq!(find(&temp), None);
    let temp = temp.with(&format!("r/Claude/{NAME}"), "1").with(&format!("l/Packages/Other_1/LocalCache/Roaming/Claude/{NAME}"), "2").with(&format!("l/Packages/Claude_x/LocalCache/Roaming/Claude/{NAME}"), "3").with(&format!("l/Claude-Data/a/{NAME}"), "4");
    let aged = |file: &str, days: u64| fs::File::options().write(true).open(temp.0.join(file)).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_secs(days * 86400)).unwrap();
    let read = || fs::read_to_string(find(&temp).unwrap()).unwrap();
    aged(&format!("r/Claude/{NAME}"), 3);
    aged(&format!("l/Claude-Data/a/{NAME}"), 2);
    assert_eq!(read(), "3");
    aged(&format!("l/Packages/Claude_x/LocalCache/Roaming/Claude/{NAME}"), 9);
    assert_eq!(read(), "4");
    assert_eq!(desktop(2).err(), Some(Fail::SignedOut));
}
