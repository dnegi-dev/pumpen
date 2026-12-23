//! What "Delete training data" removes and changes (issue #330). The decision is made here
//! from the stored records; the storage adapter only carries it out.
//!
//! Workouts, sets and skips are always cleared. Two switches say whether machines and
//! exercises, and plans, stay. People, gyms, own muscle groups, own workout types and the app
//! settings are never touched.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::migration::StoreData;
use crate::plan::Plan;
use crate::record::{RecordId, Timestamp, stores};

/// The two switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keep {
    /// Machines with their codes and seat settings, and all exercises.
    pub machines: bool,
    pub plans: bool,
}

/// How many live records the clean-up removes; soft-deleted ones are not counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Removed {
    pub workouts: usize,
    pub sets: usize,
    pub machines: usize,
    pub exercises: usize,
    pub plans: usize,
}

/// What to do with the stores. Records that are removed are really removed.
#[derive(Debug, Clone, PartialEq)]
pub struct Cleanup {
    /// Stores that are emptied.
    pub clear: Vec<&'static str>,
    /// Single records to remove from the other stores.
    pub delete: Vec<(&'static str, RecordId)>,
    /// Records to write again, complete.
    pub change: Vec<(&'static str, Value)>,
    pub removed: Removed,
}

/// Decides the clean-up of `data` (every record, soft-deleted ones included).
///
/// `draft` is a plan that is being edited and not saved yet: when only plans are kept, its
/// exercises stay too, so that it can still be saved. Its machines are dropped with
/// [`without_machines`].
pub fn cleanup(data: &StoreData, draft: Option<&Plan>, keep: Keep, now: Timestamp) -> Cleanup {
    let mut clear = vec![stores::WORKOUTS, stores::SETS, stores::SKIPS];
    let mut delete = Vec::new();
    let mut change = Vec::new();
    let mut removed = Removed {
        workouts: live(data, stores::WORKOUTS).count(),
        sets: live(data, stores::SETS).count(),
        ..Removed::default()
    };
    if !keep.machines {
        clear.extend([stores::MACHINES, stores::MACHINE_SETTINGS]);
        removed.machines = live(data, stores::MACHINES).count();
    }
    if !keep.plans {
        clear.push(stores::PLANS);
        removed.plans = live(data, stores::PLANS).count();
    }
    match (keep.machines, keep.plans) {
        (true, _) => {}
        (false, false) => {
            clear.push(stores::EXERCISES);
            removed.exercises = live(data, stores::EXERCISES).count();
        }
        (false, true) => {
            let mut used: BTreeSet<&str> = live(data, stores::PLANS)
                .flat_map(steps)
                .filter_map(|step| step.get("exercise")?.as_str())
                .collect();
            used.extend(
                draft
                    .iter()
                    .flat_map(|plan| &plan.steps)
                    .map(|step| step.exercise.as_str()),
            );
            for exercise in records(data, stores::EXERCISES) {
                if let Some(id) = id_of(exercise)
                    && !used.contains(id)
                {
                    delete.push((stores::EXERCISES, RecordId::new(id)));
                    removed.exercises += usize::from(is_live(exercise));
                }
            }
            for plan in records(data, stores::PLANS) {
                if !is_live(plan) {
                    // Nobody sees it, and its steps would point to what is deleted now.
                    if let Some(id) = id_of(plan) {
                        delete.push((stores::PLANS, RecordId::new(id)));
                    }
                } else if steps(plan).any(|s| s.get("machine").is_some_and(|m| !m.is_null())) {
                    let mut plan = plan.clone();
                    for step in plan["steps"].as_array_mut().into_iter().flatten() {
                        if let Some(machine) = step.get_mut("machine") {
                            *machine = Value::Null;
                        }
                    }
                    plan["updated_at"] = Value::from(now.0);
                    change.push((stores::PLANS, plan));
                }
            }
        }
    }
    Cleanup {
        clear,
        delete,
        change,
        removed,
    }
}

/// `plan` with no machine on any step.
pub fn without_machines(plan: &Plan) -> Plan {
    let mut plan = plan.clone();
    for step in &mut plan.steps {
        step.machine = None;
    }
    plan
}

fn records<'a>(data: &'a StoreData, store: &str) -> impl Iterator<Item = &'a Value> {
    data.get(store).into_iter().flatten()
}

