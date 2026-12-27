use super::*;

#[test]
fn texts_are_kept_once_and_in_order() {
    let mut presets = Presets::default();
    for text in ["none", "MRS2211", " none ", "", "  "] {
        presets.add(PresetField::Treatment, text);
    }
    assert_eq!(presets.of(PresetField::Treatment), ["MRS2211", "none"]);
    assert!(presets.of(PresetField::Sex).is_empty(), "fields are apart");
    assert!(!presets.can_add(PresetField::Treatment, "none "));
    assert!(presets.can_add(PresetField::Treatment, "None"));
}

#[test]
fn removed_texts_leave_nothing_behind() {
    let mut presets = Presets::default();
    presets.add(PresetField::Sex, "f");
    presets.remove(PresetField::Sex, "m");
    presets.remove(PresetField::Group, "f");
    assert_eq!(presets.of(PresetField::Sex), ["f"]);
    presets.remove(PresetField::Sex, "f");
    assert!(presets.is_empty());
}
