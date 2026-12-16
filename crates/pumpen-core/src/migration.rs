//! Format-version migration chain, shared by the IndexedDB upgrade and backup import.
//! Owned by task #19.

use std::collections::BTreeMap;

/// Current data format version.
pub const FORMAT_VERSION: u32 = 3;

/// Records per store name, as raw JSON.
pub type StoreData = BTreeMap<String, Vec<serde_json::Value>>;

/// One migration step: upgrades data from version `n` to `n + 1`.
pub type Step = fn(&mut StoreData);

/// Registered steps; entry `i` upgrades version `i + 1` to `i + 2`.
const STEPS: &[Step] = &[v1_to_v2, v2_to_v3];

/// Version 2 adds the store `workout_types` and the optional `workout_type` of a plan. Both are
/// optional, so no record changes; the new store is created empty when the database is written.
fn v1_to_v2(_data: &mut StoreData) {}

/// Version 3 adds the store `muscle_groups` and the optional `muscles` and `workout_types` of an
/// exercise. All are optional, so no record changes; the new store is created empty when the
/// database is written.
fn v2_to_v3(_data: &mut StoreData) {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationError {
    /// The data comes from a newer app version.
    Newer { found: u32, supported: u32 },
    /// Version 0 or a missing step: the data cannot be upgraded.
    Unsupported(u32),
}

impl std::fmt::Display for MigrationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrationError::Newer { found, supported } => write!(
                f,
                "data format version {found} is newer than supported version {supported}"
            ),
            MigrationError::Unsupported(v) => write!(f, "data format version {v} is unsupported"),
        }
    }
}

impl std::error::Error for MigrationError {}

/// Upgrades `data` from `from_version` to [`FORMAT_VERSION`], one version at a time.
pub fn convert_to_current(from_version: u32, data: &mut StoreData) -> Result<(), MigrationError> {
    convert(from_version, FORMAT_VERSION, STEPS, data)
}

fn convert(
    from_version: u32,
    current: u32,
    steps: &[Step],
    data: &mut StoreData,
) -> Result<(), MigrationError> {
    if from_version > current {
        return Err(MigrationError::Newer {
            found: from_version,
            supported: current,
        });
    }
    if from_version == 0 {
        return Err(MigrationError::Unsupported(0));
    }
    for v in from_version..current {
        let step = steps
            .get(v as usize - 1)
            .ok_or(MigrationError::Unsupported(v))?;
        step(data);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn v1_to_v2(d: &mut StoreData) {
        d.entry("log".into()).or_default().push(json!("1to2"));
    }

    fn v2_to_v3(d: &mut StoreData) {
        d.entry("log".into()).or_default().push(json!("2to3"));
    }

    #[test]
    fn chain_applies_in_order() {
        let steps: &[Step] = &[v1_to_v2, v2_to_v3];
        let mut data = StoreData::new();
        convert(1, 3, steps, &mut data).unwrap();
        assert_eq!(data["log"], vec![json!("1to2"), json!("2to3")]);

        let mut data = StoreData::new();
        convert(2, 3, steps, &mut data).unwrap();
        assert_eq!(data["log"], vec![json!("2to3")]);

        let mut data = StoreData::new();
        convert(3, 3, steps, &mut data).unwrap();
        assert!(data.is_empty());
    }

    #[test]
    fn newer_version_is_rejected() {
        let mut data = StoreData::new();
        assert_eq!(
            convert(4, 3, &[v1_to_v2, v2_to_v3], &mut data),
            Err(MigrationError::Newer {
                found: 4,
                supported: 3
            })
        );
        assert_eq!(
            convert_to_current(FORMAT_VERSION + 1, &mut data),
            Err(MigrationError::Newer {
                found: FORMAT_VERSION + 1,
                supported: FORMAT_VERSION
            })
        );
        assert!(data.is_empty());
    }

    #[test]
    fn current_version_and_bad_versions() {
        let mut data = StoreData::new();
        assert_eq!(convert_to_current(FORMAT_VERSION, &mut data), Ok(()));
        assert_eq!(
            convert_to_current(0, &mut data),
            Err(MigrationError::Unsupported(0))
        );
        assert_eq!(
            convert(1, 2, &[], &mut data),
            Err(MigrationError::Unsupported(1))
        );
    }
}
