//! Set logging and the active person. Owned by task #38, see ADR 0008 and ADR 0009.

use serde::{Deserialize, Serialize};

use crate::backup::BackupReminder;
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
    /// The set is still running, so it cannot be edited as a logged set.
    NotStopped,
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
            LogError::NotStopped => f.write_str("the set is still running"),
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

/// What was done in a set that is logged after the fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SetValues {
    pub reps: Option<u32>,
    pub load: Option<Load>,
    /// How long it took, only for [`Measure::Duration`].
    pub length_ms: i64,
}

/// Logs a finished set in one call, like [`start_set`], [`update_values`] and [`stop_set`].
/// It starts and stops now; a set measured by `Duration` starts `length_ms` earlier.
#[allow(clippy::too_many_arguments)]
pub fn log_set_now(
    workout: &Workout,
    person: &RecordId,
    step: &RecordId,
    exercise: &RecordId,
    machine: Option<RecordId>,
    snapshot: SettingSnapshot,
    measure: Measure,
    values: SetValues,
    sets: &[Set],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Result<Set, LogError> {
    let mut set = start_set(
        workout, person, step, exercise, machine, snapshot, sets, ids, clock,
    )?;
    update_values(&mut set, measure, values.reps, values.load, clock)?;
    stop_set(&mut set, measure, clock)?;
    if measure == Measure::Duration {
        let length = values.length_ms.max(0);
        set.started_at = Timestamp(set.started_at.0.saturating_sub(length));
    }
    Ok(set)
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

/// Where a person was after a reload: with no running set, the step of the person's newest
/// live set (by `started_at`) if it has fewer stopped live sets of the person than its
/// `target_sets` and no live skip of the person. `None` means the caller falls back to
/// [`current_step`].
pub fn resume_step(
    workout: &Workout,
    person: &RecordId,
    sets: &[Set],
    skips: &[Skip],
) -> Option<RecordId> {
    if running_set(sets, &workout.meta.id, person).is_some() {
        return None;
    }
    let newest = live_sets(sets, &workout.meta.id, person).max_by_key(|s| s.started_at)?;
    let step = workout.steps.iter().find(|st| st.id == newest.step)?;
    let done = live_sets(sets, &workout.meta.id, person)
        .filter(|s| s.step == step.id && s.stopped_at.is_some())
        .count() as u32;
    let skipped = skips_of(skips, &workout.meta.id, person)
        .iter()
        .any(|k| k.step == step.id);
    (done < step.target_sets && !skipped).then(|| step.id.clone())
}

/// What a row of the set table shows for today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowToday<'a> {
    Done(&'a Set),
    Running(&'a Set),
    /// The set to do next.
    Next,
    Later,
}

/// One row of the set table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetRow<'a> {
    /// From 1.
    pub number: u32,
    /// Last time's set with this number.
    pub last: Option<&'a Set>,
    pub today: RowToday<'a>,
    /// Beyond the planned number of sets.
    pub extra: bool,
}

/// The rows of the set table: as many as the target, the sets done and running, and last
/// time's sets (at least 1). `done_now` is sorted by `stopped_at`; the running set follows
/// them; the first row after them is `Next` (none while a set runs), then `Later`.
pub fn set_rows<'a>(
    target_sets: u32,
    running: Option<&'a Set>,
    done_now: &[&'a Set],
    last_time: &[&'a Set],
) -> Vec<SetRow<'a>> {
    let done = done_now.len();
    let used = done + usize::from(running.is_some());
    let count = (target_sets as usize).max(used).max(last_time.len()).max(1);
    (0..count)
        .map(|i| {
            let today = if i < done {
                RowToday::Done(done_now[i])
            } else if i == done {
                running.map_or(RowToday::Next, RowToday::Running)
            } else {
                RowToday::Later
            };
            SetRow {
                number: i as u32 + 1,
                last: last_time.get(i).copied(),
                today,
                extra: i as u32 + 1 > target_sets,
            }
        })
        .collect()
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
    pub const STEPS: [u16; 10] = [50, 60, 70, 85, 100, 115, 130, 150, 175, 200];
    /// The default, 100 %.
    pub const DEFAULT_PERCENT: u16 = 100;

    /// The steps, smallest first.
    pub fn steps() -> [UiScale; 10] {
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
        Self::STEPS
            .iter()
            .position(|s| *s == self.0)
            .or_else(|| Self::STEPS.iter().position(|s| *s == Self::DEFAULT_PERCENT))
            .unwrap_or(0)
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

/// When the rest between two sets counts as over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestReminder {
    Off,
    S60,
    #[default]
    S90,
    S120,
    S180,
}

impl RestReminder {
    /// The rest target in ms, `None` when off.
    pub fn millis(self) -> Option<i64> {
        match self {
            RestReminder::Off => None,
            RestReminder::S60 => Some(60_000),
            RestReminder::S90 => Some(90_000),
            RestReminder::S120 => Some(120_000),
            RestReminder::S180 => Some(180_000),
        }
    }
}

/// Whether a rest of `rest_ms` has reached the reminder; never for `Off`.
pub fn rest_ready(rest_ms: i64, reminder: RestReminder) -> bool {
    reminder.millis().is_some_and(|target| rest_ms >= target)
}

/// Shortest rest target after the adjustment, in ms (assumption A6 of the 0253 design).
pub const REST_MIN_MS: i64 = 15_000;
/// Longest rest target after the adjustment, in ms (assumption A6 of the 0253 design).
pub const REST_MAX_MS: i64 = 600_000;

/// How far a rest is from its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestLeft {
    /// This many ms of rest are left.
    Left(i64),
    /// The target was passed this many ms ago.
    Over(i64),
}

/// The rest left against the reminder plus `adjust_ms`, the target clamped to
/// [`REST_MIN_MS`]..=[`REST_MAX_MS`]; `None` when the reminder is off.
pub fn rest_left(rest_ms: i64, reminder: RestReminder, adjust_ms: i64) -> Option<RestLeft> {
    let target = (reminder.millis()? + adjust_ms).clamp(REST_MIN_MS, REST_MAX_MS);
    Some(if rest_ms < target {
        RestLeft::Left(target - rest_ms)
    } else {
        RestLeft::Over(rest_ms - target)
    })
}

/// The live stopped sets of the person and exercise in the most recent other workout (by its
/// newest `stopped_at`), in `stopped_at` order.
pub fn last_time<'a>(
    person: &RecordId,
    exercise: &RecordId,
    workout: &RecordId,
    sets: &'a [Set],
) -> Vec<&'a Set> {
    let candidates = || {
        sets.iter().filter(|s| {
            !s.meta.is_deleted()
                && &s.person == person
                && &s.exercise == exercise
                && &s.workout != workout
                && s.stopped_at.is_some()
        })
    };
    let Some(newest) = candidates().max_by_key(|s| s.stopped_at) else {
        return Vec::new();
    };
    let mut out: Vec<&Set> = candidates()
        .filter(|s| s.workout == newest.workout)
        .collect();
    out.sort_by_key(|s| s.stopped_at);
    out
}

