//! Finds dates in messages, in English and German, so a click can turn them into an event.
//!
//! Careful on purpose: a word such as "Friday" or "morgen" only counts together with a time.

use engine::util;
use jiff::civil::{Date, Time, Weekday};
use jiff::tz::TimeZone;
use jiff::ToSpan;

use crate::language::{locale, say, tr};

const MONTHS: [(&str, i8); 36] = [
    ("january", 1), ("jan", 1), ("januar", 1), ("jänner", 1), ("february", 2), ("feb", 2), ("februar", 2), ("march", 3),
    ("mar", 3), ("märz", 3), ("april", 4), ("apr", 4), ("may", 5), ("mai", 5), ("june", 6), ("jun", 6), ("juni", 6),
    ("july", 7), ("jul", 7), ("juli", 7), ("august", 8), ("aug", 8), ("september", 9), ("sep", 9), ("sept", 9),
    ("october", 10), ("oct", 10), ("oktober", 10), ("okt", 10), ("november", 11), ("nov", 11), ("december", 12),
    ("dec", 12), ("dezember", 12), ("dez", 12), ("mär", 3),
];

const DAYS: [(&str, Weekday); 14] = [
    ("monday", Weekday::Monday), ("montag", Weekday::Monday), ("tuesday", Weekday::Tuesday),
    ("dienstag", Weekday::Tuesday), ("wednesday", Weekday::Wednesday), ("mittwoch", Weekday::Wednesday),
    ("thursday", Weekday::Thursday), ("donnerstag", Weekday::Thursday), ("friday", Weekday::Friday),
    ("freitag", Weekday::Friday), ("saturday", Weekday::Saturday), ("samstag", Weekday::Saturday),
    ("sunday", Weekday::Sunday), ("sonntag", Weekday::Sunday),
];

/// A moment to come, or one that is just over: "Today at 18:00", "Tomorrow at 9:00", "Friday at 9:00".
pub(crate) fn moment(at: i64) -> String {
    moment_with(at, tr("Yesterday at {time}"), tr("Today at {time}"), tr("Tomorrow at {time}"))
}

/// The same in the middle of a sentence: "today at 18:00".
pub(crate) fn moment_in_sentence(at: i64) -> String {
    moment_with(at, tr("yesterday at {time}"), tr("today at {time}"), tr("tomorrow at {time}"))
}

/// Something that has been, behind other words: "18:00", "yesterday at 18:00", "Friday at 9:00".
pub(crate) fn past_in_sentence(at: i64) -> String {
    let (day, today) = (util::day_key(at), util::day_key(util::now()));
    if day == today {
        util::clock(at)
    } else if day.is_some() && day == today.and_then(|today| today.yesterday().ok()) {
        say!("yesterday at {time}", time = util::clock(at))
    } else {
        util::moment_stamp(locale(), at)
    }
}

fn moment_with(at: i64, yesterday_at: &str, today_at: &str, tomorrow_at: &str) -> String {
    let (Some(day), Some(today)) = (util::day_key(at), util::day_key(util::now())) else { return String::new() };
    let time = util::clock(at);
    match today.until(day).map_or(i32::MAX, |span| span.get_days()) {
        -1 => engine::i18n::fill(yesterday_at, &[("time", &time)]),
        0 => engine::i18n::fill(today_at, &[("time", &time)]),
        1 => engine::i18n::fill(tomorrow_at, &[("time", &time)]),
        2..=6 => say!("{weekday} at {time}", weekday = util::weekday_in_phrase(locale(), day.weekday()), time),
        _ => say!("{date} at {time}", date = util::day_and_month(locale(), day, day.year() != today.year()), time),
    }
}

/// A word with its place in the text, without the punctuation around it.
struct Word<'a> {
    from: usize,
    to: usize,
    text: &'a str,
    /// A comma or a full stop follows, and with it maybe another sentence
    ends: bool,
}

fn words(text: &str) -> Vec<Word<'_>> {
    let mut found = Vec::new();
    let mut from = None;
    for (at, letter) in text.char_indices().chain([(text.len(), ' ')]) {
        if !letter.is_whitespace() {
            from.get_or_insert(at);
            continue;
        }
        let Some(start) = from.take() else { continue };
        let raw = &text[start..at];
        let left = raw.trim_start_matches(['(', '"', '“', '„', '*', '_']);
        let word = left.trim_end_matches([')', ',', ';', ':', '!', '?', '"', '”', '“', '*', '_', '.']);
        let from = start + raw.len() - left.len();
        found.push(Word { from, to: from + word.len(), text: word, ends: left.len() > word.len() });
    }
    found
}

