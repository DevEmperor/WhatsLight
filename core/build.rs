//! Puts the translations of ../i18n into the program: every text once, and for each language what becomes of it, in the
//! same order. Fields end with \x1f, a line of its own inside of a text is \x1e.

use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

#[derive(Default)]
struct Entry {
    context: String,
    text: String,
    many: String,
    said: Vec<String>,
}

/// What stands between the quotes of a line.
fn quoted(line: &str) -> String {
    let inside = line.trim().strip_prefix('"').and_then(|rest| rest.strip_suffix('"')).unwrap_or_default();
    let mut text = String::new();
    let mut letters = inside.chars();
    while let Some(letter) = letters.next() {
        text.push(match letter {
            '\\' => match letters.next() {
                Some('n') => '\x1e',
                Some('t') => '\t',
                Some(other) => other,
                None => '\\',
            },
            other => other,
        });
    }
    text
}

/// The entries of a file for translators. Unsure ones have nothing said.
fn entries(file: &str) -> Vec<Entry> {
    let mut all = Vec::new();
    for block in file.split("\n\n") {
        let mut entry = Entry::default();
        let mut unsure = false;
        let mut field = 0;
        for line in block.lines() {
            if line.starts_with("#,") {
                unsure |= line.contains("fuzzy");
                continue;
            }
            if line.starts_with('#') {
                continue;
            }
            let (name, rest) = if line.starts_with('"') { ("", line) } else { line.split_once(' ').unwrap_or((line, "")) };
            field = match name {
                "" => field,
                "msgctxt" => 1,
                "msgid" => 2,
                "msgid_plural" => 3,
                _ => {
                    entry.said.push(String::new());
                    4
                }
            };
            let text = quoted(rest);
            match field {
                1 => entry.context.push_str(&text),
                2 => entry.text.push_str(&text),
                3 => entry.many.push_str(&text),
                4 => entry.said.last_mut().unwrap().push_str(&text),
                _ => {}
            }
        }
        if unsure {
            entry.said.clear();
        }
        if !entry.said.is_empty() || !entry.text.is_empty() {
            all.push(entry);
        }
    }
    all
}

fn main() {
    let folder = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../i18n");
    let out = env::var("OUT_DIR").unwrap();
    println!("cargo:rerun-if-changed={}", folder.display());

    let texts = entries(&fs::read_to_string(folder.join("whatslight.pot")).unwrap());
    let texts: Vec<Entry> = texts.into_iter().filter(|entry| !entry.text.is_empty()).collect();
    let mut list = String::new();
    for entry in &texts {
        writeln!(list, "{}\x1f{}\x1f{}", entry.context, entry.text, entry.many).unwrap();
    }
    fs::write(format!("{out}/texts"), list).unwrap();

    let mut files: Vec<_> = fs::read_dir(&folder).unwrap().filter_map(|file| Some(file.ok()?.path())).collect();
    files.retain(|file| file.extension().is_some_and(|kind| kind == "po"));
    files.sort();
    let mut languages = String::from("pub(crate) static LANGUAGES: &[(&str, &str, &str)] = &[\n");
    for file in files {
        println!("cargo:rerun-if-changed={}", file.display());
        let code = file.file_stem().unwrap().to_str().unwrap().to_owned();
        let entries = entries(&fs::read_to_string(&file).unwrap());
        let header = entries.iter().find(|entry| entry.text.is_empty()).map(|entry| entry.said.concat()).unwrap_or_default();
        let name = header.split('\x1e').find_map(|line| line.strip_prefix("X-Language-Name: ")).unwrap_or(&code).to_owned();
        let said: HashMap<_, _> = entries.iter().map(|entry| ((&entry.context, &entry.text, &entry.many), &entry.said)).collect();
        let mut lines = String::new();
        for entry in &texts {
            let said = said.get(&(&entry.context, &entry.text, &entry.many));
            // Half of the forms are of no use
            let whole = said.filter(|said| said.iter().all(|form| !form.is_empty()));
            writeln!(lines, "{}", whole.map(|said| said.join("\x1f")).unwrap_or_default()).unwrap();
        }
        fs::write(format!("{out}/{code}"), lines).unwrap();
        writeln!(languages, "    ({code:?}, {name:?}, include_str!(concat!(env!(\"OUT_DIR\"), \"/{code}\"))),").unwrap();
    }
    fs::write(format!("{out}/languages.rs"), languages + "];\n").unwrap();
}
