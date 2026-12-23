//! Screen `workout`. Owned by task #43.
//!
//! The magic button logs the sets: Up starts, Down stops, Right moves on to the next exercise
//! and Left goes back; every move is held ([ADR 0009]). Above it the screen shows whose turn it
//! is (a small carousel that also joins and removes people), the values of the set and the
//! machine's settings. A value changed during an exercise applies at once; after the set the
//! screen asks where to keep it ([ADR 0008]).
//!
//! [ADR 0009]: ../../../../docs/adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md
//! [ADR 0008]: ../../../../docs/adr/0008-typed-machine-settings-and-workout-participants.md

mod actions;
mod device;
mod dock;
mod exercises;
mod options;
mod screen;
mod words;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use leptos::prelude::*;
use pumpen_core::adapt::{self, Fit, Proposal, Reason};
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::Gym;
use pumpen_core::kinds::{ExerciseKind, Measure};
use pumpen_core::logging::{
    AppSettings, Load, NavStyle, NextOutcome, PrefillInput, REST_MAX_MS, REST_MIN_MS, RestLeft,
    RestReminder, RestSound, RowToday, Set as LoggedSet, SetLogging, SetValues, Suggestions,
    WorkoutScreen, current_step, elapsed_ms, finish_running, last_time, log_set_now, next_active,
    next_exercise, prefill, remove_set, rest_left, rest_ms, resume_step, running_set, set_rows,
    start_set, stop_set, update_values,
};
use pumpen_core::machine::Machine;
use pumpen_core::muscle::{MuscleGroup, muscle_name};
use pumpen_core::person::{Person, initials};
use pumpen_core::plan::{Plan, PlanStep};
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::progression::{self, Gain, Reason as SuggestReason, SuggestInput, Suggestion};
use pumpen_core::quick::{ensure_machine, first_weight};
use pumpen_core::record::{Record, RecordId, RecordMeta, Timestamp};
use pumpen_core::settings::{
    KeepChoice, MachineSetting, SettingField, SettingKind, SettingScope, SettingSnapshot,
    SettingValue, apply_keep, offered_choices, resolve, snapshot,
};
use pumpen_core::stats::bests;
use pumpen_core::units::Grams;
use pumpen_core::weights::format_kg_exact;
use pumpen_core::workout::{Skip, Step, Workout, step_has_sets, targets_from_last};
use pumpen_core::workout_type::{WorkoutType, type_name};
use pumpen_ui::avatar::{AvatarChip, PersonChips};
use pumpen_ui::badge::Badge;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::carousel::{Carousel, CarouselItem};
use pumpen_ui::display::{SetList, SetMark, SetRow as ListRow};
use pumpen_ui::dock::Dock;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction, TimeBar, Toast, ToastTone};
use pumpen_ui::gesture::Direction;
use pumpen_ui::input::{Stepper, Toggle, ValueField};
use pumpen_ui::layout::{Gap, Justify, Page, Row, Stack};
use pumpen_ui::magic_button::MoveSpec;
use pumpen_ui::menu::{Disclosure, MenuGroup, MenuRow};
use pumpen_ui::sheet::Sheet;
use pumpen_ui::swipe_row::SwipeRow;
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};

use crate::nav::{
    IdentifyIntent, Nav, Screen, back_home, navigate, replace, show_toast, use_moves,
};
use crate::screens::add_exercise::{AddExerciseSheet, Picked};
use crate::screens::exercises::group_by_muscle;
use crate::screens::identify::take_picked_machine;
use crate::screens::muscle_groups;
use crate::screens::summary::{
    FixSetDialog, FixTarget, Values, fix_target, load_stepper, reps_stepper, weight_list,
};
use crate::screens::workout_types;
use crate::state::AppState;

pub(crate) use self::device::commit_typing;
use self::device::*;
pub use self::screen::View;
use self::words::*;

/// The minutes "Log 10 min" starts with for someone who never did the exercise.
const DEFAULT_MINUTES: u32 = 10;

/// Targets of a step added during the workout.
const NEW_STEP_SETS: u32 = 3;
const NEW_STEP_REPS: u32 = 10;

thread_local! {
    /// Set when the identify screen was opened to add an exercise: the picked machine then
    /// becomes a new step instead of filling a step that has no machine yet.
    static ADD_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Unsaved-to-the-machine changes of setting values, by person, machine and exercise.
type Edits = BTreeMap<(RecordId, RecordId, RecordId), BTreeMap<RecordId, SettingValue>>;

/// Everything the screen reads from the database, loaded once and kept up to date by the
/// writes it makes. A record is replaced here only after its write succeeded.
#[derive(Clone)]
struct Data {
    workout: Workout,
    people: Vec<Person>,
    machines: Vec<Machine>,
    exercises: Vec<Exercise>,
    sets: Vec<LoggedSet>,
    /// The live stopped sets of earlier workouts, for "last time" and the prefill.
    earlier_sets: Arc<Vec<LoggedSet>>,
    skips: Vec<Skip>,
    settings: Vec<MachineSetting>,
    app: Option<AppSettings>,
    /// The plan the workout was started from, if it still exists.
    plan: Option<Plan>,
    gym_name: String,
    own_muscles: Vec<MuscleGroup>,
    own_types: Vec<WorkoutType>,
}

/// The people the workout screen shows: the live ones, plus removed people who are in this
/// workout, so a running workout keeps its participants.
fn visible_people(all: Vec<Person>, workout: &Workout) -> Vec<Person> {
    all.into_iter()
        .filter(|p| {
            !p.meta.is_deleted() || workout.participants.iter().any(|q| q.person == p.meta.id)
        })
        .collect()
}

async fn load(state: &AppState, id: &RecordId) -> Result<Data, String> {
    let workout = state
        .repository::<Workout>()
        .get(id)
        .await
        .map_err(|e| e.to_string())?
        .filter(|w| !w.meta.is_deleted())
        .ok_or_else(|| "This workout does not exist any more.".to_string())?;
    let people = visible_people(
        state.people().list_all().await.unwrap_or_default(),
        &workout,
    );
    let machines = state
        .repository::<Machine>()
        .list()
        .await
        .unwrap_or_default();
    let exercises = state.exercises().list().await.unwrap_or_default();
    let of_workout = |w: &RecordId| w == id;
    let (sets, earlier_sets): (Vec<LoggedSet>, Vec<LoggedSet>) = state
        .repository::<LoggedSet>()
        .list()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|s| of_workout(&s.workout) || (!s.meta.is_deleted() && !s.is_running()))
        .partition(|s| of_workout(&s.workout));
    let skips = state
        .repository::<Skip>()
        .list()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|s| of_workout(&s.workout))
        .collect();
    let settings = state.machine_settings().list().await.unwrap_or_default();
    let app = state
        .repository::<AppSettings>()
        .list()
        .await
        .unwrap_or_default()
        .into_iter()
        .next();
    let plan = match &workout.plan {
        Some(plan_id) => state
            .repository::<Plan>()
            .get(plan_id)
            .await
            .ok()
            .flatten()
            .filter(|p| !p.meta.is_deleted()),
        None => None,
    };
    let gym_name = state
        .repository::<Gym>()
        .get(&workout.gym)
        .await
        .ok()
        .flatten()
        .map(|g| g.name)
        .unwrap_or_default();
    let own_muscles = muscle_groups::load(state).await;
    let own_types = workout_types::load(state).await;
    Ok(Data {
        workout,
        people,
        machines,
        exercises,
        sets,
        earlier_sets: Arc::new(earlier_sets),
        skips,
        settings,
        app,
        plan,
        gym_name,
        own_muscles,
        own_types,
    })
}

/// Replaces the record with the same id, or appends it.
/// Replaces the record with the same id, or appends it.
fn upsert<T: Record>(list: &mut Vec<T>, record: T) {
    match list.iter_mut().find(|r| r.meta().id == record.meta().id) {
        Some(slot) => *slot = record,
        None => list.push(record),
    }
}

/// The fit of the exercise of a workout step at the workout's gym, as if it were a plan step
/// without a preferred machine.
fn fit_of(data: &Data, exercise: &RecordId, step: &Step) -> Fit {
    let plan = data.plan.clone().unwrap_or_else(|| Plan {
        meta: RecordMeta::new(RecordId::new(""), Timestamp(0)),
        name: String::new(),
        steps: Vec::new(),
        workout_type: None,
    });
    let probe = PlanStep {
        exercise: exercise.clone(),
        machine: None,
        target_sets: step.target_sets,
        target_reps: step.target_reps,
        target_weight: step.target_weight,
        target_seconds: step.target_seconds,
    };
    adapt::fit_step(
        &probe,
        &plan,
        &data.workout.gym,
        &data.exercises,
        &data.machines,
    )
}

/// The name of an exercise of the workout's data.
fn exercise_name(data: &Data, id: &RecordId) -> String {
    data.exercises
        .iter()
        .find(|e| &e.meta.id == id)
        .map_or_else(|| "Exercise".to_string(), |e| e.name.clone())
}

/// Puts `exercise` on `machine` in place of the exercise of `step`, and remembers the exercise
/// the step had as planned. Choosing the planned exercise again undoes the replacement.
/// Returns false when the step is unknown.
fn replace_step(
    workout: &mut Workout,
    step: &RecordId,
    exercise: &RecordId,
    machine: &RecordId,
) -> bool {
    let Some(slot) = workout.steps.iter_mut().find(|s| &s.id == step) else {
        return false;
    };
    if slot.replaces.is_none() {
        slot.replaces = Some(slot.exercise.clone());
    }
    slot.exercise = exercise.clone();
    slot.machine = Some(machine.clone());
    if slot.replaces.as_ref() == Some(exercise) {
        slot.replaces = None;
    }
    true
}

/// Takes a replacement back: the step has the planned exercise again and no machine. Returns
/// false when the step has no replacement.
fn restore_step(workout: &mut Workout, step: &RecordId) -> bool {
    let Some(slot) = workout.steps.iter_mut().find(|s| &s.id == step) else {
        return false;
    };
    match slot.replaces.take() {
        Some(original) => {
            slot.exercise = original;
            slot.machine = None;
            true
        }
        None => false,
    }
}

