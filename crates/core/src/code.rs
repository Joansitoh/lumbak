//! The one-time code a notification brings: the digits to type where one is signing in. What it says is of whoever sent it,
//! and nothing marks the code in it, so it is found by what is around: a word for a code near it, and nothing that makes of
//! the number a price, a date, an hour, a telephone or an order.
//!
//! When in doubt there is none: the notification shows as any other then, with all it says. In the languages of `lang`.
use crate::search::fold;

/// Of a text only so much is looked at: nobody puts a code further in.
const MOST: usize = 600;
/// How many words there may be between the word for a code and one that comes after it, or before it.
const AFTER: usize = 12;
const BEFORE: usize = 6;

/// (All of these without accents, as `fold` leaves them.)
const CODE: &[&str] = &[
    "code", "passcode", "otp", "pin", "token", "password", "verify", "verification", // English
    "codigo", "clave", "contrasena", "verificar", "verifica", "verificacion", // Spanish
    "senha", "verificacao", "confirmacao", "confirmacion",
];
/// Beside a word for a code, or after it and a "de", they make of it another thing.
const OTHER: &[&str] = &[
    "postal", "zip", "area", "country", "promo", "promotional", "discount", "coupon", "gift", "voucher", "error", "exit", "status", "source", "dress", "bar", "qr", "review", "vs", "tracking", "order", "product",
    "promocional", "promocion", "descuento", "cupon", "regalo", "barras", "seguimiento", "pedido", "producto", "pais", "fuente", "penal", "civil",
    "desconto", "cupom", "presente", "erro", "rastreio", "rastreamento", "produto", "fonte",
];
/// Shortly before a number: it is of that.
const OF_THAT: &[&str] = &[
    "ending", "ends", "card", "order", "invoice", "ticket", "ref", "reference", "booking", "flight", "room", "call", "phone", "tel", "sms", "issue", "build", "version", "under", "until", "before",
    "terminada", "terminado", "acabada", "tarjeta", "pedido", "factura", "referencia", "reserva", "vuelo", "llama", "llame", "llamanos", "telefono", "numero", "version", "hasta", "antes",
    "final", "cartao", "fatura", "voo", "quarto", "ligue", "telefone", "versao", "ate", "chamado",
];
/// Right after a number: it is so many of that.
const SO_MANY: &[&str] = &[
    "eur", "euro", "euros", "usd", "dollars", "gbp", "pounds", "dolares", "pesos", "reais", "brl", "mxn", "points", "puntos", "pontos", "people", "personas", "pessoas", "lines", "lineas", "linhas", "km", "kg", "mb",
    "gb", "steps", "pasos", "passos", "days", "dias", "minutes", "minutos", "h",
];
const IS: &[&str] = &["is", "es", "e", "sera"];
/// What may be between a word for a code and one that could be a year.
const LITTLE: &[&str] = &["is", "es", "e", "your", "the", "tu", "su", "el", "seu", "o"];

struct Word {
    from: usize,
    to: usize,
    /// Folded.
    says: String,
    digits: bool,
}

/// The digits of the code that notification brings, together however they were written ("123 456", "G-123456"); if it
/// clearly brings one.
pub fn of(title: &str, text: &str) -> Option<String> {
    let all: Vec<char> = title.chars().take(MOST).chain(['\n']).chain(text.chars().take(MOST)).collect();
    let words = words(&all);
    let is_code = |n: usize| {
        let says = |n: Option<usize>| n.and_then(|n| words.get(n)).map_or("", |w| &w.says[..]);
        let of = if matches!(says(Some(n + 1)), "de" | "do" | "da" | "of") { says(Some(n + 2)) } else { "" };
        CODE.contains(&says(Some(n))) && ![says(n.checked_sub(1)), says(Some(n + 1)), of].iter().any(|w| OTHER.contains(w))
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
        // The nearest word for a code, how many are between, and which.
        let near = codes.iter().filter_map(|&c| {
            let between = if c < first { &words[c + 1..first] } else { &words[last + 1..c] };
            (between.len() <= if c < first { AFTER } else { BEFORE }).then_some(between)
        });
        let Some(between) = near.min_by_key(|between| between.len()) else { continue };
        let little = between.len() <= 2 && between.iter().all(|w| LITTLE.contains(&&w.says[..]));
        // A few digits are a number of anything: they are to be told as the code is.
        let told = between.len() <= 2 || told(&all, &words, first);
        if (is_date(&digits) && !little) || (digits.len() < 6 && !told) {
            continue;
        }
        if best.as_ref().is_none_or(|(far, _)| between.len() < *far) || (best.as_ref().is_some_and(|(far, _)| between.len() == *far) && codes.iter().any(|c| c + between.len() + 1 == first)) {
            best = Some((between.len(), digits));
        }
    }
    best.map(|(_, digits)| digits)
}

/// The same of an e-mail, by its subject and what it says.
pub fn in_mail(subject: &str, text: &str) -> Option<String> { of(subject, text) }

