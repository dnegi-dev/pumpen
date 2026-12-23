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
    AppSettings, Load, NavStyle, NextOutcome, PrefillInput, REST_MAX_MS, REST_MIN_MS, RestLeft,
    RestReminder, RestSound, RowToday, Set as LoggedSet, SetRow, Suggestions, WorkoutScreen,
    current_step, elapsed_ms, finish_running, last_time, next_active, next_exercise, prefill,
    rest_left, rest_ms, resume_step, running_set, set_rows, start_set, stop_set, update_values,
};
use pumpen_core::machine::Machine;
use pumpen_core::muscle::{MuscleGroup, muscle_name};
use pumpen_core::person::{Person, initials};
use pumpen_core::plan::{Plan, PlanStep};
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::progression::{self, Gain, Reason as SuggestReason, SuggestInput, Suggestion};
use pumpen_core::quick::first_weight;
use pumpen_core::record::{Record, RecordId, RecordMeta, Timestamp};
use pumpen_core::settings::{
    KeepChoice, MachineSetting, SettingField, SettingKind, SettingScope, SettingValue, apply_keep,
    offered_choices, resolve, snapshot,
};
use pumpen_core::stats::bests;
use pumpen_core::weights::format_kg_exact;
use pumpen_core::workout::{Skip, Step, Workout, free_exercises, step_has_sets, targets_from_last};
use pumpen_core::workout_type::{WorkoutType, type_name};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::card::Card;
use pumpen_ui::carousel::{Carousel, CarouselItem};
use pumpen_ui::display::{Table, TableColumn};
use pumpen_ui::feedback::{
    Banner, Dialog, DialogAction, ProgressRing, Segment, SegmentBar, SegmentState, Toast,
};
use pumpen_ui::gesture::Direction;
use pumpen_ui::input::{Toggle, ValueField};
use pumpen_ui::layout::{Justify, Page, Row, Spacer, Stack};
use pumpen_ui::magic_button::MoveSpec;
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::swipe_row::SwipeRow;
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};

use crate::nav::{
    IdentifyIntent, Nav, Screen, back, navigate, replace, show_toast, use_bar_with_middle,
    use_moves,
};
use crate::screens::exercises::group_by_muscle;
use crate::screens::identify::take_picked_machine;
use crate::screens::muscle_groups;
use crate::screens::summary::{
    FixSetDialog, FixTarget, Values, fix_target, load_field, reps_field, weight_list,
};
use crate::screens::workout_types;
use crate::state::AppState;

/// Targets of a step added during the workout.
const NEW_STEP_SETS: u32 = 3;
const NEW_STEP_REPS: u32 = 10;

thread_local! {
    /// Set when the identify screen was opened from the "Add" rows: the picked machine then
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

/// The steps `person` has a stopped set on, in workout order as they see it, without `except`.
fn done_steps(d: &Data, person: &RecordId, except: &RecordId) -> Vec<Step> {
    let wid = &d.workout.meta.id;
    seen_by(&d.workout, person, &d.sets, &d.skips)
        .steps
        .into_iter()
        .filter(|step| &step.id != except && !logged_on(&d.sets, wid, person, &step.id).is_empty())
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

thread_local! {
    /// The audio context of the screen, created by the first Start or Stop (a user action).
    static AUDIO: std::cell::RefCell<Option<wasm_bindgen::JsValue>> =
        const { std::cell::RefCell::new(None) };
    /// The screen wake lock the screen holds, if any.
    static WAKE: std::cell::RefCell<Option<wasm_bindgen::JsValue>> =
        const { std::cell::RefCell::new(None) };
    /// Whether the screen wants the wake lock; a request that comes back late checks it.
    static WAKE_WANTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A property of a JavaScript object, `None` when it is missing.
fn js_get(object: &wasm_bindgen::JsValue, key: &str) -> Option<wasm_bindgen::JsValue> {
    js_sys::Reflect::get(object, &key.into())
        .ok()
        .filter(|v| !v.is_undefined() && !v.is_null())
}

/// Calls a method of a JavaScript object; `None` when it is missing or throws.
fn js_call(
    object: &wasm_bindgen::JsValue,
    name: &str,
    args: &[wasm_bindgen::JsValue],
) -> Option<wasm_bindgen::JsValue> {
    use wasm_bindgen::JsCast;
    let function: js_sys::Function = js_get(object, name)?.dyn_into().ok()?;
    let list = js_sys::Array::new();
    for arg in args {
        list.push(arg);
    }
    function.apply(object, &list).ok()
}

fn page_hidden() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_some_and(|d| d.hidden())
}

/// Creates and resumes the audio context. Browsers allow it only after a user action, so the
/// screen calls it in the first Start or Stop.
fn audio_unlock() {
    use wasm_bindgen::{JsCast, JsValue};
    fn create() -> Option<JsValue> {
        let window: JsValue = web_sys::window()?.into();
        let ctor =
            js_get(&window, "AudioContext").or_else(|| js_get(&window, "webkitAudioContext"))?;
        let ctor: js_sys::Function = ctor.dyn_into().ok()?;
        js_sys::Reflect::construct(&ctor, &js_sys::Array::new()).ok()
    }
    AUDIO.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            *slot = create();
        }
        if let Some(context) = slot.as_ref() {
            js_call(context, "resume", &[]);
        }
    });
}

/// Two short beeps (880 Hz, 150 ms each, 100 ms apart), only while the page is visible.
fn beep() {
    use wasm_bindgen::JsValue;
    fn play(context: &JsValue) -> Option<()> {
        let now = js_get(context, "currentTime")?.as_f64()?;
        let destination = js_get(context, "destination")?;
        for i in 0..2 {
            let start = now + f64::from(i) * 0.25;
            let oscillator = js_call(context, "createOscillator", &[])?;
            let gain = js_call(context, "createGain", &[])?;
            js_sys::Reflect::set(
                &js_get(&oscillator, "frequency")?,
                &"value".into(),
                &880.0.into(),
            )
            .ok()?;
            js_sys::Reflect::set(&js_get(&gain, "gain")?, &"value".into(), &0.2.into()).ok()?;
            js_call(&oscillator, "connect", std::slice::from_ref(&gain))?;
            js_call(&gain, "connect", std::slice::from_ref(&destination))?;
            js_call(&oscillator, "start", &[start.into()])?;
            js_call(&oscillator, "stop", &[(start + 0.15).into()])?;
        }
        Some(())
    }
    if page_hidden() {
        return;
    }
    AUDIO.with(|slot| {
        if let Some(context) = slot.borrow().as_ref() {
            play(context);
        }
    });
}