/// The index of the plan step that `step` of the workout was copied from: the one at the same
/// position when it has the planned exercise, else the first with that exercise.
fn plan_index(plan: &Plan, workout: &Workout, step: &RecordId) -> Option<usize> {
    let slot = workout.steps.iter().position(|s| &s.id == step)?;
    let planned = workout.steps[slot]
        .replaces
        .as_ref()
        .unwrap_or(&workout.steps[slot].exercise);
    if plan.steps.get(slot).is_some_and(|p| &p.exercise == planned) {
        return Some(slot);
    }
    plan.steps.iter().position(|p| &p.exercise == planned)
}

/// A copy of `plan` whose step for `step` has the exercise and machine of the replacement.
/// `None` when no plan step matches or it has the exercise already.
fn plan_with_replacement(
    plan: &Plan,
    workout: &Workout,
    step: &RecordId,
    now: Timestamp,
) -> Option<Plan> {
    let slot = workout.steps.iter().find(|s| &s.id == step)?;
    slot.replaces.as_ref()?;
    let index = plan_index(plan, workout, step)?;
    if plan.steps[index].exercise == slot.exercise {
        return None;
    }
    let mut changed = plan.clone();
    changed.steps[index].exercise = slot.exercise.clone();
    changed.steps[index].machine = slot.machine.clone();
    // The planned weight and time belonged to the exercise that was there.
    changed.steps[index].target_weight = None;
    changed.steps[index].target_seconds = None;
    changed.meta.touch(now);
    Some(changed)
}

/// The live exercises that have a machine in the workout's gym, with that machine.
fn ready_here(data: &Data) -> Vec<(RecordId, RecordId)> {
    let probe = Step {
        id: RecordId::new(""),
        exercise: RecordId::new(""),
        machine: None,
        target_sets: 1,
        target_reps: 1,
        target_weight: None,
        target_seconds: None,
        replaces: None,
    };
    data.exercises
        .iter()
        .filter(|e| !e.meta.is_deleted())
        .filter_map(|e| match fit_of(data, &e.meta.id, &probe) {
            Fit::Ready { machine } => Some((e.meta.id.clone(), machine)),
            _ => None,
        })
        .collect()
}

/// Whether the exercise trains nothing known: no muscles and no types of its own.
fn trains_nothing_known(exercise: Option<&Exercise>) -> bool {
    exercise.is_none_or(|e| e.muscles.is_empty() && e.workout_types.is_empty())
}

/// The workout as `person` sees it: the steps before the point where they joined are left out.
/// That point is the latest step anyone had a set or a skip on before the person joined, so a
/// person who is swiped in later is not forced through the exercises they were not there for.
fn seen_by(workout: &Workout, person: &RecordId, sets: &[LoggedSet], skips: &[Skip]) -> Workout {
    let mut seen = workout.clone();
    let joined = workout
        .participants
        .iter()
        .rev()
        .find(|p| &p.person == person && p.left_at.is_none())
        .map(|p| p.joined_at);
    let Some(joined) = joined else {
        return seen;
    };
    let touched = |step: &Step| {
        sets.iter().any(|s| {
            !s.meta.is_deleted()
                && s.workout == workout.meta.id
                && s.step == step.id
                // By its end: "Log 10 min" starts a set in the past.
                && s.stopped_at.unwrap_or(s.started_at) < joined
        }) || skips.iter().any(|k| {
            !k.meta.is_deleted()
                && k.workout == workout.meta.id
                && k.step == step.id
                && k.meta.updated_at < joined
        })
    };
    let floor = workout.steps.iter().rposition(touched).unwrap_or(0);
    seen.steps.drain(..floor);
    seen
}

/// The step `person` is on: the one of their running set, else the one they stay on after
/// logging a set (`cursor`), else the one they were in the middle of (`resume_step`, so a
/// reload keeps the place), else the first step they have neither logged nor skipped.
fn displayed_step(
    workout: &Workout,
    person: &RecordId,
    sets: &[LoggedSet],
    skips: &[Skip],
    cursor: Option<&RecordId>,
) -> Option<RecordId> {
    if let Some(running) = running_set(sets, &workout.meta.id, person) {
        return Some(running.step.clone());
    }
    if let Some(cursor) = cursor
        && workout.steps.iter().any(|s| &s.id == cursor)
    {
        return Some(cursor.clone());
    }
    if let Some(step) = resume_step(workout, person, sets, skips) {
        return Some(step);
    }
    let seen = seen_by(workout, person, sets, skips);
    current_step(&seen, person, sets, skips).map(|s| s.id.clone())
}

/// The workout is at its end when no active person has an open exercise left.
fn at_end(workout: &Workout, sets: &[LoggedSet], skips: &[Skip]) -> bool {
    workout.active_participants().into_iter().all(|person| {
        let seen = seen_by(workout, person, sets, skips);
        current_step(&seen, person, sets, skips).is_none()
    })
}

/// The sets of `person` on `step` that were stopped.
fn logged_on<'a>(
    sets: &'a [LoggedSet],
    workout: &RecordId,
    person: &RecordId,
    step: &RecordId,
) -> Vec<&'a LoggedSet> {
    sets.iter()
        .filter(|s| {
            !s.meta.is_deleted()
                && &s.workout == workout
                && &s.person == person
                && &s.step == step
                && !s.is_running()
        })
        .collect()
}

/// The step `person` is on in the loaded data, `None` when they are not in the workout.
fn step_of<'a>(
    d: &'a Data,
    person: &RecordId,
    cursor: &BTreeMap<RecordId, RecordId>,
) -> Option<&'a Step> {
    if !d.workout.active_participants().contains(&person) {
        return None;
    }
    let id = displayed_step(&d.workout, person, &d.sets, &d.skips, cursor.get(person))?;
    d.workout.steps.iter().find(|s| s.id == id)
}

/// The machine default and the override for one exercise of one person.
fn settings_for(
    settings: &[MachineSetting],
    person: &RecordId,
    machine: &RecordId,
    exercise: &RecordId,
) -> (Option<MachineSetting>, Option<MachineSetting>) {
    let of = |s: &&MachineSetting| &s.person == person && &s.machine == machine;
    let default = settings
        .iter()
        .filter(of)
        .find(|s| s.exercise.is_none())
        .cloned();
    let exercise_override = settings
        .iter()
        .filter(of)
        .find(|s| s.exercise.as_ref() == Some(exercise))
        .cloned();
    (default, exercise_override)
}

/// The values of a running set that differ from what is stored: changes made before the app
/// was closed, which still have to be asked about after the set.
fn diff_edits(
    set: &LoggedSet,
    machine: &Machine,
    settings: &[MachineSetting],
) -> BTreeMap<RecordId, SettingValue> {
    let (default, exercise_override) =
        settings_for(settings, &set.person, &machine.meta.id, &set.exercise);
    resolve(
        &machine.setting_fields,
        default.as_ref(),
        exercise_override.as_ref(),
    )
    .into_iter()
    .filter_map(|r| {
        let value = set.settings.get(&r.field)?;
        (r.value.as_ref() != Some(value)).then(|| (r.field, value.clone()))
    })
    .collect()
}

/// Whether a tap logs a set, or starts and stops it.
fn one_tap(d: &Data) -> bool {
    d.app.as_ref().map(|a| a.set_logging).unwrap_or_default() == SetLogging::OneTap
}

/// How the exercise is measured.
fn measure_of(exercises: &[Exercise], id: &RecordId) -> Measure {
    exercises
        .iter()
        .find(|e| &e.meta.id == id)
        .map_or(Measure::Weight, |e| e.measure)
}

/// The planned sets nobody has logged or skipped yet, over everyone in the workout.
fn open_sets(d: &Data) -> usize {
    let wid = &d.workout.meta.id;
    d.workout
        .active_participants()
        .into_iter()
        .map(|person| {
            seen_by(&d.workout, person, &d.sets, &d.skips)
                .steps
                .iter()
                .filter(|step| {
                    !d.skips.iter().any(|k| {
                        !k.meta.is_deleted()
                            && &k.workout == wid
                            && &k.person == person
                            && k.step == step.id
                    })
                })
                .map(|step| {
                    (step.target_sets as usize)
                        .saturating_sub(logged_on(&d.sets, wid, person, &step.id).len())
                })
                .sum::<usize>()
        })
        .sum()
}

/// What a person is doing, under their face: the running set, the rest, or "Done".
fn person_state(
    d: &Data,
    p: &Person,
    now: Timestamp,
    cursor: &BTreeMap<RecordId, RecordId>,
    adjust: &BTreeMap<RecordId, i64>,
) -> Option<String> {
    let id = &p.meta.id;
    let wid = &d.workout.meta.id;
    if !d.workout.active_participants().contains(&id) || !d.workout.is_running() {
        return None;
    }
    if let Some(set) = running_set(&d.sets, wid, id) {
        return Some(clock_text(elapsed_ms(set, now)));
    }
    if !d.workout.steps.is_empty() && step_of(d, id, cursor).is_none() {
        return Some("Done".to_string());
    }
    rest_ms(&d.sets, wid, id, now)
        .map(|ms| rest_caption(ms, Ctx::reminder(d), adjust.get(id).copied().unwrap_or(0)))
}

/// The place of a workout as text: its id, then the selected person and each cursor.
fn place_text(
    workout: &RecordId,
    selected: Option<&RecordId>,
    cursor: &BTreeMap<RecordId, RecordId>,
) -> String {
    let mut text = format!("{}\n", workout.as_str());
    if let Some(person) = selected {
        text.push_str(&format!("* {}\n", person.as_str()));
    }
    for (person, step) in cursor {
        text.push_str(&format!("{} {}\n", person.as_str(), step.as_str()));
    }
    text
}

/// The selected person and the cursors in `text`, if it is the place of `workout`.
fn place_of(text: &str, workout: &RecordId) -> (Option<RecordId>, BTreeMap<RecordId, RecordId>) {
    let mut lines = text.lines();
    let (mut selected, mut cursor) = (None, BTreeMap::new());
    if lines.next() != Some(workout.as_str()) {
        return (selected, cursor);
    }
    for line in lines {
        match line.split_once(' ') {
            Some(("*", person)) => selected = Some(RecordId::new(person)),
            Some((person, step)) => {
                cursor.insert(RecordId::new(person), RecordId::new(step));
            }
            None => {}
        }
    }
    (selected, cursor)
}

