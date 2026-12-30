//! One task's talk with a model over its provider's API: what is sent, in each of the three forms, and what is read of the
//! answer as it comes. What the provider said is sent back to it as it was, which is what they ask for: it is copied, never
//! understood. **What comes is not trusted**: it has an end, and nothing in it can do more than ask for one of our tools.
use crate::line_up::LineUp;
use super::{Form, Way, skills, tools::Skill};
use crate::{json::Json, store::quote};

/// The most an answer may be, in bytes, and how many tools it may ask for.
const MOST: usize = 4 << 20;
const CALLS: usize = 8;

#[derive(Clone, PartialEq)]
pub struct Call { pub id: String, pub name: String, pub args: String }

/// What a tool gave back: some words, and a picture (a JPEG, in base 64).
#[derive(Clone, Default, PartialEq)]
pub struct Outcome { pub text: String, pub picture: Option<String> }

/// As a picture is sent.
pub fn base64(bytes: &[u8]) -> String {
    const OF: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let n = three.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - three.len()));
        for k in 0..4 { out.push(if k <= three.len() { char::from(OF[(n >> (18 - 6 * k)) as usize & 63]) } else { '=' }); }
    }
    out
}

impl From<&str> for Outcome {
    fn from(text: &str) -> Self { Self { text: text.into(), picture: None } }
}

/// (With no `Debug`: it has all that was said and seen.)
pub struct Talk {
    form: Form,
    base: &'static str,
    model: String,
    brief: String,
    sees: bool,
    /// How much it is told to think. Not all models let themselves be told: empty, it isn't.
    pub effort: String,
    /// What was said by each, as it is sent.
    said: Vec<String>,
    /// In which of them there is a picture, and how it is written there.
    pictures: Vec<(usize, String)>,
}

/// The most pictures that go with each question, and how many stay once there are more: an old one says how something was. (Not one at a
/// time: what was already sent is cheaper for as long as it is the same.)
const PICTURES: usize = 4;
const STAY: usize = 2;