fn month(word: &str) -> Option<i8> {
    let word = word.to_lowercase();
    MONTHS.iter().find(|(name, _)| *name == word).map(|(_, month)| *month)
}

/// "12", "12th"
fn day(word: &str) -> Option<i8> {
    let digits = ["st", "nd", "rd", "th"].iter().find_map(|end| word.strip_suffix(end)).unwrap_or(word);
    let number = digits.parse().ok().filter(|day| (1..=31).contains(day))?;
    digits.bytes().all(|byte| byte.is_ascii_digit()).then_some(number)
}

fn year(word: &str) -> Option<i16> {
    word.parse().ok().filter(|year| word.len() == 4 && (2000..2100).contains(year))
}

/// The next day with this month and day, seen from `today`.
fn coming(today: Date, month: i8, day: i8) -> Option<Date> {
    let this = Date::new(today.year(), month, day).ok();
    match this {
        Some(date) if date >= today => Some(date),
        _ => Date::new(today.year() + 1, month, day).ok(),
    }
}

/// "12.1.", "12.01.2027", "2027-01-12", "12/01/2027"
fn numeric(raw: &str, full: &str, today: Date) -> Option<Date> {
    let parts = |sign: char| raw.split(sign).map(str::parse::<i16>).collect::<Result<Vec<_>, _>>().ok();
    if let Some([year, month, day]) = parts('-').as_deref()
        && *year > 1999
    {
        return Date::new(*year, i8::try_from(*month).ok()?, i8::try_from(*day).ok()?).ok();
    }
    for sign in ['.', '/'] {
        let Some(parts) = parts(sign) else { continue };
        let small = |number: i16| i8::try_from(number).ok();
        match parts.as_slice() {
            [day, month, year] => {
                let year = if *year < 100 { year + 2000 } else { *year };
                let (day, month) = if *month > 12 { (*month, *day) } else { (*day, *month) };
                return Date::new(year, small(month)?, small(day)?).ok().filter(|date| date.year() < 2100);
            }
            // "3.5" may be anything, "3.5." is a day
            [day, month] if sign == '.' && full.starts_with(&format!("{raw}.")) => {
                return coming(today, small(*month).filter(|month| (1..=12).contains(month))?, small(*day)?);
            }
            _ => {}
        }
    }
    None
}

/// A time at `words[at]` and the number of words it takes: "at 10:00", "um 18 Uhr", "7pm", "7 pm".
fn time(words: &[Word], at: usize) -> Option<(Time, usize)> {
    let first = words.get(at)?.text.to_lowercase();
    let led = matches!(first.as_str(), "at" | "um" | "ab" | "from" | "gegen");
    let at = at + usize::from(led);
    let word = words.get(at)?.text.to_lowercase();
    let next = words.get(at + 1).map(|word| word.text.to_lowercase()).unwrap_or_default();
    let (number, half) = match (word.strip_suffix("am"), word.strip_suffix("pm")) {
        (Some(number), _) => (number.to_owned(), Some(false)),
        (_, Some(number)) => (number.to_owned(), Some(true)),
        _ => (word, None),
    };
    let mut used = usize::from(led) + 1;
    let half = half.or_else(|| match next.as_str() {
        "am" => Some(false),
        "pm" => Some(true),
        _ => None,
    });
    let hours = next == "uhr" || next == "o'clock";
    if hours || matches!(next.as_str(), "am" | "pm") {
        used += 1;
    }
    let (hour, minute, exact) = match number.split_once([':', '.']) {
        Some((hour, minute)) if minute.len() == 2 => (hour.parse::<i8>().ok()?, minute.parse::<i8>().ok()?, true),
        Some(_) => return None,
        None => (number.parse::<i8>().ok()?, 0, false),
    };
    if !exact && half.is_none() && !hours && !led {
        return None;
    }
    let hour = match half {
        Some(true) if hour < 12 => hour + 12,
        Some(false) if hour == 12 => 0,
        _ => hour,
    };
    Some((Time::new(hour, minute, 0, 0).ok()?, used))
}

