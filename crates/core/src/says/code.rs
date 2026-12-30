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

    /// As well-known services word it, with made-up names and numbers.
    #[test]
    fn as_services_send_them_in_a_message() {
        brings("482913 is your Instagram code. Don't share it.", "482913");
        brings("482 913 es tu código de Instagram. No lo compartas.", "482913");
        brings("482913 é seu código do Instagram. Não o compartilhe.", "482913");
        brings("G-482913 is your Google verification code.", "482913");
        brings("G-482913 es tu código de verificación de Google.", "482913");
        brings("Use 4829 as Microsoft account security code", "4829");
        brings("Usa 482913 como código de seguridad de la cuenta Microsoft", "482913");
        brings("Your Discord verification code is: 482913", "482913");
        brings("Tu código de verificación de Discord es: 482 913", "482913");
        brings("Your WhatsApp code: 482-913\n\nDon't share this code with others", "482913");
        brings("Seu código do WhatsApp: 482-913. Não compartilhe.", "482913");
        brings("Login code: 48291. Do not give this code to anyone, even if they say they are from Telegram!", "48291");
        brings("482913 is your Amazon OTP. Do not share it with anyone.", "482913");
        brings("Your Apple Account Code is: 482913. Don't share it with anyone.", "482913");
        brings("PayPal: 482913 is your security code. Don't share your code.", "482913");
        brings("482913 is your 2FA code for Acme", "482913");
        // Of banks: what is paid, with which card and where isn't the code.
        brings("Banco Alameda: 482913 es la clave para tu compra de 1.250,00 EUR en TIENDA FAROLA con la tarjeta *4821", "482913");
        brings("Tu código para autorizar la compra de 45,90 EUR en TIENDA FAROLA es 482913. No lo compartas.", "482913");
        brings("OTP 482913 for the payment of USD 4,500.00 at FAROLA on card XX4821, valid for 10 minutes", "482913");
        brings("Banco Alameda informa: o código 482913 autoriza o Pix de R$ 1.250,00 para Vera M. às 10:30", "482913");
        brings("Token 482913 para transferência de R$ 300,00. Não informe a ninguém.", "482913");
    }

    #[track_caller]
    fn mails(subject: &str, text: &str, code: &str) {
        assert_eq!(in_mail(subject, text).as_deref(), Some(code), "{subject}: {text}");
    }

    #[test]
    fn as_services_send_them_by_mail() {
        mails("Tu cuenta de Steam: acceso desde un nuevo ordenador", "Hola, veram:\n\nEste es el código de Steam Guard que necesitas para acceder a la cuenta veram:\n\nR7K2M\n\nEste correo se ha generado por un intento de acceso desde 203.0.113.7.", "R7K2M");
        mails("Your Steam account: Access from new web or mobile device", "Request made from Spain\n\nLogin Code\n\nKHTPV\n\nIf this wasn't you", "KHTPV");
        mails("Verifica tu cuenta", "Hola, vera_m:\n\n¿Has intentado iniciar sesión en Instagram?\n\nSi has sido tú, usa el siguiente código para confirmar tu identidad:\n\n482913\n\nSi no has sido tú, cambia la contraseña.\n\n© Instagram. Example Platforms, 1601 Sample Road, Menlo Park, CA 94025", "482913");
        mails("Google verification code", "Dear Google user,\n\nWe received a request to access your Google Account vera@example.com through your e-mail address. Your Google verification code is:\n\n482913\n\nIf you did not request this code, it is possible that someone else is trying to access the account.", "482913");
        mails("Microsoft account security code", "Please use the following security code for the Microsoft account ve**a@example.com.\n\nSecurity code: 4829130\n\nOnly enter this code on an official website or app.", "4829130");
        mails("Código de segurança da conta da Microsoft", "Use o seguinte código de segurança para a conta da Microsoft ve**a@example.com.\n\nCódigo de segurança: 4829", "4829");
        mails("Verify your sign in", "Hi, Vera\n\n4 8 2 9 1 3\n\nThe verification code is good for ten minutes.", "482913");
        mails("Sign in to Acme", "We noticed a new sign-in to your account from a device that we have not seen before, in a city that is far from where you usually are. Type this code there if it was you who did it, and if not you can ignore all of this:\n\n482913\n\nAcme", "482913");
        // However much there is over it.
        mails("Acme", &format!("{}\n\nYour code is 482913", "All that a page has over it, line after line.\n".repeat(80)), "482913");
    }

    #[test]
    fn what_shops_and_others_send() {
        none("Use code 482913 at checkout for 20% off");
        none("Usa el código 482913 en tu carrito y ahorra un 20 %");
        none("Cupom: use o código 482913 no carrinho");
        none("Código de cliente: 48291300");
        none("Your customer code is 482913");
        none("Número de confirmación: 48291300");
        none("Código de tu reserva: 482913");
        none("Your booking reference code is 482913");
        none("Your code number 482913 in the queue of customer number 482914");
        none("Your verification code was sent. Reply STOP to 48291");
        none("Your invoice 48291300 is ready. Your password is the one you chose.");
        none("Factura 48291300: importe 1.250,00 €. Vence el 27/12/2026. Entra con tu clave en la web");
        none("Tu pedido 48291300 ha salido. Código de seguimiento: 48291300482913");
        none("Fatura 482913 disponível. Acesse com sua senha.");
        none("Your parcel arrives on 27 12 2026. Have your PIN ready");
        none("Contraseña cambiada el 27.12.2026 a las 10:30 desde 203.0.113.7");
        none("Store code 4821: open until 2030");
        none("Meeting ID: 482 9130 1234, no password");
        none("El código 1234567890123 de tu paquete");
        none("Pin the message from 2026 to the top");
        none("We meet in room 4821 and the code for the door comes later");
        none("Quedamos en la sala 4821 y el código llega luego");
    }

    #[track_caller]
    fn no_mail(subject: &str, text: &str) {
        assert_eq!(in_mail(subject, text), None, "{subject}: {text}");
    }

    #[test]
    fn mail_with_numbers_and_no_code() {
        no_mail("Tu pedido 48291300 está en camino", "Hola, Vera:\n\nTu pedido llega mañana.\n\nNúmero de seguimiento\n48291300\n\nTotal: 45,90 €\nTeléfono: 900 123 456\n\n¿Olvidaste tu contraseña? Entra en tu cuenta.");
        no_mail("Your receipt", "Order\n48291300\n\nDate\n27 Dec 2026\n\nTotal\n$45.90\n\nCard ending in 4821\n\nForgot your password? Call 91234567");
        no_mail("Your password was changed", "The password of vera@example.com was changed on December 27, 2026.\n\nAcme Inc., 1601 Sample Road, CA 94025\n\n2026");
        no_mail("Semana 52", "Usa el código FAROLA20 en la tienda.\n\nCódigo: FIESTA\n\nPIN: HOLAS");
        no_mail("Reunión", "La del jueves es en la sala 4821, y el código de vestimenta, el de siempre.");
        assert_eq!(in_mail("", &"code 4 ".repeat(100_000)), None);
        assert_eq!(in_mail(&"R7K2M ".repeat(9000), &"code\n".repeat(9000)), None);
    }
}