/// What the prefill of a new or running set looks at.
#[derive(Debug, Clone, Copy)]
pub struct PrefillInput<'a> {
    /// The person's running set, if any.
    pub running: Option<&'a Set>,
    /// Sets of this person and exercise already stopped in this workout, oldest first.
    pub done_now: &'a [&'a Set],
    /// Last time's sets, see [`last_time`].
    pub last_time: &'a [&'a Set],
    pub target_reps: u32,
    pub measure: Measure,
    /// The weight of a first Weight set, see [`crate::quick::first_weight`].
    pub first_weight: Option<Grams>,
}

/// The reps and load a set starts with: the running set's values; else last time's next set
/// (or the last set done now); else last time's set with the same number (or its last); else
/// the target reps and the first weight (level 1 for Level). Reps are at least 1.
pub fn prefill(input: PrefillInput) -> (u32, Option<Load>) {
    let load_of = |s: &Set| match input.measure {
        Measure::Weight => s.weight.map(Load::Weight),
        Measure::Level => s.level.map(Load::Level),
        Measure::Duration => None,
    };
    let from = |s: &Set| (s.reps.unwrap_or(input.target_reps).max(1), load_of(s));
    if let Some(running) = input.running {
        return from(running);
    }
    let done = input.done_now.len();
    if let Some(prev) = input.done_now.last() {
        // Follow last time's pattern only while the owner kept to it: if set `done` of last
        // time had another load than the set just done, keep that load and take last time's
        // reps for the next number.
        let followed = input
            .last_time
            .get(done - 1)
            .is_some_and(|l| load_of(l) == load_of(prev));
        if followed {
            return from(input.last_time.get(done).unwrap_or(prev));
        }
        let reps = input
            .last_time
            .get(done)
            .map_or(prev.reps, |l| l.reps)
            .unwrap_or(input.target_reps)
            .max(1);
        return (reps, load_of(prev));
    }
    if let Some(set) = input.last_time.get(done).or_else(|| input.last_time.last()) {
        return from(set);
    }
    let load = match input.measure {
        Measure::Weight => input.first_weight.map(Load::Weight),
        Measure::Level => Some(Load::Level(Level::new(1))),
        Measure::Duration => None,
    };
    (input.target_reps.max(1), load)
}

