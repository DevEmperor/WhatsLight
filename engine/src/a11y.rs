//! Filling translated texts.

/// Fills each `{name}` of a translated template with the value given for `name`, in one pass. A value that itself
/// contains `{name}` is not filled again, and braces that name no value stay as written.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let named = after.find('}').and_then(|close| {
            let name = &after[..close];
            values.iter().find(|(key, _)| *key == name).map(|(_, value)| (close, *value))
        });
        match named {
            Some((close, value)) => {
                out.push_str(value);
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn values_are_filled_once_and_in_any_order() {
        assert_eq!(fill("{b} after {a}", &[("a", "{b}"), ("b", "x")]), "x after {b}");
        assert_eq!(fill("keep {this} and {", &[("a", "1")]), "keep {this} and {");
    }
}
