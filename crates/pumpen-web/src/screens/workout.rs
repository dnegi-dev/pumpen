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

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::kinds::Measure;
use pumpen_core::logging::{
    AppSettings, Load, NextOutcome, Set as LoggedSet, current_step, next_active, next_exercise,
    running_set, start_set, stop_set, update_values,
};
use pumpen_core::machine::Machine;
use pumpen_core::person::{Person, initials};
use pumpen_core::plan::PlanStep;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::{Record, RecordId};
use pumpen_core::settings::{
    KeepChoice, MachineSetting, SettingField, SettingKind, SettingScope, SettingValue, apply_keep,
    offered_choices, resolve, snapshot,
};
use pumpen_core::units::{Grams, Level};
use pumpen_core::weights::{WeightList, format_kg, format_kg_exact, parse_kg};
use pumpen_core::workout::{Skip, Step, Workout};
use pumpen_ui::carousel::{Carousel, CarouselItem};
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::gesture::Direction;
use pumpen_ui::input::{Toggle, ValueField};
use pumpen_ui::layout::{Page, Stack, Tint};
use pumpen_ui::magic_button::MoveSpec;
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};

use crate::nav::{IdentifyIntent, Nav, Screen, back, navigate, replace, use_moves};
use crate::screens::identify::take_picked_machine;
use crate::state::AppState;

/// The tint while nobody is selected.
const NEUTRAL_TINT: &str = "#f2f2f2";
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
    skips: Vec<Skip>,
    settings: Vec<MachineSetting>,
    app: Option<AppSettings>,
}

async fn load(state: &AppState, id: &RecordId) -> Result<Data, String> {
    let workout = state
        .repository::<Workout>()
        .get(id)
        .await
        .map_err(|e| e.to_string())?
        .filter(|w| !w.meta.is_deleted())
        .ok_or_else(|| "This workout does not exist any more.".to_string())?;
    let people = state.people().list().await.unwrap_or_default();
    let machines = state
        .repository::<Machine>()
        .list()
        .await
        .unwrap_or_default();
    let exercises = state.exercises().list().await.unwrap_or_default();
    let of_workout = |w: &RecordId| w == id;
    let sets = state
        .repository::<LoggedSet>()
        .list()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|s| of_workout(&s.workout))
        .collect();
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
    Ok(Data {
        workout,
        people,
        machines,
        exercises,
        sets,
        skips,
        settings,
        app,
    })
}

