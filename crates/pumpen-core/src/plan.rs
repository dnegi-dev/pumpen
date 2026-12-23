//! Plans: reusable ordered lists of exercises with targets. Owned by task #35, see ADR 0008.

use serde::{Deserialize, Serialize};

use crate::ports::{Clock, IdSource};
use crate::record::{Record, RecordId, RecordMeta, stores};
use crate::units::Grams;

/// Why a plan operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// The name is empty after trimming.
    EmptyName,
    /// The plan has no steps.
    NoSteps,
    /// A target of a step is below 1.
    ZeroTarget,
    /// A step index is outside the plan.
    IndexOutOfRange(usize),
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlanError::EmptyName => f.write_str("plan name must not be empty"),
            PlanError::NoSteps => f.write_str("plan needs at least one step"),
            PlanError::ZeroTarget => f.write_str("targets must be at least 1"),
            PlanError::IndexOutOfRange(i) => write!(f, "step index {i} is outside the plan"),
        }
    }
}

impl std::error::Error for PlanError {}

/// One exercise of a plan with its targets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanStep {
    pub exercise: RecordId,
    #[serde(default)]
    pub machine: Option<RecordId>,
    pub target_sets: u32,
    pub target_reps: u32,
    /// The weight to start with for someone who never did the exercise.
    #[serde(default)]
    pub target_weight: Option<Grams>,
    /// How long a timed exercise is meant to take, per set. Its `target_reps` is not used.
    #[serde(default)]
    pub target_seconds: Option<u32>,
}

/// A reusable ordered list of exercises. Workouts copy its steps when they start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub name: String,
    #[serde(default)]
    pub steps: Vec<PlanStep>,
    /// The workout type: a built-in key or the id of an own type, see [`crate::workout_type`].
    /// `None` for no type, also for plans saved before types existed.
    #[serde(default)]
    pub workout_type: Option<String>,
}

