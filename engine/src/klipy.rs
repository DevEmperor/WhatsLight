//! GIFs from KLIPY, the service WhatsApp Web uses as well: which address to ask and what the answer means.
//!
//! The answer is `{"result": true, "data": {"data": [{"slug", "title", "type", "file": {"hd", "md", "sm", "xs"}}],
//! "has_next"}}`, and every size holds the same moving picture as `mp4`, `webp` and `jpg`.

use serde_json::Value;

/// GIFs per page. A search takes 8 to 50.
pub const PAGE: usize = 24;
/// Larger files are only taken if there is nothing else, like WhatsApp Web does
const MOST_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub id: String,
    /// A picture of it that does not move, with the ending of the file
    pub still: Option<(String, &'static str)>,
    /// A small one that moves
    pub animated: Option<(String, &'static str)>,
    /// What is sent
    pub mp4: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Trouble {
    /// The key is unknown to KLIPY
    Key,
    /// What KLIPY says about it, or nothing if the answer makes no sense
    Other(Option<String>),
}

/// The address to ask, for what is popular if there are no words. `offset` counts GIFs.
pub fn address(key: &str, words: &str, offset: usize, locale: Option<&str>) -> String {
    let words = words.trim();
    let mut url = reqwest::Url::parse("https://api.klipy.com/api/v1").expect("a fixed address");
    url.path_segments_mut().expect("https has a path").extend([
        key.trim(),
        "gifs",
        if words.is_empty() { "trending" } else { "search" },
    ]);
    {
        let mut query = url.query_pairs_mut();
        query
            .append_pair("page", &(offset / PAGE + 1).to_string())
            .append_pair("per_page", &PAGE.to_string())
            .append_pair("content_filter", "low")
            .append_pair("format_filter", "mp4,webp,jpg");
        if let Some(locale) = locale {
            query.append_pair("locale", locale);
        }
        if !words.is_empty() {
            query.append_pair("q", words);
        }
    }
    url.into()
}

/// "de_DE" out of what the system says, such as "de_DE.UTF-8".
pub fn locale(system: &str) -> Option<String> {
    let name = system.split(['.', '@']).next()?;
    let (language, region) = name.split_once('_')?;
    let letters = |part: &str| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_alphabetic());
    (letters(language) && letters(region)).then(|| format!("{}_{}", language.to_lowercase(), region.to_uppercase()))
}

/// The GIFs of an answer and whether more follow.
pub fn read(status: u16, body: &str) -> Result<(Vec<Found>, bool), Trouble> {
    let answer: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    if status >= 400 || answer["result"] != true {
        let said = answer["errors"]["message"][0].as_str().map(str::to_owned);
        // An unknown key is "404 The provided API key is invalid."
        let key = matches!(status, 401 | 403) || said.as_deref().is_some_and(|said| said.to_lowercase().contains("api key"));
        return Err(if key && status != 429 { Trouble::Key } else { Trouble::Other(said) });
    }
    let page = &answer["data"];
    let items = page["data"].as_array().ok_or(Trouble::Other(None))?;
    Ok((items.iter().filter_map(found).collect(), page["has_next"] == true))
}

fn found(item: &Value) -> Option<Found> {
    if item["type"] == "ad" {
        return None;
    }
    let id = item["slug"].as_str().map(str::to_owned).or_else(|| item["id"].as_u64().map(|id| id.to_string()))?;
    let sizes = &item["file"];
    let url = |size: &str, format: &str| {
        sizes[size][format]["url"].as_str().filter(|url| url.starts_with("https://")).map(str::to_owned)
    };
    let first = |wanted: &[(&str, &'static str)]| {
        wanted.iter().find_map(|&(size, format)| url(size, format).map(|url| (url, format)))
    };
    let film = film(sizes)?;
    let number = |name: &str| {
        film[name].as_u64().and_then(|value| u32::try_from(value).ok()).filter(|value| *value > 0).unwrap_or(200)
    };
    Some(Found {
        id,
        still: first(&[("sm", "jpg"), ("md", "jpg"), ("xs", "jpg"), ("sm", "webp"), ("md", "webp")]),
        animated: first(&[("sm", "webp"), ("xs", "webp"), ("sm", "mp4"), ("md", "mp4")]),
        mp4: film["url"].as_str()?.to_owned(),
        width: number("width"),
        height: number("height"),
    })
}

/// The small film. The next size is better if it is the smaller file, and stands in if the small one is missing.
fn film(sizes: &Value) -> Option<&Value> {
    let usable = |size: &str| {
        let film = &sizes[size]["mp4"];
        film["url"].as_str().is_some_and(|url| url.starts_with("https://")).then_some(film)
    };
    let bytes = |film: &Value| film["size"].as_u64().unwrap_or(0);
    let fits = |film: &&Value| (1..=MOST_BYTES).contains(&bytes(film));
    match (usable("sm"), usable("md")) {
        (Some(small), Some(next)) if fits(&next) && bytes(small) > bytes(next) => Some(next),
        (Some(small), _) => Some(small),
        (None, next) => [next, usable("hd"), usable("xs")].into_iter().flatten().find(fits),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn file(name: &str, size: u64) -> Value {
        json!({ "url": format!("https://static.klipy.com/{name}"), "width": 220, "height": 124, "size": size })
    }

    fn answer(items: Value) -> String {
        json!({ "result": true, "data": { "data": items, "current_page": 1, "per_page": 24, "has_next": true } }).to_string()
    }

    #[test]
    fn asks_for_what_is_popular_or_for_words() {
        let popular = address(" abc ", "  ", 0, None);
        assert!(popular.starts_with("https://api.klipy.com/api/v1/abc/gifs/trending?page=1&per_page=24&"), "{popular}");
        assert!(!popular.contains("&q=") && !popular.contains("locale"));
        let search = address("a/b?c", "guten Morgen & mehr", 48, Some("de_DE"));
        assert!(search.starts_with("https://api.klipy.com/api/v1/a%2Fb%3Fc/gifs/search?page=3&"), "{search}");
        assert!(search.ends_with("&locale=de_DE&q=guten+Morgen+%26+mehr"), "{search}");
    }

    #[test]
    fn knows_the_language_of_the_system() {
        assert_eq!(locale("de_DE.UTF-8").as_deref(), Some("de_DE"));
        assert_eq!(locale("sr_rs@latin").as_deref(), Some("sr_RS"));
        for unknown in ["C", "C.UTF-8", "POSIX", "", "de", "es_419"] {
            assert_eq!(locale(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn reads_a_page_without_its_advertisements() {
        let small = json!({ "mp4": file("small.mp4", 90_000), "webp": file("small.webp", 80_000), "jpg": file("small.jpg", 9_000) });
        let body = answer(json!([
            { "slug": "hello-cat", "type": "gif", "file": { "sm": small } },
            { "type": "ad", "content": "<html>", "width": 320 },
            { "id": 77, "type": "gif", "file": { "sm": { "mp4": file("other.mp4", 1), "webp": file("other.webp", 1) } } },
            { "slug": "no-film", "type": "gif", "file": { "sm": { "jpg": file("lonely.jpg", 1) } } },
        ]));
        let (gifs, more) = read(200, &body).unwrap();
        assert!(more);
        assert_eq!(gifs.iter().map(|gif| gif.id.as_str()).collect::<Vec<_>>(), ["hello-cat", "77"]);
        assert_eq!(gifs[0].still, Some(("https://static.klipy.com/small.jpg".into(), "jpg")));
        assert_eq!(gifs[0].animated, Some(("https://static.klipy.com/small.webp".into(), "webp")));
        assert_eq!((gifs[0].width, gifs[0].height), (220, 124));
        assert_eq!(gifs[1].still, Some(("https://static.klipy.com/other.webp".into(), "webp")));
    }

    #[test]
    fn takes_the_smaller_film() {
        let pick = |sizes: Value| film(&sizes).map(|film| film["url"].as_str().unwrap().rsplit('/').next().unwrap().to_owned());
        assert_eq!(pick(json!({ "sm": { "mp4": file("sm", 90) }, "md": { "mp4": file("md", 200) } })).as_deref(), Some("sm"));
        assert_eq!(pick(json!({ "sm": { "mp4": file("sm", 300) }, "md": { "mp4": file("md", 200) } })).as_deref(), Some("md"));
        assert_eq!(pick(json!({ "md": { "mp4": file("md", 5_000_000) }, "xs": { "mp4": file("xs", 200) } })).as_deref(), Some("xs"));
        assert_eq!(pick(json!({ "sm": { "mp4": { "url": "http://example.org/a.mp4" } } })), None);
    }

    #[test]
    fn tells_a_wrong_key_from_other_trouble() {
        let refused = r#"{"result":false,"errors":{"message":["The provided API key is invalid."]}}"#;
        assert_eq!(read(404, refused), Err(Trouble::Key));
        assert_eq!(read(403, ""), Err(Trouble::Key));
        let much = r#"{"result":false,"errors":{"message":["Too many requests for this API key."]}}"#;
        assert_eq!(read(429, much), Err(Trouble::Other(Some("Too many requests for this API key.".into()))));
        assert_eq!(read(200, "<html>"), Err(Trouble::Other(None)));
        assert_eq!(read(200, r#"{"result":true,"data":{}}"#), Err(Trouble::Other(None)));
    }
}
