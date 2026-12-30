use super::*;
use crate::i18n::Locale;

#[test]
fn stored_format() {
    let settings = Settings {
        language: Language::Fixed(Locale::English),
        appearance: Appearance::Dark,
        ..Settings::default()
    };
    let text = concat!(
        r#"{"version":2,"language":{"Fixed":"en"},"response_limit":5.0,"noise_factor":5.5,"#,
        r#""figure":{"axes":true,"scale_bar":false,"#,
        r#""scale":{"minutes":5.0,"percent":20.0}},"appearance":"Dark"}"#
    );
    assert_eq!(serde_json::to_string(&settings).unwrap(), text);
    assert_eq!(serde_json::from_str::<Settings>(text).unwrap(), settings);
}

#[test]
fn settings_without_a_limit_get_the_default() {
    let text = r#"{"version":1,"language":"System"}"#;
    let settings = serde_json::from_str::<Settings>(text).unwrap();
    assert_eq!(settings.migrated(), Settings::default());
}

#[test]
fn only_the_former_default_limit_is_replaced() {
    let limit = |version: u32, stored: f64| {
        let text =
            format!(r#"{{"version":{version},"language":"System","response_limit":{stored:?}}}"#);
        let settings: Settings = serde_json::from_str(&text).unwrap();
        settings.migrated().response_limit
    };
    assert_eq!(limit(1, 6.0), 5.0);
    assert_eq!(limit(1, 8.0), 8.0, "chosen by the user");
    assert_eq!(limit(2, 6.0), 6.0, "chosen again after the change");
}

#[test]
fn scale_bar_can_be_switched_off() {
    let mut figure = FigureSettings::default();
    assert_eq!(figure.style().scale_bar, None);
    figure.scale_bar = true;
    assert_eq!(figure.style().scale_bar, Some(figure.scale));
}

#[test]
fn follows_the_system_by_default() {
    assert_eq!(Settings::default().language, Language::System);
    assert_eq!(Settings::default().appearance, Appearance::System);
}

#[test]
fn own_texts_are_stored() {
    use crate::presets::PresetField;
    let mut settings = Settings::default();
    let stored = serde_json::to_string(&settings).unwrap();
    assert!(!stored.contains("presets"), "nothing to store");
    settings.presets.add(PresetField::Sex, "f");
    let stored = serde_json::to_string(&settings).unwrap();
    let read: Settings = serde_json::from_str(&stored).unwrap();
    assert_eq!(read, settings);
}
