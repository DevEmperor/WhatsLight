//! The emoji picker's list: every emoji with the words it is found by.

use std::collections::HashMap;

use emojis::{Group, SkinTone};
use serde_json::{Value, json};

use crate::language::tr;

/// Keywords in English from Unicode CLDR, one emoji per line, see THIRD-PARTY.md.
const KEYWORDS: &str = include_str!("../assets/emoji-keywords-en.tsv");

/// `[{name, items: [[emoji, words, tones, names]]}]`. `tones` has the five skin tones, or nothing. `names` are what it
/// is called itself, `words` also has what else it is found by.
pub(crate) fn list() -> Value {
    let bare = |emoji: &str| emoji.replace('\u{fe0f}', "");
    let keywords: HashMap<String, &str> =
        KEYWORDS.lines().filter_map(|line| line.split_once('\t')).map(|(emoji, words)| (bare(emoji), words)).collect();
    let groups: [(&str, &[Group]); 8] = [
        (tr("Smileys & People"), &[Group::SmileysAndEmotion, Group::PeopleAndBody]),
        (tr("Animals & Nature"), &[Group::AnimalsAndNature]),
        (tr("Food & Drink"), &[Group::FoodAndDrink]),
        (tr("Activity"), &[Group::Activities]),
        (tr("Travel & Places"), &[Group::TravelAndPlaces]),
        (tr("Objects"), &[Group::Objects]),
        (tr("Symbols"), &[Group::Symbols]),
        (tr("Flags"), &[Group::Flags]),
    ];
    groups
        .into_iter()
        .map(|(name, groups)| {
            let items: Vec<Value> = groups
                .iter()
                .flat_map(|group| group.emojis())
                .map(|emoji| {
                    let mut words = emoji.name().to_lowercase();
                    for more in emoji.shortcodes().chain(keywords.get(&bare(emoji.as_str())).copied()) {
                        words.push(' ');
                        words.push_str(&more.replace('_', " ").replace(" | ", " "));
                    }
                    let tones: Vec<&str> = emoji
                        .skin_tones()
                        .into_iter()
                        .flatten()
                        .filter(|tone| {
                            matches!(
                                tone.skin_tone(),
                                Some(
                                    SkinTone::Light
                                        | SkinTone::MediumLight
                                        | SkinTone::Medium
                                        | SkinTone::MediumDark
                                        | SkinTone::Dark
                                )
                            )
                        })
                        .map(|tone| tone.as_str())
                        .collect();
                    let names: Vec<String> =
                        emoji.shortcodes().chain([emoji.name()]).map(|name| name.to_lowercase().replace('_', " ")).collect();
                    json!([emoji.as_str(), words, tones, names])
                })
                .collect();
            json!({ "name": name, "items": items })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoji_are_found_by_name_and_keyword() {
        let list = list();
        let find = |word: &str| {
            list.as_array()
                .unwrap()
                .iter()
                .flat_map(|group| group["items"].as_array().unwrap())
                .filter(|item| item[1].as_str().unwrap().split(' ').any(|known| known == word))
                .map(|item| item[0].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        assert!(find("grinning").contains(&"😀".to_owned()));
        assert!(find("thumbsup").contains(&"👍".to_owned()) || find("+1").contains(&"👍".to_owned()));
        assert_eq!(list.as_array().unwrap().len(), 8);
        let thumbs = list[0]["items"].as_array().unwrap().iter().find(|item| item[0] == "👍").unwrap();
        assert_eq!(thumbs[2].as_array().unwrap().len(), 5);
    }
}
