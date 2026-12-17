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

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use leptos::prelude::*;
use pumpen_core::adapt::{self, Fit, Proposal, Reason};
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::Gym;
use pumpen_core::kinds::{ExerciseKind, Measure};
use pumpen_core::logging::{
    AppSettings, Load, NextOutcome, PrefillInput, RestReminder, Set as LoggedSet, current_step,
    edit_stopped, elapsed_ms, finish_running, last_time, next_active, next_exercise, prefill,
    remove_set, rest_ms, rest_ready, running_set, start_set, stop_set, update_values,
};
use pumpen_core::machine::Machine;
use pumpen_core::muscle::{MuscleGroup, muscle_name};
use pumpen_core::person::{Person, initials};
use pumpen_core::plan::{Plan, PlanStep};
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::{Record, RecordId, RecordMeta, Timestamp};
use pumpen_core::settings::{
    KeepChoice, MachineSetting, SettingField, SettingKind, SettingScope, SettingValue, apply_keep,
    offered_choices, resolve, snapshot,
};
use pumpen_core::units::{Grams, Level};
use pumpen_core::weights::{WeightList, default_weights, format_kg, format_kg_exact, parse_kg};
use pumpen_core::workout::{Skip, Step, Workout};
use pumpen_core::workout_type::{WorkoutType, type_name};
use pumpen_ui::carousel::{Carousel, CarouselItem};
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::gesture::Direction;
use pumpen_ui::input::{Toggle, ValueField};
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::magic_button::MoveSpec;
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};

use crate::nav::{IdentifyIntent, Nav, Screen, back, navigate, replace, show_toast, use_moves};
use crate::screens::exercises::group_by_muscle;
use crate::screens::identify::take_picked_machine;
use crate::screens::muscle_groups;
use crate::screens::workout_types;
use crate::state::AppState;

/// The reps the value field steps through; more can be typed.
const REPS_MAX: u32 = 50;
/// The levels the value field steps through; more can be typed.
const LEVEL_MAX: u32 = 30;
/// Targets of a step added during the workout.
const NEW_STEP_SETS: u32 = 3;
const NEW_STEP_REPS: u32 = 10;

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

