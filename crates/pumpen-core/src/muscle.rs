//! Muscle groups: thirteen built-in ones and the owner's own. Task #171.
//!
//! An exercise names what it trains by keys: the built-in key (`chest`) or the id of an own
//! group. Built-in groups are constants and are not stored. Own groups are records in the store
//! `muscle_groups`. Each built-in group has default workout types, so an exercise gets its types
//! from its primary muscle until the owner sets them.

use serde::{Deserialize, Serialize};

use crate::exercise::Exercise;
use crate::kinds::Measure;
use crate::ports::{Clock, IdSource};
use crate::record::{Record, RecordMeta, Timestamp, stores};

/// Longest allowed name of an own group, in characters.
pub const NAME_MAX_CHARS: usize = 30;

/// A built-in muscle group: a stable key, the name shown and the default workout-type keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltinMuscle {
    pub key: &'static str,
    pub name: &'static str,
    pub types: &'static [&'static str],
}

/// The built-in groups in display order. Their keys never change.
pub const BUILTIN: [BuiltinMuscle; 13] = [
    BuiltinMuscle {
        key: "chest",
        name: "Chest",
        types: &["push", "upper", "full_body"],
    },
    BuiltinMuscle {
        key: "back",
        name: "Back",
        types: &["pull", "upper", "full_body"],
    },
    BuiltinMuscle {
        key: "shoulders",
        name: "Shoulders",
        types: &["push", "upper", "full_body"],
    },
    BuiltinMuscle {
        key: "biceps",
        name: "Biceps",
        types: &["pull", "upper"],
    },
    BuiltinMuscle {
        key: "triceps",
        name: "Triceps",
        types: &["push", "upper"],
    },
    BuiltinMuscle {
        key: "forearms",
        name: "Forearms",
        types: &["pull", "upper"],
    },
    BuiltinMuscle {
        key: "core",
        name: "Core",
        types: &["full_body"],
    },
    BuiltinMuscle {
        key: "glutes",
        name: "Glutes",
        types: &["legs", "lower", "full_body"],
    },
    BuiltinMuscle {
        key: "quads",
        name: "Quads",
        types: &["legs", "lower", "full_body"],
    },
    BuiltinMuscle {
        key: "hamstrings",
        name: "Hamstrings",
        types: &["legs", "lower", "full_body"],
    },
    BuiltinMuscle {
        key: "adductors",
        name: "Adductors",
        types: &["legs", "lower"],
    },
    BuiltinMuscle {
        key: "calves",
        name: "Calves",
        types: &["legs", "lower"],
    },
    BuiltinMuscle {
        key: "cardio",
        name: "Cardio",
        types: &["full_body"],
    },
];

/// An own muscle group. It has no default workout types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MuscleGroup {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub name: String,
}

impl Record for MuscleGroup {
    const STORE: &'static str = stores::MUSCLE_GROUPS;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

impl MuscleGroup {
    /// The key exercises store for this group: its id.
    pub fn key(&self) -> &str {
        self.meta.id.as_str()
    }
}

/// Why the name of an own group is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MuscleError {
    /// Empty after trimming.
    Empty,
    /// Longer than [`NAME_MAX_CHARS`] characters.
    TooLong,
    /// A built-in or another own group has this name, ignoring case.
    Duplicate,
}

impl std::fmt::Display for MuscleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MuscleError::Empty => f.write_str("Muscle group name must not be empty."),
            MuscleError::TooLong => write!(
                f,
                "Muscle group name must be at most {NAME_MAX_CHARS} characters."
            ),
            MuscleError::Duplicate => f.write_str("A muscle group with this name exists already."),
        }
    }
}

impl std::error::Error for MuscleError {}