fn words(all: &[char]) -> Vec<Word> {
    let mut words = Vec::new();
    let mut at = 0;
    while at < all.len() {
        let to = at + all[at..].iter().take_while(|c| c.is_alphanumeric() || ('\u{300}'..='\u{36f}').contains(*c)).count();
        if to > at {
            let word = &all[at..to];
            words.push(Word { from: at, to, says: fold(&word.iter().collect::<String>()), digits: word.iter().all(char::is_ascii_digit) });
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
    if run.iter().any(|w| !w.digits) {
        return None;
    }
    let (from, to) = (run[0].from, run[run.len() - 1].to);
    let digits: String = run.iter().map(|w| &w.says[..]).collect();
    match run {
        [_] => (4..=8).contains(&digits.len()),
        [a, b] => matches!((a.says.len(), b.says.len()), (3, 3) | (4, 4)) && !matches!(all[a.to], '.' | ',' | ':' | '/' | '\'') && !(is_date(&a.says) && is_date(&b.says)),
        _ => false,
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
    before.is_none_or(|c| matches!(c, ':' | '\n' | '.' | '>')) || first.checked_sub(1).is_some_and(|n| IS.contains(&&words[n].says[..]))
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
mod tests {
    use super::*;

    #[track_caller]
    fn brings(text: &str, code: &str) {
        assert_eq!(of("", text).as_deref(), Some(code), "{text}");
    }

    #[track_caller]
    fn none(text: &str) {
        assert_eq!(of("", text), None, "{text}");
    }

    #[test]
    fn as_they_are_sent() {
        brings("Your verification code is 482913", "482913");
        brings("482913 is your verification code. Don't share it with anyone.", "482913");
        brings("Your one-time password: 48291300", "48291300");
        brings("Use 482913 to verify your account", "482913");
        brings("Your OTP is *4829*. It is valid for 10 minutes.", "4829");
        brings("<#> 48291 is your login code", "48291");
        brings("PIN: 4829", "4829");
        brings("Enter this code to finish signing in on the new device you are using: 4829", "4829");
        brings("482913 is your code\n@example.com #482913", "482913");
        assert_eq!(of("Verification code", "482913").as_deref(), Some("482913"));
        assert_eq!(of("482913", "Use this code to sign in").as_deref(), Some("482913"));
    }

    #[test]
    fn in_the_other_languages() {
        brings("Tu código de verificación es 482913", "482913");
        brings("482913 es tu código de acceso. No lo compartas.", "482913");
        brings("Clave: 4829. Caduca en 5 minutos", "4829");
        brings("Tu CO\u{301}DIGO es 482913", "482913");
        brings("Contraseña de un solo uso: 482913", "482913");
        brings("Seu código de verificação é 482913", "482913");
        brings("Senha 4829 para entrar", "4829");
        brings("Introduce 4829 como código", "4829");
    }

    #[test]
    fn however_it_is_written() {
        brings("Your code is 123 456", "123456");
        brings("Your code is 123\u{a0}456", "123456");
        brings("Your code: 123-456", "123456");
        brings("Your code is 1234 5678.", "12345678");
        brings("G-123456 is your verification code", "123456");
        brings("Code FB-12345", "12345");
        brings("(code 123456)", "123456");
        brings("Your code is \"123456\"", "123456");
    }

    #[test]
    fn the_right_one_of_several() {
        brings("Your code for the card ending in 4821 is 993021", "993021");
        brings("Code 993021 to pay 1250 EUR with your card 4821", "993021");
        brings("Your order is 12345678. Your code is 4821", "4821");
        brings("Order 12345678: the code for the door is 4821", "4821");
        brings("Código 993021 para pagar 1.250,00 € el 27/12/2026 a las 10:30", "993021");
        brings("Your code is 482913. Need help? Call 900 123 456", "482913");
        brings("Your code is 2024", "2024");
        brings("2024 is your code", "2024");
    }

    #[test]
    fn no_word_for_it() {
        none("482913");
        none("Your parcel 482913 is on its way");
        none("See you at the station, platform 4821");
        none("");
        assert_eq!(of("", &"9".repeat(100_000)), None);
        assert_eq!(of("", &"code 1-".repeat(20_000)), None);
    }

    #[test]
    fn a_code_of_another_kind() {
        none("Postal code 28013");
        none("Código postal: 28013");
        none("Use the promo code 2512 at the shop");
        none("Código de descuento 4821");
        none("Error code 404123");
        none("Tu código de pedido es 482913");
        none("Cupom de desconto: 4821");
        none("Dress code from 1920 parties");
        none("The code review is at building 4500 tomorrow");
        none("Código de barras 48291300");
    }

    #[test]
    fn prices_dates_hours_and_telephones() {
        none("The code costs $4821");
        none("The code costs $ 4821");
        none("The token is 4821 €");
        none("El token vale 4821 euros");
        none("The password expires on 27/12/2026");
        none("The password expires on 27-12-2026");
        none("The password expires on 20261227");
        none("Your password was changed in 2026");
        none("La contraseña caduca a las 10:30");
        none("The token went up 1,234.50 today");
        none("Password problems? Call 91234567");
        none("Password problems? +34 600 123 456");
        none("Password problems? 600123456");
        none("Password problems? (555) 123-4567");
        none("Senha? Ligue 4004 1234");
        none("Verification of order #482913 is done");
        none("Password for the 2025-2026 course");
        none("The pin went to 1.234.567 people");
        none("The code grew by 4821 lines");
    }

    #[test]
    fn neither_too_short_nor_too_long() {
        none("Your code is 482");
        none("Your code is 482913001");
        none("Your code is A1B2C3");
        none("Your code: https://example.com/482913");
        none("Your code: https://example.com/?a=482913");
        none("Your code is in someone482913@example.com");
        none("Your code is 482913-A");
        none("Your code is 12 34 56");
    }
}
