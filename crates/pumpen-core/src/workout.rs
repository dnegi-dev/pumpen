//! Workouts and participants, and skips. Owned by task #35, see ADR 0008.

use serde::{Deserialize, Serialize};

use crate::exercise::Exercise;
use crate::kinds::ExerciseKind;
use crate::logging::Set;
use crate::plan::{Plan, PlanStep};
use crate::ports::{Clock, IdSource};
use crate::record::{Record, RecordId, RecordMeta, Timestamp, stores};
use crate::units::Grams;

/// Why a workout operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkoutError {
    /// The workout has ended, so it can no longer change.
    Ended,
    /// The person is already active in the workout.
    AlreadyActive(RecordId),
    /// The person is not active in the workout.
    NotActive(RecordId),
    /// The person has never been in this workout.
    UnknownPerson(RecordId),
    /// The step is not part of this workout.
    UnknownStep(RecordId),
    /// A target is below 1.
    ZeroTarget,
    /// The step has live sets, so it cannot be removed.
    StepHasSets(RecordId),
}

impl std::fmt::Display for WorkoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkoutError::Ended => f.write_str("the workout has ended"),
            WorkoutError::AlreadyActive(p) => {
                write!(f, "person {} is already in the workout", p.as_str())
            }
            WorkoutError::NotActive(p) => {
                write!(f, "person {} is not in the workout", p.as_str())
            }
            WorkoutError::UnknownPerson(p) => {
                write!(f, "person {} has never been in this workout", p.as_str())
            }
            WorkoutError::UnknownStep(s) => {
                write!(f, "step {} is not part of this workout", s.as_str())
            }
            WorkoutError::ZeroTarget => f.write_str("targets must be at least 1"),
            WorkoutError::StepHasSets(s) => {
                write!(f, "step {} has sets and cannot be removed", s.as_str())
            }
        }
    }
}

impl std::error::Error for WorkoutError {}

/// One exercise of a workout. Copied from a plan step, or added ad hoc.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub id: RecordId,
    pub exercise: RecordId,
    #[serde(default)]
    pub machine: Option<RecordId>,
    pub target_sets: u32,
    pub target_reps: u32,
    /// Copied from the plan step, see [`PlanStep::target_weight`].
    #[serde(default)]
    pub target_weight: Option<Grams>,
    /// Copied from the plan step, see [`PlanStep::target_seconds`].
    #[serde(default)]
    pub target_seconds: Option<u32>,
    /// The exercise this step replaced at this gym. `None` for a step as planned.
    #[serde(default)]
    pub replaces: Option<RecordId>,
}

impl Step {
    /// The planned weight, unless the exercise of the step was replaced.
    pub fn planned_weight(&self) -> Option<Grams> {
        self.target_weight.filter(|_| self.replaces.is_none())
    }

    /// The planned length in seconds, unless the exercise of the step was replaced.
    pub fn planned_seconds(&self) -> Option<u32> {
        self.target_seconds.filter(|_| self.replaces.is_none())
    }
}

/// A person's stay in a workout. A person who leaves and joins again gets a new entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Participant {
    pub person: RecordId,
    pub joined_at: Timestamp,
    #[serde(default)]
    pub left_at: Option<Timestamp>,
}

/// One session at a gym, with its own steps and participants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workout {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub gym: RecordId,
    #[serde(default)]
    pub plan: Option<RecordId>,
    #[serde(default)]
    pub steps: Vec<Step>,
    #[serde(default)]
    pub participants: Vec<Participant>,
    pub started_at: Timestamp,
    #[serde(default)]
    pub ended_at: Option<Timestamp>,
}

