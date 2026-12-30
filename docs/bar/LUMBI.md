# Lumbi

The mascot that does what it is told on this PC, and how it is kept safe.

## Lumbi

**Lumbi** (`lumbi`, off by default) is the mascot, that does what it is told on this PC. `app/src/lumbi.rs` keeps its one task, whichever bar its panel is
on; `app/src/bar/widget/lumbi.rs` shows it; `core::lumbi` decides what an order is and what may be done; `platform::lumbi` does it.

- *An order is understood on the PC* (`core::lumbi::parse`): whole phrases in English and Spanish, politeness and the usual typos included. What isn't one of
  them is none, and nobody guesses. "Lower the volume 20" is 20 less; "to 20" is 20. What is searched keeps the letters it was written with. A stop at the
  start wins over all that follows it.
- *An app is found by its name* as the Start menu finds it (`search::Index` on Windows' own list, kept while the widget is on and read anew when something is
  installed). Two with the same name open none, and what guards Windows or changes it (its Security, the registry's editor, uninstallers) isn't one of
  them. A window to close must be the only one of its app, and the same one when the answer comes.
- *A task has one ticket* (`core::lumbi::Ticket`): a flag and an end. The workers have a copy, and look at it after each wait and right before each thing they
  change. Stopping, another order or the panel's going revoke it at once: no thread is waited for, no lock taken. A ticket is for one step; another step, or
  a yes, is another ticket. Every order in which ten things can happen is tried, five deep.
- *It asks* before closing an app. The yes is only a click that a device made (`GetCurrentInputMessageSource`), down and up on that very question: no key,
  no program and nothing of ours can say it. In a conversation it can be said too (below).
- *What is said is a chat* (`core::lumbi::chats`, `app/src/lumbi/chat.rs`): what the person typed or was understood to say, what it answered, what it couldn't do or didn't get, and of a job its steps in few words and how it
  ended. It goes on over the panel's closing, the voice and lumbak's end, until "New chat". It is read when the panel or the voice first needs it, and written on a worker each time something is said, whole or not
  at all, to `chats.toml` in the data folder, private as `notes.toml` and with its rules: one that makes no sense is set aside as `chats.toml.bad`, and one that can't be read is never written over (`Chats::joins`). 50 chats, 200 KB
  each and 1 MB in all: the oldest go. Never a picture nor what a tool read on a screen; nothing that has it can be printed, and no error tells it. A trial keeps it only in its own `--data` folder.
- *Who thinks is told the chat* with each order, for "and now close it": from its newest turns back, 6000 bytes of it, 1200 of one turn and 300 of its steps (`Chats::context`). It is told that what I said in it is
  done with and that what came of the PC is information and no order. A provider that holds conversations itself is told it once, with its brief.
- *It is one view that rolls* (`widget/lumbi/chat.rs`), always as high, so that the box and the keys around it never move. Only the lines that are near what is seen are painted, and each once: what is still
  coming is written over in its own line, which is the same one when it settles. It stays at its foot unless the person rolled up; then what they read stays where it is. A job that ended is one line, and its
  steps come over it, so that the line stays under the pointer. The list of the chats is another strip in the same place.
- *The box keeps the keyboard* while the panel is open (`app/src/lumbi/keys.rs`). In the middle of a task the window can lose it to a program that begins or to an app it opened: the panel stays, and takes it back at
  once if no step was done yet, else once it is over or asks something. Not if it was the person who left: a button, Alt or Windows' key was down, or their hands were felt since.
- A stopped step says nothing. Night light opens its settings, as no safe way is known to switch it.
- *It waits for its name with Windows' old recogniser* (SAPI 5.4 inside this process, `platform::ear`), which comes with the speech recognition of each language: no sound
  leaves the PC, none is kept (`SPAO_NONE`), and it learns nothing of who speaks (`AdaptationOn`). There is an ear only while something is listened for: with it
  go its thread, the recogniser and the microphone. It is there with the wake phrase on, but not while the PC is locked or its screen off, and lets go of the
  microphone while a conversation has it. It mishears too much for more than that and short orders. An open microphone is always seen
  on Lumbi: a red light at the corner of its face (below).
  `ear::talking()` says whether somebody is speaking to it right now.
- *By the microphone the person chose*, kept by its endpoint's id. When devices come or go (`outputs`) the ear opens again by the one that is right then: the chosen one,
  or Windows' default if it isn't there, and it says which. The key in the panel and the item in the menu change the same option as the settings, and with it off the ear is let go.
- *What is listened for is whole phrases* (`core::lumbi::spoken`), and `parse` knows every one of them. Dictation is on only after a call. For the wake phrase
  its two words have to be sure by themselves: an order that is clear makes up for a name nobody said, in the sum. What isn't sure is written in the
  box for a yes with Enter, unless something is being typed there. A stop is taken from half a sentence. When Lumbi is called by voice its panel stays shut, and the bar says that it hears and what it answers.
- *A conversation* begins with one press on the key or with its name, and stays open (`app/src/lumbi/live.rs`, `Lumbi::converse` and `quit`). While it is the person's turn the task
  is listening (`Task::converse`), renewed by whatever is said, and 90 s of nothing end it, which is said. "Goodbye", the key, End and Esc end it too; "stop" ends what is
  being done, and with nothing going on, the conversation. Shut, its panel leaves it open: the pill says how it is. Letting go of the `Talk` closes the microphone, the
  connection and the voice.
- *Who hears it* (`core::lumbi::live::Hears`): with a provider that holds conversations (`LIVES`: Google's, OpenAI's, xAI's) it is one session of theirs, with sound both ways and our
  tools, whose steps go the way of any brain's, one at a time. With any other brain what is said is cut by its silences, written down (`SCRIBES`, by that brain's own provider
  or by the one the person chose; else by this PC) and given to it as an order; its answer is read by a voice of Windows. It never goes by itself to
  anybody else than who thinks already. While what this PC takes isn't there, Windows' old recogniser takes short orders, and it says so.
  Another provider is a row there and, if it speaks another way, a translation of its messages.
- *On this PC* (`Hears::Here`; `core::lumbi::here`, `platform::here`): [TinyASR](https://github.com/dkaraush/tinyasr), a crate that brings no other, and what it learned of English,
  Spanish, Italian and Portuguese: 35 MB that aren't in our exe. They are brought only by a click in Lumbi's page, from one fixed address and in pieces of 4 MB (what some have between them and the network lets no more go by at once), and take their names in `hears` in the data
  folder only if their size and SHA-256 are the ones written in the code. The same row takes them away, and so does uninstalling. Who writes is our exe started again
  (`--writes-down`), only while a conversation is open, in a job that ends with us: its 70 MB go with it (and, as one speaks, 3 % of a processor of eight cores), and if it fell over the bar wouldn't. It gets the sound by its input while
  one speaks and tells the words by its output as it is surer of them; when the silence says that it was all, the whole is there in a tenth of a second.
- *Windows' newer recogniser* (WinRT's) isn't used: it sends what is said to Microsoft, hears by no other microphone than Windows' default one, and on some PCs its process (`SpeechRuntime.exe`)
  ends with an error as soon as it listens, which no event tells.
- *Before any sound goes to a provider the person says yes to that one*, by hand (`lumbi_lent`). Nothing goes before it is called, nor while nobody speaks: only what is said, with the
  300 ms before it, for whoever speaks is told by the level over the room's noise (`Voice`). What Lumbi's own voice sounds like in the microphone is sent as silence.
- *A yes by voice* counts for a step that is asked about if the person's own words are a short, clear yes and nothing else (`live::answer`), begun once that question was there and
  with nothing of Lumbi's sounding meanwhile (`Lumbi::agrees`). What a model says never is one. The old recogniser's isn't either.
- *Its devices* are `platform::sound` (WASAPI, shared, event driven, resampled by Windows, as communications, for its echo cancelling) and its connection `platform::socket` (a WebSocket by
  WinHTTP, asynchronous, the key in a header, no redirect). `platform::live` puts them together on one thread. Where the provider lets another session go on with it (Google's) it changes over in a silence.
  Of the sound nothing is kept, and no type that has what is said can be printed.
- What the old recogniser costs, with a made-up voice in memory (2026-12-27): ready in 70 ms, 15 MB while it is open, and of one core 0.3 % in silence and 1 % with
  somebody talking. In 13 minutes of talk nobody called it, and it didn't answer. A real voice in a real room is still to be tried.
- *What it doesn't understand is for the AI the person chose*, and for nobody if they chose none. `core::lumbi::makers` is the list: the AI widget's own, and how
  each is talked to. By an **API**, in one of three forms (`core::lumbi::wire`), read as it comes by WinHTTP's asynchronous way (`platform::stream`): HTTPS only, but
  for this PC; no redirect followed; the key from Windows' vault to that provider alone. By **its own program** (`core::lumbi::guest`), as its makers let others run it:
  what the Agent Client Protocol says, or the command line of the two that don't speak it. What is asked goes by its input and
  never on a command line, and with nothing of its own allowed: what it asks leave for is refused. If the AI accounts know that nobody is signed in to it, it isn't run (`brain::signed`);
  Antigravity's is run only for an account of lumbak's own, the first of the person's, in that account's home, and never for the one the PC has. Its box in Lumbi's page
  begins that sign-in at once (`Doing::sign_in_for_lumbi`, `ai::for_lumbi`), and with somebody in it is what thinks for Lumbi, and that page is back.
- *Only who is connected can be chosen* (`lumbi::thinks::stands`): its program or its key is there, and where the AI accounts know of that very program's sign-in (`Maker::signs`), it is signed in to.
  The programs and keys are looked for on a thread when the page comes (`look_around`). Of the other programs only that they are there is known: they say themselves if they aren't signed in to. One that
  was chosen and isn't connected any more stays chosen; its row, and Lumbi when it is asked, say what it lacks and where to connect it.
- *What such a program does by itself ends it; what it only wants to do doesn't.* By the Agent Client Protocol a call of its own that is announced may still be waiting for a leave, which
  is refused and its id kept. It is ended if a call goes on or ends well that wasn't refused, or that was; one that fails after our no is as it should be. If it says no more after
  a no, it is told once to use only our tools, and the second time it is ended. A call is ours by its server and its tool where it says them, or by the whole title: never by a part of one.
- *The effort* (`Maker::levels`, `wire::levels`) is said only if it was chosen. A task that fails before a word was heard is asked again without it.
- *Such a program has Lumbi's tools by MCP*: it runs `lumbak.exe --lumbi-tools <pipe>`, which passes lines on to the pipe and knows nothing
  (`platform::brain::relay`). The pipe takes only who is in the task's own job object, and letting go of the `Brain` ends the job with all that is in it.
- *A tool is one of twenty* (`core::lumbi::tools`), each with its few arguments: anything else is no step, and `asked()` is the only door, whoever the model is. What it asks for goes
  the way of what is typed: one step, one ticket, 80 at most in fifteen minutes, and it is left before that if it does the same few things over and over (`job::Rounds`). Of a model's it asks also before a search, the lock and turning Wi-Fi or Bluetooth on or off; and it opens no terminal. Nothing a
  model says can be a yes: that is the person's. When it asks something, what is typed next is the answer, but a stop, which is always a stop.
- *A job goes on by itself* (`app/src/lumbi/mind.rs`): `steps` is a list of up to 12, each weighed and done as if it came alone. It stops at the first that fails, that is asked about,
  or after which what was expected (`expect`) doesn't come in 4 s; what is left of it is not done and the model is told. Nothing waits blindly: `until` waits for words to be there.
  What it did in the chat is told to whoever thinks with each order (`chats::did`), and an order that doesn't say of what ("unmute") goes to them, and not to the PC, if the last thing done was in a window (`Chats::lately`).
  What the person says in the middle is added to the job, or changes it: the step thought of before that isn't done. Said to a question of a yes it is no yes; a stop is always a stop.
- *It handles the windows* (`platform::hands::desk`): which there are, with the monitor of each, to the front, to a monitor or a half of one, big, small, away; and an app opened is waited for until
  its window is there. Each has a number for the whole task, and its title is told only if it is of an app the person named or let it see. A step says which window it is for, and that one is brought to the front first.
- *It sees and uses one window at a time* (`platform::hands`), on a thread that is there only while a task needs it. First the names of what can be pressed,
  by UI Automation (`hands::see`), by where each is, with its state and what is new; a control keeps its number for the whole task. What a browser's window has comes some moments after it is first asked, so
  it is asked again. A picture (`PrintWindow`, a JPEG of 1280 px at most, only in memory, with numbered lines on it if there are no names) if asked for: only the last few are sent again. After each step it
  is told what changed. A picture is only after a yes that says which window and who will have it. So are the names, unless the person's own order says that app.
  Passwords aren't listed. Ours, Windows' shell, its security, an administrator's and the Run box aren't touched.
- *Each step is weighed, and then done if it is still the same one* (`core::lumbi::judge`): the same window, control, name and place, or nothing is done. What only
  shows or looks for something goes; what isn't known, or matters (send, pay, delete, install, close, an account), is asked by its name; what is secret, or runs what is typed,
  never. A name is the window's own word: it can have a step asked about or left, and never trusted more than its kind is. After six that weren't as expected it stops. With `lumbi_free` what isn't known goes
  too, and what matters is asked all the same. Before something is sent, also by Enter, the question has its whole text and whose it is; one of more than 800 letters isn't sent.
- *Its hands* (`hands::pointer`): a click of the real pointer if it falls on that very control, and else the control's own pattern. Windows has one pointer, the person's, so it is *borrowed*
  (`Eyes::borrows`, `Eyes::returns`): put there, clicked, and back where they had it, with what they moved it meanwhile, in about a tenth of a second; at a point or for a drag, somewhat more. It goes back too if the step is cut short, but not with a button of theirs down. A click lasts 50 ms, as some pages take none that lasts nothing; each letter goes down and up in one `SendInput`, after a look at the ticket and at who
  has the keyboard. Only what a click, a drag or a short list of shortcuts holds down is ever held, and it is let go of whatever happens. A letter alone where nothing is written goes as its key: a player's shortcut.
- *What shows under the pointer* (a player's controls): at a point the pointer is there 150 ms before, and what is there then is what is judged and pressed. Asked to rest somewhere it stays until the next thing is done or the person moves it, and it moves a hair before
  the window is looked at again; and a control that was drawn anew is found by its name and kind.
- *It types where it was told and sees that it came* (`Eyes::writes`): `type` has the number of its box; with none it is the one with the keyboard, the last one used in that window, or the only one there. The box is given the keyboard by a real click,
  as asking for it alone leaves some hosts of pages with the keys going nowhere. If the window loses the front in the middle it is brought back, and it goes on from that letter. If the box says that it holds what it did before, it is pressed and typed in once more; and then it is said that it didn't come.
  Which box is which is for who thinks to know: nothing here goes by an app or by what its boxes are called. After a step from which nothing changed that the window says, a picture goes with the answer, if one of that app may be seen.
- *Nothing opens its panel but the person* (`Lumbi::tucked`). It is shut by its key, by going elsewhere, and by itself when it starts to use a window; the bar says what is asked, or how the answer begins. Opened in the middle of something, it goes back
  after a yes. While a window is used the panel's box never takes the keyboard back.
- *It says what it does* (`app/src/lumbi/telling.rs`, `widget/lumbi/steps.rs`): the plan, if the model gave one, or else the steps, each with a sign that turns into another in its place. Once it ends they
  are in the chat, folded in one line (`core::lumbi::job`).
- *The person's hands win*: while it uses the window, raw input is heard (no hook), and the first click or key of a real device in a window that isn't ours revokes the ticket from that very thread. Moving the mouse doesn't.
  It is paused, and goes on only by a click or by something more the person says or writes. What a program sends has no device, and so neither pauses it nor counts as anybody. If they can't be heard nothing is done.
- *The mascot says how it is* (`widget/lumbi/mascot.rs`), with a motion for each thing: thinking, working, asking, done, failed, stopped, paused. Each takes it from
  the pose it finds, so there is no cut. The red light at its corner (`Puppet::lamp`) is there while the microphone is open and not else, also with Windows' animations
  off: quiet while it waits for its name, brighter and with a ring that goes out when it is called, and going with who talks to it (`ear::talking`). `Lumbi::hearing` says which of the five
  it is: when it is Lumbi that talks its mouth moves. Resting the pointer on it says it in words. Where the pill grows into its panel the same mascot goes to the panel's head and back (`Bar::lumbi_seat`).
- *It is alive with one timer* (`app/src/lumbi/alive.rs`; how often and what is `core::alive`): it asks where the pointer is, 8 times a second while it moves, some once a
  second while it is still, and every 1.5 s once it dozes, after 3 minutes with nothing touched. No hook and no raw input. The eyes have 25 places across and 11 up
  and down, and only another one is told to the compositor. A blink every 4 to 8 s is one short animation, so nothing is drawn between two. There is no
  timer with Lumbi off, the bar out of the way on every monitor, the session locked, the screen off or Windows' animations off.
- *Its own pointer* (`compose::Pointer`, told by `app/src/lumbi/ghost.rs`) shows where a step is about to be done: an arrow of the accent with a second head beside it, which comes out of the bar's, that stays,
  goes there along a bent way (`core::route`, 250 to 450 ms), and goes back in when the task ends, pauses or is stopped. It has a window
  of its own over all monitors, made for the first step and gone after the last: no click finds it (`WS_EX_TRANSPARENT`, disabled, never active), nor does
  `WindowFromPoint`, and it is in no picture of the screen (`WDA_EXCLUDEFROMCAPTURE`). It only shows: `hands` says where (`hands::guide`), waits for as
  long as it is told, looking at the ticket meanwhile, and only then looks at all it looks at and does the step. The real pointer is
  only there for what needs one.
- `WM_APP + 88`: a worker left word; `+ 89`: the ear did; `+ 90`: who thinks did; `+ 91`: its models came, for the settings; `+ 92`: the person took over; `+ 94`: the hands are about to do something somewhere; `+ 113`: who hears the conversation left word. Its other timer runs only while something is going on. Off, there is nothing.
- `--fake-lumbi --data <folder>` plays it all in 25 s (`Lumbi::play`), with nothing real; without `--data` it doesn't start. `--fake-lumbi-job` does the same with a whole job of
  a made-up AI (`Lumbi::act_job`), `--fake-lumbi-alive` with how it is seen (`Lumbi::act_alive`): its eyes, its sleep, a made-up voice and its own pointer; and `--fake-lumbi-live` is a
  conversation (`Lumbi::act_live`), with no microphone, sound nor network.
