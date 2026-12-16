//! Set logging and the active person. Owned by task #38, see ADR 0008 and ADR 0009.

use serde::{Deserialize, Serialize};

use crate::kinds::Measure;
use crate::ports::{Clock, IdSource};
use crate::record::{Record, RecordId, RecordMeta, Timestamp, stores};
use crate::settings::SettingSnapshot;
use crate::units::{Grams, Level};
use crate::workout::{Skip, Step, Workout, skip, skips_of};

/// Why a logging operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogError {
    /// The workout has ended.
    WorkoutEnded,
    /// The person is not an active participant of the workout.
    NotActive(RecordId),
    /// The step is not part of the workout.
    UnknownStep(RecordId),
    /// The person already has a running set in this workout.
    AlreadyRunning(RecordId),
    /// The set has already been stopped.
    AlreadyStopped,
    /// The value does not match the exercise's measure (weight versus level).
    WrongMeasure(Measure),
    /// A set needs at least 1 rep to stop.
    RepsMissing,
}

impl std::fmt::Display for LogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogError::WorkoutEnded => f.write_str("the workout has ended"),
            LogError::NotActive(p) => write!(f, "person {} is not in the workout", p.as_str()),
            LogError::UnknownStep(s) => {
                write!(f, "step {} is not part of this workout", s.as_str())
            }
            LogError::AlreadyRunning(p) => {
                write!(f, "person {} already has a running set", p.as_str())
            }
            LogError::AlreadyStopped => f.write_str("the set has already been stopped"),
            LogError::WrongMeasure(m) => write!(f, "this exercise is measured by {m:?}"),
            LogError::RepsMissing => f.write_str("reps must be at least 1"),
        }
    }
}

impl std::error::Error for LogError {}

/// The weight or level of a set, matching the exercise's `Measure`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Load {
    Weight(Grams),
    Level(Level),
}

/// One set of one person. Saved when it starts; while `stopped_at` is empty it is running.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Set {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub workout: RecordId,
    pub person: RecordId,
    pub step: RecordId,
    /// The exercise actually done, which may differ from the step's.
    pub exercise: RecordId,
    #[serde(default)]
    pub machine: Option<RecordId>,
    #[serde(default)]
    pub reps: Option<u32>,
    #[serde(default)]
    pub weight: Option<Grams>,
    #[serde(default)]
    pub level: Option<Level>,
    /// The machine settings as they were when the set started.
    #[serde(default)]
    pub settings: SettingSnapshot,
    pub started_at: Timestamp,
    #[serde(default)]
    pub stopped_at: Option<Timestamp>,
}

impl Record for Set {
    const STORE: &'static str = stores::SETS;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

impl Set {
    /// Whether the set has not been stopped yet.
    pub fn is_running(&self) -> bool {
        self.stopped_at.is_none()
    }

    /// Whether the exercise done differs from the one planned for the step.
    pub fn is_swap(&self, step: &Step) -> bool {
        self.exercise != step.exercise
    }
}

/// Starts a set for an active participant and returns it for the caller to save.
/// Reps and weight or level start empty, see [`update_values`].
/// Errors if the workout ended, the person is not active, the step is not in the workout,
/// or the person already has a running set in it.
#[allow(clippy::too_many_arguments)]
pub fn start_set(
    workout: &Workout,
    person: &RecordId,
    step: &RecordId,
    exercise: &RecordId,
    machine: Option<RecordId>,
    snapshot: SettingSnapshot,
    sets: &[Set],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Result<Set, LogError> {
    if !workout.is_running() {
        return Err(LogError::WorkoutEnded);
    }
    if !workout.active_participants().contains(&person) {
        return Err(LogError::NotActive(person.clone()));
    }
    if !workout.steps.iter().any(|s| &s.id == step) {
        return Err(LogError::UnknownStep(step.clone()));
    }
    if running_set(sets, &workout.meta.id, person).is_some() {
        return Err(LogError::AlreadyRunning(person.clone()));
    }
    let now = clock.now();
    Ok(Set {
        meta: RecordMeta::new(ids.new_id(), now),
        workout: workout.meta.id.clone(),
        person: person.clone(),
        step: step.clone(),
        exercise: exercise.clone(),
        machine,
        reps: None,
        weight: None,
        level: None,
        settings: snapshot,
        started_at: now,
        stopped_at: None,
    })
}

/// The running set of a person in a workout, if any.
pub fn running_set<'a>(sets: &'a [Set], workout: &RecordId, person: &RecordId) -> Option<&'a Set> {
    live_sets(sets, workout, person).find(|s| s.is_running())
}