impl Record for Workout {
    const STORE: &'static str = stores::WORKOUTS;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

impl Workout {
    /// A new running workout. Its steps are copies of the plan's steps with new ids, so later
    /// edits to the plan do not change it. The group joins at the start, in the given order;
    /// a person listed twice joins once. `machines` holds the machine per plan step, as
    /// [`crate::adapt::resolve`] gives it: a plan step's own machine is never copied, so a machine
    /// of another gym cannot end up in the workout. A missing entry means no machine.
    pub fn start(
        gym: RecordId,
        plan: Option<&Plan>,
        machines: &[Option<RecordId>],
        group: &[RecordId],
        ids: &dyn IdSource,
        clock: &dyn Clock,
    ) -> Workout {
        let now = clock.now();
        let steps = plan.map_or_else(Vec::new, |plan| {
            plan.steps
                .iter()
                .enumerate()
                .map(|(i, s)| Step {
                    id: ids.new_id(),
                    exercise: s.exercise.clone(),
                    machine: machines.get(i).cloned().flatten(),
                    target_sets: s.target_sets,
                    target_reps: s.target_reps,
                    target_weight: s.target_weight,
                    target_seconds: s.target_seconds,
                    replaces: None,
                })
                .collect()
        });
        let mut workout = Workout {
            meta: RecordMeta::new(ids.new_id(), now),
            gym,
            plan: plan.map(|p| p.meta.id.clone()),
            steps,
            participants: Vec::new(),
            started_at: now,
            ended_at: None,
        };
        for person in group {
            if !workout.is_active(person) {
                workout.enter(person.clone(), now);
            }
        }
        workout
    }

    /// Whether the workout has not ended.
    pub fn is_running(&self) -> bool {
        self.ended_at.is_none()
    }

    /// Active participants in join order.
    pub fn active_participants(&self) -> Vec<&RecordId> {
        self.participants
            .iter()
            .filter(|p| p.left_at.is_none())
            .map(|p| &p.person)
            .collect()
    }

    /// Adds an ad-hoc step at the end. A plan step is added the same way, with its targets.
    pub fn add_step(
        &mut self,
        step: PlanStep,
        ids: &dyn IdSource,
        clock: &dyn Clock,
    ) -> Result<(), WorkoutError> {
        self.ensure_running()?;
        if step.target_sets == 0 || step.target_reps == 0 {
            return Err(WorkoutError::ZeroTarget);
        }
        self.steps.push(Step {
            id: ids.new_id(),
            exercise: step.exercise,
            machine: step.machine,
            target_sets: step.target_sets,
            target_reps: step.target_reps,
            target_weight: step.target_weight,
            target_seconds: step.target_seconds,
            replaces: None,
        });
        self.meta.touch(clock.now());
        Ok(())
    }

    /// Removes a step; the other steps keep their order. `sets` are the sets of the workout
    /// (sets of other workouts and deleted sets are ignored). Errors if the workout has ended,
    /// the step is not part of it, or the step has a live set.
    pub fn remove_step(
        &mut self,
        step: &RecordId,
        sets: &[Set],
        clock: &dyn Clock,
    ) -> Result<(), WorkoutError> {
        self.ensure_running()?;
        let index = self
            .steps
            .iter()
            .position(|s| &s.id == step)
            .ok_or_else(|| WorkoutError::UnknownStep(step.clone()))?;
        if step_has_sets(sets, &self.meta.id, step) {
            return Err(WorkoutError::StepHasSets(step.clone()));
        }
        self.steps.remove(index);
        self.meta.touch(clock.now());
        Ok(())
    }

    /// The step that already trains `exercise` on `machine` (`None` for no machine), if any.
    pub fn step_for(&self, exercise: &RecordId, machine: Option<&RecordId>) -> Option<&Step> {
        self.steps
            .iter()
            .find(|s| &s.exercise == exercise && s.machine.as_ref() == machine)
    }

    /// Adds a person as an active participant. Errors if the person is already active.
    /// After leaving, a person may join again, which creates a second entry.
    pub fn join(&mut self, person: RecordId, clock: &dyn Clock) -> Result<(), WorkoutError> {
        self.ensure_running()?;
        if self.is_active(&person) {
            return Err(WorkoutError::AlreadyActive(person));
        }
        self.enter(person, clock.now());
        Ok(())
    }

    /// Ends the active participant's stay now. Errors if the person is not active.
    pub fn leave(&mut self, person: &RecordId, clock: &dyn Clock) -> Result<(), WorkoutError> {
        self.ensure_running()?;
        let now = clock.now();
        let entry = self
            .participants
            .iter_mut()
            .find(|p| p.left_at.is_none() && &p.person == person)
            .ok_or_else(|| WorkoutError::NotActive(person.clone()))?;
        entry.left_at = Some(now);
        self.meta.touch(now);
        Ok(())
    }