/// Checks a name for a new own group against the built-in names and the live own groups, and
/// returns it trimmed.
pub fn validate_name(candidate: &str, existing: &[MuscleGroup]) -> Result<String, MuscleError> {
    let name = candidate.trim();
    if name.is_empty() {
        return Err(MuscleError::Empty);
    }
    if name.chars().count() > NAME_MAX_CHARS {
        return Err(MuscleError::TooLong);
    }
    let key = name.to_lowercase();
    let builtin = BUILTIN.iter().any(|b| b.name.to_lowercase() == key);
    let own = existing
        .iter()
        .filter(|g| !g.meta.is_deleted())
        .any(|g| g.name.to_lowercase() == key);
    if builtin || own {
        return Err(MuscleError::Duplicate);
    }
    Ok(name.to_string())
}

/// A new own group; the caller saves the result.
pub fn create(
    name: &str,
    existing: &[MuscleGroup],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Result<MuscleGroup, MuscleError> {
    Ok(MuscleGroup {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        name: validate_name(name, existing)?,
    })
}

/// The name for a muscle key: a built-in or a live own group. `None` for an unknown or removed
/// group.
pub fn muscle_name<'a>(key: &str, own: &'a [MuscleGroup]) -> Option<&'a str> {
    if let Some(builtin) = BUILTIN.iter().find(|b| b.key == key) {
        return Some(builtin.name);
    }
    own.iter()
        .find(|g| !g.meta.is_deleted() && g.key() == key)
        .map(|g| g.name.as_str())
}

/// The workout types an exercise counts for: its own `workout_types` when not empty, else the
/// default types of its primary muscle, else none. An own muscle group has no default types.
pub fn effective_types(exercise: &Exercise) -> Vec<String> {
    if !exercise.workout_types.is_empty() {
        return exercise.workout_types.clone();
    }
    exercise
        .muscles
        .first()
        .and_then(|key| BUILTIN.iter().find(|b| b.key == key))
        .map(|b| b.types.iter().map(|t| t.to_string()).collect())
        .unwrap_or_default()
}

/// The measure a new exercise starts with for the muscles it trains: time only when Cardio is
/// among them, else weight.
pub fn default_measure(muscles: &[String]) -> Measure {
    if muscles.iter().any(|k| k == "cardio") {
        Measure::Duration
    } else {
        Measure::Weight
    }
}

