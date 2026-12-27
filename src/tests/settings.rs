use super::*;
use crate::i18n::Locale;

#[test]
fn stored_format() {
    let settings = Settings {
        language: Language::Fixed(Locale::English),
        ..Settings::default()
    };
    let text = r#"{"version":1,"language":{"Fixed":"en"},"response_limit":6.0}"#;
    assert_eq!(serde_json::to_string(&settings).unwrap(), text);
    assert_eq!(serde_json::from_str::<Settings>(text).unwrap(), settings);
}

#[test]
fn settings_without_a_limit_get_the_default() {
    let text = r#"{"version":1,"language":"System"}"#;
    let settings = serde_json::from_str::<Settings>(text).unwrap();
    assert_eq!(settings, Settings::default());
}

#[test]
fn follows_the_system_by_default() {
    assert_eq!(Settings::default().language, Language::System);
}