/// A workout without activity for this long is offered to be finished at its last activity.
const STALE_MS: i64 = 3 * 3_600_000;

/// What happens to a running set when the workout is finished: it is logged (with its reps,
/// or its time for a duration) or removed because a set with reps has none.
fn running_fate(set: &LoggedSet, measure: Measure) -> bool {
    measure == Measure::Duration || set.reps.unwrap_or(0) >= 1
}

/// What the screen shows for the selected person, read from the signals at one moment.
struct Snap {
    data: Data,
    person: Person,
    /// Whether the person is an active participant of the workout.
    active: bool,
    step: Option<Step>,
    machine: Option<Machine>,
    exercise: Option<Exercise>,
    running: Option<LoggedSet>,
}

/// The question asked after a set whose settings were changed.
#[derive(Clone)]
struct Ask {
    person: RecordId,
    machine: RecordId,
    exercise: RecordId,
    per_exercise_only: bool,
    changes: Vec<(RecordId, String, SettingValue, SettingKind)>,
}

/// An exercise to choose for a machine that was just added and offers several.
#[derive(Clone)]
struct ExerciseChoice {
    machine: RecordId,
    options: Vec<(RecordId, String)>,
}

/// The person, step, reps and load that Undo puts back.
type Pending = (RecordId, RecordId, u32, Option<Load>);

/// The state of the screen. All fields are handles, so it is cheap to clone into closures.
#[derive(Clone)]
struct Ctx {
    state: AppState,
    data: RwSignal<Option<Data>>,
    /// The index of the person in the middle of the carousel.
    selected: RwSignal<usize>,
    message: RwSignal<Option<String>>,
    /// True while a write of a move is under way.
    busy: RwSignal<bool>,
    /// The reps and load shown for the selected person's set.
    reps: RwSignal<u32>,
    load: RwSignal<Option<Load>>,
    edits: RwSignal<Edits>,
    /// The step a person stays on after logging a set, until they move on.
    cursor: RwSignal<BTreeMap<RecordId, RecordId>>,
    ask: RwSignal<Option<Ask>>,
    choose_exercise: RwSignal<Option<ExerciseChoice>>,
    confirm_end: RwSignal<bool>,
    /// The exercises sheet, and why a row in it did nothing.
    sheet_open: RwSignal<bool>,
    /// "Machine and options" below the set list.
    machine_open: RwSignal<bool>,
    /// The dialog that lists the exercises that are ready here.
    pick_open: RwSignal<bool>,
    /// The sheet that adds an exercise.
    add_open: RwSignal<bool>,
    /// The step a swipe in that list asked to remove; the dialog asks before it goes.
    remove_ask: RwSignal<Option<RecordId>>,
    /// The current time, updated every second while the page is visible.
    now: RwSignal<Timestamp>,
    /// The logged set being fixed, and the values the dialog shows for it.
    fix: RwSignal<Option<FixTarget>>,
    /// The time of the last activity of a workout that has been open for too long.
    stale: RwSignal<Option<Timestamp>>,
    /// The change of this rest's target per person in ms, kept until their next set starts.
    adjust: RwSignal<BTreeMap<RecordId, i64>>,
    /// The steps (person, step) where the owner went back to last time's values, so the
    /// suggestion stays away until the screen is opened again.
    declined: RwSignal<Vec<(RecordId, RecordId)>>,
    /// The toast of this screen, with "Undo" after a logged set.
    toast: RwSignal<Option<String>>,
    toast_action: RwSignal<String>,
    toast_tone: RwSignal<ToastTone>,
    /// A toast that waits until the question about the settings is answered.
    held_note: StoredValue<Option<(String, bool, ToastTone)>>,
    undo: StoredValue<Option<actions::Undo>>,
    /// The last press of the main button that counted.
    last_press: StoredValue<Option<Timestamp>>,
    /// The person and step the shown values belong to.
    values_for: StoredValue<Option<(RecordId, RecordId)>>,
    /// The values Undo puts back.
    pending: StoredValue<Option<Pending>>,
    /// The minutes of "Log 10 min".
    minutes: RwSignal<u32>,
}

impl Ctx {
    fn new(state: AppState) -> Self {
        Self {
            state,
            data: RwSignal::new(None),
            selected: RwSignal::new(0),
            message: RwSignal::new(None),
            busy: RwSignal::new(false),
            reps: RwSignal::new(10),
            load: RwSignal::new(None),
            edits: RwSignal::new(BTreeMap::new()),
            cursor: RwSignal::new(BTreeMap::new()),
            ask: RwSignal::new(None),
            choose_exercise: RwSignal::new(None),
            confirm_end: RwSignal::new(false),
            sheet_open: RwSignal::new(false),
            machine_open: RwSignal::new(false),
            pick_open: RwSignal::new(false),
            add_open: RwSignal::new(false),
            remove_ask: RwSignal::new(None),
            now: RwSignal::new(Timestamp(0)),
            fix: RwSignal::new(None),
            stale: RwSignal::new(None),
            adjust: RwSignal::new(BTreeMap::new()),
            declined: RwSignal::new(Vec::new()),
            toast: RwSignal::new(None),
            toast_action: RwSignal::new(String::new()),
            toast_tone: RwSignal::new(ToastTone::Plain),
            held_note: StoredValue::new(None),
            undo: StoredValue::new(None),
            last_press: StoredValue::new(None),
            values_for: StoredValue::new(None),
            pending: StoredValue::new(None),
            minutes: RwSignal::new(10),
        }
    }

    fn say(&self, text: impl Into<String>) {
        self.message.set(Some(text.into()));
    }

    /// Takes over the loaded data: picks the person in the middle, restores the changes of a
    /// running set and handles a machine that was picked on the identify screen.
    fn init(&self, data: Data) {
        let workout = &data.workout;
        let running_person = data
            .sets
            .iter()
            .find(|s| !s.meta.is_deleted() && s.is_running())
            .map(|s| s.person.clone());
        let active = self.state.active_person.get_untracked();
        let in_workout = |id: &RecordId| workout.active_participants().contains(&id);
        let (stored_person, stored_cursor) = place_of(&kept_place(), &workout.meta.id);
        self.cursor.set(stored_cursor);
        let first = running_person
            .or_else(|| stored_person.filter(|id| data.people.iter().any(|p| &p.meta.id == id)))
            .or_else(|| active.map(|p| p.meta.id).filter(|id| in_workout(id)))
            .or_else(|| {
                workout
                    .active_participants()
                    .first()
                    .map(|id| (*id).clone())
            });
        if let Some(i) = first.and_then(|id| data.people.iter().position(|p| p.meta.id == id)) {
            self.selected.set(i);
        }
        let mut edits = Edits::new();
        for set in data
            .sets
            .iter()
            .filter(|s| !s.meta.is_deleted() && s.is_running())
        {
            let machine = set
                .machine
                .as_ref()
                .and_then(|id| data.machines.iter().find(|m| &m.meta.id == id));
            if let Some(machine) = machine {
                let diff = diff_edits(set, machine, &data.settings);
                if !diff.is_empty() {
                    edits.insert(
                        (
                            set.person.clone(),
                            machine.meta.id.clone(),
                            set.exercise.clone(),
                        ),
                        diff,
                    );
                }
            }
        }
        self.edits.set(edits);
        let now = self.state.clock.now();
        let last = data.workout.last_activity(&data.sets);
        if data.workout.is_running() && now.0 - last.0 > STALE_MS {
            self.stale.set(Some(last));
        }
        self.data.set(Some(data));
        let add_only = ADD_ONLY.with(|a| a.replace(false));
        if let Some(machine) = take_picked_machine() {
            self.add_machine(machine, add_only);
        } else if self.data.with_untracked(|d| {
            d.as_ref()
                .is_some_and(|d| d.workout.is_running() && d.workout.steps.is_empty())
        }) {
            // An empty workout asks for its first exercise by itself.
            self.add_open.set(true);
        }
    }

    fn snap(&self, tracked: bool) -> Option<Snap> {
        let data = if tracked {
            self.data.get()
        } else {
            self.data.get_untracked()
        }?;
        let selected = if tracked {
            self.selected.get()
        } else {
            self.selected.get_untracked()
        };
        let cursor = if tracked {
            self.cursor.get()
        } else {
            self.cursor.get_untracked()
        };
        let person = data.people.get(selected)?.clone();
        let id = &person.meta.id;
        let active = data.workout.active_participants().contains(&id);
        let running = running_set(&data.sets, &data.workout.meta.id, id).cloned();
        let step_id = if active {
            displayed_step(&data.workout, id, &data.sets, &data.skips, cursor.get(id))
        } else {
            None
        };
        let step = step_id.and_then(|sid| data.workout.steps.iter().find(|s| s.id == sid).cloned());
        let machine = step
            .as_ref()
            .and_then(|s| s.machine.as_ref())
            .and_then(|mid| data.machines.iter().find(|m| &m.meta.id == mid))
            .cloned();
        let exercise = step
            .as_ref()
            .and_then(|s| data.exercises.iter().find(|e| e.meta.id == s.exercise))
            .cloned();
        Some(Snap {
            data,
            person,
            active,
            step,
            machine,
            exercise,
            running,
        })
    }

    /// The suggestion for the first set of the step: only with the setting on, before any set
    /// of the person on the step in this workout, and until the owner goes back to last time.
    fn suggestion(&self, snap: &Snap) -> Option<Suggestion> {
        let d = &snap.data;
        if d.app
            .as_ref()
            .map_or(Suggestions::default(), |a| a.suggestions)
            == Suggestions::Hide
        {
            return None;
        }
        let step = snap.step.as_ref()?;
        let (wid, person) = (&d.workout.meta.id, &snap.person.meta.id);
        if self
            .declined
            .with(|list| list.iter().any(|(p, s)| p == person && s == &step.id))
        {
            return None;
        }
        if d.sets.iter().any(|s| {
            !s.meta.is_deleted() && &s.workout == wid && &s.person == person && s.step == step.id
        }) {
            return None;
        }
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let list = weight_list(snap.machine.as_ref(), snap.exercise.as_ref());
        let last = last_time(person, &step.exercise, wid, &d.earlier_sets);
        let before_last = progression::session_before(person, &step.exercise, wid, &d.earlier_sets);
        progression::suggest(SuggestInput {
            measure,
            target_sets: step.target_sets,
            target_reps: step.target_reps,
            last: &last,
            before_last: &before_last,
            list: (measure == Measure::Weight).then_some(&list),
            now: self.state.clock.now(),
        })
    }