/// How the owner is told why an exercise is proposed.
fn reason_text(reason: &Reason, muscles: &[MuscleGroup], types: &[WorkoutType]) -> String {
    match reason {
        Reason::SamePrimaryMuscle(key) | Reason::SharedMuscle(key) => format!(
            "also trains {}",
            muscle_name(key, muscles).unwrap_or("the same muscle")
        ),
        Reason::SameType(key) => format!(
            "same workout type: {}",
            type_name(key, types).unwrap_or("the same type")
        ),
    }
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
                && s.started_at < joined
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
/// logging a set (`cursor`), else the first step they have neither logged nor skipped.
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
    let seen = seen_by(workout, person, sets, skips);
    current_step(&seen, person, sets, skips).map(|s| s.id.clone())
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

/// The steps `person` has neither a set nor a skip on, in workout order, as they see the
/// workout.
fn open_steps(d: &Data, person: &RecordId) -> Vec<Step> {
    let wid = &d.workout.meta.id;
    seen_by(&d.workout, person, &d.sets, &d.skips)
        .steps
        .into_iter()
        .filter(|step| {
            !d.sets.iter().any(|s| {
                !s.meta.is_deleted()
                    && &s.workout == wid
                    && &s.person == person
                    && s.step == step.id
            }) && !d.skips.iter().any(|k| {
                !k.meta.is_deleted()
                    && &k.workout == wid
                    && &k.person == person
                    && k.step == step.id
            })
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

/// Whether the step logs without a machine: an exercise that is not done on a machine.
fn is_free_step(d: &Data, step: &Step) -> bool {
    step.machine.is_none()
        && d.exercises
            .iter()
            .find(|e| e.meta.id == step.exercise)
            .is_some_and(|e| e.kind != ExerciseKind::Machine)
}

/// The weights the load steps through: the machine's own list, or the one of the exercise
/// kind for a free weight.
fn weight_list(machine: Option<&Machine>, exercise: Option<&Exercise>) -> WeightList {
    match machine {
        Some(m) => m.weights.clone(),
        None => default_weights(None, None, exercise.map(|e| e.kind)),
    }
}

/// Moves the phone briefly where the browser allows it (Android), nothing elsewhere.
fn vibrate() {
    use wasm_bindgen::JsCast;
    let Some(window) = web_sys::window() else {
        return;
    };
    let navigator = window.navigator();
    if let Ok(f) = js_sys::Reflect::get(&navigator, &"vibrate".into())
        && let Ok(f) = f.dyn_into::<js_sys::Function>()
    {
        let _ = f.call1(&navigator, &wasm_bindgen::JsValue::from_f64(200.0));
    }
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

/// Milliseconds as `m:ss`, for example `1:24`.
fn clock_text(ms: i64) -> String {
    let total = ms.max(0) / 1000;
    format!("{}:{:02}", total / 60, total % 60)
}

const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A date as weekday and day within the last 7 days (`Fri 12`), else as day and month
/// (`12 Dec`). `weekday` counts from Sunday = 0, `month` from January = 0.
fn date_label(weekday: u32, day: u32, month: u32, recent: bool) -> String {
    if recent {
        format!("{} {day}", WEEKDAYS[weekday as usize % 7])
    } else {
        format!("{day} {}", MONTHS[month as usize % 12])
    }
}

/// The weekday, day of month and month of a moment in the phone's time zone.
fn local_date(at: Timestamp) -> (u32, u32, u32) {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    (date.get_day(), date.get_date(), date.get_month())
}

/// A date for the caption of last time, relative to `now`.
fn date_text(at: Timestamp, now: Timestamp) -> String {
    let (weekday, day, month) = local_date(at);
    date_label(weekday, day, month, now.0 - at.0 < 7 * 86_400_000)
}

/// `19:15`.
fn hm_text(at: Timestamp) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    format!("{:02}:{:02}", date.get_hours(), date.get_minutes())
}

/// The calendar days between `at` and `now` in the phone's time zone.
fn days_ago(at: Timestamp, now: Timestamp) -> i64 {
    let midnight = |t: Timestamp| {
        let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(t.0 as f64));
        date.set_hours(0);
        date.set_minutes(0);
        date.set_seconds(0);
        date.set_milliseconds(0);
        date.get_time()
    };
    ((midnight(now) - midnight(at)) / 86_400_000.0).round() as i64
}

/// A time of day with its day: `19:15 today`, `19:15 yesterday`, else `19:15 on 12 Dec`.
fn when_label(hm: &str, days_ago: i64, day: u32, month: u32) -> String {
    match days_ago {
        ..=0 => format!("{hm} today"),
        1 => format!("{hm} yesterday"),
        _ => format!("{hm} on {day} {}", MONTHS[month as usize % 12]),
    }
}

fn when_text(at: Timestamp, now: Timestamp) -> String {
    let (_, day, month) = local_date(at);
    when_label(&hm_text(at), days_ago(at, now), day, month)
}

/// A workout without activity for this long is offered to be finished at its last activity.
const STALE_MS: i64 = 3 * 3_600_000;

/// What happens to a running set when the workout is finished: it is logged (with its reps,
/// or its time for a duration) or removed because a set with reps has none.
fn running_fate(set: &LoggedSet, measure: Measure) -> bool {
    measure == Measure::Duration || set.reps.unwrap_or(0) >= 1
}

/// One logged set as the owner reads it: `60 kg × 10`, `Level 8 × 12` or `1:30` for a
/// duration. Missing values are left out.
fn set_text(set: &LoggedSet, measure: Measure) -> String {
    let reps = set.reps.map(|r| r.to_string());
    let load = match measure {
        Measure::Weight => set.weight.map(format_kg_exact).map(|w| format!("{w} kg")),
        Measure::Level => set.level.map(|l| format!("Level {}", l.get())),
        Measure::Duration => return clock_text(elapsed_ms(set, Timestamp(0))),
    };
    match (load, reps) {
        (Some(load), Some(reps)) => format!("{load} \u{d7} {reps}"),
        (Some(load), None) => load,
        (None, Some(reps)) => format!("{reps} reps"),
        (None, None) => String::new(),
    }
}

/// The caption of last time: sets with the same load are joined (`60 kg × 10, 10, 8`),
/// different loads are separated by `; `. A duration lists the times.
fn last_time_text(sets: &[&LoggedSet], measure: Measure, date: Option<String>) -> String {
    if sets.is_empty() {
        return "First time".to_string();
    }
    let body = if measure == Measure::Duration {
        sets.iter()
            .map(|s| clock_text(elapsed_ms(s, Timestamp(0))))
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        let mut groups: Vec<(String, Vec<String>)> = Vec::new();
        for set in sets {
            let text = set_text(set, measure);
            let (load, reps) = match text.split_once(" \u{d7} ") {
                Some((load, reps)) => (load.to_string(), reps.to_string()),
                None => (String::new(), text),
            };
            match groups.last_mut() {
                Some((last, list)) if *last == load => list.push(reps),
                _ => groups.push((load, vec![reps])),
            }
        }
        groups
            .into_iter()
            .map(|(load, reps)| {
                if load.is_empty() {
                    reps.join(", ")
                } else {
                    format!("{load} \u{d7} {}", reps.join(", "))
                }
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    match date {
        Some(date) => format!("Last time: {body} \u{b7} {date}"),
        None => format!("Last time: {body}"),
    }
}

/// What the status line under the carousel knows.
struct Status<'a> {
    /// How long the running set has run, if one runs.
    running_ms: Option<i64>,
    /// Sets of the person done on this step.
    done: usize,
    target: u32,
    rest_ms: Option<i64>,
    ready: bool,
    /// The name of this step, and of the step after it that is still open.
    this: &'a str,
    next: Option<&'a str>,
}

/// The one line that says what is going on: running, resting, or what comes next.
fn status_text(s: &Status) -> String {
    if let Some(ms) = s.running_ms {
        return format!("Set {} running \u{b7} {}", s.done + 1, clock_text(ms));
    }
    if s.done > 0 && s.done >= s.target as usize {
        return match s.next {
            Some(next) => format!(
                "{} of {} done \u{b7} Hold \u{2192} for {next}",
                s.done, s.target
            ),
            None => format!("{} of {} done", s.done, s.target),
        };
    }
    match (s.done, s.rest_ms) {
        (0, Some(_)) => format!("Up next: {}", s.this),
        (_, Some(ms)) if s.ready => format!("Rest {} \u{b7} Ready", clock_text(ms)),
        (_, Some(ms)) => format!("Rest {}", clock_text(ms)),
        (_, None) => "Hold \u{2191} to start".to_string(),
    }
}

/// Reps typed into the field.
fn parse_reps(text: &str) -> Option<u32> {
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|n| (1..=999).contains(n))
}

/// The index of `grams` in the machine's weight list, `None` for an off-list weight.
fn weight_index(list: &WeightList, grams: Grams) -> Option<usize> {
    list.values().iter().position(|g| *g == grams)
}

/// How a weight is shown in the value field when it is not on the machine's list.
fn off_list_text(grams: Grams) -> String {
    format!("{} kg (off list)", format_kg_exact(grams))
}

/// A setting value in words; a choice shows the name of its option.
fn value_text(kind: &SettingKind, value: &SettingValue) -> String {
    match value {
        SettingValue::Number(n) => n.to_string(),
        SettingValue::Letter(c) => c.to_string(),
        SettingValue::On(true) => "on".to_string(),
        SettingValue::On(false) => "off".to_string(),
        SettingValue::Choice(i) => match kind {
            SettingKind::Choice { options } => options
                .get(*i as usize)
                .cloned()
                .unwrap_or_else(|| (i + 1).to_string()),
            _ => (i + 1).to_string(),
        },
    }
}

fn keep_label(choice: KeepChoice) -> &'static str {
    match choice {
        KeepChoice::Machine => "For the machine",
        KeepChoice::MachineAndExercise => "For the machine and this exercise",
        KeepChoice::Neither => "Neither",
    }
}

fn number_labels(min: i32, max: i32) -> Vec<String> {
    (min..=max).map(|n| n.to_string()).collect()
}

fn letter_labels(min: char, max: char) -> Vec<String> {
    (u32::from(min)..=u32::from(max))
        .filter_map(char::from_u32)
        .map(|c| c.to_string())
        .collect()
}

/// A logged set the owner taps to fix or remove.
#[derive(Clone)]
struct Fix {
    set: RecordId,
    /// Its number among the logged sets of the step, for the title and the toast.
    number: usize,
    name: String,
    measure: Measure,
    weights: WeightList,
}

/// The reps and load fields of the screen or of the dialog that fixes a set: the signals they
/// show and what a change or a wrong text does.
#[derive(Clone, Copy)]
struct Values {
    reps: RwSignal<u32>,
    load: RwSignal<Option<Load>>,
    on_reps: Callback<u32>,
    on_load: Callback<Load>,
    on_error: Callback<String>,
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
    /// The "Other options" dialog of a step that is not here or was replaced.
    options_open: RwSignal<bool>,
    /// The dialog that lists the exercises that are ready here.
    pick_open: RwSignal<bool>,
    /// The dialog that lists the other open steps of the person.
    other_open: RwSignal<bool>,
    /// The current time, updated every second while the page is visible.
    now: RwSignal<Timestamp>,
    /// The logged set being fixed, and the values the dialog shows for it.
    fix: RwSignal<Option<Fix>>,
    fix_reps: RwSignal<u32>,
    fix_load: RwSignal<Option<Load>>,
    fix_error: RwSignal<Option<String>>,
    /// The time of the last activity of a workout that has been open for too long.
    stale: RwSignal<Option<Timestamp>>,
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
            options_open: RwSignal::new(false),
            pick_open: RwSignal::new(false),
            other_open: RwSignal::new(false),
            now: RwSignal::new(Timestamp(0)),
            fix: RwSignal::new(None),
            fix_reps: RwSignal::new(10),
            fix_load: RwSignal::new(None),
            fix_error: RwSignal::new(None),
            stale: RwSignal::new(None),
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
        let first = running_person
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
        if let Some(machine) = take_picked_machine() {
            self.add_machine(machine);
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

    /// The reps and load a set starts with, or those of the running set.
    fn prefill(snap: &Snap) -> (u32, Option<Load>) {
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let Some(step) = &snap.step else {
            return (NEW_STEP_REPS, None);
        };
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
            first_on_list: weight_list(snap.machine.as_ref(), snap.exercise.as_ref())
                .values()
                .first()
                .copied(),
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

    // ---- the values of the set ----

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

    // ---- the moves of the magic button ----

    /// Up: starts a set for the selected person.
    fn start(&self) {
        self.message.set(None);
        if self.busy.get_untracked() {
            return;
        }
        let Some(snap) = self.snap(false) else {
            return;
        };
        let data = &snap.data;
        if !snap.active {
            self.say(format!(
                "{} is not in the workout. Swipe their picture down to add them.",
                snap.person.name
            ));
            return;
        }
        let Some(step) = &snap.step else {
            self.say("There is no exercise left. Add a machine or finish the workout.");
            return;
        };
        let machine = snap.machine.as_ref();
        if machine.is_none() && !Self::is_free(&snap) {
            if Self::missing_proposals(&snap).is_some() {
                self.say("This exercise is not here. Use a replacement or skip it first.");
            } else {
                self.say("This exercise needs a machine first. Use Add a machine.");
            }
            return;
        }
        let person = snap.person.meta.id.clone();
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let resolved: Vec<_> = machine
            .map(|machine| {
                machine
                    .setting_fields
                    .iter()
                    .filter(|f| !f.is_deleted())
                    .map(|f| pumpen_core::settings::ResolvedValue {
                        field: f.id.clone(),
                        value: self.effective(&person, machine, &step.exercise, &f.id),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let started = start_set(
            &data.workout,
            &person,
            &step.id,
            &step.exercise,
            machine.map(|m| m.meta.id.clone()),
            snapshot(&resolved),
            &data.sets,
            &self.state.ids,
            &self.state.clock,
        );
        let mut set = match started {
            Ok(set) => set,
            Err(e) => {
                self.say(e.to_string());
                return;
            }
        };
        let reps = (measure != Measure::Duration).then(|| self.reps.get_untracked());
        let load = self.load.get_untracked();
        if let Err(e) = update_values(&mut set, measure, reps, load, &self.state.clock) {
            self.say(e.to_string());
            return;
        }
        let step_id = step.id.clone();
        self.busy.set(true);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_set(set).await {
                this.cursor.update(|c| {
                    c.insert(person, step_id);
                });
            }
            this.busy.set(false);
        });
    }

    /// Down: stops the running set of the selected person.
    fn stop(&self) {
        self.message.set(None);
        if self.busy.get_untracked() {
            return;
        }
        let Some(snap) = self.snap(false) else {
            return;
        };
        let Some(mut set) = snap.running.clone() else {
            self.say("There is no running set to stop.");
            return;
        };
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let reps = (measure != Measure::Duration).then(|| self.reps.get_untracked());
        let load = self.load.get_untracked();
        let result = update_values(&mut set, measure, reps, load, &self.state.clock)
            .and_then(|()| stop_set(&mut set, measure, &self.state.clock));
        if let Err(e) = result {
            self.say(e.to_string());
            return;
        }
        let person = snap.person.meta.id.clone();
        let step_id = snap.step.as_ref().map(|s| s.id.clone());
        let question = snap
            .machine
            .as_ref()
            .zip(snap.step.as_ref())
            .and_then(|(machine, step)| self.question(&person, machine, step));
        self.busy.set(true);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_set(set).await {
                let number = step_id.map_or(0, |step| {
                    this.data.with_untracked(|d| {
                        d.as_ref().map_or(0, |d| {
                            logged_on(&d.sets, &d.workout.meta.id, &person, &step).len()
                        })
                    })
                });
                show_toast(format!("Set {number} logged"));
                this.ask.set(question);
                this.turn_to_next(&person);
            }
            this.busy.set(false);
        });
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
            self.say("There is no exercise left. Add a machine or finish the workout.");
            return;
        };
        let wid = &data.workout.meta.id;
        let logged = !logged_on(&data.sets, wid, &person, &step.id).is_empty();
        if logged {
            let seen = seen_by(&data.workout, &person, &data.sets, &data.skips);
            if current_step(&seen, &person, &data.sets, &data.skips).is_none() {
                self.say("That was the last exercise. Add a machine or finish the workout.");
                return;
            }
            self.cursor.update(|c| {
                c.remove(&person);
            });
            return;
        }
        let seen = seen_by(&data.workout, &person, &data.sets, &data.skips);
        // A step picked with "Do another first" is left without a skip: Next goes back to
        // the first open step.
        if current_step(&seen, &person, &data.sets, &data.skips).map(|s| &s.id) != Some(&step.id) {
            self.cursor.update(|c| {
                c.remove(&person);
            });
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
                            this.cursor.update(|c| {
                                c.remove(&person);
                            });
                        }
                        Err(e) => this.say(format!("The skip could not be saved: {e}")),
                    }
                    this.busy.set(false);
                });
            }
            NextOutcome::Moved => {
                self.cursor.update(|c| {
                    c.remove(&person);
                });
            }
            NextOutcome::Finished => {
                self.say("There is no exercise left. Add a machine or finish the workout.");
            }
        }
    }

    // ---- who is in the workout ----

    /// Swipe down on the carousel: the person joins.
    fn join(&self, index: usize) {
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let Some(person) = data.people.get(index) else {
            return;
        };
        let mut workout = data.workout.clone();
        match workout.join(person.meta.id.clone(), &self.state.clock) {
            Ok(()) => self.save_workout(workout),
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
            Ok(()) => self.save_workout(workout),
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

    // ---- machines and the end ----

    /// Opens the identify screen to pick a machine for the workout.
    fn pick_machine(&self) {
        navigate(Screen::Identify(IdentifyIntent::Pick));
    }

    /// A machine was picked: it becomes the machine of the exercise that has none yet, or a
    /// new exercise is added at the end.
    fn add_machine(&self, machine_id: RecordId) {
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
            1 => self.add_step(machine_id, options[0].0.clone()),
            _ => self.choose_exercise.set(Some(ExerciseChoice {
                machine: machine_id,
                options,
            })),
        }
    }

    fn add_step(&self, machine: RecordId, exercise: RecordId) {
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let mut workout = data.workout;
        let step = PlanStep {
            exercise,
            machine: Some(machine),
            target_sets: NEW_STEP_SETS,
            target_reps: NEW_STEP_REPS,
        };
        match workout.add_step(step, &self.state.ids, &self.state.clock) {
            Ok(()) => self.save_workout(workout),
            Err(e) => self.say(e.to_string()),
        }
    }

    // ---- an exercise that is not at this gym ----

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
        self.options_open.set(false);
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
        self.options_open.set(false);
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
        self.options_open.set(false);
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

    /// The step in place of the set values when its exercise is not at this gym: what is
    /// missing, the first proposal and the ways out.
    fn missing_view(&self, snap: &Snap, step: &Step, proposals: Vec<Proposal>) -> AnyView {
        let data = &snap.data;
        let name = exercise_name(data, &step.exercise);
        let this = self.clone();
        let progress = move || this.progress_text();
        let first = proposals.into_iter().next();
        let message = if first.is_some() {
            format!("{name} is not at {}.", data.gym_name)
        } else {
            format!("{name} is not at {}. No replacement found.", data.gym_name)
        };
        let options = {
            let this = self.clone();
            Callback::new(move |()| this.options_open.set(true))
        };
        let actions = match first {
            Some(proposal) => {
                let proposed = exercise_name(data, &proposal.exercise);
                let caption = format!(
                    "Proposal: {proposed} \u{2013} {}",
                    reason_text(&proposal.reason, &data.own_muscles, &data.own_types)
                );
                let (this, step_id) = (self.clone(), step.id.clone());
                view! {
                    <Text variant=TextVariant::Caption>{caption}</Text>
                    <Button
                        label=format!("Use {proposed}")
                        on_press=Callback::new(move |()| {
                            this.use_replacement(
                                step_id.clone(),
                                proposal.exercise.clone(),
                                proposal.machine.clone(),
                            )
                        })
                    />
                    <Button label="Other options" variant=ButtonVariant::Plain on_press=options />
                }
                .into_any()
            }
            None => {
                let this = self.clone();
                let original = data.exercises.iter().find(|e| e.meta.id == step.exercise);
                let hint = trains_nothing_known(original).then(|| {
                    let id = step.exercise.clone();
                    view! {
                        <Button
                            label=format!("Tell pumpen what {name} trains")
                            variant=ButtonVariant::Plain
                            on_press=Callback::new(move |()| navigate(Screen::Exercise(id.clone())))
                        />
                    }
                });
                view! {
                    <Button
                        label="Pick another exercise"
                        on_press=Callback::new(move |()| this.pick_open.set(true))
                    />
                    <Button label="Other options" variant=ButtonVariant::Plain on_press=options />
                    {hint}
                }
                .into_any()
            }
        };
        view! {
            <Stack>
                <Heading level=1>{name.clone()}</Heading>
                <Text variant=TextVariant::Caption>{progress}</Text>
                <Banner message=message />
                {actions}
            </Stack>
        }
        .into_any()
    }

    /// The "Other options" dialog of the current step.
    fn options_dialog(&self) -> Option<AnyView> {
        let snap = self.snap(false)?;
        let step = snap.step.clone()?;
        let data = &snap.data;
        let planned = step
            .replaces
            .clone()
            .unwrap_or_else(|| step.exercise.clone());
        let planned_name = exercise_name(data, &planned);
        let not_here = step.machine.is_none();
        let proposals = match fit_of(data, &planned, &step) {
            Fit::Missing { proposals } => proposals,
            _ => Vec::new(),
        };
        // The first proposal of a missing step is already on the step itself.
        let others: Vec<Proposal> = proposals
            .into_iter()
            .skip(usize::from(not_here))
            .filter(|p| p.exercise != step.exercise)
            .collect();
        let has_sets = data
            .sets
            .iter()
            .any(|s| s.step == step.id && !s.meta.is_deleted());
        let proposal_rows = others
            .into_iter()
            .map(|p| {
                let this = self.clone();
                let step_id = step.id.clone();
                let title = format!("Use {}", exercise_name(data, &p.exercise));
                let reason = reason_text(&p.reason, &data.own_muscles, &data.own_types);
                view! {
                    <MenuRow
                        title=title
                        chevron=false
                        value=Signal::stored(reason)
                        on_press=Callback::new(move |()| {
                            this.use_replacement(step_id.clone(), p.exercise.clone(), p.machine.clone())
                        })
                    />
                }
            })
            .collect_view();
        let pick = {
            let this = self.clone();
            view! {
                <MenuRow
                    title="Pick another exercise"
                    chevron=false
                    on_press=Callback::new(move |()| {
                        this.options_open.set(false);
                        this.pick_open.set(true);
                    })
                />
            }
        };
        let scan = not_here.then(|| {
            let this = self.clone();
            view! {
                <MenuRow
                    title="It is here: scan it"
                    chevron=false
                    on_press=Callback::new(move |()| {
                        this.options_open.set(false);
                        this.pick_machine();
                    })
                />
            }
        });
        let skip = not_here.then(|| {
            let this = self.clone();
            view! {
                <MenuRow
                    title="Skip this exercise"
                    chevron=false
                    on_press=Callback::new(move |()| {
                        this.options_open.set(false);
                        this.next();
                    })
                />
            }
        });
        let undo = (step.replaces.is_some() && !has_sets).then(|| {
            let (this, step_id) = (self.clone(), step.id.clone());
            view! {
                <MenuRow
                    title=format!("Back to {planned_name}")
                    chevron=false
                    on_press=Callback::new(move |()| this.undo_replacement(step_id.clone()))
                />
            }
        });
        let in_plan = data
            .plan
            .as_ref()
            .and_then(|plan| {
                plan_with_replacement(plan, &data.workout, &step.id, self.state.clock.now())
            })
            .is_some()
            .then(|| {
                let (this, step_id) = (self.clone(), step.id.clone());
                view! {
                    <MenuRow
                        title="Replace in the plan too"
                        chevron=false
                        on_press=Callback::new(move |()| this.replace_in_plan(step_id.clone()))
                    />
                }
            });
        let close = {
            let this = self.clone();
            DialogAction::new(
                "Close",
                ButtonVariant::Plain,
                Callback::new(move |()| this.options_open.set(false)),
            )
        };
        Some(
            view! {
                <Dialog title="Other options" actions=vec![close]>
                    <MenuGroup>{proposal_rows}{pick}{scan}{skip}{undo}{in_plan}</MenuGroup>
                </Dialog>
            }
            .into_any(),
        )
    }

    /// The dialog that lists the exercises that are ready here, grouped by what they train.
    fn pick_dialog(&self) -> Option<AnyView> {
        let snap = self.snap(false)?;
        let step = snap.step.clone()?;
        let data = &snap.data;
        let ready = ready_here(data);
        let close = {
            let this = self.clone();
            DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| this.pick_open.set(false)),
            )
        };
        let body = if ready.is_empty() {
            view! { <Text>"No exercise is ready here yet. Scan a machine of this gym."</Text> }
                .into_any()
        } else {
            let live: Vec<&Exercise> = data
                .exercises
                .iter()
                .filter(|e| ready.iter().any(|(id, _)| id == &e.meta.id))
                .collect();
            group_by_muscle(&live, &data.machines, &data.own_muscles)
                .into_iter()
                .map(|group| {
                    let rows = group
                        .rows
                        .into_iter()
                        .map(|row| {
                            let (this, step_id) = (self.clone(), step.id.clone());
                            let machine = ready
                                .iter()
                                .find(|(id, _)| id == &row.id)
                                .map(|(_, m)| m.clone());
                            let id = row.id;
                            view! {
                                <MenuRow
                                    title=row.name
                                    chevron=false
                                    on_press=Callback::new(move |()| {
                                        if let Some(machine) = &machine {
                                            this.use_replacement(
                                                step_id.clone(),
                                                id.clone(),
                                                machine.clone(),
                                            )
                                        }
                                    })
                                />
                            }
                        })
                        .collect_view();
                    view! { <MenuGroup header=group.title>{rows}</MenuGroup> }
                })
                .collect_view()
                .into_any()
        };
        Some(
            view! {
                <Dialog title="Pick another exercise" actions=vec![close]>
                    {body}
                </Dialog>
            }
            .into_any(),
        )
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

    // ---- fixing a logged set ----

    /// Opens the dialog for the logged set `id`, the `number`-th of its step.
    fn open_fix(&self, id: &RecordId, number: usize) {
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let Some(set) = data.sets.iter().find(|s| &s.meta.id == id) else {
            return;
        };
        let exercise = data.exercises.iter().find(|e| e.meta.id == set.exercise);
        let measure = exercise.map_or(Measure::Weight, |e| e.measure);
        let machine = set
            .machine
            .as_ref()
            .and_then(|mid| data.machines.iter().find(|m| &m.meta.id == mid));
        self.fix_reps.set(set.reps.unwrap_or(1).max(1));
        self.fix_load.set(match measure {
            Measure::Weight => set.weight.map(Load::Weight),
            Measure::Level => set.level.map(Load::Level),
            Measure::Duration => None,
        });
        self.fix_error.set(None);
        self.fix.set(Some(Fix {
            set: id.clone(),
            number,
            name: exercise_name(&data, &set.exercise),
            measure,
            weights: weight_list(machine, exercise),
        }));
    }

    /// Takes the values of the dialog into the logged set.
    fn save_fix(&self, fix: Fix) {
        let Some(mut set) = self.data.with_untracked(|d| {
            d.as_ref()
                .and_then(|d| d.sets.iter().find(|s| s.meta.id == fix.set).cloned())
        }) else {
            return;
        };
        let result = edit_stopped(
            &mut set,
            fix.measure,
            Some(self.fix_reps.get_untracked()),
            self.fix_load.get_untracked(),
            &self.state.clock,
        );
        if let Err(e) = result {
            self.fix_error.set(Some(e.to_string()));
            return;
        }
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_set(set).await {
                this.fix.set(None);
                show_toast(format!("Set {} changed", fix.number));
                this.refresh_prefill();
            }
        });
    }

    /// Removes the logged set; the step is open again when it was the only one.
    fn remove_fix(&self, fix: Fix) {
        let Some(mut set) = self.data.with_untracked(|d| {
            d.as_ref()
                .and_then(|d| d.sets.iter().find(|s| s.meta.id == fix.set).cloned())
        }) else {
            return;
        };
        remove_set(&mut set, &self.state.clock);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_set(set).await {
                this.fix.set(None);
                show_toast(format!("Set {} removed", fix.number));
                this.refresh_prefill();
            }
        });
    }

    /// Shows the values the next set starts with, unless a set is running.
    fn refresh_prefill(&self) {
        if let Some(snap) = self.snap(false)
            && snap.running.is_none()
        {
            let (reps, load) = Self::prefill(&snap);
            self.reps.set(reps);
            self.load.set(load);
        }
    }

    /// The dialog that fixes or removes a logged set. A duration has no values to fix.
    fn fix_dialog(&self, fix: Fix) -> AnyView {
        let (reps, load, error) = (self.fix_reps, self.fix_load, self.fix_error);
        let values = Values {
            reps,
            load,
            on_reps: Callback::new(move |n| {
                error.set(None);
                reps.set(n);
            }),
            on_load: Callback::new(move |l| {
                error.set(None);
                load.set(Some(l));
            }),
            on_error: Callback::new(move |e: String| error.set(Some(e))),
        };
        let editable = fix.measure != Measure::Duration;
        let fields = editable.then(|| {
            view! {
                {Self::reps_field(values)}
                {Self::load_field(fix.measure, &fix.weights, values)}
            }
        });
        let mut actions = Vec::new();
        if editable {
            let (this, fix) = (self.clone(), fix.clone());
            actions.push(DialogAction::new(
                "Save",
                ButtonVariant::Primary,
                Callback::new(move |()| this.save_fix(fix.clone())),
            ));
        }
        {
            let (this, fix) = (self.clone(), fix.clone());
            actions.push(DialogAction::new(
                "Remove set",
                ButtonVariant::Danger,
                Callback::new(move |()| this.remove_fix(fix.clone())),
            ));
        }
        {
            let this = self.clone();
            actions.push(DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| this.fix.set(None)),
            ));
        }
        let title = format!("Set {} \u{b7} {}", fix.number, fix.name);
        view! {
            <Dialog title=title actions=actions>
                <Stack>
                    {move || error.get().map(|m| view! { <Banner message=m /> })}
                    {fields}
                </Stack>
            </Dialog>
        }
        .into_any()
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

    // ---- views ----

    fn carousel_items(&self) -> Vec<CarouselItem> {
        let now = self.now.get();
        let cursor = self.cursor.get();
        self.data.with(|d| {
            let Some(d) = d else {
                return Vec::new();
            };
            let active = d.workout.active_participants();
            let wid = &d.workout.meta.id;
            let caption = |p: &Person| {
                let id = &p.meta.id;
                if !active.contains(&id) || !d.workout.is_running() {
                    return None;
                }
                if let Some(set) = running_set(&d.sets, wid, id) {
                    return Some(clock_text(elapsed_ms(set, now)));
                }
                if step_of(d, id, &cursor).is_none() {
                    return Some("Done".to_string());
                }
                rest_ms(&d.sets, wid, id, now).map(|ms| format!("Rest {}", clock_text(ms)))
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

    /// The line under the carousel: what the selected person is doing or what comes next.
    fn status_line(&self) -> Option<String> {
        let now = self.now.get();
        let (selected, cursor) = (self.selected.get(), self.cursor.get());
        if self.confirm_end.get() {
            return None;
        }
        self.data.with(|d| {
            let d = d.as_ref()?;
            if !d.workout.is_running() {
                return None;
            }
            let person = &d.people.get(selected)?.meta.id;
            let step = step_of(d, person, &cursor)?;
            if step.machine.is_none() && !is_free_step(d, step) {
                return None;
            }
            let wid = &d.workout.meta.id;
            let running = running_set(&d.sets, wid, person);
            let rest = rest_ms(&d.sets, wid, person, now);
            let name_of = |s: &Step| exercise_name(d, &s.exercise);
            let this = name_of(step);
            let next = open_steps(d, person)
                .into_iter()
                .find(|s| s.id != step.id)
                .map(|s| name_of(&s));
            Some(status_text(&Status {
                running_ms: running.map(|set| elapsed_ms(set, now)),
                done: logged_on(&d.sets, wid, person, &step.id).len(),
                target: step.target_sets,
                rest_ms: rest,
                ready: rest.is_some_and(|ms| rest_ready(ms, Self::reminder(d))),
                this: &this,
                next: next.as_deref(),
            }))
        })
    }

    /// The active people whose rest has reached the reminder.
    fn ready_people(&self) -> Option<Vec<RecordId>> {
        let now = self.now.get();
        self.data.with(|d| {
            let d = d.as_ref()?;
            let wid = &d.workout.meta.id;
            d.workout
                .active_participants()
                .into_iter()
                .filter(|id| {
                    rest_ms(&d.sets, wid, id, now)
                        .is_some_and(|ms| rest_ready(ms, Self::reminder(d)))
                })
                .cloned()
                .collect::<Vec<_>>()
                .into()
        })
    }

    /// "Exercise 2 of 5, set 1 of 3".
    fn progress_text(&self) -> String {
        let Some(snap) = self.snap(true) else {
            return String::new();
        };
        let Some(step) = &snap.step else {
            return String::new();
        };
        let workout = &snap.data.workout;
        let number = workout
            .steps
            .iter()
            .position(|s| s.id == step.id)
            .map_or(1, |i| i + 1);
        let done = logged_on(
            &snap.data.sets,
            &workout.meta.id,
            &snap.person.meta.id,
            &step.id,
        )
        .len();
        let set = if snap.running.is_some() {
            done
        } else {
            done + 1
        };
        let set = set.max(1);
        format!(
            "Exercise {number} of {}, set {set} of {}",
            workout.steps.len(),
            step.target_sets
        )
    }

    /// The part of the screen that depends on the selected person and their exercise.
    fn content(&self, snap: Snap) -> AnyView {
        if !snap.data.workout.is_running() {
            return view! { <Text>"This workout is finished."</Text> }.into_any();
        }
        if !snap.active {
            let text = format!(
                "{} is not in the workout. Swipe their picture down and hold to add them.",
                snap.person.name
            );
            return view! { <Text>{text}</Text> }.into_any();
        }
        let Some(step) = snap.step.clone() else {
            let text = if snap.data.workout.steps.is_empty() {
                "This workout has no exercise yet."
            } else {
                "All exercises are done."
            };
            let this = self.clone();
            return view! {
                <Stack>
                    <Text>{text}</Text>
                    <Button
                        label="Add a machine"
                        on_press=Callback::new(move |()| this.pick_machine())
                    />
                </Stack>
            }
            .into_any();
        };
        if let Some(proposals) = Self::missing_proposals(&snap) {
            return self.missing_view(&snap, &step, proposals);
        }
        let name = snap
            .exercise
            .as_ref()
            .map_or_else(|| "Exercise".to_string(), |e| e.name.clone());
        let this = self.clone();
        let progress = move || this.progress_text();
        let has_sets = snap
            .data
            .sets
            .iter()
            .any(|s| s.step == step.id && !s.meta.is_deleted());
        // A replaced step says what it stands in for, and keeps the way back.
        let instead = step.replaces.as_ref().map(|original| {
            let text = format!("Instead of {}", exercise_name(&snap.data, original));
            let this = self.clone();
            view! {
                <Text variant=TextVariant::Caption>{text}</Text>
                {(!has_sets)
                    .then(|| {
                        view! {
                            <Button
                                label="Other options"
                                variant=ButtonVariant::Plain
                                on_press=Callback::new(move |()| this.options_open.set(true))
                            />
                        }
                    })}
            }
        });
        let free = Self::is_free(&snap);
        let machine = snap.machine.clone();
        if machine.is_none() && !free {
            let this = self.clone();
            return view! {
                <Stack>
                    <Heading level=1>{name}</Heading>
                    <Text variant=TextVariant::Caption>{progress}</Text>
                    <Text>"This exercise has no machine yet."</Text>
                    <Button
                        label="Add a machine"
                        on_press=Callback::new(move |()| this.pick_machine())
                    />
                </Stack>
            }
            .into_any();
        }
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let fields: Vec<AnyView> = machine
            .as_ref()
            .map(|machine| {
                machine
                    .setting_fields
                    .iter()
                    .filter(|f| !f.is_deleted())
                    .map(|f| self.setting_field(&snap.person.meta.id, machine, &step, f))
                    .collect()
            })
            .unwrap_or_default();
        let machine_name = machine
            .as_ref()
            .map_or_else(|| "Free weight".to_string(), |m| m.name.clone());
        let weights = weight_list(machine.as_ref(), snap.exercise.as_ref());
        let reps_field = (measure != Measure::Duration).then(|| Self::reps_field(self.values()));
        let load_field = Self::load_field(measure, &weights, self.values());
        let (wid, person) = (&snap.data.workout.meta.id, snap.person.meta.id.clone());
        let last = last_time(&person, &step.exercise, wid, &snap.data.earlier_sets);
        let date = last
            .iter()
            .filter_map(|s| s.stopped_at)
            .max()
            .map(|t| date_text(t, self.state.clock.now()));
        let last_text = last_time_text(&last, measure, date);
        let others =
            (snap.running.is_none() && open_steps(&snap.data, &person).len() > 1).then(|| {
                let this = self.clone();
                view! {
                    <Button
                        label="Do another first"
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(move |()| this.other_open.set(true))
                    />
                }
            });
        let logged = {
            let (this, step_id) = (self.clone(), step.id.clone());
            move || {
                this.data.with(|d| {
                    let d = d.as_ref()?;
                    let mut sets = logged_on(&d.sets, &d.workout.meta.id, &person, &step_id);
                    sets.sort_by_key(|s| s.stopped_at);
                    if sets.is_empty() {
                        return None;
                    }
                    let rows = sets
                        .iter()
                        .enumerate()
                        .map(|(i, set)| {
                            let (open, id) = (this.clone(), set.meta.id.clone());
                            view! {
                                <MenuRow
                                    title=(i + 1).to_string()
                                    value=Signal::stored(set_text(set, measure))
                                    chevron=false
                                    on_press=Callback::new(move |()| open.open_fix(&id, i + 1))
                                />
                            }
                        })
                        .collect_view();
                    Some(view! { <MenuGroup header="Logged">{rows}</MenuGroup> })
                })
            }
        };
        view! {
            <Stack>
                <Heading level=1>{name}</Heading>
                <Text variant=TextVariant::Caption>{last_text}</Text>
                {instead}
                <Text variant=TextVariant::Caption>{progress}</Text>
                <Text variant=TextVariant::Caption>{machine_name}</Text>
                {reps_field}
                {load_field}
                {fields}
                {others}
                {logged}
            </Stack>
        }
        .into_any()
    }

    fn reps_field(v: Values) -> AnyView {
        let reps = v.reps;
        let labels: Vec<String> = (1..=REPS_MAX).map(|n| n.to_string()).collect();
        view! {
            <Stack>
                <Text variant=TextVariant::Caption>"Reps"</Text>
                <ValueField
                    labels=Signal::derive(move || labels.clone())
                    selected=Signal::derive(move || {
                        let n = reps.get();
                        (1..=REPS_MAX).contains(&n).then(|| n as usize - 1)
                    })
                    on_change=Callback::new(move |i: usize| v.on_reps.run(i as u32 + 1))
                    on_edit=Callback::new(move |text: String| match parse_reps(&text) {
                        Some(n) => v.on_reps.run(n),
                        None => v.on_error.run("Enter the reps as a whole number from 1.".into()),
                    })
                    custom_label=Signal::derive(move || reps.get().to_string())
                    inputmode="numeric"
                />
            </Stack>
        }
        .into_any()
    }

    /// The weight, stepping through the machine's own list, or the level.
    fn load_field(measure: Measure, weights: &WeightList, v: Values) -> AnyView {
        let load = v.load;
        match measure {
            Measure::Weight => {
                let list = weights.clone();
                let labels: Vec<String> = list.values().iter().map(|g| format_kg(*g)).collect();
                let selected_list = list.clone();
                let step_list = list;
                view! {
                    <Stack>
                        <Text variant=TextVariant::Caption>"Weight"</Text>
                        <ValueField
                            labels=Signal::derive(move || labels.clone())
                            selected=Signal::derive(move || match load.get() {
                                Some(Load::Weight(g)) => weight_index(&selected_list, g),
                                _ => None,
                            })
                            on_change=Callback::new(move |i: usize| {
                                if let Some(g) = step_list.values().get(i) {
                                    v.on_load.run(Load::Weight(*g));
                                }
                            })
                            on_edit=Callback::new(move |text: String| match parse_kg(&text) {
                                Ok(grams) => v.on_load.run(Load::Weight(grams)),
                                Err(e) => v.on_error.run(format!("Weight: {e}.")),
                            })
                            custom_label=Signal::derive(move || match load.get() {
                                Some(Load::Weight(g)) => off_list_text(g),
                                _ => "No weight".to_string(),
                            })
                            inputmode="decimal"
                        />
                    </Stack>
                }
                .into_any()
            }
            Measure::Level => {
                let labels: Vec<String> = (1..=LEVEL_MAX).map(|n| n.to_string()).collect();
                view! {
                    <Stack>
                        <Text variant=TextVariant::Caption>"Level"</Text>
                        <ValueField
                            labels=Signal::derive(move || labels.clone())
                            selected=Signal::derive(move || match load.get() {
                                Some(Load::Level(l)) if (1..=LEVEL_MAX).contains(&l.get()) => {
                                    Some(l.get() as usize - 1)
                                }
                                _ => None,
                            })
                            on_change=Callback::new(move |i: usize| {
                                v.on_load.run(Load::Level(Level::new(i as u32 + 1)));
                            })
                            on_edit=Callback::new(move |text: String| match text.trim().parse::<u32>() {
                                Ok(n) if n >= 1 => v.on_load.run(Load::Level(Level::new(n))),
                                _ => v.on_error.run(
                                    "Enter the level as a whole number from 1.".into(),
                                ),
                            })
                            custom_label=Signal::derive(move || match load.get() {
                                Some(Load::Level(l)) => l.get().to_string(),
                                _ => "No level".to_string(),
                            })
                            inputmode="numeric"
                        />
                    </Stack>
                }
                .into_any()
            }
            Measure::Duration => ().into_any(),
        }
    }

    /// One setting field of the machine, with the value that applies to this person now.
    fn setting_field(
        &self,
        person: &RecordId,
        machine: &Machine,
        step: &Step,
        field: &SettingField,
    ) -> AnyView {
        let value = {
            let (this, person, machine, exercise, id) = (
                self.clone(),
                person.clone(),
                machine.clone(),
                step.exercise.clone(),
                field.id.clone(),
            );
            Signal::derive(move || this.effective(&person, &machine, &exercise, &id))
        };
        let name = field.name.clone();
        let (change, edit) = (self.clone(), self.clone());
        let (change_field, edit_field) = (field.clone(), field.clone());
        let (labels, selected): (Vec<String>, Signal<Option<usize>>) = match &field.kind {
            SettingKind::OnOff => {
                return view! {
                    <Toggle
                        label=name
                        checked=Signal::derive(move || value.get() == Some(SettingValue::On(true)))
                        on_change=Callback::new(move |on: bool| {
                            change.set_setting(&change_field, SettingValue::On(on));
                        })
                    />
                }
                .into_any();
            }
            SettingKind::Number { min, max } => {
                let min = *min;
                (
                    number_labels(min, *max),
                    Signal::derive(move || match value.get() {
                        Some(SettingValue::Number(n)) => usize::try_from(n - min).ok(),
                        _ => None,
                    }),
                )
            }
            SettingKind::Letter { min, max } => {
                let min = *min;
                (
                    letter_labels(min, *max),
                    Signal::derive(move || match value.get() {
                        Some(SettingValue::Letter(c)) => {
                            usize::try_from(i64::from(u32::from(c)) - i64::from(u32::from(min)))
                                .ok()
                        }
                        _ => None,
                    }),
                )
            }
            SettingKind::Choice { options } => (
                options.clone(),
                Signal::derive(move || match value.get() {
                    Some(SettingValue::Choice(i)) => Some(i as usize),
                    _ => None,
                }),
            ),
        };
        let kind = field.kind.clone();
        let label_kind = field.kind.clone();
        let count = labels.len();
        view! {
            <Stack>
                <Text variant=TextVariant::Caption>{name}</Text>
                <ValueField
                    labels=Signal::derive(move || labels.clone())
                    selected=selected
                    on_change=Callback::new(move |i: usize| {
                        let i = i.min(count.saturating_sub(1));
                        let next = match &kind {
                            SettingKind::Number { min, .. } => {
                                SettingValue::Number(min + i as i32)
                            }
                            SettingKind::Letter { min, .. } => SettingValue::Letter(
                                char::from_u32(u32::from(*min) + i as u32).unwrap_or(*min),
                            ),
                            SettingKind::Choice { .. } => SettingValue::Choice(i as u32),
                            SettingKind::OnOff => return,
                        };
                        change.set_setting(&change_field, next);
                    })
                    on_edit=Callback::new(move |text: String| edit.edit_setting(&edit_field, &text))
                    custom_label=Signal::derive(move || {
                        value.get().map_or_else(|| "Not set".to_string(), |v| value_text(&label_kind, &v))
                    })
                />
            </Stack>
        }
        .into_any()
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

    /// Shown in place of the exercise while the end of the workout is confirmed. The held
    /// right move finishes; a tap on Cancel or the left move keeps going.
    fn finish_summary(&self) -> AnyView {
        let this = self.clone();
        let lines = self
            .finish_lines()
            .into_iter()
            .map(|line| view! { <Text>{line}</Text> })
            .collect_view();
        view! {
            <Stack>
                <Heading level=1>"Finish the workout?"</Heading>
                {lines}
                <Text variant=TextVariant::Caption>
                    "Hold the magic button to the right to finish."
                </Text>
                <Button
                    label="Cancel"
                    variant=ButtonVariant::Plain
                    on_press=Callback::new(move |()| this.confirm_end.set(false))
                />
            </Stack>
        }
        .into_any()
    }

    /// The dialog that lists the other open steps of the selected person. Choosing one makes
    /// it the person's current step; nothing is saved.
    fn other_dialog(&self) -> Option<AnyView> {
        let snap = self.snap(false)?;
        let step = snap.step.clone()?;
        let person = snap.person.meta.id.clone();
        let rows = open_steps(&snap.data, &person)
            .into_iter()
            .filter(|s| s.id != step.id)
            .map(|s| {
                let (this, person, id) = (self.clone(), person.clone(), s.id.clone());
                view! {
                    <MenuRow
                        title=exercise_name(&snap.data, &s.exercise)
                        chevron=false
                        on_press=Callback::new(move |()| {
                            this.other_open.set(false);
                            this.cursor.update(|c| {
                                c.insert(person.clone(), id.clone());
                            });
                        })
                    />
                }
            })
            .collect_view();
        let cancel = {
            let this = self.clone();
            DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| this.other_open.set(false)),
            )
        };
        Some(
            view! {
                <Dialog title="Do another first" actions=vec![cancel]>
                    <MenuGroup>{rows}</MenuGroup>
                </Dialog>
            }
            .into_any(),
        )
    }

    fn exercise_dialog(&self, choice: ExerciseChoice) -> AnyView {
        let this = self.clone();
        let cancel = {
            let this = self.clone();
            DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| this.choose_exercise.set(None)),
            )
        };
        let rows = choice
            .options
            .into_iter()
            .map(|(id, name)| {
                let (this, machine) = (this.clone(), choice.machine.clone());
                view! {
                    <ListItem
                        title=name
                        on_press=Callback::new(move |()| {
                            this.choose_exercise.set(None);
                            this.add_step(machine.clone(), id.clone());
                        })
                    />
                }
            })
            .collect_view();
        view! {
            <Dialog title="Which exercise?" actions=vec![cancel]>
                <List>{rows}</List>
            </Dialog>
        }
        .into_any()
    }
}