/// Asks for the screen wake lock where the browser has one. Errors are ignored.
fn wake_lock_request() {
    use wasm_bindgen::{JsCast, JsValue};
    WAKE_WANTED.with(|w| w.set(true));
    let held = WAKE.with(|slot| {
        slot.borrow()
            .as_ref()
            .is_some_and(|s| js_get(s, "released").and_then(|v| v.as_bool()) == Some(false))
    });
    if held || page_hidden() {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let navigator: JsValue = window.navigator().into();
    let Some(lock) = js_get(&navigator, "wakeLock") else {
        return;
    };
    let Some(promise) = js_call(&lock, "request", &["screen".into()])
        .and_then(|p| p.dyn_into::<js_sys::Promise>().ok())
    else {
        return;
    };
    wasm_bindgen_futures::spawn_local(async move {
        let Ok(sentinel) = wasm_bindgen_futures::JsFuture::from(promise).await else {
            return;
        };
        let wanted = WAKE_WANTED.with(|w| w.get());
        let kept = WAKE.with(|slot| {
            let mut slot = slot.borrow_mut();
            let held = slot
                .as_ref()
                .is_some_and(|s| js_get(s, "released").and_then(|v| v.as_bool()) == Some(false));
            if wanted && !held {
                *slot = Some(sentinel.clone());
                true
            } else {
                false
            }
        });
        if !kept {
            js_call(&sentinel, "release", &[]);
        }
    });
}

/// Lets the screen sleep again.
fn wake_lock_release() {
    WAKE_WANTED.with(|w| w.set(false));
    if let Some(sentinel) = WAKE.with(|slot| slot.borrow_mut().take()) {
        js_call(&sentinel, "release", &[]);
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

/// What the status line under the carousel knows.
struct Status<'a> {
    /// The number of the set that runs, if one runs.
    running: Option<usize>,
    /// Sets of the person done on this step.
    done: usize,
    target: u32,
    rest_ms: Option<i64>,
    /// Whether the rest reminder is on, so the ring counts the rest and the line need not.
    reminder_on: bool,
    /// The way the owner moves: the words of the line follow it.
    style: NavStyle,
    /// The name of this step, and of the step after it that is still open.
    this: &'a str,
    next: Option<&'a str>,
}

/// "Hold \u{2191} to start" in the words of the navigation style.
fn start_hint(style: NavStyle) -> &'static str {
    match style {
        NavStyle::FloatingHeld => "Hold \u{2191} to start",
        NavStyle::FloatingInstant => "Swipe \u{2191} to start",
        NavStyle::Bar => "Tap Start set",
    }
}

/// What starting one more set after the target is called, in the words of the style.
fn more_hint(style: NavStyle) -> &'static str {
    match style {
        NavStyle::FloatingHeld => "Hold \u{2191} adds one more",
        NavStyle::FloatingInstant => "Swipe \u{2191} adds one more",
        NavStyle::Bar => "Start set adds one more",
    }
}

/// How to go on to the next exercise, in the words of the style.
fn next_hint(style: NavStyle, next: &str) -> String {
    match style {
        NavStyle::FloatingHeld => format!("Hold \u{2192} for {next}"),
        NavStyle::FloatingInstant => format!("Swipe \u{2192} for {next}"),
        NavStyle::Bar => format!("Next exercise: {next}"),
    }
}

/// The sentence that says how the end of the workout is confirmed, in the words of the style.
fn finish_hint(style: NavStyle) -> &'static str {
    match style {
        NavStyle::FloatingHeld => "Hold the magic button to the right to finish.",
        NavStyle::FloatingInstant => "Swipe the magic button to the right to finish.",
        NavStyle::Bar => "Tap Finish workout to finish.",
    }
}

/// The one line that says what is going on: running, resting, or what comes next.
fn status_text(s: &Status) -> String {
    if let Some(number) = s.running {
        let extra = if number > s.target as usize {
            " \u{b7} extra"
        } else {
            ""
        };
        return format!("Set {number}{extra} running");
    }
    if s.done > 0 && s.done >= s.target as usize {
        let count = if s.done == s.target as usize {
            format!("{} of {} done", s.done, s.target)
        } else {
            format!("{} sets done", s.done)
        };
        let mut line = format!("{count} \u{b7} {}", more_hint(s.style));
        if let Some(next) = s.next {
            line.push_str(" \u{b7} ");
            line.push_str(&next_hint(s.style, next));
        }
        return line;
    }
    match (s.done, s.rest_ms) {
        (0, Some(_)) => format!("Up next: {}", s.this),
        (_, Some(_)) if s.reminder_on => format!(
            "Set {} of {} done \u{b7} next: set {}",
            s.done,
            s.target,
            s.done + 1
        ),
        (_, Some(ms)) => format!("Rest {}", clock_text(ms)),
        (_, None) => start_hint(s.style).to_string(),
    }
}

/// Whole seconds in a countdown, rounded up so the number shown never reaches 0:00 early.
fn ceil_clock(ms: i64) -> String {
    clock_text((ms.max(0) + 999) / 1000 * 1000)
}

/// A time in words for assistive technology, for example `1 minute 6 seconds`.
fn spoken_text(ms: i64) -> String {
    let total = ms.max(0) / 1000;
    let (minutes, seconds) = (total / 60, total % 60);
    let unit = |n: i64, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    match (minutes, seconds) {
        (0, s) => unit(s, "second"),
        (m, 0) => unit(m, "minute"),
        (m, s) => format!("{} {}", unit(m, "minute"), unit(s, "second")),
    }
}

/// The caption of a person in the carousel while they rest: the time left when the reminder
/// is on, else the time rested.
fn rest_caption(ms: i64, reminder: RestReminder, adjust_ms: i64) -> String {
    match rest_left(ms, reminder, adjust_ms) {
        Some(RestLeft::Left(left)) => format!("{} left", ceil_clock(left)),
        Some(RestLeft::Over(_)) => "Ready".to_string(),
        None => format!("Rest {}", clock_text(ms)),
    }
}

/// What the ring under the carousel needs to know.
struct RingInput {
    /// The sets the step plans, to tell an extra set.
    target: u32,
    /// Whether the person has a set in this workout; before the first there is no ring.
    has_sets: bool,
    /// How long the running set has run, with its number.
    running: Option<(i64, usize)>,
    /// How long last time's set with the same number took, for a Duration exercise.
    last_ms: Option<i64>,
    rest_ms: Option<i64>,
    reminder: RestReminder,
    adjust_ms: i64,
}

/// What the ring shows.
#[derive(Clone, Debug, PartialEq)]
struct RingSpec {
    fraction: Option<f64>,
    value: String,
    caption: String,
    done: bool,
    label: String,
    /// Whether the rest can be stretched or shortened: a rest with a reminder.
    adjustable: bool,
}