    /// The word for the set just stopped, if it beat last time's set with the same number, or
    /// is a personal best. `set` is the stopped set as saved.
    fn good_word(&self, set: &LoggedSet) -> Option<String> {
        self.data.with_untracked(|d| {
            let d = d.as_ref()?;
            let wid = &d.workout.meta.id;
            let measure = d
                .exercises
                .iter()
                .find(|e| e.meta.id == set.exercise)
                .map_or(Measure::Weight, |e| e.measure);
            let mut done = logged_on(&d.sets, wid, &set.person, &set.step);
            done.sort_by_key(|s| s.stopped_at);
            let number = done.iter().position(|s| s.meta.id == set.meta.id)? + 1;
            let is_best = bests(
                &set.person,
                &set.exercise,
                measure,
                &d.sets,
                &d.earlier_sets,
            )
            .iter()
            .any(|b| b.set == set.meta.id);
            if is_best {
                return Some(format!("New best: {}", set_text(set, measure)));
            }
            let last = last_time(&set.person, &set.exercise, wid, &d.earlier_sets);
            progression::gain(set, last.get(number - 1).copied(), measure)
                .map(|gain| gain_text(number, gain))
        })
    }

    /// The reps and load a set starts with, or those of the running set.
    fn prefill(&self, snap: &Snap) -> (u32, Option<Load>) {
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let Some(step) = &snap.step else {
            return (NEW_STEP_REPS, None);
        };
        if let Some(suggestion) = self.suggestion(snap) {
            return (suggestion.reps, Some(suggested_load(suggestion.load)));
        }
        let (wid, person) = (&snap.data.workout.meta.id, &snap.person.meta.id);
        let mut done = logged_on(&snap.data.sets, wid, person, &step.id);
        done.sort_by_key(|s| s.stopped_at);
        let last = last_time(person, &step.exercise, wid, &snap.data.earlier_sets);
        prefill(PrefillInput {
            running: snap.running.as_ref(),
            done_now: &done,
            last_time: &last,
            target_reps: step.target_reps,
            measure,
            first_weight: step.planned_weight().or_else(|| {
                Some(first_weight(
                    snap.exercise
                        .as_ref()
                        .map_or(ExerciseKind::Machine, |e| e.kind),
                    &weight_list(snap.machine.as_ref(), snap.exercise.as_ref()),
                ))
            }),
        })
    }

    /// The value shown for a setting field: a change made now, else the stored value.
    fn effective(
        &self,
        person: &RecordId,
        machine: &Machine,
        exercise: &RecordId,
        field: &RecordId,
    ) -> Option<SettingValue> {
        let key = (person.clone(), machine.meta.id.clone(), exercise.clone());
        if let Some(value) = self
            .edits
            .with(|e| e.get(&key).and_then(|m| m.get(field)).cloned())
        {
            return Some(value);
        }
        self.stored(person, machine, exercise, field)
    }

    fn stored(
        &self,
        person: &RecordId,
        machine: &Machine,
        exercise: &RecordId,
        field: &RecordId,
    ) -> Option<SettingValue> {
        self.data.with(|d| {
            let d = d.as_ref()?;
            let (default, over) = settings_for(&d.settings, person, &machine.meta.id, exercise);
            resolve(&machine.setting_fields, default.as_ref(), over.as_ref())
                .into_iter()
                .find(|r| &r.field == field)?
                .value
        })
    }

    /// Saves a set; it shows as logged only once the write succeeded.
    async fn put_set(&self, set: LoggedSet) -> bool {
        match self.state.repository::<LoggedSet>().put(&set).await {
            Ok(()) => {
                self.data.update(|d| {
                    if let Some(d) = d {
                        upsert(&mut d.sets, set);
                    }
                });
                true
            }
            Err(e) => {
                self.say(format!("The set could not be saved: {e}"));
                false
            }
        }
    }

    async fn put_workout(&self, workout: Workout) -> bool {
        match self.state.repository::<Workout>().put(&workout).await {
            Ok(()) => {
                self.data.update(|d| {
                    if let Some(d) = d {
                        d.workout = workout;
                    }
                });
                true
            }
            Err(e) => {
                self.say(format!("The workout could not be saved: {e}"));
                false
            }
        }
    }

    fn set_reps(&self, reps: u32) {
        self.reps.set(reps);
        self.persist_values();
    }

    fn set_load(&self, load: Load) {
        self.load.set(Some(load));
        self.persist_values();
    }

    /// The value fields of the running set: a change applies and is saved at once.
    fn values(&self) -> Values {
        let (reps, load, say) = (self.clone(), self.clone(), self.clone());
        Values {
            reps: self.reps,
            load: self.load,
            on_reps: Callback::new(move |n| reps.set_reps(n)),
            on_load: Callback::new(move |l| load.set_load(l)),
            on_error: Callback::new(move |e: String| say.say(e)),
        }
    }