/// How long a set has run (`now − started_at`) or ran (`stopped_at − started_at`); never negative.
pub fn elapsed_ms(set: &Set, now: Timestamp) -> i64 {
    (set.stopped_at.unwrap_or(now).0 - set.started_at.0).max(0)
}

/// Time since the person's newest stopped set in the workout; `None` while a set runs or
/// before the first one.
pub fn rest_ms(sets: &[Set], workout: &RecordId, person: &RecordId, now: Timestamp) -> Option<i64> {
    if running_set(sets, workout, person).is_some() {
        return None;
    }
    last_stopped(sets, workout, person).map(|t| (now.0 - t.0).max(0))
}

/// Fixes the reps and the weight or level of a stopped set. Same rules as [`update_values`];
/// reps must be at least 1 unless the exercise is measured by `Duration`. The caller saves it.
pub fn edit_stopped(
    set: &mut Set,
    measure: Measure,
    reps: Option<u32>,
    load: Option<Load>,
    clock: &dyn Clock,
) -> Result<(), LogError> {
    if set.is_running() {
        return Err(LogError::NotStopped);
    }
    if measure != Measure::Duration && reps.unwrap_or(0) < 1 {
        return Err(LogError::RepsMissing);
    }
    update_values(set, measure, reps, load, clock)
}

/// Removes a logged set (soft delete). The caller saves it.
pub fn remove_set(set: &mut Set, clock: &dyn Clock) {
    set.meta.soft_delete(clock.now());
}

/// Ends the running sets of a workout at `at`. Returns the sets stopped at `at` and the sets
/// that cannot stop (no reps on a non-Duration exercise), soft-deleted; the caller saves both.
pub fn finish_running(
    sets: &[Set],
    workout: &RecordId,
    measure_of: impl Fn(&RecordId) -> Measure,
    at: Timestamp,
    clock: &dyn Clock,
) -> (Vec<Set>, Vec<Set>) {
    let mut stopped = Vec::new();
    let mut deleted = Vec::new();
    for set in sets
        .iter()
        .filter(|s| !s.meta.is_deleted() && &s.workout == workout && s.is_running())
    {
        let mut set = set.clone();
        if measure_of(&set.exercise) != Measure::Duration && set.reps.unwrap_or(0) < 1 {
            set.meta.soft_delete(clock.now());
            deleted.push(set);
        } else {
            set.stopped_at = Some(at.max(set.started_at));
            set.meta.touch(clock.now());
            stopped.push(set);
        }
    }
    (stopped, deleted)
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

/// Whether a finished rest beeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestSound {
    #[default]
    Off,
    Beep,
}

/// Whether the screen stays on during a workout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkoutScreen {
    #[default]
    KeepOn,
    Normal,
}

/// Whether the workout shows suggestions for the next set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Suggestions {
    #[default]
    Show,
    Hide,
}

/// How a set is logged during a workout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetLogging {
    /// One tap logs a finished set.
    #[default]
    OneTap,
    /// A tap starts the set and another stops it.
    StartStop,
}

/// The weekly goal of new and older settings.
pub const DEFAULT_WEEKLY_GOAL: u8 = 2;
/// The highest weekly goal: every day.
pub const MAX_WEEKLY_GOAL: u8 = 7;

fn default_weekly_goal() -> u8 {
    DEFAULT_WEEKLY_GOAL
}

