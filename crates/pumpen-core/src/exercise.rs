//! Exercises. Owned by task #25.

use serde::{Deserialize, Serialize};

use crate::kinds::{ExerciseKind, Measure};
use crate::person::Named;
use crate::record::{Record, RecordMeta, stores};

/// A movement that is logged. A variation (such as a grip) is its own exercise with its own history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exercise {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub name: String,
    pub kind: ExerciseKind,
    pub measure: Measure,
    #[serde(default)]
    pub aliases: Vec<String>,
    /// What it trains: muscle-group keys, the first is the primary one. At most
    /// [`MUSCLES_MAX`].
    #[serde(default)]
    pub muscles: Vec<String>,
    /// Workout-type keys set by the owner. Empty means "derived from the primary muscle".
    #[serde(default)]
    pub workout_types: Vec<String>,
}

/// Most muscle groups one exercise can train.
pub const MUSCLES_MAX: usize = 3;

impl Exercise {
    /// Sets what the exercise trains: keeps the first [`MUSCLES_MAX`] distinct keys in order.
    pub fn set_muscles(&mut self, keys: &[String]) {
        let mut kept: Vec<String> = Vec::new();
        for key in keys {
            if kept.len() == MUSCLES_MAX {
                break;
            }
            if !kept.contains(key) {
                kept.push(key.clone());
            }
        }
        self.muscles = kept;
    }
}

impl Record for Exercise {
    const STORE: &'static str = stores::EXERCISES;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

impl Named for Exercise {
    fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::person::{NameError, validate_name};
    use crate::record::{RecordId, Timestamp};

    fn exercise(id: &str, name: &str) -> Exercise {
        Exercise {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: name.to_string(),
            kind: ExerciseKind::Machine,
            measure: Measure::Weight,
            aliases: vec![],
            muscles: vec![],
            workout_types: vec![],
        }
    }

    #[test]
    fn name_is_unique_ignoring_case() {
        let existing = vec![exercise("e1", "leg press")];
        assert_eq!(
            validate_name("Leg Press", &existing, None),
            Err(NameError::Duplicate)
        );
        assert_eq!(
            validate_name("Leg Press", &existing, Some(&RecordId::new("e1"))),
            Ok("Leg Press".to_string())
        );
        assert_eq!(
            validate_name("  Leg Curl  ", &existing, None),
            Ok("Leg Curl".to_string())
        );
    }

    #[test]
    fn name_is_trimmed_not_empty_and_at_most_60_characters() {
        let none: Vec<Exercise> = vec![];
        assert_eq!(validate_name("  ", &none, None), Err(NameError::Empty));
        assert_eq!(validate_name("", &none, None), Err(NameError::Empty));
        let sixty = "a".repeat(60);
        assert_eq!(validate_name(&sixty, &none, None), Ok(sixty.clone()));
        let sixty_one = "a".repeat(61);
        assert_eq!(
            validate_name(&sixty_one, &none, None),
            Err(NameError::TooLong)
        );
        // length counts characters, not bytes
        let umlauts = "ä".repeat(60);
        assert_eq!(validate_name(&umlauts, &none, None), Ok(umlauts.clone()));
    }

    #[test]
    fn deleted_exercises_do_not_block_names() {
        let mut gone = exercise("e1", "Leg Press");
        gone.meta.soft_delete(Timestamp(2));
        assert_eq!(
            validate_name("leg press", &[gone], None),
            Ok("leg press".to_string())
        );
    }

    #[test]
    fn a_format_2_exercise_has_no_muscles_and_no_types() {
        let e: Exercise = serde_json::from_value(serde_json::json!({
            "id": "x1", "updated_at": 1, "name": "Leg press",
            "kind": "machine", "measure": "weight"
        }))
        .unwrap();
        assert!(e.muscles.is_empty());
        assert!(e.workout_types.is_empty());
    }

    #[test]
    fn set_muscles_keeps_three_distinct_keys_in_order() {
        let mut e = exercise("e1", "Dip");
        let keys: Vec<String> = ["chest", "chest", "triceps", "shoulders", "core"]
            .map(String::from)
            .to_vec();
        e.set_muscles(&keys);
        assert_eq!(e.muscles, ["chest", "triceps", "shoulders"]);
    }

    #[test]
    fn exercise_serde_round_trip() {
        let mut e = exercise("x1", "Lat pulldown, wide grip");
        e.kind = ExerciseKind::Machine;
        e.measure = Measure::Level;
        e.aliases = vec!["Lat wide".into()];
        e.meta.soft_delete(Timestamp(7));
        let json = serde_json::to_value(&e).unwrap();
        assert_eq!(json["id"], "x1");
        assert_eq!(json["updated_at"], 7);
        assert_eq!(json["deleted_at"], 7);
        assert_eq!(json["kind"], "machine");
        assert_eq!(json["measure"], "level");
        let back: Exercise = serde_json::from_value(json).unwrap();
        assert_eq!(back, e);
        assert_eq!(Exercise::STORE, stores::EXERCISES);
    }
}
