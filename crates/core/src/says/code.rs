//! The one-time code a notification brings: the digits to type where one is signing in. What it says is of whoever sent it,
//! and nothing marks the code in it, so it is found by what is around: a word for a code near it, and nothing that makes of
//! the number a price, a date, an hour, a telephone or an order.
//!
//! When in doubt there is none: the notification shows as any other then, with all it says. In the languages of `lang`.
use crate::search::fold;

/// Of a text only so much is looked at: nobody puts a code further in. And of an e-mail, which has more over it.
const MOST: usize = 600;
const MAIL: usize = 6000;
/// How many words there may be between the word for a code and one that comes after it, or before it; and after it, but in a line of its own.
const AFTER: usize = 12;
const BEFORE: usize = 6;
const ALONE: usize = 40;
/// How far from a number the words are that say what is bought with it.
const NEAR: usize = 8;

/// (All of these without accents, as `fold` leaves them.)
const CODE: &[&str] = &[
    "code", "passcode", "otp", "2fa", "pin", "token", "password", "verify", "verification", // English
    "codigo", "clave", "contrasena", "verificar", "verifica", "verificacion", // Spanish
    "senha", "verificacao", "confirmacao", "confirmacion",
];
/// Beside a word for a code, or after it and a "de", they make of it another thing.
const OTHER: &[&str] = &[
    "postal", "zip", "area", "country", "promo", "promotional", "discount", "coupon", "gift", "voucher", "error", "exit", "status", "source", "dress", "bar", "qr", "review", "vs", "tracking", "order", "product",
    "promocional", "promocion", "descuento", "cupon", "regalo", "barras", "seguimiento", "pedido", "producto", "pais", "fuente", "penal", "civil",
    "desconto", "cupom", "presente", "erro", "rastreio", "rastreamento", "produto", "fonte",
    "client", "customer", "member", "membership", "invoice", "booking", "reference", "referral", "store", "shipping", "swift", "sort", "tax", "color", "colour",
    "vestimenta", "cliente", "socio", "factura", "reserva", "referencia", "localizador", "envio", "tienda", "fiscal", "fatura", "loja", "indicacao",
];
/// Shortly before a number: it is of that.
const OF_THAT: &[&str] = &[
    "number", "id", "nº", "ending", "ends", "card", "order", "invoice", "ticket", "ref", "reference", "booking", "flight", "room", "call", "phone", "tel", "sms", "issue", "build", "version", "under", "until", "before",
    "terminada", "terminado", "acabada", "tarjeta", "pedido", "factura", "referencia", "reserva", "vuelo", "llama", "llame", "llamanos", "telefono", "numero", "version", "hasta", "antes",
    "final", "cartao", "fatura", "voo", "quarto", "ligue", "telefone", "versao", "ate", "chamado",
];
/// Right after a number: it is so many of that.
const SO_MANY: &[&str] = &[
    "eur", "euro", "euros", "usd", "dollars", "gbp", "pounds", "dolares", "pesos", "reais", "brl", "mxn", "points", "puntos", "pontos", "people", "personas", "pessoas", "lines", "lineas", "linhas", "km", "kg", "mb",
    "gb", "steps", "pasos", "passos", "days", "dias", "minutes", "minutos", "h",
];
/// Near one that is to pay less with.
const SHOP: &[&str] = &["checkout", "off", "discount", "coupon", "voucher", "descuento", "cupon", "carrito", "desconto", "cupom", "carrinho"];
/// Right before a number, whoever reads it is told to write it: it is said as clearly as with a "is".
const WRITE: &[&str] = &["use", "enter", "type", "input", "usa", "utiliza", "introduce", "ingresa", "escribe", "digita", "digite", "insira", "informe"];
const AS: &[&str] = &["is", "es", "e", "as", "como", "to", "para"];
const IS: &[&str] = &["is", "es", "e", "sera"];
/// What may be between a word for a code and one that could be a year.
const LITTLE: &[&str] = &["is", "es", "e", "your", "the", "tu", "su", "el", "seu", "o"];

struct Word {
    from: usize,
    to: usize,
    /// Folded.
    says: String,
    digits: bool,
    /// It is one of Steam's: five of the capitals and numbers that can't be taken for others.
    steam: bool,
}

/// The digits of the code that notification brings, together however they were written ("123 456", "G-123456"); if it
/// clearly brings one.
pub fn of(title: &str, text: &str) -> Option<String> { find(title, text, MOST) }

/// The same of an e-mail, by its subject and what it says.
pub fn in_mail(subject: &str, text: &str) -> Option<String> { find(subject, text, MAIL) }

