use super::*;
use crate::i18n::Locale;

#[test]
fn stored_format() {
    let settings = Settings {
        language: Language::Fixed(Locale::English),
        ..Settings::default()
    };
    let text = r#"{"version":1,"language":{"Fixed":"en"}}"#;
    assert_eq!(serde_json::to_string(&settings).unwrap(), text);
    assert_eq!(serde_json::from_str::<Settings>(text).unwrap(), settings);
}

#[test]
fn follows_the_system_by_default() {
    assert_eq!(Settings::default().language, Language::System);
}
