//! Train any exercise without setting anything up first. Task #301, see ADR 0013. Pure
//! functions, no I/O.

use crate::exercise::Exercise;
use crate::exercise_catalog::{
    Hit, STARTERS, StarterExercise, fold, hit, is_named, match_name, own_words,
};
use crate::kinds::{ExerciseKind, MachineType};
use crate::logging::{Set, elapsed_ms};
use crate::machine::{Machine, free_name};
use crate::muscle::{BUILTIN, MuscleGroup};
use crate::ports::{Clock, IdSource};
use crate::record::{RecordId, RecordMeta, Timestamp};
use crate::units::{Grams, Level};
use crate::weights::{WeightList, default_weights};

/// Most exercises in [`PickList::Browse::recent`].
pub const RECENT_MAX: usize = 6;

/// The start weight of a first set on a machine or barbell.
const FIRST_WEIGHT: Grams = Grams::new(20_000);
/// The start weight of a first set with dumbbells.
const FIRST_DUMBBELL_WEIGHT: Grams = Grams::new(6_000);

/// A machine named after the exercise, without maker, model, identifiers or setting fields. It
/// is an ordinary machine: all of that can be added later.
pub fn quick_machine(
    gym: &RecordId,
    exercise: &Exercise,
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Machine {
    Machine {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        gym: gym.clone(),
        name: exercise.name.trim().to_string(),
        maker: None,
        model: None,
        machine_type: MachineType::Other,
        exercises: vec![exercise.meta.id.clone()],
        identifiers: Vec::new(),
        weights: default_weights(None, Some(MachineType::Other), Some(exercise.kind)),
        setting_fields: Vec::new(),
        per_exercise_only: false,
        aliases: Vec::new(),
    }
}

/// The new [`quick_machine`] the caller has to save before `exercise` can be trained at `gym`.
/// `None` when it needs no machine or the gym already has one for it. A name already used in the
/// gym gets a number.
pub fn ensure_machine(
    exercise: &Exercise,
    gym: &RecordId,
    machines: &[Machine],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Option<Machine> {
    if exercise.kind != ExerciseKind::Machine
        || machine_for(&exercise.meta.id, gym, machines).is_some()
    {
        return None;
    }
    let mut machine = quick_machine(gym, exercise, ids, clock);
    machine.name = free_name(&machine.name, gym, machines);
    Some(machine)
}

/// The live exercise of `existing` that counts as this starter: the one with its name, else one
/// with a search word of it as its name.
pub fn library_exercise<'a>(
    starter: &StarterExercise,
    existing: &'a [Exercise],
) -> Option<&'a Exercise> {
    let live = || existing.iter().filter(|e| !e.meta.is_deleted());
    live()
        .find(|e| fold(&e.name) == fold(starter.name))
        .or_else(|| live().find(|e| is_named(starter, &e.name)))
}

/// A new exercise from a starter entry; the caller saves it.
pub fn exercise_from_starter(
    starter: &StarterExercise,
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Exercise {
    Exercise {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        name: starter.name.to_string(),
        kind: starter.kind,
        measure: starter.measure,
        aliases: Vec::new(),
        muscles: starter.muscles.iter().map(|m| (*m).to_string()).collect(),
        workout_types: Vec::new(),
    }
}

/// The weight a person who never did the exercise starts with: the value of `weights` nearest to
/// 20 kg for machines and barbells and to 6 kg for dumbbells, else the lowest.
pub fn first_weight(kind: ExerciseKind, weights: &WeightList) -> Grams {
    match kind {
        ExerciseKind::Machine | ExerciseKind::Barbell => weights.nearest(FIRST_WEIGHT),
        ExerciseKind::Dumbbell => weights.nearest(FIRST_DUMBBELL_WEIGHT),
        ExerciseKind::Other => weights.nearest(Grams::new(0)),
    }
}

/// What a person did in their last stopped set of an exercise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LastValue {
    pub reps: Option<u32>,
    pub weight: Option<Grams>,
    pub level: Option<Level>,
    /// How long the set took.
    pub length_ms: i64,
}

/// Where an entry of the pick list comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickSource {
    /// An exercise of the library, with the machine for it at this gym, if any.
    Own {
        exercise: RecordId,
        machine: Option<RecordId>,
    },
    /// A starter that is not in the library yet, see [`exercise_from_starter`].
    Starter(&'static StarterExercise),
}

/// One exercise that can be added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickEntry {
    pub name: String,
    /// The search word the query found it by, when its name does not match.
    pub also: Option<String>,
    /// The key of the first muscle group.
    pub muscle: Option<String>,
    pub last: Option<LastValue>,
    pub source: PickSource,
}