/// Replaces the record with the same id, or appends it.
fn upsert<T: Record>(list: &mut Vec<T>, record: T) {
    match list.iter_mut().find(|r| r.meta().id == record.meta().id) {
        Some(slot) => *slot = record,
        None => list.push(record),
    }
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
fn logged_on(
    sets: &[LoggedSet],
    workout: &RecordId,
    person: &RecordId,
    step: &RecordId,
) -> Vec<LoggedSet> {
    sets.iter()
        .filter(|s| {
            !s.meta.is_deleted()
                && &s.workout == workout
                && &s.person == person
                && &s.step == step
                && !s.is_running()
        })
        .cloned()
        .collect()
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

/// Elapsed milliseconds as minutes and seconds, for example `3 min 5 s`.
fn format_elapsed(ms: i64) -> String {
    let total = ms.max(0) / 1000;
    let (minutes, seconds) = (total / 60, total % 60);
    if minutes == 0 {
        format!("{seconds} s")
    } else {
        format!("{minutes} min {seconds} s")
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
        let reps_of = |s: &LoggedSet| s.reps.unwrap_or(step.target_reps).max(1);
        let load_of = |s: &LoggedSet| match measure {
            Measure::Weight => s.weight.map(Load::Weight),
            Measure::Level => s.level.map(Load::Level),
            Measure::Duration => None,
        };
        if let Some(running) = &snap.running {
            return (reps_of(running), load_of(running));
        }
        let last = snap
            .data
            .sets
            .iter()
            .filter(|s| {
                !s.meta.is_deleted()
                    && s.person == snap.person.meta.id
                    && s.exercise == step.exercise
                    && !s.is_running()
            })
            .max_by_key(|s| s.stopped_at);
        if let Some(last) = last {
            return (reps_of(last), load_of(last));
        }
        let load = match measure {
            Measure::Weight => snap
                .machine
                .as_ref()
                .and_then(|m| m.weights.values().first().copied())
                .map(Load::Weight),
            Measure::Level => Some(Load::Level(Level::new(1))),
            Measure::Duration => None,
        };
        (step.target_reps.max(1), load)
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

    fn edit_reps(&self, text: &str) {
        match parse_reps(text) {
            Some(n) => self.set_reps(n),
            None => self.say("Enter the reps as a whole number from 1."),
        }
    }

    fn edit_weight(&self, text: &str) {
        match parse_kg(text) {
            Ok(grams) => self.set_load(Load::Weight(grams)),
            Err(e) => self.say(format!("Weight: {e}.")),
        }
    }

    fn edit_level(&self, text: &str) {
        match text.trim().parse::<u32>() {
            Ok(n) if n >= 1 => self.set_load(Load::Level(Level::new(n))),
            _ => self.say("Enter the level as a whole number from 1."),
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
        let (Some(step), Some(machine)) = (&snap.step, &snap.machine) else {
            self.say("This exercise needs a machine first. Use Add a machine.");
            return;
        };
        let person = snap.person.meta.id.clone();
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let resolved: Vec<_> = machine
            .setting_fields
            .iter()
            .filter(|f| !f.is_deleted())
            .map(|f| pumpen_core::settings::ResolvedValue {
                field: f.id.clone(),
                value: self.effective(&person, machine, &step.exercise, &f.id),
            })
            .collect();
        let started = start_set(
            &data.workout,
            &person,
            &step.id,
            &step.exercise,
            Some(machine.meta.id.clone()),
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
        let question = snap
            .machine
            .as_ref()
            .zip(snap.step.as_ref())
            .and_then(|(machine, step)| self.question(&person, machine, step));
        let elapsed = (measure == Measure::Duration)
            .then(|| {
                set.stopped_at
                    .map(|end| format_elapsed(end.0 - set.started_at.0))
            })
            .flatten();
        self.busy.set(true);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_set(set).await {
                if let Some(text) = elapsed {
                    this.say(format!("Time: {text}"));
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
            if let Some(slot) = workout.steps.iter_mut().find(|s| s.id == step.id) {
                slot.machine = Some(machine_id);
                workout.meta.touch(self.state.clock.now());
                self.save_workout(workout);
            }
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

    /// Asks to finish the workout, unless a set is still running.
    fn ask_finish(&self) {
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        if data
            .sets
            .iter()
            .any(|s| !s.meta.is_deleted() && s.is_running())
        {
            self.say("Stop the running sets before you finish.");
            return;
        }
        self.confirm_end.set(true);
    }

    fn finish(&self) {
        self.confirm_end.set(false);
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let mut workout = data.workout;
        if let Err(e) = workout.end(&self.state.clock) {
            self.say(e.to_string());
            return;
        }
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_workout(workout).await {
                this.state.active_workout.set(None);
                replace(Screen::Home);
            }
        });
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

    fn tint(&self) -> String {
        let index = self.selected.get();
        self.data
            .with(|d| {
                d.as_ref()
                    .and_then(|d| d.people.get(index))
                    .map(|p| p.color.clone())
            })
            .unwrap_or_else(|| NEUTRAL_TINT.to_string())
    }

    fn carousel_items(&self) -> Vec<CarouselItem> {
        self.data.with(|d| {
            let Some(d) = d else {
                return Vec::new();
            };
            let active = d.workout.active_participants();
            d.people
                .iter()
                .map(|p| CarouselItem {
                    key: p.meta.id.as_str().to_string(),
                    image: p.photo.clone(),
                    initials: initials(&p.name),
                    color: p.color.clone(),
                    dimmed: !active.contains(&&p.meta.id),
                })
                .collect()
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
        let name = snap
            .exercise
            .as_ref()
            .map_or_else(|| "Exercise".to_string(), |e| e.name.clone());
        let this = self.clone();
        let progress = move || this.progress_text();
        let Some(machine) = snap.machine.clone() else {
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
        };
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let fields: Vec<AnyView> = machine
            .setting_fields
            .iter()
            .filter(|f| !f.is_deleted())
            .map(|f| self.setting_field(&snap.person.meta.id, &machine, &step, f))
            .collect();
        let machine_name = machine.name.clone();
        let reps_field = (measure != Measure::Duration).then(|| self.reps_field());
        let load_field = self.load_field(measure, &machine);
        view! {
            <Stack>
                <Heading level=1>{name}</Heading>
                <Text variant=TextVariant::Caption>{progress}</Text>
                <Text variant=TextVariant::Caption>{machine_name}</Text>
                                    {reps_field}
                    {load_field}
                                {fields}
            </Stack>
        }
        .into_any()
    }

    fn reps_field(&self) -> AnyView {
        let reps = self.reps;
        let (change, edit) = (self.clone(), self.clone());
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
                    on_change=Callback::new(move |i: usize| change.set_reps(i as u32 + 1))
                    on_edit=Callback::new(move |text: String| edit.edit_reps(&text))
                    custom_label=Signal::derive(move || reps.get().to_string())
                    inputmode="numeric"
                />
            </Stack>
        }
        .into_any()
    }

    /// The weight, stepping through the machine's own list, or the level.
    fn load_field(&self, measure: Measure, machine: &Machine) -> AnyView {
        let load = self.load;
        let (change, edit) = (self.clone(), self.clone());
        match measure {
            Measure::Weight => {
                let list = machine.weights.clone();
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
                                    change.set_load(Load::Weight(*g));
                                }
                            })
                            on_edit=Callback::new(move |text: String| edit.edit_weight(&text))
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
                                change.set_load(Load::Level(Level::new(i as u32 + 1)));
                            })
                            on_edit=Callback::new(move |text: String| edit.edit_level(&text))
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

    /// Shown in place of the exercise while the end of the workout is confirmed. The held
    /// right move finishes; a tap on Cancel or the left move keeps going.
    fn finish_summary(&self) -> AnyView {
        let this = self.clone();
        let sets = self.data.with_untracked(|d| {
            d.as_ref().map_or(0, |d| {
                d.sets
                    .iter()
                    .filter(|s| !s.meta.is_deleted() && !s.is_running())
                    .count()
            })
        });
        let text = format!("{sets} sets are logged. Hold the magic button to the right to finish.");
        view! {
            <Stack>
                <Heading level=1>"Finish the workout?"</Heading>
                <Text>{text}</Text>
                <Button
                    label="Cancel"
                    variant=ButtonVariant::Plain
                    on_press=Callback::new(move |()| this.confirm_end.set(false))
                />
            </Stack>
        }
        .into_any()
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
                (
                    s.person.meta.id,
                    s.step.map(|st| st.id),
                    s.machine.map(|m| m.meta.id),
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

    let tint = {
        let c = c.clone();
        Signal::derive(move || c.tint())
    };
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
    let message = c.message;
    let selected = c.selected;

    view! {
        <Page scroll=true>
            <Tint color=tint>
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
                    {content}
                    <Button
                        label="Finish workout"
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(move |()| finish.ask_finish())
                    />
                </Stack>
            </Tint>
            {ask_view}
            {exercise_view}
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
    fn elapsed_time_is_minutes_and_seconds() {
        assert_eq!(format_elapsed(0), "0 s");
        assert_eq!(format_elapsed(42_999), "42 s");
        assert_eq!(format_elapsed(185_000), "3 min 5 s");
        assert_eq!(format_elapsed(-5), "0 s");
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
}
