//! Workout types: six built-in categories and the owner's own. Task #162.
//!
//! A plan names its type by a key: the built-in key (`push`) or the id of an own type. Built-in
//! types are constants and are not stored. Own types are records in the store `workout_types`.

use serde::{Deserialize, Serialize};

use crate::exercise::Exercise;
use crate::plan::Plan;
use crate::ports::{Clock, IdSource};
use crate::record::{Record, RecordMeta, Timestamp, stores};

/// Longest allowed name of an own type, in characters.
pub const NAME_MAX_CHARS: usize = 30;

/// A built-in type: a stable key that plans store, and the name shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltinType {
    pub key: &'static str,
    pub name: &'static str,
}

/// The built-in types in display order. Their keys never change; they cannot be renamed or removed.
pub const BUILTIN: [BuiltinType; 6] = [
    BuiltinType {
        key: "push",
        name: "Push",
    },
    BuiltinType {
        key: "pull",
        name: "Pull",
    },
    BuiltinType {
        key: "legs",
        name: "Legs",
    },
    BuiltinType {
        key: "upper",
        name: "Upper",
    },
    BuiltinType {
        key: "lower",
        name: "Lower",
    },
    BuiltinType {
        key: "full_body",
        name: "Full body",
    },
];

/// An own workout type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkoutType {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub name: String,
}

impl Record for WorkoutType {
    const STORE: &'static str = stores::WORKOUT_TYPES;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

impl WorkoutType {
    /// The key plans store for this type: its id.
    pub fn key(&self) -> &str {
        self.meta.id.as_str()
    }
}

/// Why the name of an own type is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeError {
    /// Empty after trimming.
    Empty,
    /// Longer than [`NAME_MAX_CHARS`] characters.
    TooLong,
    /// A built-in or another own type has this name, ignoring case.
    Duplicate,
}

impl std::fmt::Display for TypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeError::Empty => f.write_str("Type name must not be empty."),
            TypeError::TooLong => {
                write!(f, "Type name must be at most {NAME_MAX_CHARS} characters.")
            }
            TypeError::Duplicate => f.write_str("A type with this name exists already."),
        }
    }
}

impl std::error::Error for TypeError {}

/// Checks a name for a new own type against the built-in names and the live own types, and
/// returns it trimmed.
pub fn validate_name(candidate: &str, existing: &[WorkoutType]) -> Result<String, TypeError> {
    let name = candidate.trim();
    if name.is_empty() {
        return Err(TypeError::Empty);
    }
    if name.chars().count() > NAME_MAX_CHARS {
        return Err(TypeError::TooLong);
    }
    let key = name.to_lowercase();
    let builtin = BUILTIN.iter().any(|b| b.name.to_lowercase() == key);
    let own = existing
        .iter()
        .filter(|t| !t.meta.is_deleted())
        .any(|t| t.name.to_lowercase() == key);
    if builtin || own {
        return Err(TypeError::Duplicate);
    }
    Ok(name.to_string())
}

/// A new own type; the caller saves the result.
pub fn create(
    name: &str,
    existing: &[WorkoutType],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Result<WorkoutType, TypeError> {
    Ok(WorkoutType {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        name: validate_name(name, existing)?,
    })
}

/// The name for a type key: a built-in or a live own type. `None` for an unknown or removed type.
pub fn type_name<'a>(key: &str, own: &'a [WorkoutType]) -> Option<&'a str> {
    if let Some(builtin) = BUILTIN.iter().find(|b| b.key == key) {
        return Some(builtin.name);
    }
    own.iter()
        .find(|t| !t.meta.is_deleted() && t.key() == key)
        .map(|t| t.name.as_str())
}