/// The Workout screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let workout_id = match expect_context::<Nav>().screen().get_untracked() {
        Screen::Workout(id) => id,
        _ => RecordId::new(""),
    };
    let c = Ctx::new(state.clone());
    let load_error = RwSignal::new(None::<String>);

    {
        let c = c.clone();
        wasm_bindgen_futures::spawn_local(async move {
            match load(&c.state, &workout_id).await {
                Ok(data) => c.init(data),
                Err(e) => load_error.set(Some(e)),
            }
        });
    }

    // The values of the set follow the person and their exercise; the person's hold time
    // follows the person in the middle.
    let key = {
        let c = c.clone();
        Memo::new(move |_| {
            c.snap(true).map(|s| {
                let done = s.step.as_ref().map_or(0, |st| {
                    logged_on(
                        &s.data.sets,
                        &s.data.workout.meta.id,
                        &s.person.meta.id,
                        &st.id,
                    )
                    .len()
                });
                (
                    s.person.meta.id,
                    s.step.map(|st| st.id),
                    s.machine.map(|m| m.meta.id),
                    done,
                    s.running.is_some(),
                )
            })
        })
    };
    {
        let c = c.clone();
        Effect::new(move |_| {
            let _ = key.get();
            if let Some(snap) = c.snap(false) {
                let (reps, load) = Ctx::prefill(&snap);
                c.reps.set(reps);
                c.load.set(load);
                c.state.set_active_person(Some(snap.person));
            }
        });
    }

    // One clock for the screen: it ticks every second while the page is visible and is read
    // again when the page comes back, so a locked phone shows the right time at once. Every
    // time shown is computed from timestamps.
    {
        let clock = c.state.clone();
        let now = c.now;
        now.set(clock.clock.now());
        let tick = move || {
            if !web_sys::window()
                .and_then(|w| w.document())
                .is_some_and(|d| d.hidden())
            {
                now.set(clock.clock.now());
            }
        };
        let on_visible = tick;
        if let Ok(handle) =
            leptos::leptos_dom::helpers::set_interval_with_handle(tick, Duration::from_secs(1))
        {
            on_cleanup(move || handle.clear());
        }
        let listener = window_event_listener(leptos::ev::visibilitychange, move |_| on_visible());
        on_cleanup(move || listener.remove());
    }

    // The phone vibrates once when a person's rest reaches the reminder (where the browser
    // allows it). Those who are ready when the screen opens do not count.
    {
        let c = c.clone();
        let ready = Memo::new(move |_| c.ready_people());
        // `None` while the data loads, so the people who are ready at the start do not count.
        Effect::new(move |previous: Option<Option<Vec<RecordId>>>| {
            let current = ready.get();
            if let (Some(Some(before)), Some(now)) = (&previous, &current)
                && now.iter().any(|id| !before.contains(id))
            {
                vibrate();
            }
            current
        });
    }

    // The legend follows the screen: while the end of the workout is being confirmed, Right is
    // the held confirmation and Left cancels.
    {
        let c = c.clone();
        Effect::new(move |_| {
            let c = c.clone();
            let confirming = c.confirm_end.get();
            let spec = |direction, label: &str| MoveSpec {
                direction,
                label: label.to_string(),
            };
            let moves = if confirming {
                vec![
                    spec(Direction::Left, "Keep going"),
                    spec(Direction::Right, "Finish workout"),
                ]
            } else {
                vec![
                    spec(Direction::Left, "Back"),
                    spec(Direction::Up, "Start set"),
                    spec(Direction::Down, "Stop set"),
                    spec(Direction::Right, "Next exercise"),
                ]
            };
            use_moves(moves, move |direction| {
                if confirming {
                    match direction {
                        Direction::Right => c.finish(),
                        _ => c.confirm_end.set(false),
                    }
                    return;
                }
                match direction {
                    Direction::Up => c.start(),
                    Direction::Down => c.stop(),
                    Direction::Right => c.next(),
                    _ => back(),
                }
            });
        });
    }

    // A memo, so the carousel is told only when an avatar really changes; otherwise it would
    // re-select the old avatar while the carousel is being turned to the next person.
    let items = {
        let c = c.clone();
        Memo::new(move |_| c.carousel_items())
    };
    let content = {
        let c = c.clone();
        move || {
            let _ = key.get();
            if c.confirm_end.get() {
                return c.finish_summary();
            }
            match c.snap(false) {
                Some(snap) => c.content(snap),
                None => view! { <Text>"Loading"</Text> }.into_any(),
            }
        }
    };
    let (join, leave) = (c.clone(), c.clone());
    let finish = c.clone();
    let ask_view = {
        let c = c.clone();
        move || c.ask.get().map(|ask| c.ask_dialog(ask))
    };
    let exercise_view = {
        let c = c.clone();
        move || {
            c.choose_exercise
                .get()
                .map(|choice| c.exercise_dialog(choice))
        }
    };
    let options_view = {
        let c = c.clone();
        move || c.options_open.get().then(|| c.options_dialog()).flatten()
    };
    let pick_view = {
        let c = c.clone();
        move || c.pick_open.get().then(|| c.pick_dialog()).flatten()
    };
    let fix_view = {
        let c = c.clone();
        move || c.fix.get().map(|fix| c.fix_dialog(fix))
    };
    let stale_view = {
        let c = c.clone();
        move || c.stale.get().map(|last| c.stale_dialog(last))
    };
    let other_view = {
        let c = c.clone();
        move || c.other_open.get().then(|| c.other_dialog()).flatten()
    };
    let status = {
        let c = c.clone();
        move || {
            c.status_line()
                .map(|line| view! { <Text variant=TextVariant::Large>{line}</Text> })
        }
    };
    let message = c.message;
    let selected = c.selected;

    view! {
        <Page scroll=true>
                            <Stack>
                    {move || load_error.get().map(|m| view! { <Banner message=m /> })}
                    {move || message.get().map(|m| view! { <Banner message=m /> })}
                    <Carousel
                        items=items
                        selected=selected
                        hold_ms=state.hold_time
                        on_swipe_down=Callback::new(move |i| join.join(i))
                        on_swipe_up=Callback::new(move |i| leave.leave(i))
                    />
                    {status}
                    {content}
                    <Button
                        label="Finish workout"
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(move |()| finish.ask_finish())
                    />
                </Stack>
            {ask_view}
            {exercise_view}
            {options_view}
            {pick_view}
            {other_view}
            {fix_view}
            {stale_view}
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::record::{RecordMeta, Timestamp};
    use pumpen_core::settings::SettingSnapshot;
    use pumpen_core::testing::{FixedClock, SeqIdSource};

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
        let w = workout(&["a"], 2);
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
    fn a_recent_date_is_a_weekday_an_old_one_a_day_and_month() {
        assert_eq!(date_label(5, 12, 11, true), "Fri 12");
        assert_eq!(date_label(5, 12, 11, false), "12 Dec");
    }

    fn done_set(reps: u32, weight: Option<u32>, level: Option<u32>, ms: i64) -> LoggedSet {
        let w = workout(&["a"], 1);
        let mut s = set(&w, "a", 0, 0, Some(ms));
        s.reps = Some(reps);
        s.weight = weight.map(Grams::new);
        s.level = level.map(Level::new);
        s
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
    fn last_time_joins_sets_with_the_same_load() {
        let sets = [
            done_set(10, Some(60_000), None, 1),
            done_set(10, Some(60_000), None, 2),
            done_set(8, Some(60_000), None, 3),
        ];
        let refs: Vec<&LoggedSet> = sets.iter().collect();
        assert_eq!(
            last_time_text(&refs, Measure::Weight, Some("12 Dec".into())),
            "Last time: 60 kg \u{d7} 10, 10, 8 \u{b7} 12 Dec"
        );
        let mixed = [
            done_set(10, Some(60_000), None, 1),
            done_set(8, Some(62_500), None, 2),
        ];
        let refs: Vec<&LoggedSet> = mixed.iter().collect();
        assert_eq!(
            last_time_text(&refs, Measure::Weight, None),
            "Last time: 60 kg \u{d7} 10; 62.5 kg \u{d7} 8"
        );
    }

    #[test]
    fn last_time_of_levels_durations_and_nothing() {
        let level = [done_set(12, None, Some(8), 1)];
        let refs: Vec<&LoggedSet> = level.iter().collect();
        assert_eq!(
            last_time_text(&refs, Measure::Level, None),
            "Last time: Level 8 \u{d7} 12"
        );
        let timed = [
            done_set(1, None, None, 90_000),
            done_set(1, None, None, 75_000),
        ];
        let refs: Vec<&LoggedSet> = timed.iter().collect();
        assert_eq!(
            last_time_text(&refs, Measure::Duration, None),
            "Last time: 1:30, 1:15"
        );
        assert_eq!(last_time_text(&[], Measure::Weight, None), "First time");
    }

    #[test]
    fn the_status_line_follows_the_set() {
        let base = Status {
            running_ms: None,
            done: 0,
            target: 3,
            rest_ms: None,
            ready: false,
            this: "Leg press",
            next: Some("Curl"),
        };
        assert_eq!(status_text(&base), "Hold \u{2191} to start");
        let running = Status {
            running_ms: Some(42_000),
            done: 1,
            ..base
        };
        assert_eq!(status_text(&running), "Set 2 running \u{b7} 0:42");
        let rest = Status {
            done: 1,
            rest_ms: Some(84_000),
            ..base
        };
        assert_eq!(status_text(&rest), "Rest 1:24");
        let ready = Status {
            done: 1,
            rest_ms: Some(91_000),
            ready: true,
            ..base
        };
        assert_eq!(status_text(&ready), "Rest 1:31 \u{b7} Ready");
        let finished = Status { done: 3, ..base };
        assert_eq!(
            status_text(&finished),
            "3 of 3 done \u{b7} Hold \u{2192} for Curl"
        );
        let up_next = Status {
            rest_ms: Some(5_000),
            ..base
        };
        assert_eq!(status_text(&up_next), "Up next: Leg press");
    }

    #[test]
    fn reps_must_be_a_positive_whole_number() {
        assert_eq!(parse_reps(" 12 "), Some(12));
        assert_eq!(parse_reps("0"), None);
        assert_eq!(parse_reps("-3"), None);
        assert_eq!(parse_reps("many"), None);
    }

    #[test]
    fn off_list_weights_are_marked() {
        let list = WeightList::from_values(vec![Grams::new(5000), Grams::new(10_000)]).unwrap();
        assert_eq!(weight_index(&list, Grams::new(10_000)), Some(1));
        assert_eq!(weight_index(&list, Grams::new(61_250)), None);
        assert_eq!(off_list_text(Grams::new(61_250)), "61.25 kg (off list)");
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
