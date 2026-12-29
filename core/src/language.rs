//! The language of the app. The texts are English everywhere in the code, and `i18n/` says what becomes of them. The
//! window, this core and the engine all ask here.
//!
//! A language is chosen once, before anything is shown.

use std::collections::HashMap;
use std::sync::OnceLock;

use engine::i18n::Locale;
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/languages.rs"));
/// Context, text and its plural, one text in every line
static TEXTS: &str = include_str!(concat!(env!("OUT_DIR"), "/texts"));

struct Language {
    code: &'static str,
    /// The nearest one the engine knows, for the way it writes dates
    locale: Locale,
    /// By text and context. More than one form are those for numbers.
    said: HashMap<(&'static str, &'static str), Vec<&'static str>>,
}

static CHOSEN: OnceLock<Language> = OnceLock::new();

/// Lines inside of a text are marked, so that every text has one line.
fn lines(text: &'static str) -> &'static str {
    if text.contains('\x1e') { text.replace('\x1e', "\n").leak() } else { text }
}

fn read(code: &'static str, words: &'static str) -> Language {
    let said = TEXTS
        .lines()
        .zip(words.lines())
        .filter(|(_, said)| !said.is_empty())
        .map(|(text, said)| {
            let mut fields = text.split('\x1f').map(lines);
            let context = fields.next().unwrap_or_default();
            let one = fields.next().unwrap_or_default();
            // Asked for by the text for many, which is the one that needs the number
            let many = fields.next().unwrap_or_default();
            ((if many.is_empty() { one } else { many }, context), said.split('\x1f').map(lines).collect())
        })
        .collect();
    Language { code, locale: Locale::from_system(code).unwrap_or(Locale::Other), said }
}

/// The code of the language somebody means with a tag like "de_AT", if there is one.
fn known(tag: &str) -> Option<&'static str> {
    let tag = tag.replace('_', "-").to_lowercase();
    let parts: Vec<&str> = tag.split(['-', '.', '@']).collect();
    let all = || [("en", "", "")].into_iter().chain(LANGUAGES.iter().copied()).map(|(code, _, _)| code);
    let has = |part: &str| parts[1..].contains(&part);
    let wanted = match parts[0] {
        "zh" if has("hant") || !has("hans") && (has("tw") || has("hk") || has("mo")) => "zh-Hant",
        "zh" => "zh-Hans",
        "pt" if has("br") => "pt-BR",
        "pt" => "pt-PT",
        "no" | "nn" => "nb",
        "iw" => "he",
        "tl" => "fil",
        other => return all().find(|code| *code == other),
    };
    all().find(|code| *code == wanted)
}

/// Chooses a language by its code, or the first one there is among those of the desktop. Only the first call counts.
pub(crate) fn choose(wanted: &str, desktop: &str) -> &'static str {
    let code = known(wanted).or_else(|| desktop.split(',').find_map(known)).unwrap_or("en");
    if let Some((code, _, words)) = LANGUAGES.iter().find(|(known, _, _)| *known == code) {
        let _ = CHOSEN.set(read(code, words));
        let _ = engine::i18n::MORE.set(engine::i18n::More { text: |text, context| said(text, context), count: form });
    }
    CHOSEN.get().map_or("en", |language| language.code)
}

/// The languages to choose from, and every text of the chosen one, for the window.
pub(crate) fn everything() -> Value {
    let languages: Vec<_> = [("en", "English")].into_iter().chain(LANGUAGES.iter().map(|(code, name, _)| (*code, *name))).collect();
    let texts: Vec<_> = CHOSEN.get().into_iter().flat_map(|language| &language.said).map(|((text, context), forms)| json!([text, context, forms])).collect();
    json!({ "language": CHOSEN.get().map_or("en", |language| language.code), "languages": languages, "texts": texts })
}

pub(crate) fn locale() -> Locale {
    CHOSEN.get().map_or(Locale::English, |language| language.locale)
}

fn said(text: &str, context: &str) -> Option<&'static str> {
    let language = CHOSEN.get()?;
    let forms = language.said.get(&(text, context)).or_else(|| language.said.get(&(text, "")))?;
    forms.first().copied()
}

fn form(_one: &'static str, many: &'static str, count: u32) -> Option<&'static str> {
    let language = CHOSEN.get()?;
    let forms = language.said.get(&(many, ""))?;
    forms.get(plural(language.code, u64::from(count))).or(forms.last()).copied()
}

