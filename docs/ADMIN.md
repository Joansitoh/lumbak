# Administrators' windows

The bar is an ordinary program and stays one. Windows (UIPI) keeps such a program from acting on the windows of one that runs as administrator, and doesn't
call its keyboard hook while one is in front.

| Over an administrator's window | By itself | With the helper |
|---|---|---|
| Its button, title, icon, live preview; bars over it | Works | |
| To the front, if it isn't minimised | Works | |
| Minimise, back from minimised, close | `ShowWindowAsync` and `WM_CLOSE` are refused (error 5). Then what its own frame's buttons send is posted, `WM_SYSCOMMAND` (`wins::told`), which has been seen to come through on Windows 11 for the first two; nobody has told of the third | If that is refused too, the helper does it |
| The Windows key, Win and a number, Win+N, Win+A | Windows' own answer | The bar's |
| Alt+Tab, Win+Tab | By hot key, if no other program has it; to a minimised one, as above | The bar's. A helper from before these two refuses them, and is asked for the rest: the settings say to turn it on again |
| End task, moving it by its preview, the buttons a program puts under its preview (unless it lets them in, as Microsoft tells it to) | Don't work | Don't either: the less it can be asked, the better |

**The helper** (`platform::admin::helper`) is the same exe with a flag, an administrator's rights, no window, no compositor, no COM and a thread that sleeps until the pipe,
the bar's end or another window in front wakes it; the hook has its own thread, only while an administrator's window is in front. It ends with the bar, and
if none greets it in 10 s. At rest it should hold 1 or 2 MB of its own (reasoned, not measured).

**What is said** (`core::admin`): the bar writes 16 bytes to a named pipe and reads 8. They hold the protocol's number, what (these keys are mine; minimise,
close, bring) and a window. The other way there is one thing: a number posted to the bar's thread (`WM_APP + 81`) for what a key asked for, never the key. The bar
asks on a thread of its own, waits 300 ms, and starts the task if nobody answers; if that doesn't bring it in some 2 s it isn't asked again until the bar starts again
or the switch is turned.

**Turning it on** (`platform::admin::setup`): from the user's click the exe starts itself by `runas`, which is Windows' one question. That process copies *itself* to
`C:\Program Files\lumbak\<SID>`, which only administrators write in, and makes a task of the highest run level with no trigger. The task starts that copy and never the
one in `%LOCALAPPDATA%`, which any program of the user can change. The switch is on if the file is there: it is no setting. An account that is no
administrator's isn't offered it.

**After an update** the copy stays as it was: changing it needs the user's consent, and an update never asks. So `PROTOCOL` goes up only when an old one would
misunderstand; then it answers that it is of another version, and the settings say to turn it on again.

What somebody hostile could try, being a program of the same user with no more rights than any:

| They | It comes to |
|---|---|
| Write to the pipe | At worst, an administrator's window of this session is minimised, closed as its X does, or brought to the front. Nothing else can be asked: no text, path, key or command is ever read, and the window is looked at by the helper itself |
| Say they are the bar | They learn that Win, or Win with a number, N, A or Tab, or Alt+Tab, was pressed over an administrator's window; and the bar isn't told until it greets again |
| Keep the pipe busy, or start the task | The helper doesn't answer the bar, or runs 10 s for nobody |
| Make a pipe of that name first | The bar looks at which file its owner runs, and says nothing to it; the helper doesn't start with the name taken |
| Change the program it runs, or its task | Both are the administrators', who may be the only ones to write in them. No variable is in the task's path, and libraries are loaded from System32 only |
| Change lumbak's file between the user's yes and the copy | The file is held, and must be the very one the process runs (`setup::itself`) |
| Put a link in the way | Refused |
| Change lumbak's file **before** the user turns it on | They get what the user says yes to. So it is with anything that isn't in the programs' folder; only a signature would show it |

Another user, a web page's process and a Store app can't open the pipe at all. A session has its own pipe, and a user their own copy and task. With Windows' *Administrator
protection* the helper runs as another, hidden, account: that is why the user's number is told to it and not looked up (reasoned, not tried).

Where it is offered: Settings > System; and once each time the bar runs, when something of the user's comes to nothing for this, on the main pill, or in a dialog of
Windows' where that is not there or stands (`app/src/program/admin.rs`). "Don't ask again" is kept in `state.toml` (`admin_told`). None of it has been run for real yet: the
tests copy to a folder of their own, and never have Windows ask.
