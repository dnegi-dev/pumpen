//! Starter exercises: a static list of common exercises that pre-fills a new exercise. Task #173.
//!
//! The list is only read for suggestions; nothing is stored from it unless the owner picks an
//! entry. Muscles are built-in muscle keys, the first is the primary one.

use crate::exercise::Exercise;
use crate::kinds::{ExerciseKind, Measure};

/// Most suggestions returned for one query.
pub const MAX_SUGGESTIONS: usize = 5;

/// One common exercise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StarterExercise {
    pub name: &'static str,
    pub muscles: &'static [&'static str],
    pub kind: ExerciseKind,
    pub measure: Measure,
}

/// The starter list.
pub const STARTERS: [StarterExercise; 42] = [
    StarterExercise {
        name: "Bench press",
        muscles: &["chest", "triceps", "shoulders"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Incline bench press",
        muscles: &["chest", "shoulders", "triceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Chest press",
        muscles: &["chest", "triceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Dumbbell fly",
        muscles: &["chest"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Push-up",
        muscles: &["chest", "triceps", "shoulders"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Overhead press",
        muscles: &["shoulders", "triceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Shoulder press",
        muscles: &["shoulders", "triceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Lateral raise",
        muscles: &["shoulders"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Rear delt fly",
        muscles: &["shoulders", "back"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Triceps pushdown",
        muscles: &["triceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Triceps dip",
        muscles: &["triceps", "chest"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Skull crusher",
        muscles: &["triceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Lat pulldown",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Pull-up",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Seated row",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Barbell row",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Dumbbell row",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Deadlift",
        muscles: &["back", "hamstrings", "glutes"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Back extension",
        muscles: &["back", "glutes"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Biceps curl",
        muscles: &["biceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Barbell curl",
        muscles: &["biceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Hammer curl",
        muscles: &["biceps", "forearms"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Wrist curl",
        muscles: &["forearms"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Squat",
        muscles: &["quads", "glutes", "hamstrings"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Leg press",
        muscles: &["quads", "glutes", "hamstrings"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Leg extension",
        muscles: &["quads"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Leg curl",
        muscles: &["hamstrings"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Romanian deadlift",
        muscles: &["hamstrings", "glutes", "back"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Lunge",
        muscles: &["quads", "glutes"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Hip thrust",
        muscles: &["glutes", "hamstrings"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Glute kickback",
        muscles: &["glutes"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Hip abduction",
        muscles: &["glutes"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Standing calf raise",
        muscles: &["calves"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Seated calf raise",
        muscles: &["calves"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Crunch",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Plank",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Duration,
    },
    StarterExercise {
        name: "Cable crunch",
        muscles: &["core"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Leg raise",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
    },
    StarterExercise {
        name: "Treadmill",
        muscles: &["cardio"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
    },
    StarterExercise {
        name: "Rowing machine",
        muscles: &["cardio", "back"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
    },
    StarterExercise {
        name: "Cross trainer",
        muscles: &["cardio"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
    },
    StarterExercise {
        name: "Exercise bike",
        muscles: &["cardio", "quads"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
    },
];

fn words(name: &str) -> impl Iterator<Item = &str> {
    name.split(|c: char| c.is_whitespace() || c == '-')
        .filter(|w| !w.is_empty())
}

/// Starter exercises whose name, or a word of it, starts with `query` (ignoring case and
/// surrounding spaces), without names of live exercises in `existing`. Names that start with the
/// query come first. At most [`MAX_SUGGESTIONS`]; an empty query gives none.
pub fn suggest(query: &str, existing: &[Exercise]) -> Vec<&'static StarterExercise> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let taken = |name: &str| {
        existing
            .iter()
            .any(|e| !e.meta.is_deleted() && e.name.trim().to_lowercase() == name.to_lowercase())
    };
    let mut hits: Vec<(bool, &'static StarterExercise)> = STARTERS
        .iter()
        .filter(|s| !taken(s.name))
        .filter_map(|s| {
            let name = s.name.to_lowercase();
            if name.starts_with(&q) {
                Some((false, s))
            } else if words(&name).any(|w| w.starts_with(&q)) {
                Some((true, s))
            } else {
                None
            }
        })
        .collect();
    hits.sort_by_key(|(by_word, _)| *by_word);
    hits.into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(_, s)| s)
        .collect()
}

/// The starter entry with this name (ignoring case and surrounding spaces), for "Fill in from
/// suggestions".
pub fn match_name(name: &str) -> Option<&'static StarterExercise> {
    let name = name.trim().to_lowercase();
    STARTERS.iter().find(|s| s.name.to_lowercase() == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muscle::BUILTIN;
    use crate::record::{RecordId, RecordMeta, Timestamp};

    fn exercise(name: &str) -> Exercise {
        Exercise {
            meta: RecordMeta::new(RecordId::new(name), Timestamp(1)),
            name: name.into(),
            kind: ExerciseKind::Machine,
            measure: Measure::Weight,
            aliases: vec![],
            muscles: vec![],
            workout_types: vec![],
        }
    }

    #[test]
    fn the_list_has_about_forty_unique_entries_with_built_in_muscles() {
        assert!((38..=45).contains(&STARTERS.len()));
        let mut names: Vec<String> = STARTERS.iter().map(|s| s.name.to_lowercase()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), STARTERS.len());
        for s in &STARTERS {
            assert!(!s.muscles.is_empty() && s.muscles.len() <= 3, "{}", s.name);
            for key in s.muscles {
                assert!(BUILTIN.iter().any(|b| b.key == *key), "{}: {key}", s.name);
            }
        }
        let bench = match_name("bench press").unwrap();
        assert_eq!(bench.muscles, ["chest", "triceps", "shoulders"]);
        assert_eq!(bench.kind, ExerciseKind::Barbell);
        let chest = match_name("Chest press").unwrap();
        assert_eq!(chest.muscles, ["chest", "triceps"]);
        assert_eq!(chest.kind, ExerciseKind::Machine);
        let treadmill = match_name("Treadmill").unwrap();
        assert_eq!(treadmill.muscles, ["cardio"]);
        assert_eq!(treadmill.measure, Measure::Duration);
        for name in [
            "Lat pulldown",
            "Seated row",
            "Leg press",
            "Leg extension",
            "Leg curl",
        ] {
            assert!(match_name(name).is_some(), "{name}");
        }
    }

    #[test]
    fn suggest_matches_the_name_or_a_word_ignoring_case_and_spaces() {
        let names = |q: &str| -> Vec<&str> { suggest(q, &[]).iter().map(|s| s.name).collect() };
        assert_eq!(names("  LAT "), ["Lateral raise", "Lat pulldown"]);
        assert_eq!(names("pull"), ["Pull-up", "Lat pulldown"]);
        // "press" starts a word of several names; names starting with it would come first.
        let press = names("press");
        assert_eq!(press.len(), MAX_SUGGESTIONS);
        assert!(press.iter().all(|n| n.to_lowercase().contains("press")));
        assert_eq!(names("pres").first(), Some(&"Bench press"));
        assert_eq!(names("zzz"), Vec::<&str>::new());
    }

    #[test]
    fn names_that_start_with_the_query_come_first_and_the_list_is_cut_at_five() {
        let found = suggest("p", &[]);
        assert_eq!(found.len(), MAX_SUGGESTIONS);
        assert!(found[0].name.to_lowercase().starts_with('p'));
        let by_name: Vec<bool> = found
            .iter()
            .map(|s| s.name.to_lowercase().starts_with('p'))
            .collect();
        let first_word_hit = by_name.iter().position(|b| !b).unwrap_or(by_name.len());
        assert!(by_name[first_word_hit..].iter().all(|b| !b));
    }

    #[test]
    fn existing_live_exercises_are_left_out_but_deleted_ones_are_not() {
        let live = exercise("leg press");
        let found: Vec<_> = suggest("leg", std::slice::from_ref(&live))
            .iter()
            .map(|s| s.name)
            .collect();
        assert!(!found.contains(&"Leg press"));
        assert!(found.contains(&"Leg curl"));
        let mut gone = exercise("Leg press");
        gone.meta.soft_delete(Timestamp(2));
        let found: Vec<_> = suggest("leg", &[gone]).iter().map(|s| s.name).collect();
        assert!(found.contains(&"Leg press"));
    }

    #[test]
    fn an_empty_query_suggests_nothing() {
        assert!(suggest("", &[]).is_empty());
        assert!(suggest("   ", &[]).is_empty());
    }

    #[test]
    fn match_name_finds_an_existing_exercise_by_its_name() {
        let existing = exercise("  BENCH PRESS ");
        let entry = match_name(&existing.name).unwrap();
        assert_eq!(entry.name, "Bench press");
        assert_eq!(match_name("Made up lift"), None);
    }
}