/// Which form a number takes, in the order translators are used to. The files say the same in their first entry.
pub(crate) fn plural(code: &str, n: u64) -> usize {
    let (last, two) = (n % 10, n % 100);
    let few = (2..=4).contains(&last) && !(12..=14).contains(&two);
    match code {
        "id" | "jv" | "su" | "zh-Hans" | "zh-Hant" | "ja" | "ko" | "vi" | "th" | "ms" | "lo" => 0,
        "fr" | "pt-BR" | "hi" | "fil" | "fa" | "bn" | "gu" | "am" => usize::from(n > 1),
        "ru" | "uk" | "sr" | "hr" | "bs" => match () {
            () if last == 1 && two != 11 => 0,
            () if few => 1,
            () => 2,
        },
        "pl" => match () {
            () if n == 1 => 0,
            () if few => 1,
            () => 2,
        },
        "cs" | "sk" => match n {
            1 => 0,
            2..=4 => 1,
            _ => 2,
        },
        "lt" => match () {
            () if last == 1 && two != 11 => 0,
            () if last >= 2 && !(10..20).contains(&two) => 1,
            () => 2,
        },
        "lv" => match () {
            () if last == 1 && two != 11 => 0,
            () if n != 0 => 1,
            () => 2,
        },
        "ro" => match () {
            () if n == 1 => 0,
            () if n == 0 || (1..20).contains(&two) => 1,
            () => 2,
        },
        "sl" => match two {
            1 => 0,
            2 => 1,
            3 | 4 => 2,
            _ => 3,
        },
        "he" => match n {
            1 => 0,
            2 => 1,
            _ => 2,
        },
        "ar" => match () {
            () if n < 3 => n as usize,
            () if (3..=10).contains(&two) => 3,
            () if two >= 11 => 4,
            () => 5,
        },
        _ => usize::from(n != 1),
    }
}

/// What becomes of a text.
pub(crate) fn tr(text: &'static str) -> &'static str {
    said(text, "").unwrap_or(text)
}

/// The same for a word that means different things in different places.
pub(crate) fn tr_in(context: &'static str, text: &'static str) -> &'static str {
    said(text, context).unwrap_or(text)
}

/// The text for a number, which takes the place of `{n}`.
pub(crate) fn counted(n: u64, one: &'static str, many: &'static str) -> String {
    let number = n.to_string();
    let count = u32::try_from(n).unwrap_or(u32::MAX);
    engine::i18n::fill(form(one, many, count).unwrap_or(if n == 1 { one } else { many }), &[("n", &number)])
}

/// A text with names and other values in it: `say!("{who} left {chat}", who, chat = &title)`.
macro_rules! say {
    ($text:literal $(, $key:ident $(= $value:expr)?)* $(,)?) => {
        engine::i18n::fill(
            $crate::language::tr($text),
            &[$((stringify!($key), &$crate::language::say!(@ $key $($value)?).to_string())),*],
        )
    };
    (@ $key:ident) => { $key };
    (@ $key:ident $value:expr) => { $value };
}
pub(crate) use say;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_of_the_desktop_find_their_language() {
        assert_eq!(known("en_US"), Some("en"));
        assert_eq!(known("de-AT"), Some("de"));
        assert_eq!(known("de_DE.UTF-8"), Some("de"));
        assert_eq!(known("xx"), None);
        assert_eq!(known(""), None);
    }

    #[test]
    fn every_language_has_every_text() {
        let texts = TEXTS.lines().count();
        assert!(texts > 1000);
        for (code, _, words) in LANGUAGES {
            assert_eq!(words.lines().count(), texts, "{code}");
            assert_eq!(known(code), Some(*code));
            let missing = words.lines().filter(|line| line.is_empty()).count();
            assert_eq!(missing, 0, "{code}, see tools/translations.py");
        }
    }

    #[test]
    fn numbers_choose_a_form_that_is_there() {
        for (code, _, words) in LANGUAGES {
            let language = read(code, words);
            let most = (0..400).map(|n| plural(code, n)).max().unwrap();
            let counted = language.said.values().filter(|forms| forms.len() > 1);
            assert!(counted.into_iter().all(|forms| forms.len() == most + 1), "{code} needs {} forms", most + 1);
        }
        assert_eq!([1, 2, 5, 21, 22, 112].map(|n| plural("ru", n)), [0, 1, 2, 0, 1, 2]);
        assert_eq!([0, 1, 2, 7, 11, 100].map(|n| plural("ar", n)), [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_text_takes_its_values() {
        let who = "Emma {n}";
        assert_eq!(say!("{who} created group “{name}”", who, name = "Hike"), "Emma {n} created group “Hike”");
        assert_eq!(counted(1, "1 message added", "{n} messages added"), "1 message added");
        assert_eq!(counted(3, "1 message added", "{n} messages added"), "3 messages added");
    }
}