    /// Writes the values into the running set, if there is one.
    fn persist_values(&self) {
        let Some(snap) = self.snap(false) else {
            return;
        };
        let Some(mut set) = snap.running else {
            return;
        };
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let reps = (measure != Measure::Duration).then(|| self.reps.get_untracked());
        let load = self.load.get_untracked();
        if let Err(e) = update_values(&mut set, measure, reps, load, &self.state.clock) {
            self.say(e.to_string());
            return;
        }
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            this.put_set(set).await;
        });
    }

    /// A setting value changed now. It applies at once; the question where to keep it comes
    /// after the set.
    fn set_setting(&self, field: &SettingField, value: SettingValue) {
        if !field.kind.accepts(&value) {
            self.say("That value is outside the range of the field.");
            return;
        }
        let Some(snap) = self.snap(false) else {
            return;
        };
        let (Some(step), Some(machine)) = (&snap.step, &snap.machine) else {
            return;
        };
        let person = snap.person.meta.id.clone();
        let stored = self.stored(&person, machine, &step.exercise, &field.id);
        let key = (person, machine.meta.id.clone(), step.exercise.clone());
        self.edits.update(|edits| {
            let entry = edits.entry(key.clone()).or_default();
            if stored.as_ref() == Some(&value) {
                entry.remove(&field.id);
            } else {
                entry.insert(field.id.clone(), value.clone());
            }
            if entry.is_empty() {
                edits.remove(&key);
            }
        });
        // The set that is running records the value it was done with.
        if let Some(mut set) = snap.running {
            set.settings.insert(field.id.clone(), value);
            set.meta.touch(self.state.clock.now());
            let this = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                this.put_set(set).await;
            });
        }
    }

    fn edit_setting(&self, field: &SettingField, text: &str) {
        let parsed = match &field.kind {
            SettingKind::Number { .. } => text
                .trim()
                .parse::<i32>()
                .map_err(|_| "Enter a whole number.".to_string())
                .and_then(|n| field.kind.value_number(n).map_err(|e| e.to_string())),
            SettingKind::Letter { .. } => text
                .trim()
                .chars()
                .next()
                .ok_or_else(|| "Enter a letter.".to_string())
                .and_then(|c| {
                    field
                        .kind
                        .value_letter(c.to_ascii_uppercase())
                        .map_err(|e| e.to_string())
                }),
            SettingKind::Choice { options } => {
                let typed = text.trim().to_lowercase();
                options
                    .iter()
                    .position(|o| o.to_lowercase() == typed)
                    .ok_or_else(|| "Enter the name of one of the options.".to_string())
                    .and_then(|i| field.kind.value_choice(i as u32).map_err(|e| e.to_string()))
            }
            SettingKind::OnOff => return,
        };
        match parsed {
            Ok(value) => self.set_setting(field, value),
            Err(e) => self.say(format!("{}: {e}", field.name)),
        }
    }

    /// The question for the settings changed on this exercise, if any.
    fn question(&self, person: &RecordId, machine: &Machine, step: &Step) -> Option<Ask> {
        let key = (
            person.clone(),
            machine.meta.id.clone(),
            step.exercise.clone(),
        );
        let changes = self.edits.with_untracked(|e| e.get(&key).cloned())?;
        let changes: Vec<_> = machine
            .setting_fields
            .iter()
            .filter_map(|f| {
                changes
                    .get(&f.id)
                    .map(|v| (f.id.clone(), f.name.clone(), v.clone(), f.kind.clone()))
            })
            .collect();
        (!changes.is_empty()).then(|| Ask {
            person: person.clone(),
            machine: machine.meta.id.clone(),
            exercise: step.exercise.clone(),
            per_exercise_only: machine.per_exercise_only,
            changes,
        })
    }

    /// After a stopped set the carousel turns to the next person, per the phone setting.
    fn turn_to_next(&self, person: &RecordId) {
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let mode = data
            .app
            .as_ref()
            .map(|a| a.active_person_mode)
            .unwrap_or_default();
        let next = next_active(mode, &data.workout, person, &data.sets);
        if let Some(i) = next.and_then(|id| data.people.iter().position(|p| p.meta.id == id)) {
            self.selected.set(i);
        }
    }

    /// Puts the person on the first step they have neither logged nor skipped. The cursor is
    /// set rather than cleared, because without one `resume_step` would bring them back to an
    /// exercise they left before its target.
    fn go_to_open(&self, person: &RecordId) {
        let target = self.data.with_untracked(|d| {
            let d = d.as_ref()?;
            let seen = seen_by(&d.workout, person, &d.sets, &d.skips);
            current_step(&seen, person, &d.sets, &d.skips).map(|s| s.id.clone())
        });
        self.cursor.update(|c| match target {
            Some(id) => {
                c.insert(person.clone(), id);
            }
            None => {
                c.remove(person);
            }
        });
    }

    /// Right: the next exercise for the selected person; a skip if they logged nothing here.
    fn next(&self) {
        self.message.set(None);
        if self.busy.get_untracked() {
            return;
        }
        let Some(snap) = self.snap(false) else {
            return;
        };
        let data = &snap.data;
        let person = snap.person.meta.id.clone();
        if !snap.active {
            self.say(format!("{} is not in the workout.", snap.person.name));
            return;
        }
        if snap.running.is_some() {
            self.say("Stop the set first.");
            return;
        }
        let Some(step) = &snap.step else {
            self.say("There is no exercise left. Add an exercise or finish the workout.");
            return;
        };
        let wid = &data.workout.meta.id;
        let logged = !logged_on(&data.sets, wid, &person, &step.id).is_empty();
        if logged {
            let seen = seen_by(&data.workout, &person, &data.sets, &data.skips);
            if current_step(&seen, &person, &data.sets, &data.skips).is_none() {
                self.say("That was the last exercise. Add an exercise or finish the workout.");
                return;
            }
            self.go_to_open(&person);
            return;
        }
        let seen = seen_by(&data.workout, &person, &data.sets, &data.skips);
        // A step picked with "Do another first" is left without a skip: Next goes back to
        // the first open step.
        if current_step(&seen, &person, &data.sets, &data.skips).map(|s| &s.id) != Some(&step.id) {
            self.go_to_open(&person);
            return;
        }
        let outcome = next_exercise(
            &seen,
            &person,
            &data.sets,
            &data.skips,
            &self.state.ids,
            &self.state.clock,
        );
        match outcome {
            NextOutcome::Skipped(skip) => {
                self.busy.set(true);
                let this = self.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    match this.state.repository::<Skip>().put(&skip).await {
                        Ok(()) => {
                            this.data.update(|d| {
                                if let Some(d) = d {
                                    upsert(&mut d.skips, skip);
                                }
                            });
                            this.go_to_open(&person);
                        }
                        Err(e) => this.say(format!("The skip could not be saved: {e}")),
                    }
                    this.busy.set(false);
                });
            }
            NextOutcome::Moved => {
                self.go_to_open(&person);
            }
            NextOutcome::Finished => {
                self.say("There is no exercise left. Add an exercise or finish the workout.");
            }
        }
    }

    /// Swipe down on the carousel: the person joins.
    fn join(&self, index: usize) {
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let Some(person) = data.people.get(index) else {
            return;
        };
        let here = self.snap(false).and_then(|s| s.step).map(|s| s.id);
        let mut workout = data.workout.clone();
        match workout.join(person.meta.id.clone(), &self.state.clock) {
            Ok(()) => {
                if let Some(step) = here {
                    let id = person.meta.id.clone();
                    self.cursor.update(|c| {
                        c.insert(id, step);
                    });
                }
                self.save_workout(workout);
            }
            Err(e) => self.say(e.to_string()),
        }
    }

    /// Swipe up on the carousel: the person leaves.
    fn leave(&self, index: usize) {
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let Some(person) = data.people.get(index) else {
            return;
        };
        let id = person.meta.id.clone();
        if running_set(&data.sets, &data.workout.meta.id, &id).is_some() {
            self.say(format!("Stop {}'s set before they leave.", person.name));
            return;
        }
        if data.workout.active_participants().len() <= 1 {
            self.say("At least one person stays in the workout.");
            return;
        }
        let mut workout = data.workout.clone();
        match workout.leave(&id, &self.state.clock) {
            Ok(()) => {
                if self.selected.get_untracked() == index
                    && self.state.nav_style.get_untracked() == NavStyle::Bar
                {
                    let other = workout
                        .active_participants()
                        .first()
                        .and_then(|other| data.people.iter().position(|p| &p.meta.id == *other));
                    if let Some(other) = other {
                        self.selected.set(other);
                    }
                }
                self.save_workout(workout);
            }
            Err(e) => self.say(e.to_string()),
        }
    }

    fn save_workout(&self, workout: Workout) {
        self.message.set(None);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            this.put_workout(workout).await;
        });
    }

    /// Opens the identify screen to pick a machine for the workout.
    fn pick_machine(&self) {
        ADD_ONLY.with(|a| a.set(false));
        navigate(Screen::Identify(IdentifyIntent::Pick));
    }

    /// Opens the scanner; the machine it hands back becomes a new step of the workout.
    fn scan_to_add(&self) {
        ADD_ONLY.with(|a| a.set(true));
        navigate(Screen::Identify(IdentifyIntent::PickScan));
    }

    /// A machine was picked: it becomes the machine of the exercise that has none yet, or a
    /// new exercise is added at the end.
    fn add_machine(&self, machine_id: RecordId, add_only: bool) {
        let Some(snap) = self.snap(false) else {
            return;
        };
        let data = &snap.data;
        let Some(machine) = data.machines.iter().find(|m| m.meta.id == machine_id) else {
            self.say("That machine could not be found.");
            return;
        };
        if let Some(step) = &snap.step
            && step.machine.is_none()
            && (!add_only || machine.exercises.contains(&step.exercise))
            && !data
                .sets
                .iter()
                .any(|s| s.step == step.id && !s.meta.is_deleted())
        {
            let mut workout = data.workout.clone();
            let Some(slot) = workout.steps.iter_mut().find(|s| s.id == step.id) else {
                return;
            };
            slot.machine = Some(machine_id);
            workout.meta.touch(self.state.clock.now());
            // The machine now has the exercise, so the next workout finds it here.
            let link = (!machine.exercises.contains(&step.exercise)).then(|| {
                let mut linked = machine.clone();
                linked.exercises.push(step.exercise.clone());
                linked.meta.touch(self.state.clock.now());
                linked
            });
            let exercise_name = data
                .exercises
                .iter()
                .find(|e| e.meta.id == step.exercise)
                .map_or_else(|| "The exercise".to_string(), |e| e.name.clone());
            let this = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(linked) = link {
                    match this.state.repository::<Machine>().put(&linked).await {
                        Ok(()) => {
                            show_toast(format!("{exercise_name} is now on {}", linked.name));
                            this.data.update(|d| {
                                if let Some(d) = d {
                                    upsert(&mut d.machines, linked);
                                }
                            });
                        }
                        Err(e) => {
                            this.say(format!("The machine could not be saved: {e}"));
                            return;
                        }
                    }
                }
                this.save_workout(workout);
            });
            return;
        }
        let options: Vec<(RecordId, String)> = machine
            .exercises
            .iter()
            .filter_map(|id| {
                data.exercises
                    .iter()
                    .find(|e| &e.meta.id == id)
                    .map(|e| (id.clone(), e.name.clone()))
            })
            .collect();
        match options.len() {
            0 => self.say("This machine has no exercise yet. Open the machine and add one."),
            1 => self.add_step(Some(machine_id), options[0].0.clone()),
            _ => self.choose_exercise.set(Some(ExerciseChoice {
                machine: machine_id,
                options,
            })),
        }
    }

    /// Adds a step at the end and shows it. An exercise that is already a step of the workout
    /// is not added twice: the workout goes to that step instead.
    fn add_step(&self, machine: Option<RecordId>, exercise: RecordId) {
        self.message.set(None);
        let Some(snap) = self.snap(false) else {
            return;
        };
        let person = snap.person.meta.id.clone();
        let data = &snap.data;
        if let Some(existing) = data.workout.step_for(&exercise, machine.as_ref()) {
            let id = existing.id.clone();
            self.cursor.update(|c| {
                c.insert(person, id);
            });
            self.say("Already in this workout.");
            return;
        }
        let last = last_time(
            &person,
            &exercise,
            &data.workout.meta.id,
            &data.earlier_sets,
        );
        let (target_sets, target_reps) = targets_from_last(&last, (NEW_STEP_SETS, NEW_STEP_REPS));
        let mut workout = data.workout.clone();
        let step = PlanStep {
            exercise,
            machine,
            target_sets,
            target_reps,
            target_weight: None,
            target_seconds: None,
        };
        if let Err(e) = workout.add_step(step, &self.state.ids, &self.state.clock) {
            self.say(e.to_string());
            return;
        }
        let new_step = workout.steps.last().map(|s| s.id.clone());
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_workout(workout).await
                && let Some(id) = new_step
            {
                this.cursor.update(|c| {
                    c.insert(person, id);
                });
            }
        });
    }

    /// Whether the step of the snapshot logs without a machine (dumbbell, barbell, other).
    fn is_free(snap: &Snap) -> bool {
        snap.step.as_ref().is_some_and(|s| s.machine.is_none())
            && snap
                .exercise
                .as_ref()
                .is_some_and(|e| e.kind != ExerciseKind::Machine)
    }

    /// The proposals for the current step of the snapshot when the step has no machine and its
    /// exercise is not possible at this gym; `None` for any other step.
    fn missing_proposals(snap: &Snap) -> Option<Vec<Proposal>> {
        let step = snap.step.as_ref()?;
        if step.machine.is_some() || Self::is_free(snap) {
            return None;
        }
        match fit_of(&snap.data, &step.exercise, step) {
            Fit::Missing { proposals } => Some(proposals),
            _ => None,
        }
    }

    /// Saves a changed copy of the workout and then shows `notice` as a toast.
    fn change_workout(&self, notice: String, change: impl FnOnce(&mut Workout) -> bool) {
        self.message.set(None);
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let mut workout = data.workout;
        if !change(&mut workout) {
            return;
        }
        workout.meta.touch(self.state.clock.now());
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_workout(workout).await {
                show_toast(notice);
            }
        });
    }

    /// One tap: the step gets `exercise` on `machine` for this workout. The plan stays as it is.
    fn use_replacement(&self, step: RecordId, exercise: RecordId, machine: RecordId) {
        self.pick_open.set(false);
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let Some(current) = data.workout.steps.iter().find(|s| s.id == step) else {
            return;
        };
        let planned = current.replaces.as_ref().unwrap_or(&current.exercise);
        let notice = format!(
            "{} instead of {}",
            exercise_name(&data, &exercise),
            exercise_name(&data, planned)
        );
        self.change_workout(notice, move |w| replace_step(w, &step, &exercise, &machine));
    }

    /// Takes a replacement back: the step has its planned exercise again, and no machine.
    fn undo_replacement(&self, step: RecordId) {
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let Some(original) = data
            .workout
            .steps
            .iter()
            .find(|s| s.id == step)
            .and_then(|s| s.replaces.clone())
        else {
            return;
        };
        let notice = format!("Back to {}", exercise_name(&data, &original));
        self.change_workout(notice, move |w| restore_step(w, &step));
    }

    /// Changes the plan step of the replaced step to the replacement, for every gym.
    fn replace_in_plan(&self, step: RecordId) {
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let Some(plan) = &data.plan else {
            return;
        };
        let Some(changed) =
            plan_with_replacement(plan, &data.workout, &step, self.state.clock.now())
        else {
            return;
        };
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            match this.state.repository::<Plan>().put(&changed).await {
                Ok(()) => {
                    this.data.update(|d| {
                        if let Some(d) = d {
                            d.plan = Some(changed);
                        }
                    });
                    show_toast("Plan changed");
                }
                Err(e) => this.say(format!("The plan could not be saved: {e}")),
            }
        });
    }

    /// Asks to finish the workout; the question says what happens to running sets.
    fn ask_finish(&self) {
        self.message.set(None);
        self.confirm_end.set(true);
    }

    fn finish(&self) {
        self.finish_at(None);
    }

    /// Ends the workout at `at` (now by default): running sets are logged at that time or,
    /// without reps, removed; then the workout ends.
    fn finish_at(&self, at: Option<Timestamp>) {
        self.confirm_end.set(false);
        self.stale.set(None);
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let at = at.unwrap_or_else(|| self.state.clock.now());
        let measure_of = |id: &RecordId| {
            data.exercises
                .iter()
                .find(|e| &e.meta.id == id)
                .map_or(Measure::Weight, |e| e.measure)
        };
        let (stopped, deleted) = finish_running(
            &data.sets,
            &data.workout.meta.id,
            measure_of,
            at,
            &self.state.clock,
        );
        let mut workout = data.workout.clone();
        let workout_id = workout.meta.id.clone();
        if let Err(e) = workout.end_at(at, &self.state.clock) {
            self.say(e.to_string());
            return;
        }
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            for set in stopped.into_iter().chain(deleted) {
                if !this.put_set(set).await {
                    return;
                }
            }
            if this.put_workout(workout).await {
                this.state.active_workout.set(None);
                replace(Screen::Summary(workout_id));
            }
        });
    }

    /// Opens the dialog for the logged set `id`, the `number`-th of its step.
    fn open_fix(&self, id: &RecordId, number: usize) {
        self.data.with_untracked(|d| {
            let Some(d) = d else {
                return;
            };
            if let Some(set) = d.sets.iter().find(|s| &s.meta.id == id) {
                self.fix
                    .set(Some(fix_target(set, number, &d.exercises, &d.machines)));
            }
        });
    }

    /// Shows the values the next set starts with, unless a set is running.
    fn refresh_prefill(&self) {
        if let Some(snap) = self.snap(false)
            && snap.running.is_none()
        {
            let (reps, load) = self.prefill(&snap);
            self.reps.set(reps);
            self.load.set(load);
        }
    }

    /// The dialog for a workout that was left open: finish it when training really stopped.
    fn stale_dialog(&self, last: Timestamp) -> AnyView {
        let text = format!(
            "Last activity at {}.",
            when_text(last, self.state.clock.now())
        );
        let (finish, keep) = (self.clone(), self.clone());
        let actions = vec![
            DialogAction::new(
                format!("Finish at {}", hm_text(last)),
                ButtonVariant::Primary,
                Callback::new(move |()| finish.finish_at(Some(last))),
            ),
            DialogAction::new(
                "Keep going",
                ButtonVariant::Plain,
                Callback::new(move |()| keep.stale.set(None)),
            ),
        ];
        view! {
            <Dialog title="This workout is still open." actions=actions>
                <Text>{text}</Text>
            </Dialog>
        }
        .into_any()
    }

    /// The answer to the question after a set.
    fn answer(&self, ask: Ask, choice: KeepChoice) {
        self.ask.set(None);
        if let Some((text, undo, tone)) = self.held_note.try_update_value(Option::take).flatten() {
            self.show_note(text, undo, tone);
        }
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let (mut default, mut over) =
            settings_for(&data.settings, &ask.person, &ask.machine, &ask.exercise);
        let scope = SettingScope {
            person: ask.person.clone(),
            machine: ask.machine.clone(),
            exercise: Some(ask.exercise.clone()),
        };
        let (mut save_default, mut save_over) = (false, false);
        for (field, _, value, _) in &ask.changes {
            let result = apply_keep(
                &scope,
                default.as_ref(),
                over.as_ref(),
                field,
                value,
                choice,
                ask.per_exercise_only,
                &self.state.ids,
                &self.state.clock,
            );
            match result {
                Ok(kept) => {
                    if let Some(d) = kept.default {
                        default = Some(d);
                        save_default = true;
                    }
                    if let Some(o) = kept.exercise_override {
                        over = Some(o);
                        save_over = true;
                    }
                }
                Err(e) => {
                    self.say(e.to_string());
                    return;
                }
            }
        }
        let key = (ask.person, ask.machine, ask.exercise);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let repo = this.state.machine_settings();
            for record in [(save_default, default), (save_over, over)]
                .into_iter()
                .filter_map(|(save, r)| r.filter(|_| save))
            {
                if let Err(e) = repo.put(&record).await {
                    this.say(format!("The setting could not be saved: {e}"));
                    return;
                }
                this.data.update(|d| {
                    if let Some(d) = d {
                        upsert(&mut d.settings, record);
                    }
                });
            }
            this.edits.update(|e| {
                e.remove(&key);
            });
        });
    }

    fn carousel_items(&self) -> Vec<CarouselItem> {
        let now = self.now.get();
        let cursor = self.cursor.get();
        let adjust = self.adjust.get();
        self.data.with(|d| {
            let Some(d) = d else {
                return Vec::new();
            };
            let active = d.workout.active_participants();
            let caption = |p: &Person| {
                let state = person_state(d, p, now, &cursor, &adjust);
                Some(match state {
                    Some(state) => format!("{} \u{b7} {state}", p.name),
                    None => p.name.clone(),
                })
            };
            d.people
                .iter()
                .map(|p| CarouselItem {
                    key: p.meta.id.as_str().to_string(),
                    image: p.photo.clone(),
                    initials: initials(&p.name),
                    color: p.color.clone(),
                    dimmed: !active.contains(&&p.meta.id),
                    caption: caption(p),
                })
                .collect()
        })
    }

    /// The rest reminder of the phone.
    fn reminder(d: &Data) -> RestReminder {
        d.app.as_ref().map(|a| a.rest_reminder).unwrap_or_default()
    }

    /// The active people whose rest has reached the reminder.
    fn ready_people(&self) -> Option<Vec<RecordId>> {
        let now = self.now.get();
        let adjust = self.adjust.get();
        self.data.with(|d| {
            let d = d.as_ref()?;
            let wid = &d.workout.meta.id;
            d.workout
                .active_participants()
                .into_iter()
                .filter(|id| {
                    rest_ms(&d.sets, wid, id, now).is_some_and(|ms| {
                        let adjust = adjust.get(*id).copied().unwrap_or(0);
                        matches!(
                            rest_left(ms, Self::reminder(d), adjust),
                            Some(RestLeft::Over(_))
                        )
                    })
                })
                .cloned()
                .collect::<Vec<_>>()
                .into()
        })
    }

    /// Stretches or shortens the rest of the selected person by `delta_ms`, within the limits.
    fn adjust_rest(&self, delta_ms: i64) {
        let Some(snap) = self.snap(false) else {
            return;
        };
        let Some(base) = Self::reminder(&snap.data).millis() else {
            return;
        };
        let person = snap.person.meta.id;
        self.adjust.update(|a| {
            let next = a.get(&person).copied().unwrap_or(0) + delta_ms;
            if (REST_MIN_MS..=REST_MAX_MS).contains(&(base + next)) {
                a.insert(person, next);
            }
        });
    }

    /// Whether finishing a rest beeps.
    fn sound_on(&self) -> bool {
        self.data.with_untracked(|d| {
            d.as_ref()
                .and_then(|d| d.app.as_ref())
                .is_some_and(|a| a.rest_sound == RestSound::Beep)
        })
    }

    /// The question after a set, with the choices the machine allows.
    fn ask_dialog(&self, ask: Ask) -> AnyView {
        let lines: Vec<String> = ask
            .changes
            .iter()
            .map(|(_, name, value, kind)| format!("{name}: {}", value_text(kind, value)))
            .collect();
        let actions = offered_choices(ask.per_exercise_only)
            .into_iter()
            .map(|choice| {
                let (this, ask) = (self.clone(), ask.clone());
                let variant = if choice == KeepChoice::Neither {
                    ButtonVariant::Plain
                } else {
                    ButtonVariant::Primary
                };
                DialogAction::new(
                    keep_label(choice),
                    variant,
                    Callback::new(move |()| this.answer(ask.clone(), choice)),
                )
            })
            .collect();
        view! {
            <Dialog title="Keep the changed settings?" actions=actions>
                <Text>{lines.join(", ")}</Text>
            </Dialog>
        }
        .into_any()
    }

    /// What the owner is told before the workout ends: how long, how many, who did what, and
    /// what happens to each running set.
    fn finish_lines(&self) -> Vec<String> {
        let now = self.state.clock.now();
        self.data.with_untracked(|d| {
            let Some(d) = d else {
                return Vec::new();
            };
            let wid = &d.workout.meta.id;
            let measure_of = |id: &RecordId| {
                d.exercises
                    .iter()
                    .find(|e| &e.meta.id == id)
                    .map_or(Measure::Weight, |e| e.measure)
            };
            let live = || {
                d.sets
                    .iter()
                    .filter(|s| !s.meta.is_deleted() && &s.workout == wid)
            };
            // A set counts when it is logged, or is running and will be logged.
            let counts =
                |s: &&LoggedSet| !s.is_running() || running_fate(s, measure_of(&s.exercise));
            let mut people: Vec<&RecordId> = Vec::new();
            for p in &d.workout.participants {
                if !people.contains(&&p.person) {
                    people.push(&p.person);
                }
            }
            let minutes = ((now.0 - d.workout.started_at.0) / 60_000).max(0);
            let mut lines = vec![format!(
                "{minutes} min \u{b7} {} {} \u{b7} {} {}",
                people.len(),
                if people.len() == 1 {
                    "person"
                } else {
                    "people"
                },
                live().filter(counts).count(),
                if live().filter(counts).count() == 1 {
                    "set"
                } else {
                    "sets"
                },
            )];
            let name_of = |id: &RecordId| {
                d.people
                    .iter()
                    .find(|p| &p.meta.id == id)
                    .map_or_else(|| "Someone".to_string(), |p| p.name.clone())
            };
            for person in &people {
                let done = d
                    .workout
                    .steps
                    .iter()
                    .filter(|step| {
                        live()
                            .filter(counts)
                            .any(|s| &s.person == *person && s.step == step.id)
                    })
                    .count();
                lines.push(format!(
                    "{}: {done} of {} exercises",
                    name_of(person),
                    d.workout.steps.len()
                ));
            }
            for set in live().filter(|s| s.is_running()) {
                let name = name_of(&set.person);
                lines.push(
                    match (running_fate(set, measure_of(&set.exercise)), set.reps) {
                        (true, Some(reps)) if measure_of(&set.exercise) != Measure::Duration => {
                            format!("{name}'s running set will be logged with {reps} reps.")
                        }
                        (true, _) => format!("{name}'s running set will be logged."),
                        (false, _) => format!("{name}'s running set will be removed (no reps)."),
                    },
                );
            }
            lines
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::record::{RecordMeta, Timestamp};
    use pumpen_core::settings::SettingSnapshot;
    use pumpen_core::testing::{FixedClock, SeqIdSource};
    use pumpen_core::units::{Grams, Level};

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

    fn set(
        w: &Workout,
        person: &str,
        step: usize,
        started: i64,
        stopped: Option<i64>,
    ) -> LoggedSet {
        LoggedSet {
            meta: RecordMeta::new(
                id(&format!("set-{person}-{step}-{started}")),
                Timestamp(started),
            ),
            workout: w.meta.id.clone(),
            person: id(person),
            step: w.steps[step].id.clone(),
            exercise: w.steps[step].exercise.clone(),
            machine: None,
            reps: Some(8),
            weight: None,
            level: None,
            settings: SettingSnapshot::new(),
            started_at: Timestamp(started),
            stopped_at: stopped.map(Timestamp),
        }
    }

    #[test]
    fn a_person_stays_on_the_step_they_logged_until_they_move_on() {
        let mut w = workout(&["a"], 2);
        w.steps[0].target_sets = 1;
        let sets = vec![set(&w, "a", 0, 10, Some(20))];
        let at = displayed_step(&w, &id("a"), &sets, &[], None);
        assert_eq!(at, Some(w.steps[1].id.clone()));
        let stay = w.steps[0].id.clone();
        assert_eq!(
            displayed_step(&w, &id("a"), &sets, &[], Some(&stay)),
            Some(stay)
        );
    }

    #[test]
    fn a_reload_brings_the_person_back_to_an_unfinished_exercise() {
        let w = workout(&["a"], 2);
        let sets = vec![set(&w, "a", 0, 10, Some(20))];
        // 1 of 3 sets done and no cursor: the same exercise again.
        assert_eq!(
            displayed_step(&w, &id("a"), &sets, &[], None),
            Some(w.steps[0].id.clone())
        );
        // A skip of the exercise ends that.
        let skip = Skip {
            meta: RecordMeta::new(id("skip"), Timestamp(30)),
            workout: w.meta.id.clone(),
            person: id("a"),
            step: w.steps[0].id.clone(),
        };
        assert_eq!(
            displayed_step(&w, &id("a"), &sets, &[skip], None),
            Some(w.steps[1].id.clone())
        );
    }

    #[test]
    fn the_end_is_reached_when_every_active_person_is_done() {
        let w = workout(&["a", "b"], 1);
        assert!(!at_end(&w, &[], &[]));
        let sets = vec![set(&w, "a", 0, 10, Some(20))];
        assert!(!at_end(&w, &sets, &[]));
        let sets = vec![set(&w, "a", 0, 10, Some(20)), set(&w, "b", 0, 10, Some(20))];
        assert!(at_end(&w, &sets, &[]));
    }

    #[test]
    fn a_running_set_pins_the_step() {
        let w = workout(&["a"], 2);
        let sets = vec![set(&w, "a", 1, 10, None)];
        assert_eq!(
            displayed_step(&w, &id("a"), &sets, &[], None),
            Some(w.steps[1].id.clone())
        );
    }

    #[test]
    fn a_late_joiner_starts_where_the_others_are() {
        let mut w = workout(&["a"], 3);
        w.steps[0].target_sets = 1;
        w.steps[1].target_sets = 1;
        let sets = vec![set(&w, "a", 0, 10, Some(20)), set(&w, "a", 1, 30, Some(40))];
        w.join(id("c"), &FixedClock::new(Timestamp(50))).unwrap();
        // The third person is not forced through the two exercises done before they came.
        assert_eq!(
            displayed_step(&w, &id("c"), &sets, &[], None),
            Some(w.steps[1].id.clone())
        );
        // The first person is unaffected.
        assert_eq!(
            displayed_step(&w, &id("a"), &sets, &[], None),
            Some(w.steps[2].id.clone())
        );
    }

    #[test]
    fn minutes_logged_later_do_not_hide_exercises() {
        let w = workout(&["a"], 2);
        // Logged at 500 with a length that reaches back before the workout.
        let sets = vec![set(&w, "a", 1, -10_000, Some(500))];
        assert_eq!(seen_by(&w, &id("a"), &sets, &[]).steps.len(), 2);
    }

    #[test]
    fn people_from_the_start_begin_at_the_first_step() {
        let w = workout(&["a", "b"], 2);
        assert_eq!(
            displayed_step(&w, &id("b"), &[], &[], None),
            Some(w.steps[0].id.clone())
        );
    }

    #[test]
    fn a_choice_value_shows_its_option_name() {
        let kind = SettingKind::Choice {
            options: vec!["Manual".into(), "Hills".into()],
        };
        assert_eq!(value_text(&kind, &SettingValue::Choice(1)), "Hills");
        assert_eq!(value_text(&kind, &SettingValue::Choice(5)), "6");
        assert_eq!(
            value_text(&SettingKind::OnOff, &SettingValue::On(true)),
            "on"
        );
    }

    #[test]
    fn a_clock_is_minutes_and_two_digit_seconds() {
        assert_eq!(clock_text(0), "0:00");
        assert_eq!(clock_text(42_999), "0:42");
        assert_eq!(clock_text(84_000), "1:24");
        assert_eq!(clock_text(-5), "0:00");
    }

    #[test]
    fn a_time_of_day_says_which_day() {
        assert_eq!(when_label("19:15", 0, 17, 11), "19:15 today");
        assert_eq!(when_label("19:15", 1, 16, 11), "19:15 yesterday");
        assert_eq!(when_label("19:15", 4, 13, 11), "19:15 on 13 Dec");
    }

    #[test]
    fn a_running_set_without_reps_is_removed_unless_it_is_a_duration() {
        let w = workout(&["a"], 1);
        let mut running = set(&w, "a", 0, 10, None);
        assert!(running_fate(&running, Measure::Weight));
        running.reps = None;
        assert!(!running_fate(&running, Measure::Weight));
        running.reps = Some(0);
        assert!(!running_fate(&running, Measure::Level));
        assert!(running_fate(&running, Measure::Duration));
    }

    #[test]
    fn every_reason_reads_as_a_sentence() {
        use pumpen_core::progression::Load as L;
        let kg = |g| L::Weight(Grams::new(g));
        assert_eq!(
            reason_text_for_load(&SuggestReason::AllHit {
                sets: 3,
                reps: 10,
                load: kg(60_000)
            }),
            "Last time all 3 sets reached 10 at 60 kg, so one step up."
        );
        assert_eq!(
            reason_text_for_load(&SuggestReason::SomeShort {
                done: vec![10, 9, 8],
                load: kg(60_000),
                reps: 10
            }),
            "Last time 10, 9, 8 at 60 kg: same weight, aim for 10 on every set."
        );
        assert_eq!(
            reason_text_for_load(&SuggestReason::ShortTwice {
                reps: 10,
                load: kg(65_000)
            }),
            "Twice well below 10 reps at 65 kg, so one step down."
        );
        assert_eq!(
            reason_text_for_load(&SuggestReason::TopOfList { load: kg(60_000) }),
            "60 kg is the heaviest on this list."
        );
        assert_eq!(
            reason_text_for_load(&SuggestReason::BottomOfList {
                load: L::Level(Level::new(1))
            }),
            "Level 1 is the lightest on this list."
        );
        assert_eq!(
            reason_text_for_load(&SuggestReason::LongBreak { weeks: 7 }),
            "Last time was 7 weeks ago, so the same weight."
        );
        assert_eq!(suggestion_text(kg(62_500), 10), "62.5 kg \u{d7} 10");
        assert_eq!(
            suggestion_text(L::Level(Level::new(9)), 12),
            "Level 9 \u{d7} 12"
        );
    }

    #[test]
    fn a_good_set_gets_a_short_word() {
        assert_eq!(
            gain_text(2, Gain::MoreReps(1)),
            "Set 2: 1 rep more than last time"
        );
        assert_eq!(
            gain_text(2, Gain::MoreReps(3)),
            "Set 2: 3 reps more than last time"
        );
        assert_eq!(
            gain_text(2, Gain::MoreLoad(Grams::new(2_500))),
            "Set 2: 2.5 kg more than last time"
        );
        assert_eq!(
            gain_text(1, Gain::MoreLevel(1)),
            "Set 1: 1 level more than last time"
        );
        assert_eq!(
            gain_text(1, Gain::Longer(10_000)),
            "Set 1: 0:10 longer than last time"
        );
    }

    fn input() -> TimerInput {
        TimerInput {
            has_sets: true,
            running: None,
            last_ms: None,
            rest_ms: Some(24_000),
            reminder: RestReminder::S90,
            adjust_ms: 0,
        }
    }

    #[test]
    fn the_time_bar_counts_the_rest_down() {
        let spec = timer_spec(&input()).unwrap();
        assert_eq!(spec.value, "1:06");
        assert!((spec.fraction.unwrap() - 0.7333).abs() < 0.001);
        assert!(!spec.done && spec.adjustable);
        assert_eq!(
            spec.label,
            "Rest, 1 minute 6 seconds left of 1 minute 30 seconds"
        );
        let longer = timer_spec(&TimerInput {
            adjust_ms: 15_000,
            ..input()
        })
        .unwrap();
        assert_eq!(longer.value, "1:21");
        let over = timer_spec(&TimerInput {
            rest_ms: Some(95_000),
            ..input()
        })
        .unwrap();
        assert!(over.done);
        // Without a reminder the rest is counted up and cannot be stretched.
        let off = timer_spec(&TimerInput {
            reminder: RestReminder::Off,
            ..input()
        })
        .unwrap();
        assert_eq!((off.value.as_str(), off.adjustable), ("0:24", false));
    }

    #[test]
    fn the_time_bar_shows_a_running_set_and_nothing_before_the_first() {
        assert!(
            timer_spec(&TimerInput {
                has_sets: false,
                ..input()
            })
            .is_none()
        );
        assert!(
            timer_spec(&TimerInput {
                rest_ms: None,
                ..input()
            })
            .is_none()
        );
        let run = timer_spec(&TimerInput {
            running: Some((45_000, 1)),
            last_ms: Some(90_000),
            rest_ms: None,
            ..input()
        })
        .unwrap();
        assert_eq!((run.value.as_str(), run.fraction), ("0:45", Some(0.5)));
    }

    fn state() -> MainInput {
        MainInput {
            active: true,
            has_steps: true,
            on_step: true,
            one_tap: true,
            target: 3,
            next: Some("Shoulder press".into()),
            ..MainInput::default()
        }
    }

    #[test]
    fn the_main_button_says_what_comes_next() {
        let label = |i: MainInput| main_label(&main_action(&i), None);
        assert_eq!(label(state()), "Log set 1");
        assert_eq!(label(MainInput { done: 1, ..state() }), "Log set 2");
        assert_eq!(
            label(MainInput { done: 3, ..state() }),
            "Next: Shoulder press"
        );
        let last = MainInput {
            done: 3,
            next: None,
            ..state()
        };
        assert_eq!(label(last.clone()), "Finish workout");
        assert_eq!(
            label(MainInput {
                waiting: Some((1, "Kim".into())),
                ..last
            }),
            "Switch to Kim"
        );
        let both = MainInput {
            one_tap: false,
            done: 1,
            ..state()
        };
        assert_eq!(label(both.clone()), "Start set 2");
        assert_eq!(
            label(MainInput {
                running: Some((9_000, 2)),
                ..both
            }),
            "Stop set 2"
        );
        let timed = MainInput {
            timed: true,
            target: 1,
            ..state()
        };
        assert_eq!(label(timed.clone()), "Start");
        assert_eq!(
            label(MainInput {
                running: Some((272_000, 1)),
                ..timed
            }),
            "Stop \u{b7} 4:32"
        );
        assert_eq!(
            label(MainInput {
                has_steps: false,
                on_step: false,
                ..state()
            }),
            "Pick an exercise"
        );
    }

    #[test]
    fn with_two_people_the_button_says_whose_set_it_is() {
        assert_eq!(main_label(&Main::Log(2), Some("Kim")), "Kim: log set 2");
        assert_eq!(main_label(&Main::StartTimer, Some("Kim")), "Kim: start");
        assert_eq!(main_label(&Main::Finish, Some("Kim")), "Finish workout");
        assert_eq!(actions::logged_text(2, Some("Kim")), "Set 2 logged for Kim");
        assert_eq!(actions::logged_text(2, None), "Set 2 logged");
    }

    #[test]
    fn a_double_tap_counts_once_and_a_short_timer_not_at_all() {
        let first = Timestamp(10_000);
        assert!(actions::press_allowed(None, first));
        assert!(!actions::press_allowed(Some(first), Timestamp(10_500)));
        assert!(actions::press_allowed(Some(first), Timestamp(10_800)));
        // A clock that was set back does not lock the button.
        assert!(actions::press_allowed(Some(first), Timestamp(5_000)));
        assert!(actions::too_short(4_999));
        assert!(!actions::too_short(5_000));
    }

    #[test]
    fn a_suggestion_is_one_line() {
        use pumpen_core::progression::Load as L;
        let kg = |g| L::Weight(Grams::new(g));
        assert_eq!(
            suggestion_line(kg(55_000), Some(kg(50_000)), 10, true),
            "\u{2191} 5 kg more: last time you hit every set."
        );
        assert_eq!(
            suggestion_line(kg(45_000), Some(kg(50_000)), 10, false),
            "\u{2193} 5 kg less than last time."
        );
        assert_eq!(
            suggestion_line(kg(50_000), Some(kg(50_000)), 10, false),
            "Same as last time: aim for 10 reps."
        );
        assert_eq!(open_text(4), "4 sets are still open.");
        assert_eq!(open_text(1), "1 set is still open.");
    }

    #[test]
    fn the_place_of_a_workout_is_read_back_only_for_that_workout() {
        let cursor = BTreeMap::from([(id("a"), id("s2"))]);
        let text = place_text(&id("w"), Some(&id("a")), &cursor);
        assert_eq!(place_of(&text, &id("w")), (Some(id("a")), cursor));
        assert_eq!(place_of(&text, &id("other")), (None, BTreeMap::new()));
    }

    #[test]
    fn the_carousel_caption_follows_the_reminder() {
        assert_eq!(rest_caption(24_000, RestReminder::S90, 0), "1:06 left");
        assert_eq!(rest_caption(90_000, RestReminder::S90, 0), "Ready");
        assert_eq!(rest_caption(24_000, RestReminder::Off, 0), "Rest 0:24");
    }

    #[test]
    fn labels_cover_the_range() {
        assert_eq!(number_labels(1, 3), vec!["1", "2", "3"]);
        assert_eq!(letter_labels('A', 'C'), vec!["A", "B", "C"]);
    }

    #[test]
    fn only_the_choices_a_machine_allows_get_a_label() {
        let labels: Vec<_> = offered_choices(true).into_iter().map(keep_label).collect();
        assert_eq!(labels, vec!["For the machine and this exercise", "Neither"]);
    }

    #[test]
    fn a_replacement_keeps_the_planned_exercise_and_choosing_it_again_undoes_it() {
        let mut w = workout(&["a"], 2);
        let step = w.steps[0].id.clone();
        let planned = w.steps[0].exercise.clone();
        assert!(replace_step(&mut w, &step, &id("chest"), &id("m1")));
        assert_eq!(w.steps[0].exercise, id("chest"));
        assert_eq!(w.steps[0].machine, Some(id("m1")));
        assert_eq!(w.steps[0].replaces, Some(planned.clone()));
        // Another replacement still remembers the planned exercise, not the first replacement.
        assert!(replace_step(&mut w, &step, &id("fly"), &id("m2")));
        assert_eq!(w.steps[0].replaces, Some(planned.clone()));
        // The other step is untouched.
        assert_eq!(w.steps[1].replaces, None);
        // Choosing the planned exercise again is no replacement.
        assert!(replace_step(&mut w, &step, &planned, &id("m3")));
        assert_eq!(w.steps[0].replaces, None);
        assert!(!replace_step(&mut w, &id("nope"), &id("x"), &id("m")));
    }

    #[test]
    fn going_back_restores_the_planned_exercise_without_a_machine() {
        let mut w = workout(&["a"], 1);
        let step = w.steps[0].id.clone();
        let planned = w.steps[0].exercise.clone();
        assert!(!restore_step(&mut w, &step));
        replace_step(&mut w, &step, &id("chest"), &id("m1"));
        assert!(restore_step(&mut w, &step));
        assert_eq!(w.steps[0].exercise, planned);
        assert_eq!(w.steps[0].machine, None);
        assert_eq!(w.steps[0].replaces, None);
    }

    fn plan_of(w: &Workout) -> Plan {
        Plan {
            meta: RecordMeta::new(id("plan"), Timestamp(1)),
            name: "Push".into(),
            steps: w
                .steps
                .iter()
                .map(|s| PlanStep {
                    exercise: s.exercise.clone(),
                    machine: None,
                    target_sets: 3,
                    target_reps: 10,
                    target_weight: None,
                    target_seconds: None,
                })
                .collect(),
            workout_type: None,
        }
    }

    #[test]
    fn the_plan_changes_only_when_asked_and_only_the_replaced_step() {
        let mut w = workout(&["a"], 3);
        let plan = plan_of(&w);
        let step = w.steps[1].id.clone();
        // Nothing replaced: nothing to change in the plan.
        assert!(plan_with_replacement(&plan, &w, &step, Timestamp(5)).is_none());
        replace_step(&mut w, &step, &id("chest"), &id("m1"));
        // Replacing in the workout leaves the plan as it was.
        assert_eq!(plan.steps[1].exercise, id("ex1"));
        let changed = plan_with_replacement(&plan, &w, &step, Timestamp(5)).unwrap();
        assert_eq!(changed.steps[1].exercise, id("chest"));
        assert_eq!(changed.steps[1].machine, Some(id("m1")));
        assert_eq!(changed.steps[0], plan.steps[0]);
        assert_eq!(changed.steps[2], plan.steps[2]);
        assert_eq!(changed.meta.updated_at, Timestamp(5));
        // Once the plan has it, there is nothing left to change.
        assert!(plan_with_replacement(&changed, &w, &step, Timestamp(6)).is_none());
    }

    #[test]
    fn the_reason_reads_as_what_the_proposal_trains() {
        let own = [MuscleGroup {
            meta: RecordMeta::new(id("g1"), Timestamp(1)),
            name: "Neck".into(),
        }];
        assert_eq!(
            reason_text(&Reason::SamePrimaryMuscle("chest".into()), &own, &[]),
            "also trains Chest"
        );
        assert_eq!(
            reason_text(&Reason::SharedMuscle("g1".into()), &own, &[]),
            "also trains Neck"
        );
        assert_eq!(
            reason_text(&Reason::SameType("push".into()), &own, &[]),
            "same workout type: Push"
        );
    }

    #[test]
    fn a_removed_person_stays_in_the_workout_they_joined() {
        let person = |name: &str, deleted: bool| {
            let mut meta = RecordMeta::new(id(name), Timestamp(1));
            if deleted {
                meta.soft_delete(Timestamp(2));
            }
            Person {
                meta,
                name: name.to_string(),
                aliases: vec![],
                color: "#336699".to_string(),
                photo: None,
                hold_time: Default::default(),
            }
        };
        let all = vec![
            person("a", false),
            person("gone", true),
            person("gone-before", true),
        ];
        let kept = visible_people(all, &workout(&["a", "gone"], 0));
        let names: Vec<&str> = kept.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["a", "gone"]);
    }
}