impl Talk {
    /// None: it isn't asked by an API. With no `effort` it is told to think little: a step on the PC is no hard thought, and the
    /// person waits.
    pub fn new(way: Way, model: &str, effort: &str, brief: String, sees: bool, order: &str) -> Option<Self> {
        let Way::Api(form, base) = way else { return None };
        Some(Self { form, base, model: model.into(), brief, sees, effort: if effort.is_empty() { "low" } else { effort }.into(), said: vec![format!(r#"{{"role":"user","content":{}}}"#, quote(order))], pictures: Vec::new() })
    }

    pub fn url(&self) -> String {
        format!("{}/{}", self.base, match self.form { Form::Chat => "chat/completions", Form::Messages => "messages", Form::Responses => "responses" })
    }

    pub fn body(&self) -> String {
        let (model, brief, said) = (quote(&self.model), quote(&self.brief), self.said.join(","));
        let tools = |f: fn(&Skill) -> String| skills(self.sees).map(f).collect::<Vec<_>>().join(",");
        let thinks = |before: &str, after: &str| if self.effort.is_empty() { String::new() } else { format!("{before}{}{after}", quote(&self.effort)) };
        match self.form {
            Form::Chat => format!(
                r#"{{"model":{model},"stream":true{},"messages":[{{"role":"system","content":{brief}}},{said}],"tools":[{}]}}"#,
                thinks(r#","reasoning_effort":"#, ""),
                tools(|s| format!(r#"{{"type":"function","function":{{"name":"{}","description":{},"parameters":{}}}}}"#, s.name, quote(s.what), s.schema())),
            ),
            Form::Messages => format!(
                r#"{{"model":{model},"max_tokens":8192,"stream":true{},"cache_control":{{"type":"ephemeral"}},"system":{brief},"tool_choice":{{"type":"auto","disable_parallel_tool_use":true}},"tools":[{}],"messages":[{said}]}}"#,
                thinks(r#","output_config":{"effort":"#, "}"),
                tools(|s| format!(r#"{{"name":"{}","description":{},"input_schema":{}}}"#, s.name, quote(s.what), s.schema())),
            ),
            Form::Responses => format!(
                r#"{{"model":{model},"stream":true,"store":false,"include":["reasoning.encrypted_content"]{},"parallel_tool_calls":false,"instructions":{brief},"tools":[{}],"input":[{said}]}}"#,
                thinks(r#","reasoning":{"effort":"#, "}"),
                tools(|s| format!(r#"{{"type":"function","name":"{}","description":{},"parameters":{},"strict":false}}"#, s.name, quote(s.what), s.schema())),
            ),
        }
    }

    pub fn hear(&self) -> Hearing { Hearing { form: self.form, rest: Vec::new(), came: 0, over: false, items: Vec::new(), text: String::new(), kept: Vec::new() } }

    /// What it said, and what came of each thing it asked for.
    pub fn went(&mut self, heard: &Heard, came: &[Outcome]) {
        self.said.extend(heard.said.iter().cloned());
        let url = |b: &str| format!("data:image/jpeg;base64,{b}");
        let (mut seen, mut results) = (Vec::new(), Vec::new());
        let mut pictures = Vec::new();
        for (call, out) in heard.calls.iter().zip(came) {
            let (id, text) = (quote(&call.id), quote(&out.text));
            match self.form {
                Form::Chat => {
                    results.push(format!(r#"{{"role":"tool","tool_call_id":{id},"content":{text}}}"#));
                    // (A tool's answer is only words there: the picture comes after.)
                    if let Some(b) = &out.picture {
                        let picture = format!(r#",{{"type":"image_url","image_url":{{"url":"{}"}}}}"#, url(b));
                        seen.push(format!(r#"{{"role":"user","content":[{{"type":"text","text":"The picture that tool gave back."}}{picture}]}}"#));
                        pictures.push(picture);
                    }
                }
                Form::Messages => {
                    let picture = out.picture.as_deref().map_or(String::new(), |b| format!(r#",{{"type":"image","source":{{"type":"base64","media_type":"image/jpeg","data":"{b}"}}}}"#));
                    results.push(format!(r#"{{"type":"tool_result","tool_use_id":{id},"content":[{{"type":"text","text":{text}}}{picture}]}}"#));
                    if !picture.is_empty() { pictures.push(picture); }
                }
                Form::Responses => {
                    let picture = out.picture.as_deref().map_or(String::new(), |b| format!(r#",{{"type":"input_image","image_url":"{}"}}"#, url(b)));
                    results.push(format!(r#"{{"type":"function_call_output","call_id":{id},"output":[{{"type":"input_text","text":{text}}}{picture}]}}"#));
                    if !picture.is_empty() { pictures.push(picture); }
                }
            }
        }
        if self.form == Form::Messages { self.said.push(format!(r#"{{"role":"user","content":[{}]}}"#, results.join(","))); } else { self.said.extend(results); }
        self.said.extend(seen);
        for picture in pictures { if let Some(n) = self.said.iter().rposition(|s| s.contains(&picture)) { self.pictures.push((n, picture)); } }
        if self.pictures.len() > PICTURES {
            for (n, picture) in self.pictures.drain(..self.pictures.len() - STAY) { self.said[n] = self.said[n].replacen(&picture, "", 1); }
        }
    }
}

/// Where a provider lists its models.
pub fn list(way: Way) -> Option<String> {
    let Way::Api(form, base) = way else { return None };
    Some(format!("{base}/models{}", if form == Form::Messages { "?limit=100" } else { "" }))
}

/// Them, in what it answers: the names they are asked by.
pub fn listed(answer: &str) -> Vec<String> {
    let Some(all) = Json::of(answer) else { return Vec::new() };
    // (Not those that only draw, speak or measure.)
    const OTHER: [&str; 17] = ["embed", "whisper", "tts", "dall-e", "image", "audio", "moderation", "realtime", "transcribe", "rerank", "sora", "veo", "imagen", "speech", "flux", "lyria", "video"];
    let mut names: Vec<String> = all.get("data").unwrap_or(all).items().filter_map(|m| m.get("id")?.text())
        .map(|id| id.strip_prefix("models/").map(String::from).unwrap_or(id))
        .filter(|id| model(id) && !OTHER.iter().any(|o| id.contains(o))).take(1000).collect();
    names.line_up();
    names.dedup();
    names
}

/// How much that one can be told to think, least first, where the answer says it of its models: two of them do.
pub fn levels(answer: &str, model: &str) -> Option<Vec<&'static str>> {
    let all = Json::of(answer)?;
    let of = |m: Json| -> Option<Vec<&'static str>> {
        let known = ["minimal", "low", "medium", "high", "xhigh", "max"].into_iter();
        if let Some(efforts) = m.at(&["reasoning", "supported_efforts"]) {
            // (Nothing said of which: all.)
            let some: Vec<String> = efforts.items().filter_map(Json::text).collect();
            return Some(known.filter(|l| efforts.is_null() || some.iter().any(|s| s == l)).collect())
        }
        let effort = m.at(&["capabilities", "effort"])?;
        Some(known.filter(|l| effort.at(&[l, "supported"]).and_then(Json::flag) == Some(true)).collect())
    };
    let models = || all.get("data").unwrap_or(all).items();
    let one = models().find(|m| m.get("id").and_then(Json::text).as_deref() == Some(model));
    // (Said of others and not of this one, it can't be told.)
    one.and_then(of).or_else(|| models().any(|m| of(m).is_some()).then(Vec::new))
}

/// It can be a model's name.
pub fn model(id: &str) -> bool { (1..=120).contains(&id.len()) && !id.starts_with('-') && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.:/@+[]".contains(&b)) }

/// It can be the word for how much a model is to think.
pub fn effort(word: &str) -> bool { (1..=24).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)) && !word.starts_with('-') }

#[derive(Default)]
struct Item { id: String, name: String, args: String, kind: String, raw: String, text: String, sign: String }

/// An answer while it comes.
pub struct Hearing {
    form: Form,
    rest: Vec<u8>,
    came: usize,
    over: bool,
    items: Vec<Item>,
    text: String,
    /// What is to be said back as it came: whole items, or what goes in the message besides its words.
    kept: Vec<(String, String)>,
}

/// All of it.
pub struct Heard { pub text: String, pub calls: Vec<Call>, said: Vec<String> }

/// It isn't an answer of theirs, or says that something went wrong.
#[derive(Debug, PartialEq)]
pub struct Broken;

impl Hearing {
    /// `says` is given the words that came with these bytes. True: there is no more.
    pub fn feed(&mut self, bytes: &[u8], says: &mut dyn FnMut(&str)) -> Result<bool, Broken> {
        self.came += bytes.len();
        if self.came > MOST { return Err(Broken); }
        // (Only what is new can have the end of the line in it.)
        let mut from = self.rest.len();
        self.rest.extend_from_slice(bytes);
        while let Some(end) = self.rest[from..].iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = self.rest.drain(..=from + end).collect();
            from = 0;
            let line = String::from_utf8_lossy(&line);
            // (Each line of theirs has a whole value; what isn't data only names it, or keeps the line open.)
            let Some(data) = line.trim().strip_prefix("data:").map(str::trim).filter(|d| !d.is_empty()) else { continue };
            if data == "[DONE]" { self.over = true; } else { self.event(Json::of(data).ok_or(Broken)?, says)?; }
        }
        Ok(self.over)
    }

    fn item(&mut self, n: usize) -> Result<&mut Item, Broken> {
        if n >= 64 { return Err(Broken); }
        while self.items.len() <= n { self.items.push(Item::default()); }
        Ok(&mut self.items[n])
    }

    fn event(&mut self, e: Json, says: &mut dyn FnMut(&str)) -> Result<(), Broken> {
        if e.get("error").is_some_and(|e| !e.is_null()) { return Err(Broken); }
        let text = |j: Json, name| j.get(name).and_then(Json::text).unwrap_or_default();
        let index = |j: Json, or: usize| j.get("index").and_then(Json::number).map_or(or, |n| n as usize);
        let kind = text(e, "type");
        match self.form {
            Form::Chat => {
                let Some(choice) = e.get("choices").and_then(|c| c.items().next()) else { return Ok(()) };
                // (Cut short, or turned down: what it was asking for isn't whole.)
                if choice.get("finish_reason").and_then(Json::text).is_some_and(|why| matches!(&*why, "content_filter" | "length" | "error")) { return Err(Broken); }
                let Some(delta) = choice.get("delta") else { return Ok(()) };
                let words = text(delta, "content");
                if !words.is_empty() { says(&words); self.text += &words; }
                // (What it thought, by the names it is given: some want it back with the tools they asked for.)
                for name in ["reasoning_content", "reasoning"] {
                    let words = text(delta, name);
                    if words.is_empty() { continue }
                    match self.kept.iter_mut().find(|k| k.0 == name) { Some(k) => k.1 += &words, None => self.kept.push((name.into(), words)) }
                }
                for detail in delta.get("reasoning_details").into_iter().flat_map(Json::items) { self.kept.push(("reasoning_details".into(), detail.raw().into())); }
                for (n, call) in delta.get("tool_calls").into_iter().flat_map(Json::items).enumerate() {
                    let item = self.item(index(call, n))?;
                    if let Some(id) = call.get("id").and_then(Json::text).filter(|s| !s.is_empty()) { item.id = id; }
                    if let Some(f) = call.get("function") {
                        item.name += &text(f, "name");
                        item.args += &text(f, "arguments");
                    }
                    if let Some(more) = call.get("extra_content") { item.raw = more.raw().into(); }
                }
            }
            Form::Messages => match &*kind {
                "content_block_start" => {
                    let block = e.get("content_block").ok_or(Broken)?;
                    let item = self.item(index(e, 0))?;
                    (item.kind, item.id, item.name, item.raw, item.text) = (text(block, "type"), text(block, "id"), text(block, "name"), block.raw().into(), text(block, "text"));
                }
                "content_block_delta" => {
                    let delta = e.get("delta").ok_or(Broken)?;
                    let words = text(delta, "text");
                    let item = self.item(index(e, 0))?;
                    item.args += &text(delta, "partial_json");
                    item.sign += &text(delta, "signature");
                    item.text += &text(delta, "thinking");
                    item.text += &words;
                    if !words.is_empty() { says(&words); self.text += &words; }
                }
                "message_delta" => if e.at(&["delta", "stop_reason"]).and_then(Json::text).is_some_and(|why| !matches!(&*why, "end_turn" | "tool_use" | "stop_sequence")) { return Err(Broken); },
                "message_stop" => self.over = true,
                "error" => return Err(Broken),
                _ => {}
            },
            Form::Responses => match &*kind {
                "response.output_text.delta" => { let words = text(e, "delta"); says(&words); self.text += &words; }
                "response.output_item.done" => {
                    let done = e.get("item").ok_or(Broken)?;
                    self.kept.push((String::new(), done.raw().into()));
                    if text(done, "type") == "function_call" { self.items.push(Item { id: text(done, "call_id"), name: text(done, "name"), args: text(done, "arguments"), ..Item::default() }); }
                }
                "response.completed" => self.over = true,
                "response.failed" | "response.incomplete" | "error" => return Err(Broken),
                _ => {}
            },
        }
        Ok(())
    }

    /// There is no more of it.
    pub fn end(self) -> Result<Heard, Broken> {
        // (Of these two it is known when it is over: before that, it was cut. Some of the others just close.)
        if !self.over && self.form != Form::Chat { return Err(Broken); }
        let args = |i: &Item| if i.args.trim().is_empty() { String::from("{}") } else { i.args.clone() };
        let asked = || self.items.iter().filter(|i| !i.name.is_empty());
        let calls: Vec<Call> = asked().map(|i| Call { id: i.id.clone(), name: i.name.clone(), args: args(i) }).collect();
        if calls.len() > CALLS || calls.iter().any(|c| Json::of(&c.args).is_none()) || calls.is_empty() && self.text.trim().is_empty() { return Err(Broken); }
        let said = match self.form {
            Form::Responses => self.kept.iter().map(|k| k.1.clone()).collect(),
            Form::Messages => {
                let blocks: Vec<String> = self.items.iter().filter(|i| !i.kind.is_empty()).filter_map(|i| Some(match &*i.kind {
                    "text" if i.text.trim().is_empty() => return None,
                    "text" => format!(r#"{{"type":"text","text":{}}}"#, quote(&i.text)),
                    "thinking" => format!(r#"{{"type":"thinking","thinking":{},"signature":{}}}"#, quote(&i.text), quote(&i.sign)),
                    "tool_use" => format!(r#"{{"type":"tool_use","id":{},"name":{},"input":{}}}"#, quote(&i.id), quote(&i.name), args(i)),
                    _ => i.raw.clone(),
                })).collect();
                vec![format!(r#"{{"role":"assistant","content":[{}]}}"#, blocks.join(","))]
            }
            Form::Chat => {
                let mut all = format!(r#"{{"role":"assistant","content":{}"#, quote(&self.text));
                let (details, words): (Vec<_>, Vec<_>) = self.kept.iter().partition(|k| k.0 == "reasoning_details");
                for (name, words) in words { all += &format!(r#","{name}":{}"#, quote(words)); }
                if !details.is_empty() { all += &format!(r#","reasoning_details":[{}]"#, details.iter().map(|k| &*k.1).collect::<Vec<_>>().join(",")); }
                let asks: Vec<String> = asked().map(|i| {
                    let more = if i.raw.is_empty() { String::new() } else { format!(r#","extra_content":{}"#, i.raw) };
                    format!(r#"{{"id":{},"type":"function","function":{{"name":{},"arguments":{}}}{more}}}"#, quote(&i.id), quote(&i.name), quote(&args(i)))
                }).collect();
                if !asks.is_empty() { all += &format!(r#","tool_calls":[{}]"#, asks.join(",")); }
                vec![all + "}"]
            }
        };
        Ok(Heard { text: self.text, calls, said })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (As the network brings it: in any pieces.)
    fn heard(form: Form, lines: &str) -> (Talk, Result<Heard, Broken>, String) {
        let talk = Talk::new(Way::Api(form, "https://a.example"), "m", "", "be brief".into(), false, "pon \"algo\"\n").unwrap();
        let (mut h, mut said) = (talk.hear(), String::new());
        for piece in lines.as_bytes().chunks(7) {
            if h.feed(piece, &mut |t| said += t).is_err() { return (talk, Err(Broken), said) }
        }
        let end = h.end();
        (talk, end, said)
    }

    /// In the three forms: the words as they come, the tool asked for, and all of it sent back as it was with what came of it.
    #[test]
    fn a_step_goes_and_comes_back_in_each_form() {
        let all = [
            (Form::Chat, concat!(
                ": open\n\ndata: {\"choices\":[{\"delta\":{\"role\":\"assistant\",\"content\":\"Voy \",\"reasoning_content\":\"hm\"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"ñ\",\"reasoning_details\":[{\"type\":\"x\",\"data\":\"zz\"}],\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"extra_content\":{\"google\":{\"thought_signature\":\"sig\"}},\"function\":{\"name\":\"order\",\"arguments\":\"{\\\"text\\\":\"}}]}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"mute\\\"}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\ndata: {\"choices\":[],\"usage\":{}}\n\ndata: [DONE]\n\n"),
                &["\"reasoning_content\":\"hm\"", "\"data\":\"zz\"", "thought_signature", "\"tool_call_id\":\"c1\"", "image_url", "\"reasoning_effort\""][..]),
            (Form::Messages, concat!(
                "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{}}\n\nevent: ping\ndata: {\"type\":\"ping\"}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\",\"signature\":\"\"}}\n\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig\"}}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Voy ñ\"}}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"tool_use\",\"id\":\"c1\",\"name\":\"order\",\"input\":{}}}\n\ndata: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"text\\\":\\\"mute\\\"}\"}}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"}}\n\ndata: {\"type\":\"message_stop\"}\n\n"),
                &["\"signature\":\"sig\"", "\"tool_use_id\":\"c1\"", "\"media_type\":\"image/jpeg\"", "\"input\":{\"text\":\"mute\"}", "output_config"]),
            (Form::Responses, concat!(
                "data: {\"type\":\"response.created\",\"response\":{\"error\":null}}\n\ndata: {\"type\":\"response.output_item.done\",\"item\":{\"type\":\"reasoning\",\"encrypted_content\":\"sig\"}}\n\n",
                "data: {\"type\":\"response.output_text.delta\",\"delta\":\"Voy ñ\"}\n\n",
                "data: {\"type\":\"response.output_item.done\",\"item\":{\"type\":\"function_call\",\"call_id\":\"c1\",\"name\":\"order\",\"arguments\":\"{\\\"text\\\":\\\"mute\\\"}\"}}\n\ndata: {\"type\":\"response.completed\"}\n\n"),
                &["\"encrypted_content\":\"sig\"", "\"call_id\":\"c1\"", "input_image", "\"store\":false", "\"reasoning\":{\"effort\""]),
        ];
        for (form, lines, back) in all {
            let (mut talk, heard, said) = heard(form, lines);
            let heard = heard.unwrap_or_else(|_| panic!("{form:?}"));
            assert_eq!((&*said, &*heard.text), ("Voy ñ", "Voy ñ"), "{form:?}");
            assert!(heard.calls == [Call { id: "c1".into(), name: "order".into(), args: r#"{"text":"mute"}"#.into() }], "{form:?}");
            talk.went(&heard, &[Outcome { text: "Done.".into(), picture: Some("AAAA".into()) }]);
            let body = talk.body();
            assert!(Json::of(&body).is_some(), "{form:?} {body}");
            for part in back { assert!(body.contains(part), "{form:?} {part}\n{body}"); }
            assert!(body.contains("\"low\""));
            talk.effort = "xhigh".into();
            assert!(talk.body().contains("\"xhigh\"") && Json::of(&talk.body()).is_some());
            talk.effort.clear();
            assert!(!talk.body().contains("effort") && Json::of(&talk.body()).is_some());
        }
    }

    /// In a long job only the last pictures go on being sent, and all of it is still well written.
    #[test]
    fn old_pictures_are_not_sent_for_ever() {
        for form in [Form::Chat, Form::Messages, Form::Responses] {
            let mut talk = Talk::new(Way::Api(form, "https://x"), "m", "", String::new(), true, "a").unwrap();
            let heard = Heard { text: String::new(), said: Vec::new(), calls: vec![Call { id: "c".into(), name: "look".into(), args: "{}".into() }] };
            for n in 0..=PICTURES { talk.went(&heard, &[Outcome { text: format!("Step {n}"), picture: Some(format!("PIC{n}")) }]); }
            let body = talk.body();
            assert_eq!((body.matches("PIC").count(), body.contains("PIC4"), body.contains("Step 0")), (STAY, true, true), "{form:?}");
            assert!(Json::of(&body).is_some(), "{form:?} {body}");
        }
    }

    /// Cut, turned down, made up or without an end: it is no answer, and nothing is done.
    #[test]
    fn what_is_no_whole_answer_is_none() {
        for (form, lines) in [
            (Form::Chat, "data: {\"error\":{\"message\":\"no\"}}\n\n"), (Form::Chat, "data: nonsense\n\n"), (Form::Chat, "data: [DONE]\n\n"),
            (Form::Chat, "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"a\",\"function\":{\"name\":\"order\",\"arguments\":\"{\\\"te\"}}]}}]}\n\n"),
            (Form::Chat, "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":1e9,\"id\":\"a\"}]}}]}\n\n"),
            (Form::Messages, "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"refusal\"}}\n\ndata: {\"type\":\"message_stop\"}\n\n"),
            (Form::Messages, "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"half\"}}\n\n"),
            (Form::Responses, "data: {\"type\":\"response.output_text.delta\",\"delta\":\"half\"}\n\n"), (Form::Responses, "data: {\"type\":\"response.failed\"}\n\n"),
        ] {
            assert!(heard(form, lines).1.is_err(), "{form:?} {lines}");
        }
        let mut h = Talk::new(Way::Api(Form::Chat, ""), "m", "", String::new(), false, "a").unwrap().hear();
        assert!(h.feed(&vec![b'a'; MOST + 1], &mut |_| {}).is_err());
    }

    #[test]
    fn how_much_a_model_can_think_is_what_its_provider_says() {
        let all = r#"{"data":[{"id":"a/x","reasoning":{"supported_efforts":["high","low","none"]}},{"id":"a/any","reasoning":{"supported_efforts":null}},{"id":"a/none"},
            {"id":"c","capabilities":{"effort":{"supported":true,"low":{"supported":true},"max":{"supported":false},"high":{"supported":true}}}}]}"#;
        assert_eq!(levels(all, "a/x"), Some(vec!["low", "high"]));
        assert_eq!((levels(all, "c"), levels(all, "a/none"), levels(all, "a/any").unwrap().len()), (Some(vec!["low", "high"]), Some(vec![]), 6));
        assert_eq!(levels(r#"{"data":[{"id":"a"}]}"#, "a"), None, "nothing is said of any");
    }

    #[test]
    fn a_picture_is_sent_in_base_64() {
        assert_eq!(["", "f", "fo", "foo", "foob"].map(|s| base64(s.as_bytes())), ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
    }

    #[test]
    fn the_models_are_those_one_can_talk_with() {
        assert_eq!(listed(r#"{"data":[{"id":"models/gemini-x"},{"id":"b/model:free"},{"id":"text-embedding-3"},{"id":"bad name\n"},{"id":7},{"id":"b/model:free"}]}"#), ["b/model:free", "gemini-x"]);
        assert_eq!(listed(r#"[{"id":"a"}]"#), ["a"]);
        assert!(listed("<html>").is_empty() && !model("") && !model("a b") && !model("--x") && !model("x\""));
    }
}