    /// Ends the workout now. Active participants leave at the same time.
    pub fn end(&mut self, clock: &dyn Clock) -> Result<(), WorkoutError> {
        self.end_at(clock.now(), clock)
    }

    /// Ends the workout at `at` (never before it started): `ended_at` and every open `left_at`
    /// are set to it, `updated_at` to the clock's now.
    pub fn end_at(&mut self, at: Timestamp, clock: &dyn Clock) -> Result<(), WorkoutError> {
        self.ensure_running()?;
        let at = at.max(self.started_at);
        for entry in self.participants.iter_mut().filter(|p| p.left_at.is_none()) {
            entry.left_at = Some(at);
        }
        self.ended_at = Some(at);
        self.meta.touch(clock.now());
        Ok(())
    }

    /// The newest time anything happened in the workout: its start, joins and leaves, and the
    /// start and stop of its live sets.
    pub fn last_activity(&self, sets: &[Set]) -> Timestamp {
        let participants = self
            .participants
            .iter()
            .flat_map(|p| [Some(p.joined_at), p.left_at]);
        let own_sets = sets
            .iter()
            .filter(|s| s.workout == self.meta.id && !s.meta.is_deleted())
            .flat_map(|s| [Some(s.started_at), s.stopped_at]);
        participants
            .chain(own_sets)
            .flatten()
            .fold(self.started_at, Timestamp::max)
    }

    fn ensure_running(&self) -> Result<(), WorkoutError> {
        if self.is_running() {
            Ok(())
        } else {
            Err(WorkoutError::Ended)
        }
    }

    fn is_active(&self, person: &RecordId) -> bool {
        self.participants
            .iter()
            .any(|p| p.left_at.is_none() && &p.person == person)
    }

    fn has_been_in(&self, person: &RecordId) -> bool {
        self.participants.iter().any(|p| &p.person == person)
    }

    fn enter(&mut self, person: RecordId, now: Timestamp) {
        self.participants.push(Participant {
            person,
            joined_at: now,
            left_at: None,
        });
        self.meta.touch(now);
    }
}

/// A person skips a step of a workout. The person then moves on; the others are not affected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skip {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub workout: RecordId,
    pub person: RecordId,
    pub step: RecordId,
}

impl Record for Skip {
    const STORE: &'static str = stores::SKIPS;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

/// The live skips of one person in one workout.
pub fn skips_of<'a>(skips: &'a [Skip], workout: &RecordId, person: &RecordId) -> Vec<&'a Skip> {
    skips
        .iter()
        .filter(|s| !s.meta.is_deleted() && &s.workout == workout && &s.person == person)
        .collect()
}