/// Dates in a text written at `written`: from, to in bytes, and the moment meant.
pub(crate) fn find(text: &str, written: i64) -> Vec<(usize, usize, i64)> {
    if !text.bytes().any(|byte| byte.is_ascii_digit()) {
        return Vec::new();
    }
    let zone = TimeZone::system();
    let Some(today) = util::day_key(written) else { return Vec::new() };
    let words = words(text);
    let mut found = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let word = &words[at];
        let lower = word.text.to_lowercase();
        let after = words.get(at + 1);
        let mut used = 1;
        // The word alone would mean too little
        let mut needs_time = false;
        let mut date = numeric(word.text, &text[word.from..], today);
        if date.is_none()
            && let Some(after) = after
        {
            let pair = match (day(word.text), month(after.text), month(word.text), day(after.text)) {
                (Some(day), Some(month), ..) => Some((day, month)),
                // "May 5" but not "may 5 people"
                (_, _, Some(month), Some(day)) if word.text.starts_with(char::is_uppercase) => Some((day, month)),
                _ => None,
            };
            if let Some((day, month)) = pair {
                used = 2;
                let year = words.get(at + 2).and_then(|word| year(word.text));
                used += usize::from(year.is_some());
                date = match year {
                    Some(year) => Date::new(year, month, day).ok(),
                    None => coming(today, month, day),
                };
            }
        }
        if date.is_none() {
            needs_time = true;
            date = match lower.as_str() {
                "today" | "tonight" | "heute" => Some(today),
                "tomorrow" | "morgen" => today.checked_add(1.day()).ok(),
                "übermorgen" => today.checked_add(2.days()).ok(),
                _ => DAYS.iter().find(|(name, _)| *name == lower).and_then(|(_, day)| {
                    (0..7).filter_map(|days| today.checked_add(days.days()).ok()).find(|date| date.weekday() == *day)
                }),
            };
        }
        let Some(date) = date else {
            at += 1;
            continue;
        };
        let clock = time(&words, at + used);
        if needs_time && clock.is_none() || words[at..at + used].iter().rev().skip(1).any(|word| word.ends && needs_time) {
            at += 1;
            continue;
        }
        used += clock.map_or(0, |(_, used)| used);
        let moment = date.to_datetime(clock.map_or(Time::constant(12, 0, 0, 0), |(time, _)| time));
        if let Ok(moment) = moment.to_zoned_datetime(zone.clone()) {
            found.push((word.from, words[at + used - 1].to, moment.timestamp().as_second()));
        }
        at += used;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::Timestamp;

    fn found(text: &str) -> Vec<String> {
        // Friday, 25 December 2026, noon
        let noon = Date::constant(2026, 12, 25).at(12, 0, 0, 0).to_zoned_datetime(TimeZone::system()).unwrap();
        find(text, noon.timestamp().as_second())
            .into_iter()
            .map(|(from, to, at)| {
                let at = Timestamp::from_second(at).unwrap().to_zoned_datetime(TimeZone::system());
                format!("{} = {}", &text[from..to], at.strftime("%Y-%m-%d %H:%M"))
            })
            .collect()
    }

    #[test]
    fn dates_of_many_shapes() {
        for (text, expected) in [
            ("open on 12 January at 10:00, ok?", "12 January at 10:00 = 2027-01-12 10:00"),
            ("Am 3. Mai 2027 um 18 Uhr!", "3. Mai 2027 um 18 Uhr = 2027-05-03 18:00"),
            ("bis zum 14.02.2027.", "14.02.2027 = 2027-02-14 12:00"),
            ("am 14.2. geht es", "14.2 = 2027-02-14 12:00"),
            ("Kommst du morgen um 19:30 Uhr?", "morgen um 19:30 Uhr = 2026-12-26 19:30"),
            ("tomorrow at 7 pm works", "tomorrow at 7 pm = 2026-12-26 19:00"),
            ("Friday 7pm", "Friday 7pm = 2026-12-25 19:00"),
            ("deadline 2027-03-01", "2027-03-01 = 2027-03-01 12:00"),
            ("March 5 at 9:15am", "March 5 at 9:15am = 2027-03-05 09:15"),
        ] {
            assert_eq!(found(text), [expected], "{text}");
        }
    }

    #[test]
    fn other_numbers_stay_text() {
        for text in [
            "Guten Morgen, 3 Kaffee bitte", "version 3.5 is out", "we may 5 people", "see you Friday", "1/2 cup",
            "192.168.1.1", "It is 10 o'clock", "31.02.2027", "call 2027",
        ] {
            assert!(found(text).is_empty(), "{text}: {:?}", found(text));
        }
    }
}
