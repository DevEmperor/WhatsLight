//! Text of messages, ready to draw.

use engine::markup::{self, Mention};
use serde::Serialize;
use unicode_segmentation::UnicodeSegmentation;

const BOLD: u8 = 1;
const ITALIC: u8 = 2;
const STRIKE: u8 = 4;
const CODE: u8 = 8;
const LINK: u8 = 16;
const MENTION: u8 = 32;
const QUOTE: u8 = 64;

/// Characters shown before "Read more", as on WhatsApp Web.
const FOLDED: usize = 768;

/// Text without markup characters. Positions count UTF-16 units, like Qt does.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct Styled {
    pub text: String,
    /// start, length, styles, address of a link
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub spans: Vec<(usize, usize, u8, String)>,
    /// More text follows
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub folded: bool,
}

pub(crate) fn styled(text: &str, mentions: &[Mention], whole: bool) -> Styled {
    let mut cut = None;
    if !whole && text.len() > FOLDED {
        // Only fold if that hides a real part of it
        cut = text.char_indices().nth(FOLDED).filter(|(at, _)| text[*at..].chars().nth(120).is_some());
    }
    let shown = cut.map_or(text, |(at, _)| text[..at].trim_end());
    let mut result = Styled { folded: cut.is_some(), ..Styled::default() };
    let mut position = 0;
    for span in markup::parse(shown, mentions) {
        // The window draws a real bar beside quoted lines
        if span.quote && span.text == "▎ " {
            continue;
        }
        let length = span.text.encode_utf16().count();
        let mut styles = 0;
        for (set, style) in [
            (span.bold, BOLD),
            (span.italic, ITALIC),
            (span.strike, STRIKE),
            (span.mono, CODE),
            (span.link.is_some(), LINK),
            (span.mention, MENTION),
            (span.quote, QUOTE),
        ] {
            if set {
                styles |= style;
            }
        }
        if styles != 0 && length > 0 {
            result.spans.push((position, length, styles, span.link.unwrap_or_default()));
        }
        position += length;
        result.text.push_str(&span.text);
    }
    if result.folded {
        result.text.push('…');
    }
    result
}

impl Styled {
    /// Addresses that open in a browser
    pub fn links(&self) -> impl Iterator<Item = &str> {
        self.spans.iter().map(|(.., link)| link.as_str()).filter(|link| link.starts_with("http"))
    }


    /// Dates become links of the form "date:" and the moment. Links and code that are there already stay as they are.
    pub fn with_dates(mut self, written: i64) -> Self {
        for (from, to, moment) in crate::dates::find(&self.text, written) {
            let units = |text: &str| text.encode_utf16().count();
            let (start, length) = (units(&self.text[..from]), units(&self.text[from..to]));
            let taken = self.spans.iter().any(|(at, long, styles, _)| {
                styles & (LINK | CODE | MENTION) != 0 && *at < start + length && start < at + long
            });
            if !taken {
                self.spans.push((start, length, LINK, format!("date:{moment}")));
            }
        }
        self
    }
}

/// The number of emoji if the text has nothing else and at most three, otherwise 0.
pub(crate) fn emoji_only(text: &str) -> u8 {
    let mut count = 0;
    for part in text.trim().graphemes(true) {
        if part.trim().is_empty() {
            continue;
        }
        if count == 3 || !is_emoji(part) {
            return 0;
        }
        count += 1;
    }
    count
}

fn is_emoji(part: &str) -> bool {
    // Digits and signs are emoji only with their own selector
    if part.chars().next().is_none_or(|first| first.is_ascii()) && !part.contains('\u{20e3}') {
        return false;
    }
    if emojis::get(part).is_some() {
        return true;
    }
    // Sequences newer than the table still start with a pictograph
    part.chars().next().is_some_and(|first| matches!(first as u32, 0x1F1E6..=0x1F1FF | 0x1F300..=0x1FAFF))
}

/// Everything on one line, for previews.
pub(crate) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Nothing if there is nothing to see in a text, however many blanks and invisible letters somebody typed.
pub(crate) fn seen(text: &str) -> &str {
    let empty = |letter: char| {
        letter.is_whitespace()
            || letter.is_control()
            || matches!(letter, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}')
            || matches!(letter, '\u{180b}'..='\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}')
            || matches!(letter, '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}')
            || matches!(letter, '\u{feff}' | '\u{ffa0}' | '\u{e0000}'..='\u{e0fff}')
    };
    if text.chars().all(empty) { "" } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_of_nothing_is_empty() {
        for nothing in ["", " \n", "\u{200e}\u{2800}", "\u{3164}\u{fe0f}"] {
            assert_eq!(seen(nothing), "");
        }
        assert_eq!(seen(" At work \u{200e}"), " At work \u{200e}");
        assert_eq!(seen("👩\u{200d}🔬"), "👩\u{200d}🔬");
    }

    #[test]
    fn spans_count_like_qt() {
        let styled = styled("😀 *bold* and https://example.org", &[], false);
        assert_eq!(styled.text, "😀 bold and https://example.org");
        assert_eq!(styled.spans[0], (3, 4, BOLD, String::new()));
        assert_eq!(styled.spans[1].0, 12);
        assert_eq!(styled.spans[1].2, LINK);
        assert!(styled.spans[1].3.starts_with("https://example.org"));
    }

    #[test]
    fn only_short_runs_of_emoji_are_large() {
        for (text, count) in [("😀", 1), ("👍🏽 ❤️", 2), ("👨‍👩‍👧‍👦😀😀", 3), ("😀😀😀😀", 0), ("ok 😀", 0), ("1", 0), ("", 0), ("🇩🇪", 1)] {
            assert_eq!(emoji_only(text), count, "{text}");
        }
    }

    #[test]
    fn long_text_is_folded_until_it_is_opened() {
        let long = "word ".repeat(400);
        let folded = styled(&long, &[], false);
        assert!(folded.folded && folded.text.chars().count() < 800);
        assert!(!styled(&long, &[], true).folded);
        assert!(!styled(&"x".repeat(FOLDED + 40), &[], false).folded);
    }
}
