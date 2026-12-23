//! Backup file and reminder rule. Owned by task #28.
//!
//! The backup is one JSON file ([ADR 0004](../../../docs/adr/0004-json-backup-and-sets-csv-export.md)).
//! It holds every store, soft-deleted records included, so a restore gives back the exact state.
//! This module knows no concrete record type: it works on [`StoreData`] from the kernel.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::migration::{FORMAT_VERSION, MigrationError, StoreData, convert_to_current};
use crate::record::{Timestamp, stores};

/// Value of the `format` field in every backup file.
pub const BACKUP_FORMAT: &str = "pumpen-backup";

/// The backup file as written and read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackupFile {
    pub format: String,
    pub format_version: u32,
    pub app_version: String,
    /// RFC 3339 UTC with milliseconds.
    pub exported_at: String,
    pub stores: StoreData,
}

/// Counts shown to the user before a restore. Live records only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupSummary {
    pub exported_at: String,
    pub workouts: usize,
    pub sets: usize,
    pub people: usize,
}

/// A backup file read and converted to the current format version.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedBackup {
    /// The file with its stores converted to the current version.
    pub file: BackupFile,
    pub summary: BackupSummary,
}

/// Why a backup file cannot be restored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupError {
    /// The text is not JSON.
    NotJson,
    /// JSON, but not a pumpen backup (wrong or missing `format`, or a malformed header or stores).
    WrongFormat,
    /// Written by a newer app: `file` is its format version, `supported` the current one.
    Newer { file: u32, supported: u32 },
    /// The stores could not be converted to the current version.
    Migration(MigrationError),
}

impl fmt::Display for BackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackupError::NotJson => write!(f, "the file is not JSON"),
            BackupError::WrongFormat => write!(f, "the file is not a pumpen backup"),
            BackupError::Newer { file, supported } => write!(
                f,
                "the backup has format version {file}, newer than {supported}: update the app"
            ),
            BackupError::Migration(e) => write!(f, "the backup cannot be converted: {e}"),
        }
    }
}

impl std::error::Error for BackupError {}

/// Builds the file for the current format version. `stores` must contain every record,
/// soft-deleted ones included.
pub fn build_backup(app_version: &str, now: Timestamp, stores: StoreData) -> BackupFile {
    BackupFile {
        format: BACKUP_FORMAT.to_owned(),
        format_version: FORMAT_VERSION,
        app_version: app_version.to_owned(),
        exported_at: now.to_rfc3339(),
        stores,
    }
}

/// Pretty-printed JSON text of the file.
pub fn backup_to_json(file: &BackupFile) -> String {
    // A BackupFile holds only strings, integers and JSON values, so serialization cannot fail.
    serde_json::to_string_pretty(file).unwrap_or_default()
}

/// File name for a backup taken at `now`, from its UTC date.
pub fn backup_file_name(now: Timestamp) -> String {
    let (y, m, d) = now.to_utc_ymd();
    format!("pumpen-backup-{y:04}-{m:02}-{d:02}.json")
}

/// Reads a backup file and converts it to the current format version.
pub fn parse_backup(json: &str) -> Result<ParsedBackup, BackupError> {
    parse_with_version(json, FORMAT_VERSION, convert_to_current)
}

/// [`parse_backup`] with the current version and the conversion passed in, so tests can use a
/// test-only chain. The kernel's own chain is private to `migration`, so it is not reachable here.
fn parse_with_version<F>(json: &str, current: u32, convert: F) -> Result<ParsedBackup, BackupError>
where
    F: FnOnce(u32, &mut StoreData) -> Result<(), MigrationError>,
{
    let value: Value = serde_json::from_str(json).map_err(|_| BackupError::NotJson)?;
    if value.get("format").and_then(Value::as_str) != Some(BACKUP_FORMAT) {
        return Err(BackupError::WrongFormat);
    }
    let version = value
        .get("format_version")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or(BackupError::WrongFormat)?;
    // Checked before the full decode, so a newer file is reported as newer even if its layout changed.
    if version > current {
        return Err(BackupError::Newer {
            file: version,
            supported: current,
        });
    }
    let mut file: BackupFile =
        serde_json::from_value(value).map_err(|_| BackupError::WrongFormat)?;
    convert(file.format_version, &mut file.stores).map_err(BackupError::Migration)?;
    file.format_version = current;

    let summary = BackupSummary {
        exported_at: file.exported_at.clone(),
        workouts: count_live(&file.stores, stores::WORKOUTS),
        sets: count_live(&file.stores, stores::SETS),
        people: count_live(&file.stores, stores::PEOPLE),
    };
    Ok(ParsedBackup { file, summary })
}