fn weekly_goal_up_to_max<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    let goal = u64::deserialize(d)?;
    Ok(goal.min(u64::from(MAX_WEEKLY_GOAL)) as u8)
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
    /// `Some(gym)`: the owner always trains in this gym, so the app never asks which. Old data
    /// has none, which is the normal behavior.
    #[serde(default)]
    pub single_gym: Option<RecordId>,
    #[serde(default)]
    pub color_mode: ColorMode,
    #[serde(default)]
    pub screen_transition: ScreenTransition,
    #[serde(default)]
    pub ui_scale: UiScale,
    #[serde(default)]
    pub nav_style: NavStyle,
    #[serde(default)]
    pub rest_reminder: RestReminder,
    #[serde(default)]
    pub backup_reminder: BackupReminder,
    #[serde(default)]
    pub rest_sound: RestSound,
    #[serde(default)]
    pub screen: WorkoutScreen,
    #[serde(default)]
    pub suggestions: Suggestions,
    /// Trained days per week to aim for, 0 (off) to [`MAX_WEEKLY_GOAL`].
    #[serde(
        default = "default_weekly_goal",
        deserialize_with = "weekly_goal_up_to_max"
    )]
    pub weekly_goal: u8,
    #[serde(default)]
    pub set_logging: SetLogging,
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
            single_gym: None,
            color_mode: ColorMode::default(),
            screen_transition: ScreenTransition::default(),
            ui_scale: UiScale::default(),
            nav_style: NavStyle::default(),
            rest_reminder: RestReminder::default(),
            backup_reminder: BackupReminder::default(),
            rest_sound: RestSound::default(),
            screen: WorkoutScreen::default(),
            suggestions: Suggestions::default(),
            weekly_goal: DEFAULT_WEEKLY_GOAL,
            set_logging: SetLogging::default(),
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
                target_weight: None,
                target_seconds: None,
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
        assert_eq!(steps, [50, 60, 70, 85, 100, 115, 130, 150, 175, 200]);
        assert_eq!(UiScale::default().percent(), 100);
        assert_eq!(UiScale::clamped(0).percent(), 50);
        assert_eq!(UiScale::clamped(55).percent(), 50);
        assert_eq!(UiScale::clamped(65).percent(), 60);
        assert_eq!(UiScale::clamped(77).percent(), 70);
        assert_eq!(UiScale::clamped(78).percent(), 85);
        assert_eq!(UiScale::clamped(92).percent(), 85);
        assert_eq!(UiScale::clamped(93).percent(), 100);
        assert_eq!(UiScale::clamped(120).percent(), 115);
        assert_eq!(UiScale::clamped(999).percent(), 200);
        assert_eq!(UiScale::clamped(160).percent(), 150);
        assert_eq!(UiScale::default().step_index(), 4);
        assert_eq!(UiScale::clamped(130).step_index(), 6);
        let old: AppSettings = serde_json::from_str(r#"{"id":"x","updated_at":1}"#).unwrap();
        assert_eq!(old.backup_reminder, BackupReminder::Days7);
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
        assert_eq!(old.single_gym, None);
        let single: AppSettings =
            serde_json::from_str(r#"{"id":"x","updated_at":1,"single_gym":"g"}"#).unwrap();
        assert_eq!(single.single_gym, Some(id("g")));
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

    fn mk(
        sid: &str,
        wid: &str,
        ex: &str,
        started: i64,
        stopped: Option<i64>,
        reps: Option<u32>,
        grams: Option<u32>,
    ) -> Set {
        Set {
            meta: RecordMeta::new(id(sid), Timestamp(0)),
            workout: id(wid),
            person: id("a"),
            step: id("st"),
            exercise: id(ex),
            machine: None,
            reps,
            weight: grams.map(Grams::new),
            level: None,
            settings: SettingSnapshot::new(),
            started_at: Timestamp(started),
            stopped_at: stopped.map(Timestamp),
        }
    }

    fn refs(v: &[Set]) -> Vec<&Set> {
        v.iter().collect()
    }

    #[test]
    fn last_time_is_the_newest_other_workout() {
        let sets = vec![
            mk("1", "w1", "press", 0, Some(10), Some(10), Some(50_000)),
            mk("2", "w2", "press", 100, Some(120), Some(10), Some(60_000)),
            mk("3", "w2", "press", 130, Some(150), Some(8), Some(55_000)),
            mk("4", "cur", "press", 200, Some(210), Some(5), Some(70_000)),
            mk("5", "w3", "squat", 300, Some(310), Some(5), Some(70_000)),
            {
                let mut d = mk("6", "w4", "press", 400, Some(410), Some(5), Some(1));
                d.meta.soft_delete(Timestamp(1));
                d
            },
        ];
        let got = last_time(&id("a"), &id("press"), &id("cur"), &sets);
        let ids: Vec<&str> = got.iter().map(|s| s.meta.id.as_str()).collect();
        assert_eq!(ids, ["2", "3"]);
        assert!(last_time(&id("zed"), &id("press"), &id("cur"), &sets).is_empty());
    }

    fn input<'a>(done: &'a [&'a Set], last: &'a [&'a Set]) -> PrefillInput<'a> {
        PrefillInput {
            running: None,
            done_now: done,
            last_time: last,
            target_reps: 12,
            measure: Measure::Weight,
            first_weight: Some(Grams::new(5_000)),
        }
    }

    #[test]
    fn prefill_follows_last_time_by_set_number() {
        let last = vec![
            mk("1", "w", "press", 0, Some(1), Some(10), Some(60_000)),
            mk("2", "w", "press", 0, Some(2), Some(10), Some(60_000)),
            mk("3", "w", "press", 0, Some(3), Some(8), Some(55_000)),
        ];
        let now = vec![
            mk("4", "c", "press", 0, Some(1), Some(9), Some(62_000)),
            mk("5", "c", "press", 0, Some(2), Some(9), Some(62_000)),
        ];
        let last_refs = refs(&last);
        assert_eq!(
            prefill(input(&[], &last_refs)),
            (10, Some(Load::Weight(Grams::new(60_000))))
        );
        assert_eq!(
            prefill(input(&refs(&now), &last_refs)),
            (8, Some(Load::Weight(Grams::new(62_000))))
        );
        // Last time had fewer sets: repeat the one just done; with a third done set too.
        let short = refs(&last[..1]);
        assert_eq!(
            prefill(input(&refs(&now), &short)),
            (9, Some(Load::Weight(Grams::new(62_000))))
        );
        // No last time: the last set of this workout.
        assert_eq!(
            prefill(input(&refs(&now), &[])),
            (9, Some(Load::Weight(Grams::new(62_000))))
        );
        // Beyond last time's sets with nothing done now: its last set.
        let mut inp = input(&[], &last_refs);
        inp.running = Some(&now[0]);
        assert_eq!(prefill(inp), (9, Some(Load::Weight(Grams::new(62_000)))));
    }

    #[test]
    fn prefill_without_history_uses_target_and_list() {
        assert_eq!(
            prefill(input(&[], &[])),
            (12, Some(Load::Weight(Grams::new(5_000))))
        );
        let mut level = input(&[], &[]);
        level.measure = Measure::Level;
        assert_eq!(prefill(level), (12, Some(Load::Level(Level::new(1)))));
        let mut dur = input(&[], &[]);
        dur.measure = Measure::Duration;
        dur.target_reps = 0;
        assert_eq!(prefill(dur), (1, None));
    }

    #[test]
    fn the_planned_weight_is_only_for_someone_without_a_last_value() {
        let planned = |last: &[&Set]| {
            let mut input = input(&[], last);
            input.first_weight = Some(Grams::new(30_000));
            prefill(input)
        };
        assert_eq!(planned(&[]), (12, Some(Load::Weight(Grams::new(30_000)))));
        let last = mk(
            "1",
            "old",
            "press",
            1_000,
            Some(5_000),
            Some(8),
            Some(45_000),
        );
        assert_eq!(
            planned(&[&last]),
            (8, Some(Load::Weight(Grams::new(45_000))))
        );
    }

    #[test]
    fn elapsed_and_rest() {
        let running = mk("1", "w", "press", 1_000, None, None, None);
        assert_eq!(elapsed_ms(&running, Timestamp(43_000)), 42_000);
        assert_eq!(elapsed_ms(&running, Timestamp(500)), 0);
        let stopped = mk("2", "w", "press", 1_000, Some(5_000), Some(5), Some(1));
        assert_eq!(elapsed_ms(&stopped, Timestamp(99_000)), 4_000);

        let sets = vec![stopped];
        assert_eq!(
            rest_ms(&sets, &id("w"), &id("a"), Timestamp(89_000)),
            Some(84_000)
        );
        assert_eq!(rest_ms(&sets, &id("w"), &id("b"), Timestamp(89_000)), None);
        let with_running = vec![sets[0].clone(), running];
        assert_eq!(
            rest_ms(&with_running, &id("w"), &id("a"), Timestamp(89_000)),
            None
        );
    }

    #[test]
    fn edit_stopped_rules() {
        let clock = FixedClock::new(Timestamp(77));
        let mut set = mk("1", "w", "press", 0, Some(5), Some(8), Some(60_000));
        assert_eq!(
            edit_stopped(&mut set, Measure::Weight, Some(0), None, &clock),
            Err(LogError::RepsMissing)
        );
        edit_stopped(
            &mut set,
            Measure::Weight,
            Some(8),
            Some(Load::Weight(Grams::new(62_500))),
            &clock,
        )
        .unwrap();
        assert_eq!(set.weight, Some(Grams::new(62_500)));
        assert_eq!(set.meta.updated_at, Timestamp(77));
        assert_eq!(
            edit_stopped(
                &mut set,
                Measure::Level,
                Some(8),
                Some(Load::Weight(Grams::new(1))),
                &clock
            ),
            Err(LogError::WrongMeasure(Measure::Level))
        );
        edit_stopped(&mut set, Measure::Duration, None, None, &clock).unwrap();
        let mut running = mk("2", "w", "press", 0, None, Some(8), None);
        assert_eq!(
            edit_stopped(&mut running, Measure::Weight, Some(8), None, &clock),
            Err(LogError::NotStopped)
        );
    }

    #[test]
    fn remove_set_soft_deletes() {
        let mut set = mk("1", "w", "press", 0, Some(5), Some(8), Some(1));
        remove_set(&mut set, &FixedClock::new(Timestamp(9)));
        assert!(set.meta.is_deleted());
        assert_eq!(set.meta.deleted_at, Some(Timestamp(9)));
    }

    #[test]
    fn finish_running_stops_or_deletes() {
        let sets = vec![
            mk("1", "w", "press", 100, None, Some(8), Some(1)),
            mk("2", "w", "press", 100, None, None, None),
            mk("3", "w", "plank", 100, None, None, None),
            mk("4", "other", "press", 100, None, Some(8), Some(1)),
            mk("5", "w", "press", 100, Some(150), Some(8), Some(1)),
        ];
        let measure = |e: &RecordId| {
            if e.as_str() == "plank" {
                Measure::Duration
            } else {
                Measure::Weight
            }
        };
        let clock = FixedClock::new(Timestamp(999));
        let (stopped, deleted) = finish_running(&sets, &id("w"), measure, Timestamp(500), &clock);
        let ids = |v: &[Set]| {
            v.iter()
                .map(|s| s.meta.id.as_str().to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&stopped), ["1", "3"]);
        assert_eq!(ids(&deleted), ["2"]);
        assert_eq!(stopped[0].stopped_at, Some(Timestamp(500)));
        assert_eq!(stopped[0].meta.updated_at, Timestamp(999));
        assert!(deleted[0].meta.is_deleted());
        // Never before the start.
        let (stopped, _) = finish_running(&sets, &id("w"), measure, Timestamp(50), &clock);
        assert_eq!(stopped[0].stopped_at, Some(Timestamp(100)));
    }

    #[test]
    fn rest_reminder_default_serde_and_ready() {
        let old: AppSettings = serde_json::from_str(r#"{"id":"x","updated_at":1}"#).unwrap();
        assert_eq!(old.rest_reminder, RestReminder::S90);
        assert_eq!(old.rest_reminder.millis(), Some(90_000));
        let off: AppSettings =
            serde_json::from_str(r#"{"id":"x","updated_at":1,"rest_reminder":"off"}"#).unwrap();
        assert_eq!(off.rest_reminder, RestReminder::Off);
        assert_eq!(
            serde_json::to_string(&RestReminder::S180).unwrap(),
            r#""s180""#
        );
        assert!(!rest_ready(89_000, RestReminder::S90));
        assert!(rest_ready(90_000, RestReminder::S90));
        assert!(!rest_ready(10_000_000, RestReminder::Off));
        assert_eq!(RestReminder::S60.millis(), Some(60_000));
        assert_eq!(RestReminder::S120.millis(), Some(120_000));
    }

    fn at(mut s: Set, started: i64) -> Set {
        s.started_at = Timestamp(started);
        s
    }

    #[test]
    fn resume_step_stays_on_an_unfinished_step() {
        let w = workout(&["a"], 3);
        let sets = vec![done(&w, "a", 0, 20)];
        assert_eq!(
            resume_step(&w, &id("a"), &sets, &[]),
            Some(w.steps[0].id.clone())
        );
        // 3 of 3 sets: done.
        let full: Vec<Set> = (0..3).map(|i| done(&w, "a", 0, 20 + i)).collect();
        assert_eq!(resume_step(&w, &id("a"), &full, &[]), None);
        // A running set: the caller uses it.
        let running = vec![start(&w, "a", 0, &[]).unwrap()];
        assert_eq!(resume_step(&w, &id("a"), &running, &[]), None);
        // A skip of the step.
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(Timestamp(40));
        let sk = skip(&w, &id("a"), &w.steps[0].id, &[], &ids, &clock).unwrap();
        assert_eq!(resume_step(&w, &id("a"), &sets, &[sk]), None);
        // Nothing logged, or another person.
        assert_eq!(resume_step(&w, &id("a"), &[], &[]), None);
        assert_eq!(resume_step(&w, &id("b"), &sets, &[]), None);
    }

    #[test]
    fn resume_step_looks_at_the_newest_set_only() {
        let w = workout(&["a"], 3);
        let sets = vec![
            at(done(&w, "a", 0, 20), 10),
            at(done(&w, "a", 1, 40), 30),
            at(done(&w, "a", 1, 60), 50),
            at(done(&w, "a", 1, 80), 70),
        ];
        // Step 0 has 1 of 3, but the newest set is on step 1, which is complete.
        assert_eq!(resume_step(&w, &id("a"), &sets, &[]), None);
        let sets = vec![at(done(&w, "a", 0, 20), 10), at(done(&w, "a", 1, 40), 30)];
        assert_eq!(
            resume_step(&w, &id("a"), &sets, &[]),
            Some(w.steps[1].id.clone())
        );
    }

    #[test]
    fn set_rows_follow_target_done_and_last_time() {
        let w = workout(&["a"], 1);
        let done_sets = vec![done(&w, "a", 0, 20), done(&w, "a", 0, 30)];
        let last: Vec<Set> = (0..4)
            .map(|i| {
                mk(
                    &format!("l{i}"),
                    "old",
                    "ex0",
                    0,
                    Some(1),
                    Some(10),
                    Some(60_000),
                )
            })
            .collect();
        let (d, l) = (refs(&done_sets), refs(&last));
        let rows = set_rows(3, None, &d, &l);
        assert_eq!(rows.len(), 4);
        assert!(matches!(rows[0].today, RowToday::Done(_)));
        assert!(matches!(rows[1].today, RowToday::Done(_)));
        assert_eq!(rows[2].today, RowToday::Next);
        assert_eq!(rows[3].today, RowToday::Later);
        assert!(rows[3].extra && !rows[2].extra);
        assert_eq!(rows[3].last.map(|s| s.meta.id.as_str()), Some("l3"));
        assert_eq!(rows[0].number, 1);

        let running = start(&w, "a", 0, &[]).unwrap();
        let rows = set_rows(3, Some(&running), &d, &[]);
        assert_eq!(rows.len(), 3);
        assert!(matches!(rows[2].today, RowToday::Running(_)));
        assert!(rows.iter().all(|r| r.today != RowToday::Next));

        let rows = set_rows(0, None, &[], &[]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].today, RowToday::Next);
    }

    #[test]
    fn rest_left_counts_down_and_over() {
        let r = RestReminder::S90;
        assert_eq!(rest_left(60_000, r, 15_000), Some(RestLeft::Left(45_000)));
        assert_eq!(rest_left(120_000, r, 0), Some(RestLeft::Over(30_000)));
        assert_eq!(rest_left(10_000, r, -120_000), Some(RestLeft::Left(5_000)));
        assert_eq!(rest_left(15_000, r, -120_000), Some(RestLeft::Over(0)));
        assert_eq!(
            rest_left(0, RestReminder::S180, 900_000),
            Some(RestLeft::Left(REST_MAX_MS))
        );
        assert_eq!(rest_left(1, RestReminder::Off, 0), None);
    }

    #[test]
    fn prefill_keeps_a_deliberate_load() {
        let last: Vec<Set> = [60_000, 60_000, 60_000]
            .iter()
            .enumerate()
            .map(|(i, g)| {
                mk(
                    &format!("l{i}"),
                    "w",
                    "press",
                    0,
                    Some(i as i64),
                    Some(10),
                    Some(*g),
                )
            })
            .collect();
        let now = vec![mk("n", "c", "press", 0, Some(1), Some(10), Some(62_500))];
        assert_eq!(
            prefill(input(&refs(&now), &refs(&last))),
            (10, Some(Load::Weight(Grams::new(62_500))))
        );
        // The pattern of last time is followed: 60, 62.5, 65.
        let pattern: Vec<Set> = [60_000, 62_500, 65_000]
            .iter()
            .enumerate()
            .map(|(i, g)| {
                mk(
                    &format!("p{i}"),
                    "w",
                    "press",
                    0,
                    Some(i as i64),
                    Some(10),
                    Some(*g),
                )
            })
            .collect();
        let now = vec![mk("n", "c", "press", 0, Some(1), Some(10), Some(60_000))];
        assert_eq!(
            prefill(input(&refs(&now), &refs(&pattern))),
            (10, Some(Load::Weight(Grams::new(62_500))))
        );
        // Changed load and no last-time set to take the reps from: keep the reps just done.
        let now = vec![mk("n", "c", "press", 0, Some(1), Some(7), Some(62_500))];
        let one = refs(&last[..1]);
        assert_eq!(
            prefill(input(&refs(&now), &one)),
            (7, Some(Load::Weight(Grams::new(62_500))))
        );
    }

    #[test]
    fn new_settings_default_for_old_data() {
        let old: AppSettings = serde_json::from_str(r#"{"id":"x","updated_at":1}"#).unwrap();
        assert_eq!(old.rest_sound, RestSound::Off);
        assert_eq!(old.screen, WorkoutScreen::KeepOn);
        assert_eq!(old.suggestions, Suggestions::Show);
        let s: AppSettings = serde_json::from_str(
            r#"{"id":"x","updated_at":1,"rest_sound":"beep","screen":"normal","suggestions":"hide"}"#,
        )
        .unwrap();
        assert_eq!(
            (s.rest_sound, s.screen, s.suggestions),
            (RestSound::Beep, WorkoutScreen::Normal, Suggestions::Hide)
        );
        let new = AppSettings::new(&SeqIdSource::new(), &FixedClock::new(Timestamp(1)));
        assert_eq!(new.rest_sound, RestSound::Off);
    }

    #[test]
    fn settings_saved_before_the_goal_get_the_defaults() {
        let old: AppSettings = serde_json::from_str(r#"{"id":"x","updated_at":1}"#).unwrap();
        assert_eq!((old.weekly_goal, old.set_logging), (2, SetLogging::OneTap));
        let high: AppSettings = serde_json::from_str(
            r#"{"id":"x","updated_at":1,"weekly_goal":900,"set_logging":"start_stop"}"#,
        )
        .unwrap();
        assert_eq!(
            (high.weekly_goal, high.set_logging),
            (7, SetLogging::StartStop)
        );
    }

    #[test]
    fn one_call_logs_a_finished_set() {
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(Timestamp(100_000));
        let w = workout(&["a"], 1);
        let st = &w.steps[0];
        let log = |w: &Workout, person: &str, measure, values, sets: &[Set]| {
            log_set_now(
                w,
                &id(person),
                &st.id,
                &st.exercise,
                None,
                SettingSnapshot::default(),
                measure,
                values,
                sets,
                &ids,
                &clock,
            )
        };
        let values = SetValues {
            reps: Some(10),
            load: Some(Load::Weight(Grams::new(20_000))),
            length_ms: 0,
        };
        let set = log(&w, "a", Measure::Weight, values, &[]).unwrap();
        assert_eq!(set.stopped_at, Some(Timestamp(100_000)));
        assert_eq!(set.started_at, Timestamp(100_000));
        assert_eq!(set.weight, Some(Grams::new(20_000)));
        assert_eq!(
            log(&w, "b", Measure::Weight, values, &[]),
            Err(LogError::NotActive(id("b")))
        );
        let running = [start(&w, "a", 0, &[]).unwrap()];
        assert_eq!(
            log(&w, "a", Measure::Weight, values, &running),
            Err(LogError::AlreadyRunning(id("a")))
        );
        assert_eq!(
            log(&w, "a", Measure::Weight, SetValues::default(), &[]),
            Err(LogError::RepsMissing)
        );
        let timed = SetValues {
            length_ms: 60_000,
            ..SetValues::default()
        };
        let set = log(&w, "a", Measure::Duration, timed, &[]).unwrap();
        assert_eq!(set.started_at, Timestamp(40_000));
        assert_eq!(set.stopped_at, Some(Timestamp(100_000)));
    }
}