fn live_sets<'a, 'b>(
    sets: &'a [Set],
    workout: &'b RecordId,
    person: &'b RecordId,
) -> impl Iterator<Item = &'a Set> + use<'a, 'b> {
    sets.iter()
        .filter(move |s| !s.meta.is_deleted() && &s.workout == workout && &s.person == person)
}

/// Sets the reps and the weight or level of a set. The load must match the exercise's
/// `measure`; a set never holds both a weight and a level. The caller saves the set.
pub fn update_values(
    set: &mut Set,
    measure: Measure,
    reps: Option<u32>,
    load: Option<Load>,
    clock: &dyn Clock,
) -> Result<(), LogError> {
    let (weight, level) = match (measure, load) {
        (_, None) => (None, None),
        (Measure::Weight, Some(Load::Weight(w))) => (Some(w), None),
        (Measure::Level, Some(Load::Level(l))) => (None, Some(l)),
        (m, Some(_)) => return Err(LogError::WrongMeasure(m)),
    };
    set.reps = reps;
    set.weight = weight;
    set.level = level;
    set.meta.touch(clock.now());
    Ok(())
}

/// Stops a running set now. Its reps must be at least 1, unless the exercise is measured by
/// `Duration`.
pub fn stop_set(set: &mut Set, measure: Measure, clock: &dyn Clock) -> Result<(), LogError> {
    if !set.is_running() {
        return Err(LogError::AlreadyStopped);
    }
    if measure != Measure::Duration && set.reps.unwrap_or(0) < 1 {
        return Err(LogError::RepsMissing);
    }
    let now = clock.now();
    set.stopped_at = Some(now);
    set.meta.touch(now);
    Ok(())
}

/// The first step of the workout that has no live set and no live skip of the person.
pub fn current_step<'a>(
    workout: &'a Workout,
    person: &RecordId,
    sets: &[Set],
    skips: &[Skip],
) -> Option<&'a Step> {
    let skipped = skips_of(skips, &workout.meta.id, person);
    workout.steps.iter().find(|step| {
        !live_sets(sets, &workout.meta.id, person).any(|s| s.step == step.id)
            && !skipped.iter().any(|s| s.step == step.id)
    })
}

/// What `next_exercise` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextOutcome {
    /// The person moved on without anything to save.
    Moved,
    /// The current step had no set, so this skip was created; the caller saves it.
    Skipped(Skip),
    /// The person has no step left (or cannot skip: not in the workout, or it ended).
    Finished,
}

/// Moves a person to the next exercise. A current step without a set of the person becomes
/// a skip; the other participants are not affected.
pub fn next_exercise(
    workout: &Workout,
    person: &RecordId,
    sets: &[Set],
    skips: &[Skip],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> NextOutcome {
    let Some(step) = current_step(workout, person, sets, skips) else {
        return NextOutcome::Finished;
    };
    if live_sets(sets, &workout.meta.id, person).any(|s| s.step == step.id) {
        return NextOutcome::Moved;
    }
    match skip(workout, person, &step.id, skips, ids, clock) {
        Ok(skip) => NextOutcome::Skipped(skip),
        Err(_) => NextOutcome::Finished,
    }
}

/// Who is active after a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivePersonMode {
    /// The next active participant in join order, wrapping around.
    #[default]
    NextInGroup,
    /// The same person stays active.
    SamePerson,
    /// The participant whose last stopped set is the oldest; never-logged first.
    LongestRest,
}

/// How screens change: sliding like pages, or at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScreenTransition {
    /// The old screen leaves and the new one enters sideways.
    #[default]
    Slide,
    /// Screens change at once.
    Off,
}

/// Size of the whole UI in percent, one of a fixed list of steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UiScale(u16);

impl UiScale {
    /// The allowed percentages, smallest first.
    pub const STEPS: [u16; 5] = [85, 100, 115, 130, 150];
    /// The default, 100 %.
    pub const DEFAULT_PERCENT: u16 = 100;

    /// The steps, smallest first.
    pub fn steps() -> [UiScale; 5] {
        Self::STEPS.map(UiScale)
    }