/// The ring of the person in the middle: the rest left, or the time of the running set.
fn ring_spec(i: &RingInput) -> Option<RingSpec> {
    if !i.has_sets {
        return None;
    }
    if let Some((elapsed, number)) = i.running {
        let value = clock_text(elapsed);
        return Some(match i.last_ms.filter(|ms| *ms > 0) {
            Some(last) => {
                let longer = elapsed > last;
                let caption = if longer {
                    "longer than last time".to_string()
                } else {
                    format!("of {}", clock_text(last))
                };
                RingSpec {
                    fraction: Some((elapsed as f64 / last as f64).clamp(0.0, 1.0)),
                    label: format!(
                        "Set {number}, {} of {} last time",
                        spoken_text(elapsed),
                        spoken_text(last)
                    ),
                    value,
                    caption,
                    done: false,
                    adjustable: false,
                }
            }
            None => RingSpec {
                fraction: None,
                label: format!("Set {number}, {}", spoken_text(elapsed)),
                value,
                caption: if number > i.target as usize {
                    format!("set {number} \u{b7} extra")
                } else {
                    format!("set {number}")
                },
                done: false,
                adjustable: false,
            },
        });
    }
    let rest = i.rest_ms?;
    let target = (i.reminder.millis()? + i.adjust_ms).clamp(REST_MIN_MS, REST_MAX_MS);
    Some(match rest_left(rest, i.reminder, i.adjust_ms)? {
        RestLeft::Left(left) => RingSpec {
            fraction: Some((left as f64 / target as f64).clamp(0.0, 1.0)),
            value: ceil_clock(left),
            caption: format!("left of {}", clock_text(target)),
            done: false,
            label: format!(
                "Rest, {} left of {}",
                spoken_text(left),
                spoken_text(target)
            ),
            adjustable: true,
        },
        RestLeft::Over(over) => RingSpec {
            fraction: Some(1.0),
            value: "Ready".to_string(),
            caption: format!("+{} over", clock_text(over)),
            done: true,
            label: format!(
                "Rest over, ready, {} past {}",
                spoken_text(over),
                spoken_text(target)
            ),
            adjustable: true,
        },
    })
}

/// "Machine 4 \u{b7} Exercise 2 of 5 \u{b7} 38 min".
fn header_caption(machine: &str, number: usize, total: usize, minutes: i64) -> String {
    format!("{machine} \u{b7} Exercise {number} of {total} \u{b7} {minutes} min")
}

/// The segments of the bar, one per step, and the words for assistive technology.
fn segment_bar(
    steps: &[Step],
    current: &RecordId,
    has_set: impl Fn(&RecordId) -> bool,
    skipped: impl Fn(&RecordId) -> bool,
) -> (Vec<Segment>, String) {
    let mut done = 0;
    let segments = steps
        .iter()
        .map(|step| {
            let state = if &step.id == current {
                SegmentState::Current
            } else if has_set(&step.id) {
                SegmentState::Done
            } else if skipped(&step.id) {
                SegmentState::Skipped
            } else {
                SegmentState::Open
            };
            if has_set(&step.id) {
                done += 1;
            }
            Segment { state }
        })
        .collect();
    let number = steps
        .iter()
        .position(|s| &s.id == current)
        .map_or(1, |i| i + 1);
    (
        segments,
        format!("Exercise {number} of {}, {done} done", steps.len()),
    )
}

/// The text of one cell of the Today column.
fn today_text(today: &RowToday, measure: Measure, now: Timestamp) -> String {
    match today {
        RowToday::Done(set) => format!("{} \u{2713}", set_text(set, measure)),
        RowToday::Running(set) => format!("running {}", clock_text(elapsed_ms(set, now))),
        RowToday::Next => "next".to_string(),
        RowToday::Later => "\u{2014}".to_string(),
    }
}

/// The cells of the set table: Set, Last time, Today.
fn table_cells(rows: &[SetRow], measure: Measure, now: Timestamp) -> Vec<Vec<String>> {
    rows.iter()
        .map(|row| {
            let number = if row.extra {
                format!("{} \u{b7} extra", row.number)
            } else {
                row.number.to_string()
            };
            let last = row
                .last
                .map_or_else(|| "\u{2014}".to_string(), |set| set_text(set, measure));
            vec![number, last, today_text(&row.today, measure, now)]
        })
        .collect()
}

/// The suggested load as the load the fields take.
fn suggested_load(load: progression::Load) -> Load {
    match load {
        progression::Load::Weight(grams) => Load::Weight(grams),
        progression::Load::Level(level) => Load::Level(level),
    }
}

/// A load in words: `60 kg` or `Level 9`.
fn load_words(load: progression::Load) -> String {
    match load {
        progression::Load::Weight(grams) => format!("{} kg", format_kg_exact(grams)),
        progression::Load::Level(level) => format!("Level {}", level.get()),
    }
}

/// `62.5 kg \u{d7} 10`, the title of the suggestion.
fn suggestion_text(load: progression::Load, reps: u32) -> String {
    format!("{} \u{d7} {reps}", load_words(load))
}

/// The one sentence that says why a load was suggested.
fn reason_text_for_load(reason: &SuggestReason) -> String {
    match reason {
        SuggestReason::LongBreak { weeks } => {
            format!("Last time was {weeks} weeks ago, so the same weight.")
        }
        SuggestReason::AllHit { sets, reps, load } => format!(
            "Last time all {sets} sets reached {reps} at {}, so one step up.",
            load_words(*load)
        ),
        SuggestReason::TopOfList { load } => {
            format!("{} is the heaviest on this list.", load_words(*load))
        }
        SuggestReason::ShortTwice { reps, load } => format!(
            "Twice well below {reps} reps at {}, so one step down.",
            load_words(*load)
        ),
        SuggestReason::BottomOfList { load } => {
            format!("{} is the lightest on this list.", load_words(*load))
        }
        SuggestReason::SomeShort { done, load, reps } => format!(
            "Last time {} at {}: same weight, aim for {reps} on every set.",
            done.iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(", "),
            load_words(*load)
        ),
    }
}