/// Number of records in `store` whose `deleted_at` is absent or null.
fn count_live(data: &StoreData, store: &str) -> usize {
    data.get(store).map_or(0, |records| {
        records
            .iter()
            .filter(|r| r.get("deleted_at").is_none_or(Value::is_null))
            .count()
    })
}

/// How long after the last JSON export the backup reminder shows; `Off` never shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupReminder {
    Off,
    Days3,
    #[default]
    Days7,
    Days14,
    Days30,
}

impl BackupReminder {
    /// The interval in days, `None` when off.
    pub fn days(self) -> Option<i64> {
        match self {
            BackupReminder::Off => None,
            BackupReminder::Days3 => Some(3),
            BackupReminder::Days7 => Some(7),
            BackupReminder::Days14 => Some(14),
            BackupReminder::Days30 => Some(30),
        }
    }
}

/// Ended workouts before the first reminder is due.
const FIRST_REMINDER_WORKOUTS: usize = 3;

/// Whether to show the export reminder. Needs a reminder that is not off. Without any export it
/// is due from the third ended workout on; after one, when the last JSON export is older than the
/// chosen interval and there is an ended workout.
pub fn needs_reminder(
    ended_workouts: usize,
    last_json_export: Option<Timestamp>,
    now: Timestamp,
    reminder: BackupReminder,
) -> bool {
    let Some(days) = reminder.days() else {
        return false;
    };
    match last_json_export {
        None => ended_workouts >= FIRST_REMINDER_WORKOUTS,
        Some(last) => ended_workouts > 0 && now.0.saturating_sub(last.0) > days * 86_400_000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::Step;
    use serde_json::json;

    /// 2026-12-12 00:00 UTC.
    const DAY_2026_12_12: Timestamp = Timestamp(1_797_033_600_000);

    #[test]
    fn an_export_with_planned_weight_and_time_imports_again_at_version_3() {
        let mut data = StoreData::new();
        data.insert(
            stores::PLANS.into(),
            vec![json!({"id": "p", "updated_at": 1, "name": "A", "steps": [
                {"exercise": "e", "target_sets": 3, "target_reps": 12, "target_weight": 30000},
                {"exercise": "b", "target_sets": 1, "target_reps": 1, "target_seconds": 600},
                {"exercise": "old", "target_sets": 3, "target_reps": 10}
            ]})],
        );
        let json = backup_to_json(&build_backup("0.1.0", DAY_2026_12_12, data.clone()));
        assert!(json.contains("\"format_version\": 3") || json.contains("\"format_version\":3"));
        let parsed = parse_backup(&json).unwrap();
        let plan: crate::plan::Plan =
            serde_json::from_value(parsed.file.stores[stores::PLANS][0].clone()).unwrap();
        assert_eq!(plan.steps[0].target_weight.map(|g| g.get()), Some(30_000));
        assert_eq!(plan.steps[1].target_seconds, Some(600));
        assert_eq!(plan.steps[2].target_weight, None);
    }

    fn sample_stores() -> StoreData {
        let mut data = StoreData::new();
        data.insert(
            stores::WORKOUTS.into(),
            vec![
                json!({"id": "w1", "updated_at": 1, "deleted_at": null, "date": "2026-12-01"}),
                json!({"id": "w2", "updated_at": 2, "deleted_at": null, "date": "2026-12-02"}),
                json!({"id": "w3", "updated_at": 3, "deleted_at": null, "date": "2026-12-03"}),
                json!({"id": "w4", "updated_at": 9, "deleted_at": 9, "date": "2026-12-04"}),
            ],
        );
        data.insert(
            stores::SETS.into(),
            vec![json!({"id": "s1", "updated_at": 4, "deleted_at": null, "reps": 10})],
        );
        data.insert(
            stores::PEOPLE.into(),
            vec![json!({"id": "p1", "updated_at": 5, "name": "Ana", "weight_grams": 61250})],
        );
        data
    }

    fn fixture_v1() -> String {
        json!({
            "format": BACKUP_FORMAT,
            "format_version": 1,
            "app_version": "0.1.0",
            "exported_at": "2026-12-01T10:00:00.000Z",
            "stores": {
                "workouts": [
                    {"id": "w1", "updated_at": 1, "deleted_at": null},
                    {"id": "w2", "updated_at": 2, "deleted_at": 3}
                ]
            }
        })
        .to_string()
    }

    #[test]
    fn backup_keeps_soft_deleted_records_and_round_trips() {
        let input = sample_stores();
        let text = backup_to_json(&build_backup("0.1.0", DAY_2026_12_12, input.clone()));
        let parsed = parse_backup(&text).expect("own backup parses");

        assert_eq!(parsed.file.stores, input);
        let deleted = &parsed.file.stores[stores::WORKOUTS][3];
        assert_eq!(deleted["id"], json!("w4"));
        assert_eq!(deleted["deleted_at"], json!(9));
        assert_eq!(parsed.file.format, BACKUP_FORMAT);
        assert_eq!(parsed.file.format_version, FORMAT_VERSION);
        assert_eq!(parsed.file.app_version, "0.1.0");
        assert_eq!(parsed.file.exported_at, DAY_2026_12_12.to_rfc3339());
    }

    #[test]
    fn older_version_is_converted_by_the_chain() {
        // Test-only chain: version 1 to 2 adds a field to every workout.
        let step: Step = |data: &mut StoreData| {
            for record in data.entry(stores::WORKOUTS.into()).or_default() {
                record["note"] = json!("converted");
            }
        };
        let chain = |from: u32, data: &mut StoreData| {
            if from == 1 {
                step(data);
            }
            Ok(())
        };

        let parsed = parse_with_version(&fixture_v1(), 2, chain).expect("v1 converts");
        assert_eq!(parsed.file.format_version, 2);
        assert_eq!(
            parsed.file.stores[stores::WORKOUTS][0]["note"],
            json!("converted")
        );
        assert_eq!(parsed.summary.workouts, 1);
    }

    #[test]
    fn version_1_fixture_parses_with_the_kernel_chain() {
        let parsed = parse_backup(&fixture_v1()).expect("v1 fixture parses");
        assert_eq!(parsed.file.format_version, FORMAT_VERSION);
        assert_eq!(parsed.summary.exported_at, "2026-12-01T10:00:00.000Z");
    }

    fn fixture_v2() -> String {
        json!({
            "format": BACKUP_FORMAT,
            "format_version": 2,
            "app_version": "0.1.0",
            "exported_at": "2026-12-15T10:00:00.000Z",
            "stores": {
                "plans": [
                    {"id": "p1", "updated_at": 1, "name": "Push day", "steps": [],
                     "workout_type": "push"}
                ],
                "workout_types": [
                    {"id": "t1", "updated_at": 1, "name": "Arms"}
                ]
            }
        })
        .to_string()
    }

    fn fixture_v3() -> String {
        json!({
            "format": BACKUP_FORMAT,
            "format_version": 3,
            "app_version": "0.1.0",
            "exported_at": "2026-12-16T10:00:00.000Z",
            "stores": {
                "exercises": [
                    {"id": "e1", "updated_at": 1, "name": "Bench press", "kind": "barbell",
                     "measure": "weight", "muscles": ["chest", "m1"],
                     "workout_types": ["push"]}
                ],
                "muscle_groups": [
                    {"id": "m1", "updated_at": 1, "name": "Neck"}
                ]
            }
        })
        .to_string()
    }

    #[test]
    fn version_3_fixture_keeps_the_muscle_groups() {
        let parsed = parse_backup(&fixture_v3()).expect("v3 fixture parses");
        assert_eq!(parsed.file.format_version, FORMAT_VERSION);
        assert_eq!(parsed.file.stores[stores::MUSCLE_GROUPS].len(), 1);
        assert_eq!(
            parsed.file.stores[stores::EXERCISES][0]["muscles"][0],
            "chest"
        );
    }

    #[test]
    fn version_2_fixture_keeps_the_workout_types() {
        let parsed = parse_backup(&fixture_v2()).expect("v2 fixture parses");
        assert_eq!(parsed.file.format_version, FORMAT_VERSION);
        assert_eq!(parsed.file.stores[stores::WORKOUT_TYPES].len(), 1);
        assert_eq!(parsed.file.stores[stores::PLANS][0]["workout_type"], "push");
    }

    #[test]
    fn newer_version_is_refused() {
        let newer = fixture_v1().replace("\"format_version\":1", "\"format_version\":4");
        assert_eq!(
            parse_with_version(&newer, 3, |_, _| Ok(())).map(|_| ()),
            Err(BackupError::Newer {
                file: 4,
                supported: 3
            })
        );
        let newer_real = fixture_v1().replace(
            "\"format_version\":1",
            &format!("\"format_version\":{}", FORMAT_VERSION + 1),
        );
        assert_eq!(
            parse_backup(&newer_real).map(|_| ()),
            Err(BackupError::Newer {
                file: FORMAT_VERSION + 1,
                supported: FORMAT_VERSION
            })
        );
    }

    #[test]
    fn version_zero_is_a_migration_error() {
        let zero = fixture_v1().replace("\"format_version\":1", "\"format_version\":0");
        assert_eq!(
            parse_backup(&zero).map(|_| ()),
            Err(BackupError::Migration(MigrationError::Unsupported(0)))
        );
    }

    #[test]
    fn not_json_and_wrong_format_are_told_apart() {
        assert_eq!(
            parse_backup("this is not json").map(|_| ()),
            Err(BackupError::NotJson)
        );
        let other = fixture_v1().replace(BACKUP_FORMAT, "pumpen-sets");
        assert_eq!(
            parse_backup(&other).map(|_| ()),
            Err(BackupError::WrongFormat)
        );
        assert_eq!(
            parse_backup(r#"{"stores": {}}"#).map(|_| ()),
            Err(BackupError::WrongFormat)
        );
    }

    #[test]
    fn summary_counts_live_records_only() {
        let text = backup_to_json(&build_backup("0.1.0", DAY_2026_12_12, sample_stores()));
        let parsed = parse_backup(&text).unwrap();
        assert_eq!(parsed.summary.workouts, 3);
        assert_eq!(parsed.summary.sets, 1);
        assert_eq!(parsed.summary.people, 1);
        assert_eq!(parsed.summary.exported_at, DAY_2026_12_12.to_rfc3339());
    }

    #[test]
    fn reminder_is_due_after_seven_days_only() {
        let day = 86_400_000;
        let last = Timestamp(DAY_2026_12_12.0 - 7 * day);
        let last_plus_1ms = Timestamp(DAY_2026_12_12.0 - 7 * day - 1);

        assert!(!needs_reminder(
            3,
            Some(last),
            DAY_2026_12_12,
            BackupReminder::Days7
        ));
        assert!(needs_reminder(
            3,
            Some(last_plus_1ms),
            DAY_2026_12_12,
            BackupReminder::Days7
        ));
        assert!(needs_reminder(
            3,
            None,
            DAY_2026_12_12,
            BackupReminder::Days7
        ));
    }

    #[test]
    fn the_first_reminder_waits_for_the_third_workout() {
        let due = |n| needs_reminder(n, None, DAY_2026_12_12, BackupReminder::Days7);
        assert!(!due(2));
        assert!(due(3));
    }

    #[test]
    fn reminder_never_shows_without_data() {
        let day = 86_400_000;
        let old = Timestamp(DAY_2026_12_12.0 - 30 * day);
        assert!(!needs_reminder(
            0,
            None,
            DAY_2026_12_12,
            BackupReminder::Days7
        ));
        assert!(!needs_reminder(
            0,
            Some(old),
            DAY_2026_12_12,
            BackupReminder::Days7
        ));
        assert!(!needs_reminder(
            0,
            Some(DAY_2026_12_12),
            DAY_2026_12_12,
            BackupReminder::Days7
        ));
    }

    #[test]
    fn reminder_is_not_due_for_a_recent_export() {
        let recent = Timestamp(DAY_2026_12_12.0 - 86_400_000);
        assert!(!needs_reminder(
            3,
            Some(recent),
            DAY_2026_12_12,
            BackupReminder::Days7
        ));
    }

    #[test]
    fn reminder_follows_the_chosen_interval_and_off_never_shows() {
        let day = 86_400_000;
        let at = |d: i64| Timestamp(DAY_2026_12_12.0 - d * day - 1);
        let due = |d, r| needs_reminder(3, Some(at(d)), DAY_2026_12_12, r);
        assert!(due(3, BackupReminder::Days3));
        assert!(!due(2, BackupReminder::Days3));
        assert!(due(14, BackupReminder::Days14));
        assert!(!due(13, BackupReminder::Days14));
        assert!(!due(29, BackupReminder::Days30));
        assert!(due(30, BackupReminder::Days30));
        assert!(!needs_reminder(
            3,
            None,
            DAY_2026_12_12,
            BackupReminder::Off
        ));
        assert!(!due(400, BackupReminder::Off));
        assert_eq!(BackupReminder::default(), BackupReminder::Days7);
    }

    #[test]
    fn backup_file_name_uses_utc_date() {
        assert_eq!(
            backup_file_name(DAY_2026_12_12),
            "pumpen-backup-2026-12-12.json"
        );
    }
}