/// The entries of one muscle group: own ones that are no starter by name, then in the order of
/// [`STARTERS`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickGroup {
    /// `None` for exercises without a known muscle group.
    pub muscle: Option<String>,
    pub entries: Vec<PickEntry>,
}

/// The content of an "Add exercise" list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickList {
    /// Without a query.
    Browse {
        /// What the person did last, newest first.
        recent: Vec<PickEntry>,
        /// All others: built-in groups first, then own groups.
        groups: Vec<PickGroup>,
    },
    /// With a query: names that start with it, then names that contain it, then hits in search
    /// words.
    Found(Vec<PickEntry>),
}

/// The exercises of the library and the starters not in it, with the last value of `person`.
/// `muscles` are the own muscle groups; a key of none of them or of the built-in ones counts as
/// no group.
#[allow(clippy::too_many_arguments)]
pub fn pick_list(
    query: &str,
    exercises: &[Exercise],
    machines: &[Machine],
    gym: &RecordId,
    sets: &[Set],
    person: &RecordId,
    muscles: &[MuscleGroup],
) -> PickList {
    let last_set = |exercise: &RecordId| {
        sets.iter()
            .filter(|s| {
                !s.meta.is_deleted()
                    && &s.person == person
                    && &s.exercise == exercise
                    && s.stopped_at.is_some()
            })
            .max_by_key(|s| s.stopped_at)
    };
    let live = || exercises.iter().filter(|e| !e.meta.is_deleted());
    let mut entries: Vec<(Option<Timestamp>, PickEntry)> = live()
        .map(|e| {
            let set = last_set(&e.meta.id);
            let entry = PickEntry {
                name: e.name.clone(),
                also: None,
                muscle: e.muscles.first().cloned(),
                last: set.map(|s| LastValue {
                    reps: s.reps,
                    weight: s.weight,
                    level: s.level,
                    length_ms: elapsed_ms(s, s.started_at),
                }),
                source: PickSource::Own {
                    exercise: e.meta.id.clone(),
                    machine: machine_for(&e.meta.id, gym, machines).map(|m| m.meta.id.clone()),
                },
            };
            (set.and_then(|s| s.stopped_at), entry)
        })
        .collect();
    let in_library = |starter: &StarterExercise| live().any(|e| is_named(starter, &e.name));
    entries.extend(STARTERS.iter().filter(|s| !in_library(s)).map(|s| {
        let entry = PickEntry {
            name: s.name.to_string(),
            also: None,
            muscle: s.muscles.first().map(|m| (*m).to_string()),
            last: None,
            source: PickSource::Starter(s),
        };
        (None, entry)
    }));
    entries.sort_by_key(|(_, e)| e.name.to_lowercase());

    let query = fold(query);
    if !query.is_empty() {
        let mut found: Vec<(Hit, PickEntry)> = entries
            .into_iter()
            .filter_map(|(_, mut e)| {
                let words = match &e.source {
                    PickSource::Starter(s) => s.also.to_vec(),
                    PickSource::Own { exercise, .. } => live()
                        .find(|x| &x.meta.id == exercise)
                        .map(own_words)
                        .unwrap_or_default(),
                };
                let (at, word) = hit(&query, &e.name, words)?;
                // A word start inside counts like any other place inside.
                let at = match at {
                    Hit::Word => Hit::Inside,
                    Hit::AlsoWord => Hit::AlsoInside,
                    at => at,
                };
                e.also = word.map(str::to_string);
                Some((at, e))
            })
            .collect();
        found.sort_by_key(|(at, _)| *at);
        return PickList::Found(found.into_iter().map(|(_, e)| e).collect());
    }

    let (mut done, rest): (Vec<_>, Vec<_>) = entries.into_iter().partition(|(at, _)| at.is_some());
    done.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let older = done.split_off(done.len().min(RECENT_MAX));
    let mut others: Vec<PickEntry> = older.into_iter().chain(rest).map(|(_, e)| e).collect();
    others.sort_by_key(|e| e.name.to_lowercase());
    // The place in the starter list; own exercises that are none of them come first. The sort is
    // stable, so those stay by name.
    others.sort_by_key(|e| {
        match_name(&e.name)
            .and_then(|m| STARTERS.iter().position(|s| s.name == m.name))
            .map_or(0, |at| at + 1)
    });

    let own = muscles
        .iter()
        .filter(|g| !g.meta.is_deleted())
        .map(MuscleGroup::key);
    let keys: Vec<&str> = BUILTIN.iter().map(|m| m.key).chain(own).collect();
    let mut groups: Vec<PickGroup> = keys
        .iter()
        .map(Some)
        .chain([None])
        .map(|key| PickGroup {
            muscle: key.map(|k| (*k).to_string()),
            entries: Vec::new(),
        })
        .collect();
    for entry in others {
        let at = entry
            .muscle
            .as_deref()
            .and_then(|m| keys.iter().position(|k| *k == m))
            .unwrap_or(keys.len());
        groups[at].entries.push(entry);
    }
    groups.retain(|g| !g.entries.is_empty());
    PickList::Browse {
        recent: done.into_iter().map(|(_, e)| e).collect(),
        groups,
    }
}