impl Record for Plan {
    const STORE: &'static str = stores::PLANS;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

fn check_step(step: &PlanStep) -> Result<(), PlanError> {
    if step.target_sets == 0 || step.target_reps == 0 {
        Err(PlanError::ZeroTarget)
    } else {
        Ok(())
    }
}

fn check(name: &str, steps: &[PlanStep]) -> Result<(), PlanError> {
    if name.trim().is_empty() {
        return Err(PlanError::EmptyName);
    }
    if steps.is_empty() {
        return Err(PlanError::NoSteps);
    }
    steps.iter().try_for_each(check_step)
}

/// Checks the plan's rules: a non-empty name, at least one step, and targets of at least 1.
pub fn validate(plan: &Plan) -> Result<(), PlanError> {
    check(&plan.name, &plan.steps)
}

/// A new valid plan. The name is trimmed; the caller saves the result.
pub fn create(
    name: &str,
    steps: Vec<PlanStep>,
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Result<Plan, PlanError> {
    check(name, &steps)?;
    Ok(Plan {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        name: name.trim().to_string(),
        steps,
        workout_type: None,
    })
}

/// Appends a step at the end. Its targets must be at least 1.
pub fn add_step(plan: &mut Plan, step: PlanStep, clock: &dyn Clock) -> Result<(), PlanError> {
    check_step(&step)?;
    plan.steps.push(step);
    plan.meta.touch(clock.now());
    Ok(())
}

/// Removes the step at `index` and returns it.
pub fn remove_step(
    plan: &mut Plan,
    index: usize,
    clock: &dyn Clock,
) -> Result<PlanStep, PlanError> {
    if index >= plan.steps.len() {
        return Err(PlanError::IndexOutOfRange(index));
    }
    let step = plan.steps.remove(index);
    plan.meta.touch(clock.now());
    Ok(step)
}

/// Moves the step at `from` so that it ends up at index `to`; the other steps keep their order.
pub fn move_step(
    plan: &mut Plan,
    from: usize,
    to: usize,
    clock: &dyn Clock,
) -> Result<(), PlanError> {
    let len = plan.steps.len();
    if from >= len {
        return Err(PlanError::IndexOutOfRange(from));
    }
    if to >= len {
        return Err(PlanError::IndexOutOfRange(to));
    }
    let step = plan.steps.remove(from);
    plan.steps.insert(to, step);
    plan.meta.touch(clock.now());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Timestamp;
    use crate::testing::{FixedClock, SeqIdSource};

    fn step(exercise: &str) -> PlanStep {
        PlanStep {
            exercise: RecordId::new(exercise),
            machine: None,
            target_sets: 3,
            target_reps: 10,
            target_weight: None,
            target_seconds: None,
        }
    }

    fn plan(steps: Vec<PlanStep>) -> Plan {
        Plan {
            meta: RecordMeta::new(RecordId::new("p1"), Timestamp(1)),
            name: "Push".into(),
            steps,
            workout_type: None,
        }
    }

    fn exercises(plan: &Plan) -> Vec<&str> {
        plan.steps.iter().map(|s| s.exercise.as_str()).collect()
    }

    #[test]
    fn validate_rejects_empty_name_no_steps_and_zero_targets() {
        let mut p = plan(vec![step("a")]);
        assert_eq!(validate(&p), Ok(()));
        p.name = "  ".into();
        assert_eq!(validate(&p), Err(PlanError::EmptyName));
        p.name = "Push".into();
        p.steps.clear();
        assert_eq!(validate(&p), Err(PlanError::NoSteps));
        let mut zero_sets = step("a");
        zero_sets.target_sets = 0;
        assert_eq!(validate(&plan(vec![zero_sets])), Err(PlanError::ZeroTarget));
        let mut zero_reps = step("a");
        zero_reps.target_reps = 0;
        assert_eq!(validate(&plan(vec![zero_reps])), Err(PlanError::ZeroTarget));
    }

    #[test]
    fn create_trims_name_and_validates_before_use() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let p = create("  Legs ", vec![step("squat")], &ids, &clock).unwrap();
        assert_eq!(p.name, "Legs");
        assert_eq!(p.meta.id, RecordId::new("id-1"));
        assert_eq!(p.meta.updated_at, Timestamp(5));
        assert_eq!(
            create("", vec![step("squat")], &ids, &clock),
            Err(PlanError::EmptyName)
        );
        assert_eq!(
            create("Legs", vec![], &ids, &clock),
            Err(PlanError::NoSteps)
        );
    }

    #[test]
    fn add_step_appends_and_rejects_zero_targets() {
        let clock = FixedClock::new(Timestamp(7));
        let mut p = plan(vec![step("a")]);
        add_step(&mut p, step("b"), &clock).unwrap();
        assert_eq!(exercises(&p), ["a", "b"]);
        assert_eq!(p.meta.updated_at, Timestamp(7));
        let mut bad = step("c");
        bad.target_reps = 0;
        assert_eq!(add_step(&mut p, bad, &clock), Err(PlanError::ZeroTarget));
        assert_eq!(exercises(&p), ["a", "b"]);
    }

    #[test]
    fn remove_step_returns_the_step_and_checks_index() {
        let clock = FixedClock::new(Timestamp(7));
        let mut p = plan(vec![step("a"), step("b"), step("c")]);
        let removed = remove_step(&mut p, 1, &clock).unwrap();
        assert_eq!(removed.exercise, RecordId::new("b"));
        assert_eq!(exercises(&p), ["a", "c"]);
        assert_eq!(
            remove_step(&mut p, 2, &clock),
            Err(PlanError::IndexOutOfRange(2))
        );
    }

    #[test]
    fn move_step_reorders_and_keeps_the_others_in_order() {
        let clock = FixedClock::new(Timestamp(7));
        let mut p = plan(vec![step("a"), step("b"), step("c"), step("d")]);
        move_step(&mut p, 0, 2, &clock).unwrap();
        assert_eq!(exercises(&p), ["b", "c", "a", "d"]);
        move_step(&mut p, 3, 0, &clock).unwrap();
        assert_eq!(exercises(&p), ["d", "b", "c", "a"]);
        assert_eq!(
            move_step(&mut p, 0, 4, &clock),
            Err(PlanError::IndexOutOfRange(4))
        );
        assert_eq!(
            move_step(&mut p, 4, 0, &clock),
            Err(PlanError::IndexOutOfRange(4))
        );
    }

    #[test]
    fn the_type_is_kept_and_an_old_plan_loads_without_one() {
        let mut p = plan(vec![step("a")]);
        p.workout_type = Some("push".into());
        let back: Plan = serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
        assert_eq!(back.workout_type.as_deref(), Some("push"));
        let old = serde_json::json!({
            "id": "p0", "updated_at": 1, "name": "Old",
            "steps": [{"exercise": "e1", "target_sets": 3, "target_reps": 10}]
        });
        let old: Plan = serde_json::from_value(old).unwrap();
        assert_eq!(old.workout_type, None);
    }

    #[test]
    fn planned_weight_and_time_survive_and_old_plans_have_none() {
        let mut p = plan(vec![step("a"), step("bike")]);
        p.steps[0].target_weight = Some(Grams::new(30_000));
        p.steps[1].target_seconds = Some(600);
        let back: Plan = serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
        assert_eq!(back, p);
        let old = serde_json::json!({"exercise": "e", "target_sets": 3, "target_reps": 10});
        let old: PlanStep = serde_json::from_value(old).unwrap();
        assert_eq!((old.target_weight, old.target_seconds), (None, None));
    }

    #[test]
    fn plan_serde_round_trip() {
        let mut p = plan(vec![PlanStep {
            exercise: RecordId::new("e1"),
            machine: Some(RecordId::new("m1")),
            target_sets: 4,
            target_reps: 8,
            target_weight: None,
            target_seconds: None,
        }]);
        p.meta.soft_delete(Timestamp(9));
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!(json["id"], "p1");
        assert_eq!(json["deleted_at"], 9);
        assert_eq!(json["steps"][0]["machine"], "m1");
        let back: Plan = serde_json::from_value(json).unwrap();
        assert_eq!(back, p);
        assert_eq!(Plan::STORE, stores::PLANS);
    }
}