/// Removes an own type (soft delete) and clears it from every plan and exercise that used it.
/// Returns the indices of the plans and of the exercises that changed; the caller saves those.
pub fn remove(
    ty: &mut WorkoutType,
    plans: &mut [Plan],
    exercises: &mut [Exercise],
    now: Timestamp,
) -> (Vec<usize>, Vec<usize>) {
    ty.meta.soft_delete(now);
    let mut changed = Vec::new();
    for (i, plan) in plans.iter_mut().enumerate() {
        if plan.workout_type.as_deref() == Some(ty.key()) {
            plan.workout_type = None;
            plan.meta.touch(now);
            changed.push(i);
        }
    }
    let mut changed_exercises = Vec::new();
    for (i, exercise) in exercises.iter_mut().enumerate() {
        if exercise.workout_types.iter().any(|k| k == ty.key()) {
            exercise.workout_types.retain(|k| k != ty.key());
            exercise.meta.touch(now);
            changed_exercises.push(i);
        }
    }
    (changed, changed_exercises)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::{backup_to_json, build_backup, parse_backup};
    use crate::memory::InMemoryRepository;
    use crate::migration::StoreData;
    use crate::ports::Repository;
    use crate::record::RecordId;
    use crate::testing::{FixedClock, SeqIdSource, block_on};

    fn own(clock: &FixedClock, ids: &SeqIdSource, name: &str) -> WorkoutType {
        create(name, &[], ids, clock).unwrap()
    }

    fn exercise(id: &str, types: &[&str]) -> Exercise {
        Exercise {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: id.into(),
            kind: crate::kinds::ExerciseKind::Machine,
            measure: crate::kinds::Measure::Weight,
            aliases: Vec::new(),
            muscles: Vec::new(),
            workout_types: types.iter().map(|t| t.to_string()).collect(),
        }
    }

    fn plan(id: &str, workout_type: Option<&str>) -> Plan {
        Plan {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: id.into(),
            steps: Vec::new(),
            workout_type: workout_type.map(str::to_string),
        }
    }

    #[test]
    fn the_built_in_types_are_six_with_stable_keys_and_no_record() {
        let keys: Vec<_> = BUILTIN.iter().map(|b| b.key).collect();
        assert_eq!(
            keys,
            ["push", "pull", "legs", "upper", "lower", "full_body"]
        );
        assert_eq!(type_name("full_body", &[]), Some("Full body"));
        let repo = InMemoryRepository::<WorkoutType>::new();
        assert!(block_on(repo.list_all()).unwrap().is_empty());
    }

    #[test]
    fn an_own_type_is_stored_and_found_by_its_key() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let t = create("  Arms ", &[], &ids, &clock).unwrap();
        assert_eq!(t.name, "Arms");
        let repo = InMemoryRepository::<WorkoutType>::new();
        block_on(repo.put(&t)).unwrap();
        let all = block_on(repo.list()).unwrap();
        assert_eq!(all, vec![t.clone()]);
        assert_eq!(type_name(t.key(), &all), Some("Arms"));
        assert_eq!(WorkoutType::STORE, stores::WORKOUT_TYPES);
    }

    #[test]
    fn empty_too_long_and_duplicate_names_are_refused() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let arms = own(&clock, &ids, "Arms");
        assert_eq!(validate_name("   ", &[]), Err(TypeError::Empty));
        assert_eq!(
            validate_name(&"x".repeat(NAME_MAX_CHARS + 1), &[]),
            Err(TypeError::TooLong)
        );
        assert!(validate_name(&"x".repeat(NAME_MAX_CHARS), &[]).is_ok());
        assert_eq!(
            validate_name("aRMS", std::slice::from_ref(&arms)),
            Err(TypeError::Duplicate)
        );
        assert_eq!(validate_name("PUSH", &[]), Err(TypeError::Duplicate));
        assert_eq!(validate_name(" full BODY ", &[]), Err(TypeError::Duplicate));
        assert_eq!(create("push", &[], &ids, &clock), Err(TypeError::Duplicate));
        // A removed type frees its name.
        let mut gone = arms;
        gone.meta.soft_delete(Timestamp(9));
        assert_eq!(validate_name("Arms", &[gone]), Ok("Arms".into()));
    }

    #[test]
    fn removing_a_type_clears_it_from_the_plans_that_used_it() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let mut arms = own(&clock, &ids, "Arms");
        let mut plans = vec![
            plan("a", Some(arms.key())),
            plan("b", Some("push")),
            plan("c", None),
        ];
        let mut exercises = vec![exercise("e1", &[arms.key(), "push"]), exercise("e2", &[])];
        let (changed, changed_exercises) =
            remove(&mut arms, &mut plans, &mut exercises, Timestamp(9));
        assert_eq!(changed, [0]);
        assert_eq!(changed_exercises, [0]);
        assert_eq!(exercises[0].workout_types, ["push"]);
        assert_eq!(exercises[0].meta.updated_at, Timestamp(9));
        assert!(arms.meta.is_deleted());
        assert_eq!(plans[0].workout_type, None);
        assert_eq!(plans[0].meta.updated_at, Timestamp(9));
        assert_eq!(plans[1].workout_type.as_deref(), Some("push"));
        assert_eq!(type_name(arms.key(), std::slice::from_ref(&arms)), None);
    }

    #[test]
    fn a_backup_includes_and_restores_the_own_types() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let arms = own(&clock, &ids, "Arms");
        let mut data = StoreData::new();
        data.insert(
            stores::WORKOUT_TYPES.into(),
            vec![serde_json::to_value(&arms).unwrap()],
        );
        let text = backup_to_json(&build_backup("0.1.0", Timestamp(1), data));
        let parsed = parse_backup(&text).unwrap();
        let restored: WorkoutType =
            serde_json::from_value(parsed.file.stores[stores::WORKOUT_TYPES][0].clone()).unwrap();
        assert_eq!(restored, arms);
        assert!(stores::ALL.contains(&stores::WORKOUT_TYPES));
    }
}