/// A skip of `step` by `person` in `workout`. If a live skip for the same triple already
/// exists in `existing_skips`, that skip is returned instead of a new one. The caller saves
/// the result. Errors if the person was never in the workout or the step is not in it.
pub fn skip(
    workout: &Workout,
    person: &RecordId,
    step: &RecordId,
    existing_skips: &[Skip],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Result<Skip, WorkoutError> {
    if !workout.has_been_in(person) {
        return Err(WorkoutError::UnknownPerson(person.clone()));
    }
    if !workout.steps.iter().any(|s| &s.id == step) {
        return Err(WorkoutError::UnknownStep(step.clone()));
    }
    let existing = existing_skips.iter().find(|s| {
        !s.meta.is_deleted()
            && s.workout == workout.meta.id
            && &s.person == person
            && &s.step == step
    });
    if let Some(found) = existing {
        return Ok(found.clone());
    }
    ensure_running(workout)?;
    Ok(Skip {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        workout: workout.meta.id.clone(),
        person: person.clone(),
        step: step.clone(),
    })
}

/// Whether `step` of `workout` has a live (not deleted) set in `sets`.
pub fn step_has_sets(sets: &[Set], workout: &RecordId, step: &RecordId) -> bool {
    sets.iter()
        .any(|s| !s.meta.is_deleted() && &s.workout == workout && &s.step == step)
}

fn ensure_running(workout: &Workout) -> Result<(), WorkoutError> {
    if workout.is_running() {
        Ok(())
    } else {
        Err(WorkoutError::Ended)
    }
}

/// The targets of a step added during a workout: the number of sets of the last session and
/// the reps of its first set (at least 1 each), else `default` (sets, reps). `last` is the
/// stopped sets of the person and exercise in their most recent other workout.
pub fn targets_from_last(last: &[&Set], default: (u32, u32)) -> (u32, u32) {
    if last.is_empty() {
        return default;
    }
    let sets = u32::try_from(last.len()).unwrap_or(u32::MAX).max(1);
    let reps = last
        .iter()
        .find_map(|s| s.reps)
        .filter(|r| *r >= 1)
        .unwrap_or(default.1);
    (sets, reps)
}

/// The exercises that can be added without a machine: live ones whose kind is not Machine.
pub fn free_exercises(exercises: &[Exercise]) -> Vec<&Exercise> {
    exercises
        .iter()
        .filter(|e| !e.meta.is_deleted() && e.kind != ExerciseKind::Machine)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FixedClock, SeqIdSource};

    fn done_set(reps: Option<u32>, at: i64) -> Set {
        Set {
            meta: RecordMeta::new(id(&format!("set-{at}")), Timestamp(at)),
            workout: id("old"),
            person: id("p"),
            step: id("s"),
            exercise: id("e"),
            machine: None,
            reps,
            weight: None,
            level: None,
            settings: Default::default(),
            started_at: Timestamp(at),
            stopped_at: Some(Timestamp(at + 1)),
        }
    }

    #[test]
    fn an_added_step_starts_with_the_sets_of_the_last_session() {
        let sets = [done_set(Some(8), 1), done_set(Some(6), 2)];
        let last: Vec<&Set> = sets.iter().collect();
        assert_eq!(targets_from_last(&last, (3, 10)), (2, 8));
        assert_eq!(targets_from_last(&[], (3, 10)), (3, 10));
        let zero = [done_set(Some(0), 1)];
        let last: Vec<&Set> = zero.iter().collect();
        assert_eq!(targets_from_last(&last, (3, 10)), (1, 10));
        let none = [done_set(None, 1)];
        let last: Vec<&Set> = none.iter().collect();
        assert_eq!(targets_from_last(&last, (3, 10)), (1, 10));
    }

    #[test]
    fn a_step_is_found_by_exercise_and_machine() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(1)));
        let mut w = Workout::start(id("gym-1"), None, &[], &[], &ids, &clock);
        let step = |e: &str, m: Option<&str>| PlanStep {
            exercise: id(e),
            machine: m.map(id),
            target_sets: 3,
            target_reps: 10,
            target_weight: None,
            target_seconds: None,
        };
        w.add_step(step("press", Some("m1")), &ids, &clock).unwrap();
        w.add_step(step("curl", None), &ids, &clock).unwrap();
        assert!(w.step_for(&id("press"), Some(&id("m1"))).is_some());
        assert!(w.step_for(&id("press"), Some(&id("m2"))).is_none());
        assert!(w.step_for(&id("press"), None).is_none());
        assert!(w.step_for(&id("curl"), None).is_some());
    }

    #[test]
    fn only_live_exercises_without_a_machine_kind_are_free() {
        let exercise = |name: &str, kind, deleted: bool| {
            let mut meta = RecordMeta::new(id(name), Timestamp(1));
            if deleted {
                meta.deleted_at = Some(Timestamp(2));
            }
            Exercise {
                meta,
                name: name.into(),
                kind,
                measure: crate::kinds::Measure::Weight,
                aliases: vec![],
                muscles: vec![],
                workout_types: vec![],
            }
        };
        let all = [
            exercise("press", ExerciseKind::Machine, false),
            exercise("curl", ExerciseKind::Dumbbell, false),
            exercise("squat", ExerciseKind::Barbell, false),
            exercise("plank", ExerciseKind::Other, false),
            exercise("gone", ExerciseKind::Other, true),
        ];
        let names: Vec<&str> = free_exercises(&all)
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(names, ["curl", "squat", "plank"]);
    }

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn plan_step(exercise: &str) -> PlanStep {
        PlanStep {
            exercise: id(exercise),
            machine: None,
            target_sets: 3,
            target_reps: 10,
            target_weight: None,
            target_seconds: None,
        }
    }

    fn plan_with(steps: Vec<PlanStep>) -> Plan {
        Plan {
            meta: RecordMeta::new(id("plan-1"), Timestamp(1)),
            name: "Push".into(),
            steps,
            workout_type: None,
        }
    }

    fn start_with_group(plan: Option<&Plan>, group: &[RecordId]) -> (Workout, SeqIdSource) {
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(Timestamp(100));
        let machines = vec![None; plan.map_or(0, |p| p.steps.len())];
        (
            Workout::start(id("gym-1"), plan, &machines, group, &ids, &clock),
            ids,
        )
    }

    #[test]
    fn start_copies_the_planned_weight_and_time_until_the_exercise_is_replaced() {
        let mut plan = plan_with(vec![plan_step("a"), plan_step("bike")]);
        plan.steps[0].target_weight = Some(Grams::new(30_000));
        plan.steps[1].target_seconds = Some(600);
        let (workout, _) = start_with_group(Some(&plan), &[]);
        let mut step = workout.steps[0].clone();
        assert_eq!(step.planned_weight(), Some(Grams::new(30_000)));
        assert_eq!(workout.steps[1].planned_seconds(), Some(600));
        step.replaces = Some(id("a"));
        assert_eq!(step.planned_weight(), None);
    }

    #[test]
    fn a_workout_saved_without_planned_values_loads() {
        let old = serde_json::json!({
            "id": "w", "updated_at": 1, "gym": "g", "started_at": 1,
            "steps": [{"id": "s", "exercise": "e", "target_sets": 3, "target_reps": 10}]
        });
        let old: Workout = serde_json::from_value(old).unwrap();
        assert_eq!(old.steps[0].target_weight, None);
        assert_eq!(old.steps[0].target_seconds, None);
    }

    #[test]
    fn start_copies_plan_steps_and_later_plan_edits_do_not_change_it() {
        let mut plan = plan_with(vec![plan_step("a"), plan_step("b"), plan_step("c")]);
        let (workout, _) = start_with_group(Some(&plan), &[]);
        assert_eq!(workout.plan, Some(id("plan-1")));
        assert_eq!(workout.steps.len(), 3);
        assert_ne!(workout.steps[0].id, workout.steps[1].id);

        plan.steps.clear();
        plan.steps.push(plan_step("z"));
        assert_eq!(workout.steps.len(), 3);
        assert_eq!(workout.steps[0].exercise, id("a"));
        assert_eq!(workout.steps[2].exercise, id("c"));
    }

    #[test]
    fn start_takes_the_resolved_machines_never_the_plan_steps_own() {
        let mut step = plan_step("a");
        step.machine = Some(id("machine-elsewhere"));
        let plan = plan_with(vec![step, plan_step("b"), plan_step("c")]);
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(100)));
        let resolved = [None, Some(id("here"))];
        let w = Workout::start(id("gym-1"), Some(&plan), &resolved, &[], &ids, &clock);
        assert_eq!(w.steps[0].machine, None);
        assert_eq!(w.steps[1].machine, Some(id("here")));
        assert_eq!(w.steps[2].machine, None);
        assert!(w.steps.iter().all(|s| s.replaces.is_none()));
    }

    #[test]
    fn a_workout_saved_without_replaces_still_loads() {
        let json = serde_json::json!({
            "id": "w1", "updated_at": 1, "gym": "g", "started_at": 1,
            "steps": [{"id": "s1", "exercise": "e1", "target_sets": 3, "target_reps": 10}]
        });
        let w: Workout = serde_json::from_value(json).unwrap();
        assert_eq!(w.steps[0].replaces, None);
    }

    #[test]
    fn start_without_plan_has_no_steps_and_add_step_appends_in_order() {
        let (mut workout, ids) = start_with_group(None, &[]);
        assert!(workout.steps.is_empty());
        assert_eq!(workout.plan, None);
        let clock = FixedClock::new(Timestamp(101));
        workout.add_step(plan_step("a"), &ids, &clock).unwrap();
        workout.add_step(plan_step("b"), &ids, &clock).unwrap();
        let order: Vec<&str> = workout.steps.iter().map(|s| s.exercise.as_str()).collect();
        assert_eq!(order, ["a", "b"]);
    }

    #[test]
    fn add_step_rejects_zero_targets_and_ended_workouts() {
        let (mut workout, ids) = start_with_group(None, &[]);
        let clock = FixedClock::new(Timestamp(101));
        let mut bad = plan_step("a");
        bad.target_sets = 0;
        assert_eq!(
            workout.add_step(bad, &ids, &clock),
            Err(WorkoutError::ZeroTarget)
        );
        workout.end(&clock).unwrap();
        assert_eq!(
            workout.add_step(plan_step("b"), &ids, &clock),
            Err(WorkoutError::Ended)
        );
    }

    #[test]
    fn group_joins_at_start_and_late_joiner_is_listed_in_join_order() {
        let (mut workout, _) = start_with_group(None, &[id("a"), id("b")]);
        let clock = FixedClock::new(Timestamp(200));
        workout.join(id("c"), &clock).unwrap();
        let active: Vec<&str> = workout
            .active_participants()
            .iter()
            .map(|p| p.as_str())
            .collect();
        assert_eq!(active, ["a", "b", "c"]);

        workout.leave(&id("a"), &clock).unwrap();
        let active: Vec<&str> = workout
            .active_participants()
            .iter()
            .map(|p| p.as_str())
            .collect();
        assert_eq!(active, ["b", "c"]);
        assert_eq!(workout.participants[0].left_at, Some(Timestamp(200)));
    }

    #[test]
    fn start_ignores_a_person_listed_twice() {
        let (workout, _) = start_with_group(None, &[id("a"), id("a")]);
        assert_eq!(workout.participants.len(), 1);
    }

    #[test]
    fn join_errors_when_active_and_rejoin_after_leave_creates_second_entry() {
        let (mut workout, _) = start_with_group(None, &[id("a")]);
        let clock = FixedClock::new(Timestamp(300));
        assert_eq!(
            workout.join(id("a"), &clock),
            Err(WorkoutError::AlreadyActive(id("a")))
        );
        workout.leave(&id("a"), &clock).unwrap();
        assert_eq!(
            workout.leave(&id("a"), &clock),
            Err(WorkoutError::NotActive(id("a")))
        );
        workout.join(id("a"), &clock).unwrap();
        assert_eq!(workout.participants.len(), 2);
        assert_eq!(workout.active_participants(), [&id("a")]);
    }

    #[test]
    fn end_closes_active_participants_and_stops_the_workout() {
        let (mut workout, _) = start_with_group(None, &[id("a"), id("b")]);
        assert!(workout.is_running());
        let clock = FixedClock::new(Timestamp(400));
        workout.end(&clock).unwrap();
        assert!(!workout.is_running());
        assert_eq!(workout.ended_at, Some(Timestamp(400)));
        assert!(workout.active_participants().is_empty());
        assert_eq!(workout.end(&clock), Err(WorkoutError::Ended));
        assert_eq!(workout.join(id("c"), &clock), Err(WorkoutError::Ended));
    }

    #[test]
    fn skip_is_per_person_and_idempotent() {
        let plan = plan_with(vec![plan_step("a"), plan_step("b"), plan_step("c")]);
        let (workout, ids) = start_with_group(Some(&plan), &[id("A"), id("B")]);
        let clock = FixedClock::new(Timestamp(500));
        let step2 = workout.steps[1].id.clone();

        let first = skip(&workout, &id("A"), &step2, &[], &ids, &clock).unwrap();
        assert_eq!(first.workout, workout.meta.id);
        assert_eq!(first.person, id("A"));
        assert_eq!(first.step, step2);

        let saved = vec![first.clone()];
        let again = skip(&workout, &id("A"), &step2, &saved, &ids, &clock).unwrap();
        assert_eq!(again, first);

        assert_eq!(skips_of(&saved, &workout.meta.id, &id("A")).len(), 1);
        assert!(skips_of(&saved, &workout.meta.id, &id("B")).is_empty());
    }

    #[test]
    fn skip_errors_for_person_or_step_not_in_workout() {
        let plan = plan_with(vec![plan_step("a")]);
        let (workout, ids) = start_with_group(Some(&plan), &[id("A")]);
        let clock = FixedClock::new(Timestamp(500));
        let step = workout.steps[0].id.clone();
        assert_eq!(
            skip(&workout, &id("X"), &step, &[], &ids, &clock),
            Err(WorkoutError::UnknownPerson(id("X")))
        );
        assert_eq!(
            skip(&workout, &id("A"), &id("nope"), &[], &ids, &clock),
            Err(WorkoutError::UnknownStep(id("nope")))
        );
    }

    #[test]
    fn deleted_skip_does_not_count_as_existing() {
        let plan = plan_with(vec![plan_step("a")]);
        let (workout, ids) = start_with_group(Some(&plan), &[id("A")]);
        let clock = FixedClock::new(Timestamp(500));
        let step = workout.steps[0].id.clone();
        let mut gone = skip(&workout, &id("A"), &step, &[], &ids, &clock).unwrap();
        gone.meta.soft_delete(Timestamp(501));
        let fresh = skip(&workout, &id("A"), &step, &[gone.clone()], &ids, &clock).unwrap();
        assert_ne!(fresh.meta.id, gone.meta.id);
        assert_eq!(skips_of(&[gone], &workout.meta.id, &id("A")).len(), 0);
    }

    #[test]
    fn workout_and_skip_serde_round_trip() {
        let plan = plan_with(vec![plan_step("a")]);
        let (mut workout, ids) = start_with_group(Some(&plan), &[id("A")]);
        workout.meta.soft_delete(Timestamp(9));
        let json = serde_json::to_value(&workout).unwrap();
        assert_eq!(json["id"], workout.meta.id.as_str());
        assert_eq!(json["deleted_at"], 9);
        assert_eq!(json["participants"][0]["left_at"], serde_json::Value::Null);
        let back: Workout = serde_json::from_value(json).unwrap();
        assert_eq!(back, workout);
        assert_eq!(Workout::STORE, stores::WORKOUTS);

        let clock = FixedClock::new(Timestamp(600));
        let s = skip(&workout, &id("A"), &workout.steps[0].id, &[], &ids, &clock).unwrap();
        let back: Skip = serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();
        assert_eq!(back, s);
        assert_eq!(Skip::STORE, stores::SKIPS);
    }

    #[test]
    fn last_activity_is_the_newest_time() {
        let ids = SeqIdSource::new();
        let mut w = Workout::start(
            id("gym"),
            None,
            &[],
            &[id("a")],
            &ids,
            &FixedClock::new(Timestamp(10)),
        );
        assert_eq!(w.last_activity(&[]), Timestamp(10));
        w.join(id("b"), &FixedClock::new(Timestamp(20))).unwrap();
        w.leave(&id("b"), &FixedClock::new(Timestamp(30))).unwrap();
        assert_eq!(w.last_activity(&[]), Timestamp(30));
        let mk = |wid: &str, started: i64, stopped: Option<i64>, deleted: bool| {
            let mut s = Set {
                meta: RecordMeta::new(id("s"), Timestamp(0)),
                workout: id(wid),
                person: id("a"),
                step: id("st"),
                exercise: id("e"),
                machine: None,
                reps: None,
                weight: None,
                level: None,
                settings: Default::default(),
                started_at: Timestamp(started),
                stopped_at: stopped.map(Timestamp),
            };
            if deleted {
                s.meta.soft_delete(Timestamp(1));
            }
            s
        };
        let sets = vec![
            mk(w.meta.id.as_str(), 40, Some(55), false),
            mk(w.meta.id.as_str(), 60, None, false),
            mk("other", 900, Some(990), false),
            mk(w.meta.id.as_str(), 800, Some(850), true),
        ];
        assert_eq!(w.last_activity(&sets), Timestamp(60));
    }

    #[test]
    fn end_at_sets_times_and_clamps() {
        let ids = SeqIdSource::new();
        let mut w = Workout::start(
            id("gym"),
            None,
            &[],
            &[id("a"), id("b")],
            &ids,
            &FixedClock::new(Timestamp(100)),
        );
        w.leave(&id("b"), &FixedClock::new(Timestamp(150))).unwrap();
        let mut early = w.clone();
        w.end_at(Timestamp(400), &FixedClock::new(Timestamp(999)))
            .unwrap();
        assert_eq!(w.ended_at, Some(Timestamp(400)));
        assert_eq!(w.participants[0].left_at, Some(Timestamp(400)));
        assert_eq!(w.participants[1].left_at, Some(Timestamp(150)));
        assert_eq!(w.meta.updated_at, Timestamp(999));
        assert_eq!(
            w.end_at(Timestamp(500), &FixedClock::new(Timestamp(1))),
            Err(WorkoutError::Ended)
        );
        early
            .end_at(Timestamp(5), &FixedClock::new(Timestamp(7)))
            .unwrap();
        assert_eq!(early.ended_at, Some(Timestamp(100)));
    }

    fn set_of(workout: &str, step: &str, deleted: bool) -> Set {
        let mut meta = RecordMeta::new(id("set-x"), Timestamp(5));
        if deleted {
            meta.deleted_at = Some(Timestamp(6));
        }
        Set {
            meta,
            workout: id(workout),
            person: id("p"),
            step: id(step),
            exercise: id("e"),
            machine: None,
            reps: None,
            weight: None,
            level: None,
            settings: Default::default(),
            started_at: Timestamp(5),
            stopped_at: None,
        }
    }

    #[test]
    fn remove_step_keeps_the_order_of_the_others() {
        let plan = plan_with(vec![plan_step("a"), plan_step("b"), plan_step("c")]);
        let (mut w, _) = start_with_group(Some(&plan), &[]);
        let (b, clock) = (w.steps[1].id.clone(), FixedClock::new(Timestamp(200)));
        w.remove_step(&b, &[], &clock).unwrap();
        let names: Vec<_> = w.steps.iter().map(|s| s.exercise.as_str()).collect();
        assert_eq!(names, ["a", "c"]);
        assert_eq!(w.meta.updated_at, Timestamp(200));
    }

    #[test]
    fn remove_step_refuses_unknown_steps_and_ended_workouts() {
        let plan = plan_with(vec![plan_step("a")]);
        let (mut w, _) = start_with_group(Some(&plan), &[]);
        let clock = FixedClock::new(Timestamp(200));
        assert_eq!(
            w.remove_step(&id("nope"), &[], &clock),
            Err(WorkoutError::UnknownStep(id("nope")))
        );
        let first = w.steps[0].id.clone();
        w.end(&clock).unwrap();
        assert_eq!(w.remove_step(&first, &[], &clock), Err(WorkoutError::Ended));
        assert_eq!(w.steps.len(), 1);
    }

    #[test]
    fn remove_step_refuses_a_step_with_live_sets_only() {
        let plan = plan_with(vec![plan_step("a"), plan_step("b")]);
        let (mut w, _) = start_with_group(Some(&plan), &[]);
        let clock = FixedClock::new(Timestamp(200));
        let (a, b) = (w.steps[0].id.clone(), w.steps[1].id.clone());
        let wid = w.meta.id.as_str().to_string();
        let sets = [
            set_of(&wid, a.as_str(), false),
            set_of(&wid, b.as_str(), true),
            set_of("other-workout", b.as_str(), false),
        ];
        assert_eq!(
            w.remove_step(&a, &sets, &clock),
            Err(WorkoutError::StepHasSets(a.clone()))
        );
        assert!(step_has_sets(&sets, &w.meta.id, &a));
        assert!(!step_has_sets(&sets, &w.meta.id, &b));
        w.remove_step(&b, &sets, &clock).unwrap();
        assert_eq!(w.steps.len(), 1);
    }
}
