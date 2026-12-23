//! Records saved before ADR 0014 still carry fields that are gone. They load, the rest of each
//! record is kept, and the fields are not written again.

use pumpen_core::backup::parse_backup;
use pumpen_core::logging::{AppSettings, ColorMode};
use pumpen_core::person::Person;

const SETTINGS: &str = r#"{"id":"s","updated_at":5,"nav_style":"floating_held",
    "color_mode":"dark","single_gym":"g","weekly_goal":4}"#;
const PERSON: &str = r##"{"id":"p","updated_at":7,"name":"Anna","aliases":["Annie"],
    "color":"#3cb44b","photo":"data:x","hold_time":3500}"##;

#[test]
fn old_settings_and_people_load_and_keep_the_rest() {
    let settings: AppSettings = serde_json::from_str(SETTINGS).unwrap();
    assert_eq!(settings.color_mode, ColorMode::Dark);
    assert_eq!(settings.weekly_goal, 4);
    assert!(settings.single_gym.is_some());
    let person: Person = serde_json::from_str(PERSON).unwrap();
    assert_eq!(
        (person.name.as_str(), person.color.as_str()),
        ("Anna", "#3cb44b")
    );
    assert_eq!(person.aliases, ["Annie"]);
    assert_eq!(person.photo.as_deref(), Some("data:x"));
    let written = serde_json::to_string(&(settings, person)).unwrap();
    assert!(!written.contains("nav_style") && !written.contains("hold_time"));
}

#[test]
fn a_backup_from_before_is_read() {
    let json = format!(
        r#"{{"format":"pumpen-backup","format_version":3,"app_version":"0.1.0",
        "exported_at":"2026-12-01T10:00:00.000Z",
        "stores":{{"app_settings":[{SETTINGS}],"people":[{PERSON}]}}}}"#
    );
    let parsed = parse_backup(&json).unwrap();
    assert_eq!(parsed.summary.people, 1);
    for record in &parsed.file.stores["people"] {
        serde_json::from_value::<Person>(record.clone()).unwrap();
    }
    for record in &parsed.file.stores["app_settings"] {
        serde_json::from_value::<AppSettings>(record.clone()).unwrap();
    }
}
