//! Takes out of web addresses what does not lead anywhere and only says who shared or clicked them. The rest of an address
//! stays exactly as it was. When in doubt a part stays, since a link that no longer works helps nobody.

/// Marks of advertising and newsletters that mean the same on every page.
const EVERYWHERE: [&str; 25] = [
    "fbclid", "gclid", "gclsrc", "dclid", "gbraid", "wbraid", "msclkid", "twclid", "ttclid", "yclid", "ysclid", "li_fat_id",
    "igshid", "igsh", "epik", "srsltid", "mc_cid", "mc_eid", "_hsenc", "_hsmi", "_gl", "_openstat", "wt_mc", "s_cid",
    "__twitter_impression",
];
const EVERYWHERE_FROM: [&str; 5] = ["utm_", "mtm_", "pk_campaign", "pk_kwd", "hsa_"];

/// Pages with marks of their own: a host without its ending where it has many, and what goes. A "*" ends a beginning.
const PAGES: [(&[&str], &[&str]); 13] = [
    (&["youtube.com", "youtu.be", "youtube-nocookie.com"], &["si", "feature", "pp"]),
    (&["spotify.com"], &["si", "sp_cid", "context", "nd", "dl_branch"]),
    (&["twitter.com", "x.com"], &["s", "t", "ref_src", "ref_url", "cn", "cxt"]),
    (&["tiktok.com"], &["_r", "_t", "_d", "is_from_webapp", "is_copy_url", "sender_device", "sender_web_id", "web_id", "share_*"]),
    (&["facebook.com"], &["mibextid", "rdid", "share_url", "paipv", "eav", "ref", "refsrc", "__cft__*", "__tn__", "__xts__*"]),
    (&["linkedin.com"], &["trk", "trackingId", "lipi", "rcm", "refId", "midToken", "midSig", "trkEmail", "eid", "otpToken"]),
    (&["reddit.com"], &["share_id", "rdt", "ref", "ref_source", "correlation_id"]),
    (
        &["amazon"],
        &[
            "ref", "ref_", "pd_rd_*", "pf_rd_*", "content-id", "qid", "sr", "crid", "sprefix", "dib", "dib_tag", "_encoding",
            "cv_ct_cx", "sbo", "social_share", "skipTwisterOG", "ds",
        ],
    ),
    (&["ebay"], &["_trkparms", "_trksid", "amdata", "mkcid", "mkrid", "mkevt", "ssspo", "sssrc", "ssuid", "widget_ver", "media"]),
    (&["aliexpress"], &["spm", "scm", "pvid", "algo_*", "aff_*", "pdp_npi", "curPageLogUid", "utparam-url", "gps-id"]),
    (
        &["google"],
        &[
            "ved", "ei", "sca_esv", "sca_upv", "sxsrf", "gs_lp", "gs_lcrp", "gs_ssp", "gs_ivs", "sclient", "uact", "aqs", "oq",
            "sourceid", "iflsig", "biw", "bih", "dpr", "g_ep", "g_st", "entry",
        ],
    ),
    (&["nytimes.com"], &["smid", "smtyp", "referringSource"]),
    (&["bbc.com", "bbc.co.uk"], &["at_*", "ns_*", "xtor"]),
];

/// Where such a mark says what the page is about, for example which newsletter somebody leaves.
const LEFT_ALONE: [&str; 3] = ["list-manage.com", "mailchimp.com", "doubleclick.net"];
/// With one of these the address is signed, and every change breaks it.
const SIGNED: [&str; 6] = ["x-amz-signature", "x-goog-signature", "signature", "sig", "hmac", "hash"];

/// The address without them, or None if there is nothing to take out.
pub(crate) fn clean(link: &str) -> Option<String> {
    let start = ["https://", "http://"].into_iter().find(|start| link.get(..start.len()).is_some_and(|own| own.eq_ignore_ascii_case(start)))?;
    let (address, fragment) = link.split_once('#').map_or((link, None), |(address, fragment)| (address, Some(fragment)));
    let (page, query) = address.split_once('?').map_or((address, None), |(page, query)| (page, Some(query)));
    let host = page[start.len()..].split('/').next().unwrap_or_default().to_ascii_lowercase();
    let host = host.rsplit('@').next().unwrap_or_default().split(':').next().unwrap_or_default();
    if LEFT_ALONE.iter().any(|known| on(host, known)) {
        return None;
    }
    let own = PAGES.iter().find(|(hosts, _)| hosts.iter().any(|known| on(host, known))).map(|(_, marks)| *marks).unwrap_or_default();
    let name = |part: &str| part.split('=').next().unwrap_or_default().replace("%5B", "[").replace("%5b", "[");
    let parts: Vec<&str> = query.map(|query| query.split('&').collect()).unwrap_or_default();
    if parts.iter().any(|part| SIGNED.contains(&name(part).to_ascii_lowercase().as_str())) {
        return None;
    }
    let left: Vec<&str> = parts.iter().copied().filter(|part| !is_mark(&name(part), own)).collect();

    // Amazon writes it into the path as well: "/dp/B0…/ref=sr_1_3"
    let page = match page.rfind("/ref=") {
        Some(at) if on(host, "amazon") && !page[at + 1..].contains('/') => &page[..at],
        _ => page,
    };
    let fragment = fragment.filter(|fragment| !fragment.starts_with("utm_") && !fragment.starts_with("xtor="));
    let mut cleaned = page.to_owned();
    if !left.is_empty() && query.is_some() {
        cleaned.push('?');
        cleaned.push_str(&left.join("&"));
    }
    if let Some(fragment) = fragment {
        cleaned.push('#');
        cleaned.push_str(fragment);
    }
    // An empty question mark is no reason to touch an address
    (left.len() < parts.len() || page.len() < address.split('?').next().unwrap_or_default().len() || fragment.is_none() && link.contains('#'))
        .then_some(cleaned)
}