fn find(title: &str, text: &str, most: usize) -> Option<String> {
    let all: Vec<char> = title.chars().take(MOST).chain(['\n']).chain(text.chars().take(most)).collect();
    let words = words(&all);
    let is_code = |n: usize| {
        let says = |n: Option<usize>| n.and_then(|n| words.get(n)).map_or("", |w| &w.says[..]);
        // ("Código de cliente", "code of the order", "número de confirmación".)
        let link = |says: &str| matches!(says, "de" | "do" | "da" | "del" | "of" | "the" | "tu" | "su" | "seu" | "your");
        let of = (n + 1..n + 4).find(|n| !link(says(Some(*n)))).filter(|to| *to > n + 1).map_or("", |to| says(Some(to)));
        let numbered = link(says(n.checked_sub(1))) && matches!(says(n.checked_sub(2)), "numero" | "number");
        CODE.contains(&says(Some(n))) && !numbered && ![says(n.checked_sub(1)), says(Some(n + 1)), of].iter().any(|w| OTHER.contains(w))
    };
    let codes: Vec<usize> = (0..words.len()).filter(|n| is_code(*n)).collect();
    if codes.is_empty() {
        return None;
    }
    let mut best: Option<(usize, String)> = None;
    let mut at = 0;
    while at < words.len() {
        let (first, last) = (at, run(&all, &words, at));
        at = last + 1;
        let Some(digits) = digits(&all, &words, first, last) else { continue };
        let (from, to) = (first.saturating_sub(NEAR), words.len().min(last + 1 + NEAR));
        if words[from..to].iter().any(|w| SHOP.contains(&&w.says[..])) {
            continue;
        }
        // The nearest word for a code, how many are between, and which.
        let after = if alone(&all, &words, first, last) { ALONE } else { AFTER };
        let near = codes.iter().filter_map(|&c| {
            let between = if c < first { &words[c + 1..first] } else { &words[last + 1..c] };
            (between.len() <= if c < first { after } else { BEFORE }).then_some(between)
        });
        let Some(between) = near.min_by_key(|between| between.len()) else { continue };
        let little = between.len() <= 2 && between.iter().all(|w| LITTLE.contains(&&w.says[..]));
        // A few digits are a number of anything: they are to be told as the code is.
        let said = told(&all, &words, first);
        // (Before the word for it, it has to be said that it is that: "4829 is your…", "4829 as…", and not "room 4829, and the code…".)
        let is = codes.contains(&(last + 1)) || words.get(last + 1).is_some_and(|w| AS.contains(&&w.says[..]));
        let told = if codes.iter().any(|c| *c + between.len() + 1 == first) { between.len() <= 2 || said } else { is && (between.len() <= 2 || said) };
        if (is_date(&digits) && !little) || (digits.len() < 6 && !told) || (words[first].steam && !said) {
            continue;
        }
        if best.as_ref().is_none_or(|(far, _)| between.len() < *far) || (best.as_ref().is_some_and(|(far, _)| between.len() == *far) && codes.iter().any(|c| c + between.len() + 1 == first)) {
            best = Some((between.len(), digits));
        }
    }
    best.map(|(_, digits)| digits)
}

fn words(all: &[char]) -> Vec<Word> {
    let mut words = Vec::new();
    let mut at = 0;
    while at < all.len() {
        let to = at + all[at..].iter().take_while(|c| c.is_alphanumeric() || ('\u{300}'..='\u{36f}').contains(*c)).count();
        if to > at {
            let word = &all[at..to];
            let digits = word.iter().all(char::is_ascii_digit);
            let steam = word.len() == 5 && !digits && word.iter().all(|c| "BCDFGHJKMNPQRTVWXY2346789".contains(*c));
            words.push(Word { from: at, to, says: fold(&word.iter().collect::<String>()), digits, steam });
        }
        at = to.max(at + 1);
    }
    words
}

/// The last word of the number that begins with that one: "600 123 456", "10:30", "27/12/2026" and "1.234,50" are one each.
fn run(all: &[char], words: &[Word], first: usize) -> usize {
    let long = |w: &Word| w.to - w.from;
    let mut last = first;
    while let (true, Some(next)) = (words[last].digits, words.get(last + 1)) {
        let joins = next.from == words[last].to + 1
            && all[next.from].is_ascii_digit()
            && match all[words[last].to] {
                '-' | '.' | ',' | ':' | '/' | '\'' => true,
                ' ' | '\u{a0}' | '\u{2009}' | '\u{202f}' => long(&words[last]) <= 4 && long(next) <= 4,
                _ => false,
            };
        if !joins {
            break;
        }
        last += 1;
    }
    last
}

