use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::*;

#[test]
fn locale_from_system_tag() {
    assert_eq!(Locale::from_tag("de-DE"), Locale::German);
    assert_eq!(Locale::from_tag("de_AT.UTF-8"), Locale::German);
    assert_eq!(Locale::from_tag("DE"), Locale::German);
    assert_eq!(Locale::from_tag("en-US"), Locale::English);
    assert_eq!(Locale::from_tag("fr-FR"), Locale::English);
    assert_eq!(Locale::from_tag(""), Locale::English);
}

#[test]
fn language_setting() {
    assert_eq!(Language::Fixed(Locale::German).resolve(), Locale::German);
    assert_eq!(Language::System.resolve(), Locale::system());
    assert_eq!(Locale::German.native_name(), "Deutsch");
    assert_eq!(Locale::English.native_name(), "English");
}

#[test]
fn texts_in_both_languages() {
    // Default in tests: German. Setting it again covers the switch without
    // disturbing other tests.
    set(Locale::German);
    assert_eq!(current(), Locale::German);
    assert_eq!(tr!("input.leave_out"), "Auslassen");
    assert_eq!(rust_i18n::t!("input.leave_out", locale = "en"), "Leave out");
    assert_eq!(
        tr!("results.summary", rois = 3, excluded = 1, corrected = 2),
        "Ausgewertete ROIs: 3, ausgelassen: 1, von Hand korrigierte Peaks: 2",
        "placeholder"
    );
}

/// Keys from `locales/app.yml` with their languages and texts.
fn locale_file() -> Vec<(String, Vec<(String, String)>)> {
    let text = include_str!("../../locales/app.yml");
    let mut keys: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for line in text.lines() {
        if line.starts_with('#') || line.starts_with("_version") || line.trim().is_empty() {
            continue;
        }
        if let Some(key) = line.strip_suffix(':').filter(|_| !line.starts_with(' ')) {
            keys.push((key.to_owned(), Vec::new()));
        } else if let Some((language, value)) = line.trim().split_once(": ") {
            let (_, texts) = keys.last_mut().unwrap();
            texts.push((language.to_owned(), value.to_owned()));
        }
    }
    keys
}

fn placeholders(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = text
        .match_indices("%{")
        .map(|(i, _)| &text[i..i + text[i..].find('}').unwrap()])
        .collect();
    found.sort_unstable();
    found
}

#[test]
fn every_key_has_all_languages_and_same_placeholders() {
    let keys = locale_file();
    assert!(!keys.is_empty());
    for (key, texts) in &keys {
        let codes: Vec<&str> = texts.iter().map(|(code, _)| code.as_str()).collect();
        assert_eq!(codes, Locale::ALL.map(Locale::code), "{key}");
        assert_eq!(
            placeholders(&texts[0].1),
            placeholders(&texts[1].1),
            "{key}"
        );
    }
}

fn source_files(directory: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        // Tests also contain texts that only look like a use.
        .filter(|path| !path.ends_with("tests"))
        .flat_map(|path| {
            if path.is_dir() {
                source_files(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

/// Keys used as `tr!("key")`, also with a line break after the bracket.
fn used_keys() -> HashSet<String> {
    let mut used = HashSet::new();
    for path in source_files(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))) {
        let text = std::fs::read_to_string(&path).unwrap();
        for (i, _) in text.match_indices("tr!(") {
            // Only the macro `tr!`, not e.g. `include_str!`.
            if text[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                continue;
            }
            if let Some(rest) = text[i + 4..].trim_start().strip_prefix('"') {
                used.insert(rest[..rest.find('"').unwrap()].to_owned());
            }
        }
    }
    used
}

#[test]
fn used_and_defined_keys_match() {
    let defined: HashSet<String> = locale_file().into_iter().map(|(key, _)| key).collect();
    let used = used_keys();
    let missing: Vec<_> = used.difference(&defined).collect();
    let unused: Vec<_> = defined.difference(&used).collect();
    assert!(missing.is_empty(), "missing: {missing:?}");
    assert!(unused.is_empty(), "unused: {unused:?}");
}