/// Every address in a text that can be cleaned, with what it becomes.
pub(crate) fn found(text: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for word in text.split_whitespace() {
        // "Look:https://…" and "[here](https://…)" have something before the address
        let Some(at) = word.find("https://").or_else(|| word.find("http://")) else { continue };
        let Some(link) = engine::safety::first_link(&word[at..]) else { continue };
        if let Some(cleaned) = clean(&link)
            && found.iter().all(|(known, _)| *known != link)
        {
            found.push((link, cleaned));
        }
    }
    found
}

/// "amazon" stands for amazon.de, amazon.co.uk and so on, with or without something in front.
fn on(host: &str, known: &str) -> bool {
    if known.contains('.') {
        return host == known || host.strip_suffix(known).is_some_and(|rest| rest.ends_with('.'));
    }
    let mut parts: Vec<&str> = host.split('.').collect();
    parts.pop();
    // The ending has two parts in "amazon.co.uk"
    let second = parts.pop();
    second == Some(known) || matches!(second, Some("co" | "com")) && parts.pop() == Some(known)
}

fn is_mark(name: &str, own: &[&str]) -> bool {
    let fits = |mark: &&str| match mark.strip_suffix('*') {
        Some(beginning) => name.starts_with(beginning),
        None => name == *mark,
    };
    let lower = name.to_ascii_lowercase();
    EVERYWHERE.contains(&lower.as_str()) || EVERYWHERE_FROM.iter().any(|start| lower.starts_with(start)) || own.iter().any(fits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_go_and_the_rest_stays_as_it_was() {
        for (link, cleaned) in [
            ("https://example.org/a?utm_source=x&utm_medium=y", "https://example.org/a"),
            ("https://example.org/a?id=7&fbclid=Iw&page=2#top", "https://example.org/a?id=7&page=2#top"),
            ("https://example.org/ä?q=a%20b&UTM_Campaign=1", "https://example.org/ä?q=a%20b"),
            ("https://youtu.be/dQw4?si=abc&t=42", "https://youtu.be/dQw4?t=42"),
            ("https://www.youtube.com/watch?v=dQw4&feature=shared&list=PL1", "https://www.youtube.com/watch?v=dQw4&list=PL1"),
            ("https://open.spotify.com/track/1?si=2", "https://open.spotify.com/track/1"),
            ("https://www.instagram.com/p/C1/?igsh=MzR&img_index=2", "https://www.instagram.com/p/C1/?img_index=2"),
            ("https://x.com/a/status/1?s=20&t=xyz", "https://x.com/a/status/1"),
            ("https://www.amazon.de/dp/B01/ref=sr_1_3?crid=1&qid=2&th=1", "https://www.amazon.de/dp/B01?th=1"),
            ("https://smile.amazon.co.uk/dp/B01?pd_rd_w=1", "https://smile.amazon.co.uk/dp/B01"),
            ("https://www.facebook.com/a?story_fbid=1&__cft__[0]=x&__tn__=y", "https://www.facebook.com/a?story_fbid=1"),
            ("https://www.google.com/search?q=rust&ved=2&sca_esv=3", "https://www.google.com/search?q=rust"),
            ("https://example.org/a#utm_source=x", "https://example.org/a"),
        ] {
            assert_eq!(clean(link).as_deref(), Some(cleaned), "{link}");
            assert_eq!(clean(cleaned), None, "{cleaned}");
        }
    }

    #[test]
    fn what_may_mean_something_is_left_alone() {
        for link in [
            "https://example.org/a?si=1&t=2&ref=3&s=4",
            "https://example.org/a?",
            "https://example.org/a#part",
            "https://xx.com/a?s=20",
            "https://notamazon.example.org/ref=1",
            "https://bucket.s3.amazonaws.com/a?utm_source=x&X-Amz-Signature=1",
            "https://us1.list-manage.com/unsubscribe?u=1&mc_eid=2",
            "https://www.google.com/maps?q=1&hl=de",
            "mailto:somebody@example.org?utm_source=x",
            "tel:+4930",
            "https://",
            "",
        ] {
            assert_eq!(clean(link), None, "{link}");
        }
    }

    #[test]
    fn addresses_are_found_in_a_text() {
        let text = "Look (https://youtu.be/a?si=1), or https://example.org and\nhttps://youtu.be/a?si=1 again: [b](https://x.com/b?s=20)";
        let found = found(text);
        let expected = [("https://youtu.be/a?si=1", "https://youtu.be/a"), ("https://x.com/b?s=20", "https://x.com/b")];
        assert_eq!(found, expected.map(|(link, cleaned)| (link.to_owned(), cleaned.to_owned())));
    }
}