    /// The factor as a percentage.
    pub fn percent(self) -> u16 {
        self.0
    }

    /// The step nearest to `percent`; the smaller one on a tie.
    pub fn clamped(percent: u16) -> UiScale {
        let nearest = Self::STEPS
            .into_iter()
            .min_by_key(|s| s.abs_diff(percent))
            .unwrap_or(Self::DEFAULT_PERCENT);
        UiScale(nearest)
    }

    /// Position in [`UiScale::steps`].
    pub fn step_index(self) -> usize {
        Self::STEPS.iter().position(|s| *s == self.0).unwrap_or(1)
    }
}

impl Default for UiScale {
    fn default() -> Self {
        UiScale(Self::DEFAULT_PERCENT)
    }
}

/// How the user moves between screens outside the workout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NavStyle {
    /// The bottom bar with Back and Next, plain taps.
    #[default]
    Bar,
    /// The floating magic button; a move is held for the hold time.
    FloatingHeld,
    /// The floating magic button; a move reacts without a hold.
    FloatingInstant,
}

/// The person who is active after a set by `current`, or `None` if nobody is active.
/// If `current` left the workout, the next active participant after their place is chosen.
pub fn next_active(
    mode: ActivePersonMode,
    workout: &Workout,
    current: &RecordId,
    sets: &[Set],
) -> Option<RecordId> {
    let entries = &workout.participants;
    let active = |i: usize| entries[i].left_at.is_none();
    match mode {
        ActivePersonMode::SamePerson if workout.active_participants().contains(&current) => {
            Some(current.clone())
        }
        ActivePersonMode::LongestRest => (0..entries.len())
            .filter(|&i| active(i))
            .min_by_key(|&i| (last_stopped(sets, &workout.meta.id, &entries[i].person), i))
            .map(|i| entries[i].person.clone()),
        _ => {
            let at = entries.iter().rposition(|p| &p.person == current);
            let start = at.map_or(0, |i| i + 1);
            (0..entries.len())
                .map(|k| (start + k) % entries.len())
                .find(|&i| active(i))
                .map(|i| entries[i].person.clone())
        }
    }
}

fn last_stopped(sets: &[Set], workout: &RecordId, person: &RecordId) -> Option<Timestamp> {
    live_sets(sets, workout, person)
        .filter_map(|s| s.stopped_at)
        .max()
}

/// How the app looks: follow the phone, or always dark or light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    /// Follow the phone.
    #[default]
    Auto,
    Dark,
    Light,
}

/// The one phone-wide record: who is active after a set, and backup bookkeeping.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(flatten)]
    pub meta: RecordMeta,
    #[serde(default)]
    pub active_person_mode: ActivePersonMode,
    #[serde(default)]
    pub last_json_export_at: Option<Timestamp>,
    #[serde(default)]
    pub last_gym: Option<RecordId>,
    #[serde(default)]
    pub color_mode: ColorMode,
    #[serde(default)]
    pub screen_transition: ScreenTransition,
    #[serde(default)]
    pub ui_scale: UiScale,
    #[serde(default)]
    pub nav_style: NavStyle,
}