/// Removes an own group (soft delete) and takes its key from every exercise that had it. Returns
/// the indices of the exercises that changed; the caller saves those.
pub fn remove(group: &mut MuscleGroup, exercises: &mut [Exercise], now: Timestamp) -> Vec<usize> {
    group.meta.soft_delete(now);
    let mut changed = Vec::new();
    for (i, exercise) in exercises.iter_mut().enumerate() {
        if exercise.muscles.iter().any(|k| k == group.key()) {
            exercise.muscles.retain(|k| k != group.key());
            exercise.meta.touch(now);
            changed.push(i);
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::{backup_to_json, build_backup, parse_backup};
    use crate::kinds::{ExerciseKind, Measure};
    use crate::memory::InMemoryRepository;
    use crate::migration::StoreData;
    use crate::ports::Repository;
    use crate::record::RecordId;
    use crate::testing::{FixedClock, SeqIdSource, block_on};

    fn exercise(id: &str, muscles: &[&str], types: &[&str]) -> Exercise {
        Exercise {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: id.into(),
            kind: ExerciseKind::Machine,
            measure: Measure::Weight,
            aliases: Vec::new(),
            muscles: muscles.iter().map(|m| m.to_string()).collect(),
            workout_types: types.iter().map(|t| t.to_string()).collect(),
        }
    }

    #[test]
    fn cardio_anywhere_makes_the_default_measure_time_only() {
        let keys = |k: &[&str]| k.iter().map(|m| m.to_string()).collect::<Vec<_>>();
        assert_eq!(default_measure(&keys(&[])), Measure::Weight);
        assert_eq!(default_measure(&keys(&["chest", "core"])), Measure::Weight);
        assert_eq!(default_measure(&keys(&["cardio"])), Measure::Duration);
        assert_eq!(
            default_measure(&keys(&["quads", "cardio"])),
            Measure::Duration
        );
    }

    #[test]
    fn the_thirteen_built_in_groups_have_stable_keys_and_no_record() {
        let keys: Vec<_> = BUILTIN.iter().map(|b| b.key).collect();
        assert_eq!(
            keys,
            [
                "chest",
                "back",
                "shoulders",
                "biceps",
                "triceps",
                "forearms",
                "core",
                "glutes",
                "quads",
                "hamstrings",
                "adductors",
                "calves",
                "cardio"
            ]
        );
        assert_eq!(muscle_name("hamstrings", &[]), Some("Hamstrings"));
        assert_eq!(BUILTIN[0].types, ["push", "upper", "full_body"]);
        assert_eq!(BUILTIN[11].types, ["legs", "lower"]);
        let repo = InMemoryRepository::<MuscleGroup>::new();
        assert!(block_on(repo.list_all()).unwrap().is_empty());
    }

    #[test]
    fn an_own_group_is_stored_and_found_by_its_key() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let g = create("  Neck ", &[], &ids, &clock).unwrap();
        assert_eq!(g.name, "Neck");
        let repo = InMemoryRepository::<MuscleGroup>::new();
        block_on(repo.put(&g)).unwrap();
        let all = block_on(repo.list()).unwrap();
        assert_eq!(all, vec![g.clone()]);
        assert_eq!(muscle_name(g.key(), &all), Some("Neck"));
        assert_eq!(MuscleGroup::STORE, stores::MUSCLE_GROUPS);
    }

    #[test]
    fn empty_too_long_and_duplicate_names_are_refused() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let neck = create("Neck", &[], &ids, &clock).unwrap();
        assert_eq!(validate_name("  ", &[]), Err(MuscleError::Empty));
        assert_eq!(
            validate_name(&"x".repeat(NAME_MAX_CHARS + 1), &[]),
            Err(MuscleError::TooLong)
        );
        assert!(validate_name(&"x".repeat(NAME_MAX_CHARS), &[]).is_ok());
        assert_eq!(
            validate_name("nECK", std::slice::from_ref(&neck)),
            Err(MuscleError::Duplicate)
        );
        assert_eq!(validate_name(" CHEST ", &[]), Err(MuscleError::Duplicate));
        let mut gone = neck;
        gone.meta.soft_delete(Timestamp(9));
        assert_eq!(validate_name("Neck", &[gone]), Ok("Neck".into()));
    }

    #[test]
    fn effective_types_follow_the_primary_muscle_unless_set() {
        let e = exercise("e", &["chest", "triceps"], &[]);
        assert_eq!(effective_types(&e), ["push", "upper", "full_body"]);
        let own = exercise("e", &["chest"], &["pull"]);
        assert_eq!(effective_types(&own), ["pull"]);
        assert!(effective_types(&exercise("e", &[], &[])).is_empty());
        assert!(effective_types(&exercise("e", &["m-own"], &[])).is_empty());
    }

    #[test]
    fn removing_a_group_takes_its_key_from_the_exercises() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let mut neck = create("Neck", &[], &ids, &clock).unwrap();
        let mut list = vec![
            exercise("a", &["chest", neck.key()], &[]),
            exercise("b", &["chest"], &[]),
        ];
        let changed = remove(&mut neck, &mut list, Timestamp(9));
        assert_eq!(changed, [0]);
        assert!(neck.meta.is_deleted());
        assert_eq!(list[0].muscles, ["chest"]);
        assert_eq!(list[0].meta.updated_at, Timestamp(9));
        assert_eq!(muscle_name(neck.key(), std::slice::from_ref(&neck)), None);
    }

    #[test]
    fn a_backup_includes_and_restores_the_own_groups() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let neck = create("Neck", &[], &ids, &clock).unwrap();
        let mut data = StoreData::new();
        data.insert(
            stores::MUSCLE_GROUPS.into(),
            vec![serde_json::to_value(&neck).unwrap()],
        );
        let text = backup_to_json(&build_backup("0.1.0", Timestamp(1), data));
        let parsed = parse_backup(&text).unwrap();
        let restored: MuscleGroup =
            serde_json::from_value(parsed.file.stores[stores::MUSCLE_GROUPS][0].clone()).unwrap();
        assert_eq!(restored, neck);
        assert!(stores::ALL.contains(&stores::MUSCLE_GROUPS));
    }
}