/// The word for a set that beat last time's set with the same number.
fn gain_text(number: usize, gain: Gain) -> String {
    let plural = |n: u32| if n == 1 { "" } else { "s" };
    match gain {
        Gain::MoreReps(n) => format!("Set {number}: {n} rep{} more than last time", plural(n)),
        Gain::MoreLoad(grams) => format!(
            "Set {number}: {} kg more than last time",
            format_kg_exact(grams)
        ),
        Gain::MoreLevel(n) => format!("Set {number}: {n} level{} more than last time", plural(n)),
        Gain::Longer(ms) => format!("Set {number}: {} longer than last time", clock_text(ms)),
    }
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
    /// The step a swipe in that list asked to remove; the dialog asks before it goes.
    remove_ask: RwSignal<Option<RecordId>>,
    /// Why a swipe in that list did nothing (the step has sets).
    remove_note: RwSignal<Option<String>>,
    /// The dialog that lists the exercises that need no machine.
    free_open: RwSignal<bool>,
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
    /// The word for a set that beat last time, shown for 3 s.
    good: RwSignal<Option<String>>,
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
            remove_ask: RwSignal::new(None),
            remove_note: RwSignal::new(None),
            free_open: RwSignal::new(false),
            now: RwSignal::new(Timestamp(0)),
            fix: RwSignal::new(None),
            stale: RwSignal::new(None),
            adjust: RwSignal::new(BTreeMap::new()),
            declined: RwSignal::new(Vec::new()),
            good: RwSignal::new(None),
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
        let add_only = ADD_ONLY.with(|a| a.replace(false));
        if let Some(machine) = take_picked_machine() {
            self.add_machine(machine, add_only);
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

    /// The card with the suggestion and its reason, above the values.
    fn suggestion_card(&self) -> Option<AnyView> {
        let snap = self.snap(true)?;
        let suggestion = self.suggestion(&snap)?;
        let title = format!(
            "Suggested: {}",
            suggestion_text(suggestion.load, suggestion.reps)
        );
        let reason = reason_text_for_load(&suggestion.reason);
        let (this, step) = (self.clone(), snap.step.clone()?);
        let person = snap.person.meta.id.clone();
        let back = Callback::new(move |()| {
            this.declined
                .update(|list| list.push((person.clone(), step.id.clone())));
            this.refresh_prefill();
        });
        Some(
            view! {
                <Card title=title>
                    <Stack>
                        <Text>{reason}</Text>
                        <Button
                            label="Use last time's"
                            variant=ButtonVariant::Plain
                            on_press=back
                        />
                    </Stack>
                </Card>
            }
            .into_any(),
        )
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
            first_weight: Some(first_weight(
                snap.exercise
                    .as_ref()
                    .map_or(ExerciseKind::Machine, |e| e.kind),
                &weight_list(snap.machine.as_ref(), snap.exercise.as_ref()),
            )),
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
        if self.sound_on() {
            audio_unlock();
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
        self.adjust.update(|a| {
            a.remove(&person);
        });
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
        if self.sound_on() {
            audio_unlock();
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
        let stopped = set.clone();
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
                match this.good_word(&stopped) {
                    Some(word) => this.good.set(Some(word)),
                    None => show_toast(format!("Set {number} logged")),
                }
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
        ADD_ONLY.with(|a| a.set(false));
        navigate(Screen::Identify(IdentifyIntent::Pick));
    }

    /// Opens the identify screen in the given way; the machine it hands back becomes a new
    /// step of the workout.
    fn add_by(&self, intent: IdentifyIntent) {
        ADD_ONLY.with(|a| a.set(true));
        navigate(Screen::Identify(intent));
    }

    /// The rows that add an exercise: scan, number, the registered machines, a new machine and
    /// an exercise without a machine. Choosing one closes the "Go to exercise" dialog.
    fn add_group(&self, chevron: bool) -> AnyView {
        let row = |title: &'static str, run: fn(&Ctx)| {
            let this = self.clone();
            view! {
                <MenuRow
                    title=title
                    chevron=chevron
                    on_press=Callback::new(move |()| {
                        this.message.set(None);
                        this.other_open.set(false);
                        run(&this);
                    })
                />
            }
        };
        let scan = row("Scan QR code", |c| c.add_by(IdentifyIntent::PickScan));
        let number = row("Machine number", |c| c.add_by(IdentifyIntent::Pick));
        let mine = row("My machines", |c| c.add_by(IdentifyIntent::PickRegistered));
        let new = row("New machine", |c| c.add_by(IdentifyIntent::PickNew));
        let free = row("Exercise without a machine", |c| c.free_open.set(true));
        view! {
            <MenuGroup header="Add">{scan}{number}{mine}{new}{free}</MenuGroup>
        }
        .into_any()
    }

    /// The dialog that lists the exercises that need no machine.
    fn free_dialog(&self) -> Option<AnyView> {
        let data = self.data.get_untracked()?;
        let mut free = free_exercises(&data.exercises);
        free.sort_by_key(|e| e.name.to_lowercase());
        let cancel = {
            let this = self.clone();
            DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| this.free_open.set(false)),
            )
        };
        let body = if free.is_empty() {
            view! { <Text>"No exercise without a machine yet. Add one under Exercises."</Text> }
                .into_any()
        } else {
            let rows = free
                .into_iter()
                .map(|e| {
                    let (this, id) = (self.clone(), e.meta.id.clone());
                    view! {
                        <MenuRow
                            title=e.name.clone()
                            chevron=false
                            on_press=Callback::new(move |()| {
                                this.free_open.set(false);
                                this.add_step(None, id.clone());
                            })
                        />
                    }
                })
                .collect_view();
            view! { <MenuGroup>{rows}</MenuGroup> }.into_any()
        };
        Some(
            view! {
                <Dialog title="Exercise without a machine" actions=vec![cancel]>
                    {body}
                </Dialog>
            }
            .into_any(),
        )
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
        let progress = move || this.header_text();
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
        let finish_now = (self.state.nav_style.get_untracked() == NavStyle::Bar
            && !at_end(&data.workout, &data.sets, &data.skips))
        .then(|| {
            let this = self.clone();
            view! {
                <MenuRow
                    title="Finish workout now"
                    chevron=false
                    on_press=Callback::new(move |()| {
                        this.options_open.set(false);
                        this.ask_finish();
                    })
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
                    <MenuGroup>{proposal_rows}{pick}{scan}{skip}{undo}{in_plan}{finish_now}</MenuGroup>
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
        let adjust = self.adjust.get();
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
                rest_ms(&d.sets, wid, id, now).map(|ms| {
                    let adjust = adjust.get(id).copied().unwrap_or(0);
                    rest_caption(ms, Self::reminder(d), adjust)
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

    /// The line under the carousel: what the selected person is doing or what comes next.
    fn status_line(&self) -> Option<String> {
        let now = self.now.get();
        let (selected, cursor) = (self.selected.get(), self.cursor.get());
        let style = self.state.nav_style.get();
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
                running: running.map(|_| logged_on(&d.sets, wid, person, &step.id).len() + 1),
                done: logged_on(&d.sets, wid, person, &step.id).len(),
                target: step.target_sets,
                rest_ms: rest,
                reminder_on: Self::reminder(d).millis().is_some(),
                style,
                this: &this,
                next: next.as_deref(),
            }))
        })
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

    /// "Machine 4 \u{b7} Exercise 2 of 5 \u{b7} 38 min".
    fn header_text(&self) -> String {
        let now = self.now.get();
        let Some(snap) = self.snap(true) else {
            return String::new();
        };
        let Some(step) = &snap.step else {
            return String::new();
        };
        let workout = &snap.data.workout;
        let seen = seen_by(
            workout,
            &snap.person.meta.id,
            &snap.data.sets,
            &snap.data.skips,
        );
        let steps = if seen.steps.iter().any(|s| s.id == step.id) {
            &seen.steps
        } else {
            &workout.steps
        };
        let number = steps
            .iter()
            .position(|s| s.id == step.id)
            .map_or(1, |i| i + 1);
        let machine = match &snap.machine {
            Some(machine) => machine.name.as_str(),
            None if Self::is_free(&snap) => "Free weight",
            None => "No machine",
        };
        let minutes = (now.0 - workout.started_at.0).max(0) / 60_000;
        header_caption(machine, number, steps.len(), minutes)
    }

    /// The bar of the exercises the selected person sees, and its words.
    fn segments(&self) -> (Vec<Segment>, String) {
        let Some(snap) = self.snap(true) else {
            return (Vec::new(), String::new());
        };
        let Some(step) = &snap.step else {
            return (Vec::new(), String::new());
        };
        let d = &snap.data;
        let (wid, person) = (&d.workout.meta.id, &snap.person.meta.id);
        let seen = seen_by(&d.workout, person, &d.sets, &d.skips);
        let steps = if seen.steps.iter().any(|s| s.id == step.id) {
            seen.steps
        } else {
            d.workout.steps.clone()
        };
        segment_bar(
            &steps,
            &step.id,
            |id| !logged_on(&d.sets, wid, person, id).is_empty(),
            |id| {
                d.skips.iter().any(|k| {
                    !k.meta.is_deleted()
                        && &k.workout == wid
                        && &k.person == person
                        && &k.step == id
                })
            },
        )
    }

    /// The ring of the selected person: the rest left or the running set.
    fn ring(&self) -> Option<RingSpec> {
        let now = self.now.get();
        let (selected, cursor, adjust) =
            (self.selected.get(), self.cursor.get(), self.adjust.get());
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
            let wid = &d.workout.meta.id;
            let running = running_set(&d.sets, wid, person);
            let done = logged_on(&d.sets, wid, person, &step.id).len();
            let duration = d
                .exercises
                .iter()
                .find(|e| e.meta.id == step.exercise)
                .is_some_and(|e| e.measure == Measure::Duration);
            let last_ms = if duration {
                last_time(person, &step.exercise, wid, &d.earlier_sets)
                    .get(done)
                    .map(|set| elapsed_ms(set, Timestamp(0)))
            } else {
                None
            };
            ring_spec(&RingInput {
                target: step.target_sets,
                has_sets: d
                    .sets
                    .iter()
                    .any(|s| !s.meta.is_deleted() && &s.workout == wid && &s.person == person),
                running: running.map(|set| (elapsed_ms(set, now), done + 1)),
                last_ms,
                rest_ms: rest_ms(&d.sets, wid, person, now),
                reminder: Self::reminder(d),
                adjust_ms: adjust.get(person).copied().unwrap_or(0),
            })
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
                "Add what you train first."
            } else {
                "All exercises are done."
            };
            let add = self.add_group(true);
            return view! {
                <Stack>
                    <Text>{text}</Text>
                    {add}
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
        let progress = move || this.header_text();
        let this = self.clone();
        let segments = Signal::derive(move || this.segments().0);
        let this = self.clone();
        let segments_label = Signal::derive(move || this.segments().1);
        let has_sets = snap
            .data
            .sets
            .iter()
            .any(|s| s.step == step.id && !s.meta.is_deleted());
        // A replaced step says what it stands in for, and keeps the way back. In the bar style
        // the options also hold "Finish workout now", so the button shows before the end.
        let early = self.state.nav_style.get_untracked() == NavStyle::Bar
            && !at_end(&snap.data.workout, &snap.data.sets, &snap.data.skips);
        let options = ((step.replaces.is_some() && !has_sets) || early).then(|| {
            let this = self.clone();
            view! {
                <Button
                    label="Other options"
                    variant=ButtonVariant::Plain
                    on_press=Callback::new(move |()| this.options_open.set(true))
                />
            }
        });
        let instead = step.replaces.as_ref().map(|original| {
            let text = format!("Instead of {}", exercise_name(&snap.data, original));
            view! { <Text variant=TextVariant::Caption>{text}</Text> }
        });
        let free = Self::is_free(&snap);
        let machine = snap.machine.clone();
        if machine.is_none() && !free {
            let this = self.clone();
            return view! {
                <Stack>
                    <Heading level=1>{name}</Heading>
                    <Text variant=TextVariant::Caption>{progress}</Text>
                    <SegmentBar segments=segments label=segments_label />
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
        let weights = weight_list(machine.as_ref(), snap.exercise.as_ref());
        let reps_field = (measure != Measure::Duration).then(|| reps_field(self.values()));
        let load_field = load_field(measure, &weights, self.values());
        let (wid, person) = (&snap.data.workout.meta.id, snap.person.meta.id.clone());
        let last = last_time(&person, &step.exercise, wid, &snap.data.earlier_sets);
        // Last time sits in the table, its date in the table caption; the line under the name
        // only says when there is none.
        let last_date = last
            .iter()
            .filter_map(|s| s.stopped_at)
            .max()
            .map(|t| format!("Last time: {}", date_text(t, self.state.clock.now())));
        let card = {
            let this = self.clone();
            move || this.suggestion_card()
        };
        let first_time = last.is_empty().then(|| {
            view! { <Text variant=TextVariant::Caption>"First time"</Text> }
        });
        let others = snap.running.is_none().then(|| {
            let this = self.clone();
            view! {
                <Button
                    label="Go to exercise"
                    variant=ButtonVariant::Plain
                    on_press=Callback::new(move |()| {
                        this.remove_note.set(None);
                        this.other_open.set(true);
                    })
                />
            }
        });
        let table = {
            let this = self.clone();
            let (rows_c, step_id) = (self.clone(), step.id.clone());
            let (person_rows, person_click) = (person.clone(), person.clone());
            let columns = vec![
                TableColumn {
                    title: "Set".to_string(),
                    numeric: false,
                },
                TableColumn {
                    title: "Last time".to_string(),
                    numeric: true,
                },
                TableColumn {
                    title: "Today".to_string(),
                    numeric: true,
                },
            ];
            let step_click = step_id.clone();
            let rows = Signal::derive(move || {
                let now = rows_c.now.get();
                rows_c.data.with(|d| {
                    let Some(d) = d else {
                        return Vec::new();
                    };
                    let wid = &d.workout.meta.id;
                    let mut done = logged_on(&d.sets, wid, &person_rows, &step_id);
                    done.sort_by_key(|s| s.stopped_at);
                    let running =
                        running_set(&d.sets, wid, &person_rows).filter(|s| s.step == step_id);
                    let last = last_time(&person_rows, &step.exercise, wid, &d.earlier_sets);
                    let target = d
                        .workout
                        .steps
                        .iter()
                        .find(|s| s.id == step_id)
                        .map_or(0, |s| s.target_sets);
                    table_cells(&set_rows(target, running, &done, &last), measure, now)
                })
            });
            let on_row = Callback::new(move |index: usize| {
                let id = this.data.with_untracked(|d| {
                    let d = d.as_ref()?;
                    let mut done =
                        logged_on(&d.sets, &d.workout.meta.id, &person_click, &step_click);
                    done.sort_by_key(|s| s.stopped_at);
                    done.get(index).map(|s| s.meta.id.clone())
                });
                if let Some(id) = id {
                    this.open_fix(&id, index + 1);
                }
            });
            match last_date {
                Some(date) => {
                    view! { <Table columns=columns rows=rows caption=date on_row=on_row /> }
                        .into_any()
                }
                None => view! { <Table columns=columns rows=rows on_row=on_row /> }.into_any(),
            }
        };
        view! {
            <Stack>
                <Heading level=1>{name}</Heading>
                <Text variant=TextVariant::Caption>{progress}</Text>
                {instead}
                <SegmentBar segments=segments label=segments_label />
                {first_time}
                {options}
                {card}
                {reps_field}
                {load_field}
                {fields}
                {table}
                {others}
            </Stack>
        }
        .into_any()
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
        let hint = finish_hint(self.state.nav_style.get_untracked());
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
                    {hint}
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

    /// The dialog that lists the other open steps of the selected person, then the done ones.
    /// Choosing one makes it the person's current step; nothing is saved.
    fn other_dialog(&self) -> Option<AnyView> {
        let snap = self.snap(false)?;
        let step = snap.step.clone()?;
        let person = snap.person.meta.id.clone();
        let wid = snap.data.workout.meta.id.clone();
        let row = |s: Step, value: Option<String>| {
            let (this, person, id) = (self.clone(), person.clone(), s.id.clone());
            let title = exercise_name(&snap.data, &s.exercise);
            let has_sets = step_has_sets(&snap.data.sets, &wid, &s.id);
            let (swipe, blocked, remove_id) = (self.clone(), self.clone(), s.id.clone());
            let (assist, blocked_name) = (format!("Remove {title}"), title.clone());
            let on_press = Callback::new(move |()| {
                this.other_open.set(false);
                this.cursor.update(|c| {
                    c.insert(person.clone(), id.clone());
                });
            });
            let menu_row = match value {
                Some(value) => view! {
                    <MenuRow title=title value=Signal::stored(value) chevron=false on_press=on_press />
                }
                .into_any(),
                None => view! { <MenuRow title=title chevron=false on_press=on_press /> }.into_any(),
            };
            view! {
                <SwipeRow
                    label="Remove"
                    assist_label=assist
                    enabled=Signal::stored(!has_sets)
                    on_swipe=Callback::new(move |()| {
                        swipe.remove_note.set(None);
                        swipe.other_open.set(false);
                        swipe.remove_ask.set(Some(remove_id.clone()));
                    })
                    on_blocked=Callback::new(move |()| {
                        blocked
                            .remove_note
                            .set(Some(format!("{blocked_name} has sets. Delete them first.")));
                    })
                >
                    {menu_row}
                </SwipeRow>
            }
            .into_any()
        };
        let open: Vec<AnyView> = open_steps(&snap.data, &person)
            .into_iter()
            .filter(|s| s.id != step.id)
            .map(|s| row(s, None))
            .collect();
        let done: Vec<AnyView> = done_steps(&snap.data, &person, &step.id)
            .into_iter()
            .map(|s| {
                let count = logged_on(&snap.data.sets, &wid, &person, &s.id).len();
                let value = format!("{count} of {}", s.target_sets);
                row(s, Some(value))
            })
            .collect();
        let open_group = (!open.is_empty()).then(|| view! { <MenuGroup>{open}</MenuGroup> });
        let done_group =
            (!done.is_empty()).then(|| view! { <MenuGroup header="Done">{done}</MenuGroup> });
        let cancel = {
            let this = self.clone();
            DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| this.other_open.set(false)),
            )
        };
        let add = self.add_group(false);
        let note = self.remove_note;
        Some(
            view! {
                <Dialog title="Go to exercise" actions=vec![cancel]>
                    <Stack>
                        {move || note.get().map(|m| view! { <Banner message=m /> })}
                        {open_group}{done_group}{add}
                    </Stack>
                </Dialog>
            }
            .into_any(),
        )
    }

    /// Asks before a step that a swipe picked is removed from the workout. Keeping it goes back
    /// to the list. Removing it also moves the people who stood on it to their next step.
    fn remove_dialog(&self, step_id: RecordId) -> Option<AnyView> {
        let data = self.data.get()?;
        let step = data.workout.steps.iter().find(|s| s.id == step_id)?;
        let name = exercise_name(&data, &step.exercise);
        let keep = {
            let this = self.clone();
            DialogAction::new(
                "Keep",
                ButtonVariant::Plain,
                Callback::new(move |()| {
                    this.remove_ask.set(None);
                    this.other_open.set(true);
                }),
            )
        };
        let remove = {
            let this = self.clone();
            DialogAction::new(
                "Remove",
                ButtonVariant::Danger,
                Callback::new(move |()| {
                    this.remove_ask.set(None);
                    this.remove_step(&step_id);
                }),
            )
        };
        let title = format!("Remove {name} from this workout?");
        Some(
            view! {
                <Dialog title=title actions=vec![keep, remove]>
                    <Text>"Its planned sets and reps are dropped. Nothing is logged for it."</Text>
                </Dialog>
            }
            .into_any(),
        )
    }

    /// Removes a step without sets. The people whose current step it was move on to the
    /// first open step; the dialog with the list opens again.
    fn remove_step(&self, id: &RecordId) {
        self.message.set(None);
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let mut workout = data.workout;
        if let Err(e) = workout.remove_step(id, &data.sets, &self.state.clock) {
            self.say(e.to_string());
            self.other_open.set(true);
            return;
        }
        let (this, id) = (self.clone(), id.clone());
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_workout(workout).await {
                this.cursor.update(|c| c.retain(|_, step| step != &id));
            }
            this.other_open.set(true);
        });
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
                            this.add_step(Some(machine.clone()), id.clone());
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
                let (reps, load) = c.prefill(&snap);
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
        let sound = c.clone();
        let ready = Memo::new(move |_| c.ready_people());
        // `None` while the data loads, so the people who are ready at the start do not count.
        Effect::new(move |previous: Option<Option<Vec<RecordId>>>| {
            let current = ready.get();
            if let (Some(Some(before)), Some(now)) = (&previous, &current)
                && now.iter().any(|id| !before.contains(id))
            {
                vibrate();
                if sound.sound_on() {
                    beep();
                }
            }
            current
        });
    }

    // The screen stays on during a running workout when the setting says so: the wake lock is
    // asked for again when the page becomes visible (the browser drops it when it is hidden)
    // and released when the workout ends or the screen is left.
    {
        let data = c.data;
        let keep_on = Memo::new(move |_| {
            data.with(|d| {
                d.as_ref().is_some_and(|d| {
                    d.workout.is_running()
                        && d.app
                            .as_ref()
                            .map_or(WorkoutScreen::default(), |a| a.screen)
                            == WorkoutScreen::KeepOn
                })
            })
        });
        Effect::new(move |_| {
            if keep_on.get() {
                wake_lock_request();
            } else {
                wake_lock_release();
            }
        });
        let listener = window_event_listener(leptos::ev::visibilitychange, move |_| {
            if keep_on.get_untracked() {
                wake_lock_request();
            }
        });
        on_cleanup(move || {
            listener.remove();
            wake_lock_release();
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

    // The tap bar of the workout (Navigation setting "bar"): Back, Start or Stop set, Next
    // exercise, plain taps. While the end is confirmed it offers Keep going and Finish workout.
    {
        let (c, back_c, mid_c, next_c) = (c.clone(), c.clone(), c.clone(), c.clone());
        let (confirming, data) = (c.confirm_end, c.data);
        let running = Memo::new(move |_| c.snap(true).is_some_and(|s| s.running.is_some()));
        let ended = Memo::new(move |_| {
            data.get()
                .is_some_and(|d| at_end(&d.workout, &d.sets, &d.skips))
        });
        let tap = |label: &str, run: Callback<()>| Some(BarAction::new(label, run));
        use_bar_with_middle(
            Signal::derive(move || {
                let c = back_c.clone();
                if confirming.get() {
                    tap(
                        "Keep going",
                        Callback::new(move |()| c.confirm_end.set(false)),
                    )
                } else {
                    tap("Back", Callback::new(move |()| back()))
                }
            }),
            Signal::derive(move || {
                let c = mid_c.clone();
                if confirming.get() {
                    None
                } else if running.get() {
                    tap("Stop set", Callback::new(move |()| c.stop()))
                } else {
                    tap("Start set", Callback::new(move |()| c.start()))
                }
            }),
            Signal::derive(move || {
                let c = next_c.clone();
                if confirming.get() {
                    tap("Finish workout", Callback::new(move |()| c.finish()))
                } else if ended.get() {
                    tap("Finish workout", Callback::new(move |()| c.ask_finish()))
                } else {
                    tap("Next exercise", Callback::new(move |()| c.next()))
                }
            }),
        );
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
    let free_view = {
        let c = c.clone();
        move || c.free_open.get().then(|| c.free_dialog()).flatten()
    };
    let fix_view = {
        let c = c.clone();
        move || {
            c.fix.get().map(|target| {
                let (saved, close) = (c.clone(), c.clone());
                view! {
                    <FixSetDialog
                        target=target
                        on_saved=Callback::new(move |set| {
                            saved
                                .data
                                .update(|d| {
                                    if let Some(d) = d {
                                        upsert(&mut d.sets, set);
                                    }
                                });
                            saved.refresh_prefill();
                        })
                        on_close=Callback::new(move |()| close.fix.set(None))
                    />
                }
            })
        }
    };
    let stale_view = {
        let c = c.clone();
        move || c.stale.get().map(|last| c.stale_dialog(last))
    };
    let other_view = {
        let c = c.clone();
        move || c.other_open.get().then(|| c.other_dialog()).flatten()
    };
    let remove_view = {
        let c = c.clone();
        move || c.remove_ask.get().and_then(|id| c.remove_dialog(id))
    };
    let status = {
        let c = c.clone();
        move || {
            c.status_line()
                .map(|line| view! { <Text variant=TextVariant::Large>{line}</Text> })
        }
    };
    let ring = {
        let c = c.clone();
        Memo::new(move |_| c.ring())
    };
    let ring_on = Memo::new(move |_| ring.get().is_some());
    let adjustable = Memo::new(move |_| ring.get().is_some_and(|r| r.adjustable));
    let from_ring = move |f: fn(&RingSpec) -> String| {
        Signal::derive(move || ring.get().as_ref().map(f).unwrap_or_default())
    };
    let fraction = Signal::derive(move || ring.get().and_then(|r| r.fraction));
    let ring_done = Signal::derive(move || ring.get().is_some_and(|r| r.done));
    let (value, caption, label) = (
        from_ring(|r| r.value.clone()),
        from_ring(|r| r.caption.clone()),
        from_ring(|r| r.label.clone()),
    );
    let (shorter, longer) = (c.clone(), c.clone());
    let minus = Callback::new(move |()| shorter.adjust_rest(-15_000));
    let plus = Callback::new(move |()| longer.adjust_rest(15_000));
    let good = c.good;
    let message = c.message;
    let selected = c.selected;
    let nav_style = state.nav_style;
    // The carousel swipes keep the hold only in the held style (ADR 0009, amendment).
    let swipe_hold = {
        let (hold, style) = (state.hold_time, state.nav_style);
        Signal::derive(move || {
            if style.get() == NavStyle::FloatingHeld {
                hold.get()
            } else {
                0
            }
        })
    };

    view! {
        <Page scroll=true>
                            <Stack>
                    {move || load_error.get().map(|m| view! { <Banner message=m /> })}
                    {move || message.get().map(|m| view! { <Banner message=m /> })}
                    <Carousel
                        items=items
                        selected=selected
                        hold_ms=swipe_hold
                        on_swipe_down=Callback::new(move |i| join.join(i))
                        on_swipe_up=Callback::new(move |i| leave.leave(i))
                    />
                    <Show when=move || ring_on.get()>
                        <ProgressRing
                            fraction=fraction
                            value=value
                            caption=caption
                            done=ring_done
                            label=label
                        />
                    </Show>
                    <Show when=move || adjustable.get()>
                        <Row justify=Justify::Center>
                            <Button
                                label="\u{2212}15 s"
                                variant=ButtonVariant::Plain
                                on_press=minus
                            />
                            <Button
                                label="+15 s"
                                variant=ButtonVariant::Plain
                                on_press=plus
                            />
                        </Row>
                    </Show>
                    {status}
                    {content}
                    <Spacer />
                    {move || {
                        let c = finish.clone();
                        let show = nav_style.get() != NavStyle::Bar
                            || c.data.get().is_some_and(|d| at_end(&d.workout, &d.sets, &d.skips));
                        show.then(|| {
                            view! {
                                <Button
                                    label="Finish workout"
                                    variant=ButtonVariant::Plain
                                    on_press=Callback::new(move |()| c.ask_finish())
                                />
                            }
                        })
                    }}
                </Stack>
            <Toast message=good duration_ms=3000 />
            {ask_view}
            {exercise_view}
            {options_view}
            {pick_view}
            {other_view}
            {remove_view}
            {free_view}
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

    #[test]
    fn the_set_table_puts_last_time_next_to_today() {
        let last = [
            done_set(10, Some(60_000), None, 1),
            done_set(10, Some(60_000), None, 2),
            done_set(8, Some(60_000), None, 3),
        ];
        let last: Vec<&LoggedSet> = last.iter().collect();
        let today = [done_set(10, Some(62_500), None, 1)];
        let today: Vec<&LoggedSet> = today.iter().collect();
        let rows = set_rows(3, None, &today, &last);
        assert_eq!(
            table_cells(&rows, Measure::Weight, Timestamp(0)),
            vec![
                vec!["1", "60 kg \u{d7} 10", "62.5 kg \u{d7} 10 \u{2713}"],
                vec!["2", "60 kg \u{d7} 10", "next"],
                vec!["3", "60 kg \u{d7} 8", "\u{2014}"],
            ]
        );
        let more = [
            done_set(10, Some(62_500), None, 1),
            done_set(10, Some(62_500), None, 2),
            done_set(9, Some(62_500), None, 3),
            done_set(8, Some(62_500), None, 4),
        ];
        let more: Vec<&LoggedSet> = more.iter().collect();
        let rows = set_rows(3, None, &more, &last);
        let cells = table_cells(&rows, Measure::Weight, Timestamp(0));
        assert_eq!(
            cells[3],
            vec!["4 \u{b7} extra", "\u{2014}", "62.5 kg \u{d7} 8 \u{2713}"]
        );
        let timed = [done_set(1, None, None, 90_000)];
        let timed: Vec<&LoggedSet> = timed.iter().collect();
        let rows = set_rows(2, None, &[], &timed);
        let cells = table_cells(&rows, Measure::Duration, Timestamp(0));
        assert_eq!(cells[0], vec!["1", "1:30", "next"]);
    }

    #[test]
    fn the_status_line_follows_the_set() {
        let base = Status {
            running: None,
            done: 0,
            target: 3,
            rest_ms: None,
            reminder_on: true,
            style: NavStyle::FloatingHeld,
            this: "Leg press",
            next: Some("Curl"),
        };
        assert_eq!(status_text(&base), "Hold \u{2191} to start");
        let running = Status {
            running: Some(2),
            done: 1,
            ..base
        };
        assert_eq!(status_text(&running), "Set 2 running");
        let extra = Status {
            running: Some(4),
            done: 3,
            ..base
        };
        assert_eq!(status_text(&extra), "Set 4 \u{b7} extra running");
        let rest = Status {
            done: 2,
            rest_ms: Some(84_000),
            ..base
        };
        assert_eq!(status_text(&rest), "Set 2 of 3 done \u{b7} next: set 3");
        let no_reminder = Status {
            reminder_on: false,
            ..rest
        };
        assert_eq!(status_text(&no_reminder), "Rest 1:24");
        let finished = Status { done: 3, ..base };
        assert_eq!(
            status_text(&finished),
            "3 of 3 done \u{b7} Hold \u{2191} adds one more \u{b7} Hold \u{2192} for Curl"
        );
        let up_next = Status {
            rest_ms: Some(5_000),
            ..base
        };
        assert_eq!(status_text(&up_next), "Up next: Leg press");
    }

    #[test]
    fn the_words_follow_the_navigation_style() {
        let bar = Status {
            running: None,
            done: 0,
            target: 3,
            rest_ms: None,
            reminder_on: true,
            style: NavStyle::Bar,
            this: "Leg press",
            next: Some("Curl"),
        };
        assert_eq!(status_text(&bar), "Tap Start set");
        let instant = Status {
            style: NavStyle::FloatingInstant,
            ..bar
        };
        assert_eq!(status_text(&instant), "Swipe \u{2191} to start");
        let more = Status { done: 4, ..bar };
        assert_eq!(
            status_text(&more),
            "4 sets done \u{b7} Start set adds one more \u{b7} Next exercise: Curl"
        );
        let done = Status { done: 3, ..bar };
        assert_eq!(
            status_text(&done),
            "3 of 3 done \u{b7} Start set adds one more \u{b7} Next exercise: Curl"
        );
        for style in [
            NavStyle::Bar,
            NavStyle::FloatingHeld,
            NavStyle::FloatingInstant,
        ] {
            let all = format!(
                "{} {} {} {}",
                start_hint(style),
                more_hint(style),
                next_hint(style, "X"),
                finish_hint(style)
            );
            assert_eq!(all.contains("Hold"), style == NavStyle::FloatingHeld);
            assert_eq!(all.contains("Swipe"), style == NavStyle::FloatingInstant);
        }
        assert_eq!(finish_hint(NavStyle::Bar), "Tap Finish workout to finish.");
    }

    fn input() -> RingInput {
        RingInput {
            target: 3,
            has_sets: true,
            running: None,
            last_ms: None,
            rest_ms: Some(24_000),
            reminder: RestReminder::S90,
            adjust_ms: 0,
        }
    }

    #[test]
    fn the_ring_counts_the_rest_down() {
        let spec = ring_spec(&input()).unwrap();
        assert_eq!(spec.value, "1:06");
        assert_eq!(spec.caption, "left of 1:30");
        assert!((spec.fraction.unwrap() - 0.7333).abs() < 0.001);
        assert!(!spec.done && spec.adjustable);
        assert_eq!(
            spec.label,
            "Rest, 1 minute 6 seconds left of 1 minute 30 seconds"
        );
        let longer = ring_spec(&RingInput {
            adjust_ms: 15_000,
            ..input()
        })
        .unwrap();
        assert_eq!(
            (longer.value.as_str(), longer.caption.as_str()),
            ("1:21", "left of 1:45")
        );
        let over = ring_spec(&RingInput {
            rest_ms: Some(95_000),
            ..input()
        })
        .unwrap();
        assert_eq!(
            (over.value.as_str(), over.caption.as_str()),
            ("Ready", "+0:05 over")
        );
        assert!(over.done);
    }

    #[test]
    fn the_ring_is_missing_where_it_has_nothing_to_say() {
        assert!(
            ring_spec(&RingInput {
                has_sets: false,
                ..input()
            })
            .is_none()
        );
        assert!(
            ring_spec(&RingInput {
                reminder: RestReminder::Off,
                ..input()
            })
            .is_none()
        );
        assert!(
            ring_spec(&RingInput {
                rest_ms: None,
                ..input()
            })
            .is_none()
        );
        let off = ring_spec(&RingInput {
            running: Some((42_000, 3)),
            reminder: RestReminder::Off,
            rest_ms: None,
            ..input()
        })
        .unwrap();
        assert_eq!(
            (off.value.as_str(), off.caption.as_str()),
            ("0:42", "set 3")
        );
        let extra = ring_spec(&RingInput {
            running: Some((42_000, 4)),
            rest_ms: None,
            ..input()
        })
        .unwrap();
        assert_eq!(extra.caption, "set 4 \u{b7} extra");
        assert_eq!(off.fraction, None);
        assert!(!off.adjustable);
    }

    #[test]
    fn a_running_duration_set_fills_toward_last_time() {
        let run = |elapsed| {
            ring_spec(&RingInput {
                running: Some((elapsed, 1)),
                last_ms: Some(90_000),
                rest_ms: None,
                ..input()
            })
            .unwrap()
        };
        let half = run(45_000);
        assert_eq!(
            (half.fraction, half.caption.as_str()),
            (Some(0.5), "of 1:30")
        );
        let past = run(100_000);
        assert_eq!(
            (past.fraction, past.caption.as_str()),
            (Some(1.0), "longer than last time")
        );
    }

    #[test]
    fn the_carousel_caption_follows_the_reminder() {
        assert_eq!(rest_caption(24_000, RestReminder::S90, 0), "1:06 left");
        assert_eq!(rest_caption(90_000, RestReminder::S90, 0), "Ready");
        assert_eq!(rest_caption(24_000, RestReminder::Off, 0), "Rest 0:24");
    }

    #[test]
    fn the_header_and_the_bar_say_where_the_person_is() {
        assert_eq!(
            header_caption("Machine 4", 2, 5, 38),
            "Machine 4 \u{b7} Exercise 2 of 5 \u{b7} 38 min"
        );
        let step = |n: &str| Step {
            id: RecordId::new(n),
            exercise: RecordId::new("e"),
            machine: None,
            target_sets: 3,
            target_reps: 10,
            replaces: None,
        };
        let steps: Vec<Step> = ["a", "b", "c", "d", "e"].into_iter().map(step).collect();
        let (segments, label) = segment_bar(
            &steps,
            &RecordId::new("b"),
            |id| id.as_str() == "a",
            |id| id.as_str() == "c",
        );
        let states: Vec<_> = segments.iter().map(|s| s.state).collect();
        assert_eq!(
            states,
            [
                SegmentState::Done,
                SegmentState::Current,
                SegmentState::Skipped,
                SegmentState::Open,
                SegmentState::Open
            ]
        );
        assert_eq!(label, "Exercise 2 of 5, 1 done");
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