impl Record for AppSettings {
    const STORE: &'static str = stores::APP_SETTINGS;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

impl AppSettings {
    /// Default settings for a fresh install.
    pub fn new(ids: &dyn IdSource, clock: &dyn Clock) -> Self {
        Self {
            meta: RecordMeta::new(ids.new_id(), clock.now()),
            active_person_mode: ActivePersonMode::default(),
            last_json_export_at: None,
            last_gym: None,
            color_mode: ColorMode::default(),
            screen_transition: ScreenTransition::default(),
            ui_scale: UiScale::default(),
            nav_style: NavStyle::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::PlanStep;
    use crate::settings::SettingValue;
    use crate::testing::{FixedClock, SeqIdSource};
    use std::collections::BTreeMap;

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn workout(people: &[&str], steps: usize) -> Workout {
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(Timestamp(1));
        let group: Vec<RecordId> = people.iter().map(|p| id(p)).collect();
        let mut w = Workout::start(id("gym"), None, &[], &group, &ids, &clock);
        for i in 0..steps {
            let step = PlanStep {
                exercise: id(&format!("ex{i}")),
                machine: None,
                target_sets: 3,
                target_reps: 10,
            };
            w.add_step(step, &ids, &clock).unwrap();
        }
        w
    }

    fn start(w: &Workout, person: &str, step: usize, sets: &[Set]) -> Result<Set, LogError> {
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(Timestamp(10));
        let st = &w.steps[step];
        start_set(
            w,
            &id(person),
            &st.id,
            &st.exercise,
            None,
            SettingSnapshot::new(),
            sets,
            &ids,
            &clock,
        )
    }

    fn done(w: &Workout, person: &str, step: usize, at: i64) -> Set {
        let mut s = start(w, person, step, &[]).unwrap();
        s.reps = Some(8);
        s.stopped_at = Some(Timestamp(at));
        s
    }

    #[test]
    fn one_running_set_per_person() {
        let w = workout(&["a", "b"], 2);
        let first = start(&w, "a", 0, &[]).unwrap();
        let sets = vec![first];
        assert!(matches!(
            start(&w, "a", 1, &sets),
            Err(LogError::AlreadyRunning(_))
        ));
        assert!(start(&w, "b", 0, &sets).is_ok());
    }

    #[test]
    fn left_or_unknown_person_cannot_start() {
        let mut w = workout(&["a", "b"], 1);
        w.leave(&id("b"), &FixedClock::new(Timestamp(5))).unwrap();
        assert!(matches!(
            start(&w, "b", 0, &[]),
            Err(LogError::NotActive(_))
        ));
        assert!(matches!(
            start(&w, "zed", 0, &[]),
            Err(LogError::NotActive(_))
        ));
    }

    #[test]
    fn unknown_step_and_ended_workout() {
        let mut w = workout(&["a"], 1);
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(Timestamp(10));
        let r = start_set(
            &w,
            &id("a"),
            &id("nope"),
            &id("ex0"),
            None,
            SettingSnapshot::new(),
            &[],
            &ids,
            &clock,
        );
        assert!(matches!(r, Err(LogError::UnknownStep(_))));
        w.end(&clock).unwrap();
        assert_eq!(start(&w, "a", 0, &[]), Err(LogError::WorkoutEnded));
    }

    #[test]
    fn values_follow_the_measure() {
        let w = workout(&["a"], 1);
        let clock = FixedClock::new(Timestamp(11));
        let mut s = start(&w, "a", 0, &[]).unwrap();
        let weight = Load::Weight(Grams::new(20_000));
        let level = Load::Level(Level::new(4));
        assert_eq!(
            update_values(&mut s, Measure::Level, Some(8), Some(weight), &clock),
            Err(LogError::WrongMeasure(Measure::Level))
        );
        assert_eq!(
            update_values(&mut s, Measure::Weight, Some(8), Some(level), &clock),
            Err(LogError::WrongMeasure(Measure::Weight))
        );
        update_values(&mut s, Measure::Weight, Some(8), Some(weight), &clock).unwrap();
        assert_eq!((s.weight, s.level), (Some(Grams::new(20_000)), None));
        update_values(&mut s, Measure::Level, Some(8), Some(level), &clock).unwrap();
        assert_eq!((s.weight, s.level), (None, Some(Level::new(4))));
    }

    #[test]
    fn duration_set_stops_without_reps() {
        let w = workout(&["a"], 1);
        let clock = FixedClock::new(Timestamp(20));
        let mut s = start(&w, "a", 0, &[]).unwrap();
        stop_set(&mut s, Measure::Duration, &clock).unwrap();
        assert_eq!(s.stopped_at, Some(Timestamp(20)));
    }

    #[test]
    fn duration_set_rejects_load() {
        let w = workout(&["a"], 1);
        let clock = FixedClock::new(Timestamp(20));
        let mut s = start(&w, "a", 0, &[]).unwrap();
        let weight = Load::Weight(Grams::new(20_000));
        let level = Load::Level(Level::new(4));
        assert_eq!(
            update_values(&mut s, Measure::Duration, None, Some(weight), &clock),
            Err(LogError::WrongMeasure(Measure::Duration))
        );
        assert_eq!(
            update_values(&mut s, Measure::Duration, None, Some(level), &clock),
            Err(LogError::WrongMeasure(Measure::Duration))
        );
        update_values(&mut s, Measure::Duration, None, None, &clock).unwrap();
    }

    #[test]
    fn stop_needs_reps() {
        let w = workout(&["a"], 1);
        let clock = FixedClock::new(Timestamp(20));
        let mut s = start(&w, "a", 0, &[]).unwrap();
        assert_eq!(
            stop_set(&mut s, Measure::Weight, &clock),
            Err(LogError::RepsMissing)
        );
        s.reps = Some(0);
        assert_eq!(
            stop_set(&mut s, Measure::Weight, &clock),
            Err(LogError::RepsMissing)
        );
        s.reps = Some(8);
        stop_set(&mut s, Measure::Weight, &clock).unwrap();
        assert_eq!(s.stopped_at, Some(Timestamp(20)));
        assert_eq!(
            stop_set(&mut s, Measure::Weight, &clock),
            Err(LogError::AlreadyStopped)
        );
    }

    #[test]
    fn snapshot_is_kept() {
        let w = workout(&["a"], 1);
        let seat = id("seat");
        let mut live: SettingSnapshot = BTreeMap::new();
        live.insert(seat.clone(), SettingValue::Number(4));
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(Timestamp(10));
        let st = &w.steps[0];
        let s = start_set(
            &w,
            &id("a"),
            &st.id,
            &st.exercise,
            None,
            live.clone(),
            &[],
            &ids,
            &clock,
        )
        .unwrap();
        live.insert(seat.clone(), SettingValue::Number(6));
        assert_eq!(s.settings.get(&seat), Some(&SettingValue::Number(4)));
    }

    #[test]
    fn swap_is_detected() {
        let w = workout(&["a"], 2);
        let mut s = start(&w, "a", 1, &[]).unwrap();
        assert!(!s.is_swap(&w.steps[1]));
        s.exercise = id("other");
        assert!(s.is_swap(&w.steps[1]));
    }

    #[test]
    fn current_step_per_person() {
        let w = workout(&["a", "b"], 4);
        let sets = vec![
            done(&w, "a", 0, 20),
            done(&w, "a", 1, 30),
            done(&w, "b", 0, 25),
        ];
        assert_eq!(current_step(&w, &id("a"), &sets, &[]), Some(&w.steps[2]));
        assert_eq!(current_step(&w, &id("b"), &sets, &[]), Some(&w.steps[1]));
    }

    #[test]
    fn next_exercise_skips_and_finishes() {
        let w = workout(&["a", "b"], 3);
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(Timestamp(40));
        let mut sets = vec![
            done(&w, "a", 0, 20),
            done(&w, "a", 1, 30),
            done(&w, "b", 0, 25),
        ];
        let mut skips = Vec::new();
        let out = next_exercise(&w, &id("b"), &sets, &skips, &ids, &clock);
        let NextOutcome::Skipped(sk) = out else {
            panic!("expected a skip, got {out:?}");
        };
        assert_eq!((&sk.person, &sk.step), (&id("b"), &w.steps[1].id));
        skips.push(sk);
        assert_eq!(current_step(&w, &id("b"), &sets, &skips), Some(&w.steps[2]));
        assert_eq!(current_step(&w, &id("a"), &sets, &skips), Some(&w.steps[2]));
        sets.push(done(&w, "b", 2, 50));
        assert_eq!(
            next_exercise(&w, &id("b"), &sets, &skips, &ids, &clock),
            NextOutcome::Finished
        );
    }

    #[test]
    fn next_in_group_wraps_and_skips_those_who_left() {
        let mut w = workout(&["a", "b", "c"], 1);
        w.leave(&id("b"), &FixedClock::new(Timestamp(5))).unwrap();
        let m = ActivePersonMode::NextInGroup;
        assert_eq!(next_active(m, &w, &id("a"), &[]), Some(id("c")));
        assert_eq!(next_active(m, &w, &id("c"), &[]), Some(id("a")));
        // The one who left: the next active one after their place.
        assert_eq!(next_active(m, &w, &id("b"), &[]), Some(id("c")));
    }

    #[test]
    fn same_person_stays_unless_they_left() {
        let mut w = workout(&["a", "b"], 1);
        let m = ActivePersonMode::SamePerson;
        assert_eq!(next_active(m, &w, &id("a"), &[]), Some(id("a")));
        w.leave(&id("a"), &FixedClock::new(Timestamp(5))).unwrap();
        assert_eq!(next_active(m, &w, &id("a"), &[]), Some(id("b")));
    }

    #[test]
    fn longest_rest_prefers_never_logged_then_oldest() {
        let w = workout(&["a", "b"], 2);
        let m = ActivePersonMode::LongestRest;
        let sets = vec![done(&w, "a", 0, 20)];
        assert_eq!(next_active(m, &w, &id("a"), &sets), Some(id("b")));
        let both = vec![done(&w, "a", 0, 20), done(&w, "b", 0, 30)];
        assert_eq!(next_active(m, &w, &id("b"), &both), Some(id("a")));
        // Tie: join order.
        assert_eq!(next_active(m, &w, &id("b"), &[]), Some(id("a")));
    }

    #[test]
    fn screen_transition_is_lowercase_and_defaults_to_slide() {
        assert_eq!(
            serde_json::to_string(&ScreenTransition::Off).unwrap(),
            r#""off""#
        );
        let off: AppSettings =
            serde_json::from_str(r#"{"id":"x","updated_at":1,"screen_transition":"off"}"#).unwrap();
        assert_eq!(off.screen_transition, ScreenTransition::Off);
        assert_eq!(ScreenTransition::default(), ScreenTransition::Slide);
    }

    #[test]
    fn ui_scale_steps_percent_and_clamped() {
        let steps: Vec<u16> = UiScale::steps().iter().map(|s| s.percent()).collect();
        assert_eq!(steps, [85, 100, 115, 130, 150]);
        assert_eq!(UiScale::default().percent(), 100);
        assert_eq!(UiScale::clamped(0).percent(), 85);
        assert_eq!(UiScale::clamped(92).percent(), 85);
        assert_eq!(UiScale::clamped(93).percent(), 100);
        assert_eq!(UiScale::clamped(120).percent(), 115);
        assert_eq!(UiScale::clamped(999).percent(), 150);
        assert_eq!(UiScale::clamped(130).step_index(), 3);
        let s: AppSettings =
            serde_json::from_str(r#"{"id":"x","updated_at":1,"ui_scale":130}"#).unwrap();
        assert_eq!(s.ui_scale.percent(), 130);
        assert_eq!(
            serde_json::to_string(&UiScale::clamped(150)).unwrap(),
            "150"
        );
    }

    #[test]
    fn nav_style_is_snake_case_and_defaults_to_bar() {
        assert_eq!(
            serde_json::to_string(&NavStyle::FloatingInstant).unwrap(),
            r#""floating_instant""#
        );
        let held: AppSettings =
            serde_json::from_str(r#"{"id":"x","updated_at":1,"nav_style":"floating_held"}"#)
                .unwrap();
        assert_eq!(held.nav_style, NavStyle::FloatingHeld);
        assert_eq!(NavStyle::default(), NavStyle::Bar);
    }

    #[test]
    fn app_settings_defaults_and_roundtrip() {
        let s = AppSettings::new(&SeqIdSource::new(), &FixedClock::new(Timestamp(1)));
        assert_eq!(s.active_person_mode, ActivePersonMode::NextInGroup);
        assert_eq!(AppSettings::STORE, stores::APP_SETTINGS);
        let back: AppSettings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
        let old: AppSettings = serde_json::from_str(r#"{"id":"x","updated_at":1}"#).unwrap();
        assert_eq!(old.active_person_mode, ActivePersonMode::NextInGroup);
        assert_eq!(old.color_mode, ColorMode::Auto);
        assert_eq!(old.screen_transition, ScreenTransition::Slide);
        assert_eq!(old.ui_scale.percent(), 100);
        assert_eq!(old.nav_style, NavStyle::Bar);
        assert_eq!(Set::STORE, stores::SETS);
    }

    #[test]
    fn color_mode_is_a_lowercase_string() {
        for (mode, text) in [
            (ColorMode::Auto, "\"auto\""),
            (ColorMode::Dark, "\"dark\""),
            (ColorMode::Light, "\"light\""),
        ] {
            assert_eq!(serde_json::to_string(&mode).unwrap(), text);
            assert_eq!(serde_json::from_str::<ColorMode>(text).unwrap(), mode);
        }
        let s: AppSettings =
            serde_json::from_str(r#"{"id":"x","updated_at":1,"color_mode":"dark"}"#).unwrap();
        assert_eq!(s.color_mode, ColorMode::Dark);
    }
}