/// Those words as the digits of a code, if nothing in them or right beside them tells of another thing.
fn digits(all: &[char], words: &[Word], first: usize, last: usize) -> Option<String> {
    let run = &words[first..=last];
    if let [w] = run && w.steam {
        let beside = |c: Option<&char>| c.is_none_or(|c| c.is_whitespace() || matches!(c, ':' | '.' | '"' | '*'));
        return (beside(w.from.checked_sub(1).and_then(|n| all.get(n))) && beside(all.get(w.to))).then(|| all[w.from..w.to].iter().collect());
    }
    if run.iter().any(|w| !w.digits) {
        return None;
    }
    let (from, to) = (run[0].from, run[run.len() - 1].to);
    let digits: String = run.iter().map(|w| &w.says[..]).collect();
    match run {
        [_] => (4..=8).contains(&digits.len()),
        [a, b] => matches!((a.says.len(), b.says.len()), (3, 3) | (4, 4)) && !matches!(all[a.to], '.' | ',' | ':' | '/' | '\'') && !(is_date(&a.says) && is_date(&b.says)),
        // ("4 8 2 9 1 3", as those are read that have each digit in a box of its own.)
        _ => (4..=8).contains(&run.len()) && run.iter().all(|w| w.says.len() == 1) && run[..run.len() - 1].iter().all(|w| all[w.to] == ' '),
    }
    .then_some(())?;

    let money = |c: &char| matches!(c, '$' | '€' | '£' | '¥' | '%');
    let space = |c: &&char| **c == ' ' || **c == '\u{a0}';
    let (mut before, mut after) = (all[..from].iter().rev().skip_while(space), all[to..].iter().skip_while(space));
    // ("(11) 4821-1234" is a telephone.)
    if before.next().is_some_and(|c| money(c) || *c == '+' || (*c == ')' && run.len() > 1)) || after.next().is_some_and(money) {
        return None;
    }
    let before = first.checked_sub(1).map(|n| &words[n]);
    match from.checked_sub(1).map(|n| all[n]) {
        // "G-123456": who sends it, and then the code.
        Some('-') if !before.is_some_and(|w| w.to + 1 == from && w.to - w.from <= 3 && all[w.from..w.to].iter().all(char::is_ascii_uppercase)) => return None,
        Some('#' | '/' | '\\' | '@' | '_' | '=' | '&' | '.' | ',' | '\'') => return None,
        _ => {}
    }
    if matches!(all.get(to), Some('/' | '\\' | '@' | '_' | '=' | '&' | '-' | '°')) {
        return None;
    }
    let of_that = words[..first].iter().rev().take(3).take_while(|w| !IS.contains(&&w.says[..])).any(|w| OF_THAT.contains(&&w.says[..]));
    let so_many = words.get(last + 1).is_some_and(|w| w.from <= to + 1 && SO_MANY.contains(&&w.says[..]));
    (!of_that && !so_many).then_some(digits)
}

/// It is said there that something is that number: "…: 4821", "… is 4821", or it is what a sentence begins with.
fn told(all: &[char], words: &[Word], first: usize) -> bool {
    let before = all[..words[first].from].iter().rev().find(|c| **c != ' ' && **c != '\u{a0}');
    let word = first.checked_sub(1).map_or("", |n| &words[n].says[..]);
    before.is_none_or(|c| matches!(c, ':' | '\n' | '.' | '>')) || IS.contains(&word) || WRITE.contains(&word)
}

/// It has a line of its own.
fn alone(all: &[char], words: &[Word], first: usize, last: usize) -> bool {
    let ends = |c: Option<&char>| c.is_none_or(|c| *c == '\n');
    let blank = |c: &&char| **c == ' ' || **c == '\u{a0}' || **c == '\r';
    ends(all[..words[first].from].iter().rev().find(|c| !blank(c))) && ends(all[words[last].to..].iter().find(|c| !blank(c)))
}

/// It could be a year, or a day written without anything between.
fn is_date(digits: &str) -> bool {
    let part = |from: usize, to: usize| digits.get(from..to).and_then(|p| p.parse::<u32>().ok()).unwrap_or(0);
    let is = |year: u32, month: u32, day: u32| (1900..2100).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day);
    match digits.len() {
        4 => is(part(0, 4), 1, 1),
        8 => is(part(0, 4), part(4, 6), part(6, 8)) || is(part(4, 8), part(2, 4), part(0, 2)),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