fn live<'a>(data: &'a StoreData, store: &str) -> impl Iterator<Item = &'a Value> {
    records(data, store).filter(|r| is_live(r))
}

fn is_live(record: &Value) -> bool {
    record.get("deleted_at").is_none_or(Value::is_null)
}

fn id_of(record: &Value) -> Option<&str> {
    record.get("id")?.as_str()
}

fn steps(plan: &Value) -> impl Iterator<Item = &Value> {
    plan.get("steps")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::PlanStep;
    use crate::record::RecordMeta;
    use serde_json::json;

    const BOTH: Keep = Keep {
        machines: true,
        plans: true,
    };
    const ONLY_MACHINES: Keep = Keep {
        machines: true,
        plans: false,
    };
    const ONLY_PLANS: Keep = Keep {
        machines: false,
        plans: true,
    };
    const NEITHER: Keep = Keep {
        machines: false,
        plans: false,
    };

    fn data() -> StoreData {
        let mut data = StoreData::new();
        for name in stores::ALL {
            data.insert(name.to_string(), vec![json!({"id": format!("{name}-1")})]);
        }
        let mut put = |name: &str, records: Vec<Value>| {
            data.insert(name.to_string(), records);
        };
        put(
            stores::WORKOUTS,
            vec![
                json!({"id": "w1"}),
                json!({"id": "w2", "deleted_at": null}),
                json!({"id": "w3", "deleted_at": 5}),
            ],
        );
        put(
            stores::SETS,
            vec![
                json!({"id": "s1"}),
                json!({"id": "s2", "deleted_at": 5}),
                json!({"id": "s3", "deleted_at": 5}),
            ],
        );
        put(
            stores::EXERCISES,
            vec![
                json!({"id": "used"}),
                json!({"id": "used-gone", "deleted_at": 5}),
                json!({"id": "old-plan-only"}),
                json!({"id": "unused"}),
                json!({"id": "unused-gone", "deleted_at": 5}),
                json!({"id": "drafted"}),
            ],
        );
        put(
            stores::MACHINES,
            vec![json!({"id": "m1"}), json!({"id": "m2", "deleted_at": 5})],
        );
        put(
            stores::PLANS,
            vec![
                json!({"id": "p1", "updated_at": 1, "name": "A", "extra": 7, "steps": [
                    {"exercise": "used", "machine": "m1", "target_sets": 3, "target_reps": 8},
                    {"exercise": "used-gone", "machine": null},
                ]}),
                json!({"id": "p2", "updated_at": 1, "steps": [{"exercise": "used"}]}),
                json!({"id": "p3", "deleted_at": 5, "steps": [
                    {"exercise": "old-plan-only", "machine": "m1"},
                ]}),
            ],
        );
        data
    }

    fn gone(ids: &[&str], store: &'static str) -> Vec<(&'static str, RecordId)> {
        ids.iter().map(|id| (store, RecordId::new(*id))).collect()
    }

    #[test]
    fn keeping_both_clears_only_the_training_data() {
        let result = cleanup(&data(), None, BOTH, Timestamp(9));
        assert_eq!(
            result.clear,
            [stores::WORKOUTS, stores::SETS, stores::SKIPS]
        );
        assert!(result.delete.is_empty() && result.change.is_empty());
        assert_eq!(
            result.removed,
            Removed {
                workouts: 2,
                sets: 1,
                ..Removed::default()
            }
        );
    }

    #[test]
    fn keeping_machines_also_clears_the_plans() {
        let result = cleanup(&data(), None, ONLY_MACHINES, Timestamp(9));
        assert_eq!(
            result.clear,
            [stores::WORKOUTS, stores::SETS, stores::SKIPS, stores::PLANS]
        );
        assert!(result.delete.is_empty() && result.change.is_empty());
        assert_eq!(
            result.removed,
            Removed {
                workouts: 2,
                sets: 1,
                plans: 2,
                ..Removed::default()
            }
        );
    }

    #[test]
    fn keeping_plans_keeps_their_exercises_and_drops_the_machines() {
        let result = cleanup(&data(), None, ONLY_PLANS, Timestamp(9));
        assert_eq!(
            result.clear,
            [
                stores::WORKOUTS,
                stores::SETS,
                stores::SKIPS,
                stores::MACHINES,
                stores::MACHINE_SETTINGS
            ]
        );
        let mut expected = gone(
            &["old-plan-only", "unused", "unused-gone", "drafted"],
            stores::EXERCISES,
        );
        expected.extend(gone(&["p3"], stores::PLANS));
        assert_eq!(result.delete, expected);
        // Only the plan that named a machine is written again, with everything else as it was.
        assert_eq!(
            result.change,
            [(
                stores::PLANS,
                json!({"id": "p1", "updated_at": 9, "name": "A", "extra": 7, "steps": [
                    {"exercise": "used", "machine": null, "target_sets": 3, "target_reps": 8},
                    {"exercise": "used-gone", "machine": null},
                ]})
            )]
        );
        assert_eq!(
            result.removed,
            Removed {
                workouts: 2,
                sets: 1,
                machines: 1,
                exercises: 3,
                plans: 0,
            }
        );
    }

    #[test]
    fn keeping_neither_clears_machines_exercises_and_plans() {
        let result = cleanup(&data(), None, NEITHER, Timestamp(9));
        assert_eq!(
            result.clear,
            [
                stores::WORKOUTS,
                stores::SETS,
                stores::SKIPS,
                stores::MACHINES,
                stores::MACHINE_SETTINGS,
                stores::PLANS,
                stores::EXERCISES
            ]
        );
        assert!(result.delete.is_empty() && result.change.is_empty());
        assert_eq!(
            result.removed,
            Removed {
                workouts: 2,
                sets: 1,
                machines: 1,
                exercises: 4,
                plans: 2,
            }
        );
    }

    #[test]
    fn people_gyms_and_settings_are_never_touched() {
        for keep in [BOTH, ONLY_MACHINES, ONLY_PLANS, NEITHER] {
            let result = cleanup(&data(), None, keep, Timestamp(9));
            let touched = result
                .clear
                .iter()
                .copied()
                .chain(result.delete.iter().map(|d| d.0))
                .chain(result.change.iter().map(|c| c.0));
            for store in touched {
                assert!(
                    ![
                        stores::PEOPLE,
                        stores::GYMS,
                        stores::APP_SETTINGS,
                        stores::WORKOUT_TYPES,
                        stores::MUSCLE_GROUPS
                    ]
                    .contains(&store),
                    "{keep:?} {store}"
                );
            }
        }
    }

    fn draft() -> Plan {
        Plan {
            meta: RecordMeta::new(RecordId::new("d"), Timestamp(1)),
            name: "Draft".to_string(),
            steps: vec![PlanStep {
                exercise: RecordId::new("drafted"),
                machine: Some(RecordId::new("m1")),
                target_sets: 3,
                target_reps: 8,
                target_weight: None,
                target_seconds: None,
            }],
            workout_type: None,
        }
    }

    #[test]
    fn an_unsaved_draft_keeps_its_exercises_when_plans_stay() {
        let result = cleanup(&data(), Some(&draft()), ONLY_PLANS, Timestamp(9));
        let drafted = (stores::EXERCISES, RecordId::new("drafted"));
        assert!(!result.delete.contains(&drafted));
        assert_eq!(result.removed.exercises, 2);
        assert_eq!(without_machines(&draft()).steps[0].machine, None);
    }

    #[test]
    fn empty_stores_remove_nothing() {
        let result = cleanup(&StoreData::new(), None, NEITHER, Timestamp(9));
        assert_eq!(result.removed, Removed::default());
        assert!(result.delete.is_empty() && result.change.is_empty());
    }
}
