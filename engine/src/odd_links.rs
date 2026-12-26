//! Web addresses that may only look like those of another site: letters of a second alphabet between Latin ones, names
//! written entirely in letters that look Latin, and rare signs that differ from a common letter by a dot.
//!
//! Browsers check names in the same way. Names in one alphabet and the letters of European languages are fine.

use icu_properties::CodePointMapData;
use icu_properties::props::Script;

/// Names that are copied most, without accents.
const FAMOUS: &[&str] = &[
    "amazon", "apple", "binance", "dhl", "dropbox", "ebay", "facebook", "fedex", "github", "google", "icloud", "instagram",
    "linkedin", "microsoft", "netflix", "outlook", "paypal", "spotify", "telegram", "tiktok", "twitter", "ups", "whatsapp",
    "wikipedia", "youtube",
];
/// Cyrillic and Greek letters that nobody tells from Latin ones, and the endings where such names are at home.
const LIKE_LATIN: [(Script, &str, &[&str]); 2] = [
    (Script::Cyrillic, "асԁеһіјӏорԛѕԝхуъьҽпгѵѡ", &["bg", "by", "kz", "me", "mk", "rs", "ru", "su", "ua", "uz"]),
    (Script::Greek, "αικνρυωηοτ", &["cy", "gr"]),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Odd {
    /// The name of the site as it reads
    pub host: String,
    /// The letters of it that are not what they seem
    pub letters: Vec<char>,
}

/// What is odd about a web address, or nothing if it can be trusted to be what it says.
pub fn look(link: &str) -> Option<Odd> {
    // Nearly every address ends here
    if link.is_ascii() && !link.to_ascii_lowercase().contains("xn--") {
        return None;
    }
    let url = reqwest::Url::parse(link).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let host = idna::domain_to_unicode(url.host_str()?).0;
    if host.is_ascii() {
        return None;
    }
    let ending = host.trim_end_matches('.').rsplit('.').next().unwrap_or_default();
    let mut letters: Vec<char> = host.split('.').flat_map(|part| odd_letters(part, ending)).collect();
    letters.sort_unstable();
    letters.dedup();
    (!letters.is_empty()).then_some(Odd { host: host.clone(), letters })
}

fn odd_letters(part: &str, ending: &str) -> Vec<char> {
    let foreign: Vec<char> = part.chars().filter(|letter| !letter.is_ascii()).collect();
    if foreign.is_empty() {
        return foreign;
    }
    let mut alphabets: Vec<Script> = part.chars().filter_map(alphabet).collect();
    alphabets.sort_unstable();
    alphabets.dedup();
    match alphabets[..] {
        [] => Vec::new(),
        [Script::Latin] => {
            if FAMOUS.contains(&crate::util::search_key(part).as_str()) {
                return foreign;
            }
            foreign.into_iter().filter(|letter| !usual(*letter, ending)).collect()
        }
        [only] => {
            let copied = LIKE_LATIN.iter().any(|(script, like, home)| {
                *script == only && !home.contains(&ending) && ending.is_ascii() && foreign.iter().all(|letter| like.contains(*letter))
            });
            if copied { foreign } else { Vec::new() }
        }
        // Japanese and Korean names have Latin words in them
        [a, b] if (a == Script::Latin && b == Script::Han) || (a == Script::Han && b == Script::Latin) => Vec::new(),
        _ => foreign,
    }
}

/// The alphabet of a letter. Digits, hyphens and accents belong to all of them.
fn alphabet(letter: char) -> Option<Script> {
    match CodePointMapData::<Script>::new().get(letter) {
        Script::Common | Script::Inherited => None,
        // Written together
        Script::Hiragana | Script::Katakana | Script::Hangul | Script::Bopomofo => Some(Script::Han),
        script => Some(script),
    }
}

/// Latin letters that names in European languages and in Vietnamese are made of.
fn usual(letter: char, ending: &str) -> bool {
    match letter {
        'þ' | 'ð' => matches!(ending, "is" | "fo"),
        'ı' => matches!(ending, "tr" | "az"),
        'ĸ' | 'ŀ' | 'ŉ' | 'ſ' => false,
        '\u{DF}'..='\u{17F}' | '\u{218}'..='\u{21B}' => true,
        'ơ' | 'ư' | '\u{1EA0}'..='\u{1EF9}' => ending == "vn",
        _ => CodePointMapData::<Script>::new().get(letter) == Script::Common,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters(link: &str) -> String {
        look(link).map(|odd| odd.letters.into_iter().collect()).unwrap_or_default()
    }

    #[test]
    fn names_that_copy_another_one_are_odd() {
        // The first "a" is Cyrillic
        assert_eq!(letters("https://p\u{430}ypal.com/login"), "\u{430}");
        assert_eq!(letters("https://xn--pypal-4ve.com"), "\u{430}");
        // Every letter is Cyrillic
        assert_eq!(look("https://www.\u{430}\u{440}\u{440}\u{4cf}\u{435}.com").map(|odd| odd.letters.len()), Some(4));
        assert_eq!(letters("https://ẉhatsapp.com"), "ẉ");
        assert_eq!(letters("http://whätsapp.com"), "ä");
        assert_eq!(letters("https://goog\u{131}e.com"), "\u{131}");
        assert_eq!(letters("https://γoogle.com"), "γ");
        assert_eq!(letters("https://login.þaypal.example.com"), "þ");
        assert_eq!(look("https://ẉhatsapp.com/a?b").map(|odd| odd.host), Some("ẉhatsapp.com".into()));
    }

    #[test]
    fn honest_names_are_not() {
        for link in [
            "https://example.org/über?q=привет",
            "https://münchen.de",
            "https://xn--mnchen-3ya.de",
            "https://łódź.pl",
            "https://président.fr",
            "https://straße.example",
            "https://яндекс.рф",
            "https://пример.com",
            "https://сор.ru",
            "https://παράδειγμα.gr",
            "https://日本語.jp",
            "https://東京abcタワー.jp",
            "https://한국어.kr",
            "https://مثال.com",
            "https://việtnam.vn",
            "https://þjóð.is",
            "mailto:jörg@münchen.de",
            "tel:+491234",
            "date:1700000000",
            "",
        ] {
            assert_eq!(look(link), None, "{link}");
        }
    }
}