/// A live machine of `gym` that has `exercise`.
fn machine_for<'a>(
    exercise: &RecordId,
    gym: &RecordId,
    machines: &'a [Machine],
) -> Option<&'a Machine> {
    machines
        .iter()
        .find(|m| !m.meta.is_deleted() && &m.gym == gym && m.exercises.contains(exercise))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::Measure;
    use crate::logging::{Load, PrefillInput, prefill};
    use crate::testing::{FixedClock, SeqIdSource};
    use crate::weights::generate_kg;

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn clock() -> FixedClock {
        FixedClock::new(Timestamp(1))
    }

    fn exercise(name: &str) -> Exercise {
        let starter = match_name(name).unwrap();
        let mut e = exercise_from_starter(starter, &SeqIdSource::new(), &clock());
        e.meta.id = id(name);
        e
    }

    fn set(exercise: &str, person: &str, at: i64, reps: u32) -> Set {
        Set {
            meta: RecordMeta::new(id(&format!("s{at}")), Timestamp(at)),
            workout: id("w"),
            person: id(person),
            step: id("step"),
            exercise: id(exercise),
            machine: None,
            reps: Some(reps),
            weight: Some(Grams::new(30_000)),
            level: None,
            settings: Default::default(),
            started_at: Timestamp(at),
            stopped_at: Some(Timestamp(at)),
        }
    }

    fn pick(query: &str, exercises: &[Exercise], sets: &[Set]) -> PickList {
        pick_list(query, exercises, &[], &id("gym"), sets, &id("me"), &[])
    }

    #[test]
    fn a_machine_is_made_once() {
        let ids = SeqIdSource::new();
        let press = exercise("Leg press");
        let m = ensure_machine(&press, &id("gym"), &[], &ids, &clock()).unwrap();
        assert_eq!(m.name, "Leg press");
        assert_eq!((m.maker.clone(), m.model.clone()), (None, None));
        assert_eq!(m.machine_type, MachineType::Other);
        assert!(!m.weights.values().is_empty());
        assert_eq!(m.exercises, vec![press.meta.id.clone()]);
        assert_eq!(
            ensure_machine(&press, &id("gym"), &[m], &ids, &clock()),
            None
        );
    }

    #[test]
    fn a_machine_in_another_gym_does_not_count() {
        let ids = SeqIdSource::new();
        let press = exercise("Leg press");
        let there = quick_machine(&id("other"), &press, &ids, &clock());
        let here = ensure_machine(
            &press,
            &id("gym"),
            std::slice::from_ref(&there),
            &ids,
            &clock(),
        )
        .unwrap();
        assert_eq!(here.gym, id("gym"));
        assert_eq!(here.name, "Leg press");
        let mut unlinked = here.clone();
        unlinked.exercises.clear();
        let second = ensure_machine(&press, &id("gym"), &[unlinked], &ids, &clock()).unwrap();
        assert_eq!(second.name, "Leg press 2");
    }

    #[test]
    fn a_starter_is_taken_from_the_library_by_its_name_or_a_search_word() {
        let starter = match_name("Leg press").unwrap();
        let mut german = exercise("Leg press");
        german.name = "Beinpresse".into();
        let both = [german.clone(), exercise("Leg press")];
        assert_eq!(library_exercise(starter, &both).unwrap().name, "Leg press");
        assert_eq!(
            library_exercise(starter, &[german]).unwrap().name,
            "Beinpresse"
        );
        assert_eq!(library_exercise(starter, &[exercise("Leg curl")]), None);
    }

    #[test]
    fn free_weights_need_no_machine() {
        let curl = exercise("Biceps curl");
        assert_eq!(curl.kind, ExerciseKind::Dumbbell);
        assert_eq!(
            ensure_machine(&curl, &id("gym"), &[], &SeqIdSource::new(), &clock()),
            None
        );
    }

    #[test]
    fn a_query_finds_starters_and_own_exercises_once() {
        let names = |list: PickList| match list {
            PickList::Found(entries) => entries.into_iter().map(|e| e.name).collect::<Vec<_>>(),
            PickList::Browse { .. } => panic!("expected a flat list"),
        };
        let starters: Vec<&str> = STARTERS
            .iter()
            .filter(|s| {
                s.name.to_lowercase().contains("leg")
                    || s.also.iter().any(|a| a.to_lowercase().contains("leg"))
            })
            .map(|s| s.name)
            .collect();
        let fresh = names(pick("Leg", &[], &[]));
        assert_eq!(fresh.len(), starters.len());
        assert!(starters.iter().all(|n| fresh.iter().any(|f| f == n)));
        let own = names(pick("leg", &[exercise("Leg press")], &[]));
        assert_eq!(own, fresh);
        // Names that start with the query come before those that only contain it.
        let curls = names(pick("barbell", &[], &[]));
        assert_eq!(curls[..2], ["Barbell curl", "Barbell row"]);
        let press = names(pick("row", &[], &[]));
        assert!(press.contains(&"Seated row".to_string()));
    }

    #[test]
    fn a_search_word_finds_after_the_names_and_says_so() {
        let found = |query: &str, own: &[Exercise]| match pick(query, own, &[]) {
            PickList::Found(entries) => entries,
            PickList::Browse { .. } => panic!("expected a flat list"),
        };
        let presses = found("beinpresse", &[]);
        assert_eq!(presses[0].name, "Leg press");
        assert_eq!(presses[0].also.as_deref(), Some("Beinpresse"));
        assert_eq!(found("adduktoren", &[])[0].name, "Hip adduction");
        let words: Vec<bool> = found("press", &[])
            .iter()
            .map(|e| e.also.is_some())
            .collect();
        assert!(words.is_sorted());
        assert!(words.contains(&false) && words.contains(&true));
        let mut own = exercise("Leg press");
        own.name = "Beinpresse".into();
        let names: Vec<String> = found("presse", &[own.clone()])
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert!(names.contains(&"Beinpresse".to_string()));
        assert!(!names.contains(&"Leg press".to_string()));
        assert_eq!(found("leg press", &[own])[0].name, "Leg press calf raise");
    }

    #[test]
    fn a_group_lists_own_exercises_and_then_the_starter_order() {
        let mut own = exercise("Bench press");
        own.name = "Zercher press".into();
        let mut picked = exercise("Push-up");
        picked.meta.id = id("picked");
        let PickList::Browse { groups, .. } = pick("", &[own, picked], &[]) else {
            panic!("expected groups");
        };
        let chest: Vec<&str> = groups[0].entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            chest[..6],
            [
                "Zercher press",
                "Bench press",
                "Incline bench press",
                "Chest press",
                "Dumbbell fly",
                "Push-up"
            ]
        );
    }

    #[test]
    fn recent_lists_what_was_done_newest_first() {
        let exercises = ["Leg press", "Leg curl", "Lat pulldown"].map(exercise);
        let sets = [
            set("Leg press", "me", 10, 8),
            set("Leg press", "me", 40, 12),
            set("Leg curl", "me", 30, 10),
            set("Lat pulldown", "me", 20, 9),
            set("Lat pulldown", "other", 90, 1),
        ];
        let PickList::Browse { recent, groups } = pick("", &exercises, &sets) else {
            panic!("expected groups");
        };
        let got: Vec<(&str, Option<u32>)> = recent
            .iter()
            .map(|e| (e.name.as_str(), e.last.and_then(|l| l.reps)))
            .collect();
        assert_eq!(
            got,
            [
                ("Leg press", Some(12)),
                ("Leg curl", Some(10)),
                ("Lat pulldown", Some(9))
            ]
        );
        let others: usize = groups.iter().map(|g| g.entries.len()).sum();
        assert_eq!(others, STARTERS.len() - 3);
        assert_eq!(groups[0].muscle.as_deref(), Some("chest"));
    }

    #[test]
    fn hip_adduction_counts_under_adductors() {
        let adduction = exercise("Hip adduction");
        let sets = [set("Hip adduction", "me", 10, 8)];
        let split = crate::trends::muscle_split(&sets, &[adduction]);
        assert_eq!(split.groups, vec![("adductors".to_string(), 1)]);
    }

    #[test]
    fn a_first_set_starts_near_twenty_kilograms() {
        let list = generate_kg(Grams::new(5_000), Grams::new(5_000), 30).unwrap();
        let input = PrefillInput {
            running: None,
            done_now: &[],
            last_time: &[],
            target_reps: 10,
            measure: Measure::Weight,
            first_weight: Some(first_weight(ExerciseKind::Machine, &list)),
        };
        assert_eq!(prefill(input), (10, Some(Load::Weight(Grams::new(20_000)))));
        assert_eq!(
            first_weight(ExerciseKind::Dumbbell, &list),
            Grams::new(5_000)
        );
        assert_eq!(first_weight(ExerciseKind::Other, &list), Grams::new(5_000));
    }
}
