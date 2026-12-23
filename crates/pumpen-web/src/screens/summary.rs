//! Screen `summary` (task #201): what each person did in a finished workout.
//!
//! The screen opens right after a workout is finished. `WorkoutSummary` is the view itself, so
//! the history detail can show the same thing for an older workout. Numbers come from
//! `pumpen_core::stats`; this file only chooses the words.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::Gym;
use pumpen_core::kinds::Measure;
use pumpen_core::logging::{Load, Set as LoggedSet, edit_stopped, last_time, remove_set};
use pumpen_core::machine::Machine;
use pumpen_core::muscle::{MuscleGroup, muscle_name};
use pumpen_core::person::Person;
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::{RecordId, Timestamp};
use pumpen_core::stats::{
    Best, BestKind, Change, Comparison, PersonSummary, Total, best_value, bests, compare,
    previous_best, previous_workout, summarize,
};
use pumpen_core::trends::{
    Day, Period, PeriodKind, muscle_split, position_in_period, totals, workout_facts,
};
use pumpen_core::units::{Grams, Level};
use pumpen_core::weights::{WeightList, default_weights, format_kg, format_kg_exact, parse_kg};
use pumpen_core::workout::{Skip, Workout};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::chart::{BarItem, BarList, Stat};
use pumpen_ui::display::{CalendarCell, CalendarGrid, Table, TableColumn};
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::input::Stepper;
use pumpen_ui::input::{Choice, ValueField};
use pumpen_ui::layout::{Gap, Page, Row, Stack};
use pumpen_ui::menu::{Disclosure, MenuGroup, MenuRow, RowTone};
use pumpen_ui::text::{ButtonVariant, Heading, PageTitle, Text, TextVariant};

use crate::nav::{Nav, Screen, back, navigate, replace, show_toast, use_bar};
use crate::state::AppState;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
/// A space that does not break the line, between the groups of digits and before a unit.
const NBSP: char = '\u{a0}';

/// `8 Dec`.
fn short_date(weekday: u32, day: u32, month: u32, with_weekday: bool) -> String {
    let date = format!("{day} {}", MONTHS[month as usize % 12]);
    if with_weekday {
        format!("{} {date}", WEEKDAYS[weekday as usize % 7])
    } else {
        date
    }
}

/// A date in the phone's time zone, as `8 Dec` or with the weekday as `Tue 8 Dec`.
pub(crate) fn date_text(at: Timestamp, with_weekday: bool) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    short_date(
        date.get_day(),
        date.get_date(),
        date.get_month(),
        with_weekday,
    )
}

/// The weekday of a moment in the phone's time zone, as `Tue`.
pub(crate) fn weekday_text(at: Timestamp) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    WEEKDAYS[date.get_day() as usize % 7].to_string()
}

/// A number with a no-break space between the thousands: `4 250`.
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(NBSP);
        }
        out.push(c);
    }
    out
}

/// A volume in whole kg: `1 920 kg`.
fn volume_text(grams: u64) -> String {
    format!("{}{NBSP}kg", thousands((grams + 500) / 1000))
}

/// Milliseconds as `m:ss`.
fn clock_text(ms: i64) -> String {
    let total = ms.max(0) / 1000;
    format!("{}:{:02}", total / 60, total % 60)
}

/// How long a workout or a person's part took: `52 min`.
pub(crate) fn minutes_text(ms: i64) -> String {
    format!("{} min", ms.max(0) / 60_000)
}

/// A longer time: `1 h 40 min` above 59 minutes, else `40 min`.
fn hours_text(ms: i64) -> String {
    let minutes = ms.max(0) / 60_000;
    if minutes > 59 {
        format!("{} h {} min", minutes / 60, minutes % 60)
    } else {
        format!("{minutes} min")
    }
}

/// The local calendar day of a moment in the phone's time zone.
fn local_day(at: Timestamp) -> Day {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    Day::from_ymd(
        date.get_full_year() as i32,
        date.get_month() + 1,
        date.get_date(),
    )
}

/// Most rows of the muscle list; the rest is summed as "Other".
const MUSCLE_ROWS: usize = 5;

/// The rows of "Trained today": at most five, the rest summed as "Other". Empty with fewer than
/// two groups. `rows` are (name, sets), most sets first.
fn muscle_items(rows: Vec<(String, u32)>) -> Vec<BarItem> {
    if rows.len() < 2 {
        return Vec::new();
    }
    let item = |name: String, sets: u32| BarItem {
        label: name,
        value: f64::from(sets),
        value_label: count_text(sets as usize, "set", "sets"),
    };
    let rest: u32 = rows.iter().skip(MUSCLE_ROWS).map(|r| r.1).sum();
    let mut items: Vec<BarItem> = if rest > 0 {
        rows.iter().take(MUSCLE_ROWS - 1)
    } else {
        rows.iter().take(MUSCLE_ROWS)
    }
    .map(|(name, sets)| item(name.clone(), *sets))
    .collect();
    if rest > 0 {
        let other: u32 = rows.iter().skip(MUSCLE_ROWS - 1).map(|r| r.1).sum();
        items.push(item("Other".to_string(), other));
    }
    items
}

/// The line under the week strip: `Workout 2 this week · 1 h 40 min` or, for an older week,
/// `Workout 2 of 4 that week · 3 h 5 min`.
fn week_text(position: u32, count: u32, current: bool, duration_ms: i64) -> String {
    let time = hours_text(duration_ms);
    if current {
        format!("Workout {position} this week \u{b7} {time}")
    } else {
        format!("Workout {position} of {count} that week \u{b7} {time}")
    }
}

/// `1 set`, `18 sets`.
fn count_text(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// One set as the owner reads it: `82.5 kg × 3`, `Level 8 × 12` or `1:30`.
fn set_text(set: &LoggedSet, measure: Measure) -> String {
    let reps = set.reps.map(|r| r.to_string());
    let load = match measure {
        Measure::Weight => set
            .weight
            .map(|w| format!("{}{NBSP}kg", format_kg_exact(w))),
        Measure::Level => set.level.map(|l| format!("Level {}", l.get())),
        Measure::Duration => {
            let ms = set.stopped_at.map_or(0, |end| end.0 - set.started_at.0);
            return clock_text(ms);
        }
    };
    match (load, reps) {
        (Some(load), Some(reps)) => format!("{load} \u{d7} {reps}"),
        (Some(load), None) => load,
        (None, Some(reps)) => format!("{reps} reps"),
        (None, None) => String::new(),
    }
}

/// What the total of an exercise says next to its best set.
fn total_text(total: Total) -> String {
    match total {
        Total::Volume(grams) => volume_text(grams),
        Total::Level { time_ms, .. } => clock_text(time_ms),
        Total::Time { total_ms, .. } => format!("{} total", clock_text(total_ms)),
    }
}

/// The change of a volume against last time: `↑ 6 % vs 8 Dec`.
fn percent_text(percent: i64, since: &str) -> String {
    match percent {
        0 => format!("\u{2192} same as {since}"),
        p if p > 0 => format!("\u{2191} {p} % vs {since}"),
        p => format!("\u{2193} {} % vs {since}", -p),
    }
}

/// The change of the best set of an exercise against last time: `↓ 5 kg vs 8 Dec`.
fn change_text(change: Change, measure: Measure, since: &str) -> String {
    let size = |n: i64| match measure {
        Measure::Weight => format!(
            "{}{NBSP}kg",
            format_kg_exact(pumpen_core::units::Grams::new(n.max(0) as u32))
        ),
        Measure::Level => format!("{n}{NBSP}{}", if n == 1 { "level" } else { "levels" }),
        Measure::Duration => clock_text(n),
    };
    match change {
        Change::Up(n) => format!("\u{2191} {} vs {since}", size(n)),
        Change::Down(n) => format!("\u{2193} {} vs {since}", size(n)),
        Change::Same => format!("\u{2192} same as {since}"),
    }
}

/// How much a best improved: `↑ 2.5 kg`, `↑ 1 level`, `↑ 0:20`.
fn step_text(kind: BestKind, step: i64) -> String {
    let size = match kind {
        BestKind::HeaviestWeight | BestKind::BestE1rm => format!(
            "{}{NBSP}kg",
            format_kg_exact(Grams::new(step.clamp(0, i64::from(u32::MAX)) as u32))
        ),
        BestKind::HighestLevel => {
            format!("{step}{NBSP}{}", if step == 1 { "level" } else { "levels" })
        }
        BestKind::LongestSet => clock_text(step),
    };
    format!("\u{2191} {size}")
}

/// The value of a new best row: the set and how much it beat the earlier best by.
fn best_row_text(best: &Best, set: &LoggedSet, measure: Measure, previous: Option<i64>) -> String {
    let shown = match best.kind {
        BestKind::BestE1rm => format!(
            "1RM {}",
            volume_text(best_value(best.kind, set).unwrap_or(0).max(0) as u64)
        ),
        _ => set_text(set, measure),
    };
    match best_value(best.kind, set).zip(previous) {
        Some((now, before)) => format!("{shown} \u{b7} {}", step_text(best.kind, now - before)),
        None => shown,
    }
}

/// Most new-best rows before "and N more".
const BEST_ROWS: usize = 5;

/// The headline of a person's summary: new bests, a first time, or nothing.
fn headline_text(bests: usize, first_times: usize) -> Option<String> {
    if bests > 0 {
        Some(format!(
            "\u{2605} {bests} new {}",
            if bests == 1 { "best" } else { "bests" }
        ))
    } else if first_times > 0 {
        Some(format!(
            "First time with {}",
            count_text(first_times, "exercise", "exercises")
        ))
    } else {
        None
    }
}

/// "6 of 6 exercises · 18 sets · 48 min", with ", 1 skipped" when something was skipped.
fn facts_text(summary: &PersonSummary) -> String {
    let mut text = format!(
        "{} of {} {} \u{b7} {} \u{b7} {}",
        summary.exercises_done,
        summary.exercises_seen,
        if summary.exercises_seen == 1 {
            "exercise"
        } else {
            "exercises"
        },
        count_text(summary.sets, "set", "sets"),
        minutes_text(summary.duration_ms),
    );
    if summary.skipped > 0 {
        text.push_str(&format!(", {} skipped", summary.skipped));
    }
    text
}

/// The reps the value field steps through; more can be typed.
const REPS_MAX: u32 = 50;
/// The levels the value field steps through; more can be typed.
const LEVEL_MAX: u32 = 30;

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

/// The weights the load steps through: the machine's own list, or the one of the exercise
/// kind for a free weight.
pub(crate) fn weight_list(machine: Option<&Machine>, exercise: Option<&Exercise>) -> WeightList {
    match machine {
        Some(m) => m.weights.clone(),
        None => default_weights(None, None, exercise.map(|e| e.kind)),
    }
}

/// The reps and load fields of the workout screen or of the dialog that fixes a set: the
/// signals they show and what a change or a wrong text does.
#[derive(Clone, Copy)]
pub(crate) struct Values {
    pub(crate) reps: RwSignal<u32>,
    pub(crate) load: RwSignal<Option<Load>>,
    pub(crate) on_reps: Callback<u32>,
    pub(crate) on_load: Callback<Load>,
    pub(crate) on_error: Callback<String>,
}

/// The reps as the large stepper of the workout dock.
pub(crate) fn reps_stepper(v: Values) -> AnyView {
    let reps = v.reps;
    let labels: Vec<String> = (1..=REPS_MAX).map(|n| n.to_string()).collect();
    view! {
        <Stepper
            labels=Signal::stored(labels)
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
            unit="reps"
            inputmode="numeric"
            decrease_label="Fewer reps"
            increase_label="More reps"
        />
    }
    .into_any()
}

/// The weight or the level as the large stepper of the workout dock; nothing for a duration.
pub(crate) fn load_stepper(measure: Measure, weights: &WeightList, v: Values) -> AnyView {
    let load = v.load;
    match measure {
        Measure::Weight => {
            let list = weights.clone();
            let labels: Vec<String> = list.values().iter().map(|g| format_kg_exact(*g)).collect();
            let selected_list = list.clone();
            view! {
                <Stepper
                    labels=Signal::stored(labels)
                    selected=Signal::derive(move || match load.get() {
                        Some(Load::Weight(g)) => weight_index(&selected_list, g),
                        _ => None,
                    })
                    on_change=Callback::new(move |i: usize| {
                        if let Some(g) = list.values().get(i) {
                            v.on_load.run(Load::Weight(*g));
                        }
                    })
                    on_edit=Callback::new(move |text: String| match parse_kg(&text) {
                        Ok(grams) => v.on_load.run(Load::Weight(grams)),
                        Err(e) => v.on_error.run(format!("Weight: {e}.")),
                    })
                    custom_label=Signal::derive(move || match load.get() {
                        Some(Load::Weight(g)) => format_kg_exact(g),
                        _ => "\u{2013}".to_string(),
                    })
                    unit="kg"
                    inputmode="decimal"
                    decrease_label="Less weight"
                    increase_label="More weight"
                />
            }
            .into_any()
        }
        Measure::Level => {
            let labels: Vec<String> = (1..=LEVEL_MAX).map(|n| n.to_string()).collect();
            view! {
                <Stepper
                    labels=Signal::stored(labels)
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
                        _ => v.on_error.run("Enter the level as a whole number from 1.".into()),
                    })
                    custom_label=Signal::derive(move || match load.get() {
                        Some(Load::Level(l)) => l.get().to_string(),
                        _ => "\u{2013}".to_string(),
                    })
                    unit="Level"
                    inputmode="numeric"
                    decrease_label="Lower level"
                    increase_label="Higher level"
                />
            }
            .into_any()
        }
        Measure::Duration => ().into_any(),
    }
}

/// The reps field: stepping through the numbers, or typing one.
pub(crate) fn reps_field(v: Values) -> AnyView {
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
pub(crate) fn load_field(measure: Measure, weights: &WeightList, v: Values) -> AnyView {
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

/// A logged set the owner taps to fix or remove.
#[derive(Clone)]
pub(crate) struct FixTarget {
    set: LoggedSet,
    /// Its number among the logged sets of the step, for the title and the toast.
    number: usize,
    name: String,
    exercise: RecordId,
    measure: Measure,
    weights: WeightList,
}

/// What the dialog needs to fix `set`, the `number`-th of its exercise.
pub(crate) fn fix_target(
    set: &LoggedSet,
    number: usize,
    exercises: &[Exercise],
    machines: &[Machine],
) -> FixTarget {
    let exercise = exercises.iter().find(|e| e.meta.id == set.exercise);
    let machine = set
        .machine
        .as_ref()
        .and_then(|id| machines.iter().find(|m| &m.meta.id == id));
    FixTarget {
        set: set.clone(),
        number,
        name: exercise.map_or_else(|| "Exercise".to_string(), |e| e.name.clone()),
        exercise: set.exercise.clone(),
        measure: exercise.map_or(Measure::Weight, |e| e.measure),
        weights: weight_list(machine, exercise),
    }
}

/// The dialog that fixes or removes a logged set: Save, Remove set and Cancel (a duration has no
/// values to fix, so only Remove and Cancel). It saves the set itself and tells `on_saved` the
/// changed or removed (soft-deleted) set; `on_close` is called when the dialog is done.
/// With `on_open_exercise` the dialog also offers "Open exercise".
#[component]
pub(crate) fn FixSetDialog(
    target: FixTarget,
    on_saved: Callback<LoggedSet>,
    on_close: Callback<()>,
    #[prop(optional)] on_open_exercise: Option<Callback<RecordId>>,
) -> impl IntoView {
    let state = expect_context::<AppState>();
    let reps = RwSignal::new(target.set.reps.unwrap_or(1).max(1));
    let load = RwSignal::new(match target.measure {
        Measure::Weight => target.set.weight.map(Load::Weight),
        Measure::Level => target.set.level.map(Load::Level),
        Measure::Duration => None,
    });
    let error: RwSignal<Option<String>> = RwSignal::new(None);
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
    let editable = target.measure != Measure::Duration;
    let fields = editable.then(|| {
        view! {
            {reps_field(values)}
            {load_field(target.measure, &target.weights, values)}
        }
    });
    let number = target.number;
    // Writes the set, then reports it. The dialog stays open when the write fails.
    let write = {
        let state = state.clone();
        move |set: LoggedSet, toast: &'static str| {
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match state.repository::<LoggedSet>().put(&set).await {
                    Ok(()) => {
                        show_toast(format!("Set {number} {toast}"));
                        // Closing first: the caller may rebuild this dialog's owner on `on_saved`.
                        on_close.run(());
                        on_saved.run(set);
                    }
                    Err(e) => error.set(Some(format!("The set could not be saved: {e}"))),
                }
            });
        }
    };
    let mut actions = Vec::new();
    if editable {
        let (set, measure, clock, write) = (
            target.set.clone(),
            target.measure,
            state.clock,
            write.clone(),
        );
        actions.push(DialogAction::new(
            "Save",
            ButtonVariant::Primary,
            Callback::new(move |()| {
                let mut changed = set.clone();
                match edit_stopped(
                    &mut changed,
                    measure,
                    Some(reps.get_untracked()),
                    load.get_untracked(),
                    &clock,
                ) {
                    Ok(()) => write(changed, "changed"),
                    Err(e) => error.set(Some(e.to_string())),
                }
            }),
        ));
    }
    {
        let (set, clock) = (target.set.clone(), state.clock);
        actions.push(DialogAction::new(
            "Remove set",
            ButtonVariant::Danger,
            Callback::new(move |()| {
                let mut removed = set.clone();
                remove_set(&mut removed, &clock);
                write(removed, "removed");
            }),
        ));
    }
    if let Some(open) = on_open_exercise {
        let exercise = target.exercise.clone();
        actions.push(DialogAction::new(
            "Open exercise",
            ButtonVariant::Plain,
            Callback::new(move |()| open.run(exercise.clone())),
        ));
    }
    actions.push(DialogAction::new(
        "Cancel",
        ButtonVariant::Plain,
        Callback::new(move |()| on_close.run(())),
    ));
    let title = format!("Set {} \u{b7} {}", target.number, target.name);
    view! {
        <Dialog title=title actions=actions>
            <Stack>
                {move || error.get().map(|m| view! { <Banner message=m /> })}
                {fields}
            </Stack>
        </Dialog>
    }
}

/// One exercise of a person: the rows under its name.
#[derive(Clone)]
struct ExerciseView {
    name: String,
    exercise: RecordId,
    /// The best set (with "★ Best" before it when it is a new best) and the total.
    best: String,
    total: String,
    /// The change against last time, when there is a comparison.
    change: Option<String>,
    /// Today's sets next to the compared ones.
    table: SetTable,
}

/// The sets of an exercise today and in the compared workout.
#[derive(Clone)]
struct SetTable {
    columns: Vec<TableColumn>,
    rows: Vec<Vec<String>>,
    caption: Option<String>,
}

/// The week strip and its line.
#[derive(Clone)]
struct WeekView {
    caption: &'static str,
    cells: Vec<CalendarCell>,
    text: Option<String>,
}

/// One new best of a person: the exercise and what the best was.
#[derive(Clone)]
struct BestRow {
    exercise: RecordId,
    name: String,
    value: String,
}

/// Everything one person sees.
#[derive(Clone)]
struct PersonView {
    person: RecordId,
    name: String,
    headline: Option<String>,
    volume: Option<String>,
    facts: String,
    best_rows: Vec<BestRow>,
    muscles: Vec<BarItem>,
    cardio: Option<String>,
    week: WeekView,
    exercises: Vec<ExerciseView>,
}

/// What the screen reads once.
#[derive(Clone)]
struct Loaded {
    workout: Workout,
    people: Vec<Person>,
    exercises: Vec<Exercise>,
    machines: Vec<Machine>,
    plan: Option<Plan>,
    gym_name: String,
    sets: Vec<LoggedSet>,
    skips: Vec<Skip>,
    workouts: Vec<Workout>,
    own_muscles: Vec<MuscleGroup>,
    now: Timestamp,
}

async fn load(state: &AppState, id: &RecordId) -> Result<Loaded, String> {
    let workout = state
        .repository::<Workout>()
        .get(id)
        .await
        .map_err(|e| e.to_string())?
        .filter(|w| !w.meta.is_deleted())
        .ok_or_else(|| "This workout does not exist any more.".to_string())?;
    let plan = match &workout.plan {
        Some(plan) => state
            .repository::<Plan>()
            .get(plan)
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
    Ok(Loaded {
        people: state.people().list_all().await.unwrap_or_default(),
        exercises: state.exercises().list().await.unwrap_or_default(),
        machines: state
            .repository::<Machine>()
            .list()
            .await
            .unwrap_or_default(),
        sets: state
            .repository::<LoggedSet>()
            .list()
            .await
            .unwrap_or_default(),
        skips: state.repository::<Skip>().list().await.unwrap_or_default(),
        workouts: state
            .repository::<Workout>()
            .list()
            .await
            .unwrap_or_default(),
        own_muscles: super::muscle_groups::load(state).await,
        now: state.clock.now(),
        workout,
        plan,
        gym_name,
    })
}

/// The sets of `line` today next to the compared ones: those of `previous`, else last time.
fn set_table(
    data: &Loaded,
    person: &RecordId,
    line: &pumpen_core::stats::ExerciseLine,
    today: &[&LoggedSet],
    best: Option<&RecordId>,
    previous: Option<&Workout>,
    earlier: &[LoggedSet],
) -> SetTable {
    let wid = &data.workout.meta.id;
    let from_previous: Vec<&LoggedSet> = previous.map_or_else(Vec::new, |w| {
        let mut sets: Vec<&LoggedSet> = data
            .sets
            .iter()
            .filter(|s| {
                s.workout == w.meta.id
                    && !s.meta.is_deleted()
                    && s.stopped_at.is_some()
                    && &s.person == person
                    && s.exercise == line.exercise
            })
            .collect();
        sets.sort_by_key(|s| s.stopped_at);
        sets
    });
    let (compared, date) = if from_previous.is_empty() {
        let sets = last_time(person, &line.exercise, wid, earlier);
        let at = sets.first().map(|s| {
            data.workouts
                .iter()
                .find(|w| w.meta.id == s.workout)
                .map_or(s.started_at, |w| w.started_at)
        });
        (sets, at)
    } else {
        (from_previous, previous.map(|w| w.started_at))
    };
    let column = |title: String| TableColumn {
        title,
        numeric: false,
    };
    let (Some(date), false) = (date, compared.is_empty()) else {
        return SetTable {
            columns: vec![column("Set".into()), column("Today".into())],
            rows: today
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    vec![
                        set_number(i, Some(&s.meta.id) == best),
                        set_text(s, line.measure),
                    ]
                })
                .collect(),
            caption: Some("First time".into()),
        };
    };
    let rows = (0..today.len().max(compared.len()))
        .map(|i| {
            let side = |sets: &[&LoggedSet]| {
                sets.get(i)
                    .map_or_else(|| "\u{2013}".to_string(), |s| set_text(s, line.measure))
            };
            let starred = today.get(i).is_some_and(|s| Some(&s.meta.id) == best);
            vec![set_number(i, starred), side(today), side(&compared)]
        })
        .collect();
    SetTable {
        columns: vec![
            column("Set".into()),
            column("Today".into()),
            column(date_text(date, false)),
        ],
        rows,
        caption: None,
    }
}

/// The set number, with a star before it for the best set.
fn set_number(index: usize, best: bool) -> String {
    if best {
        format!("\u{2605} {}", index + 1)
    } else {
        (index + 1).to_string()
    }
}

/// The week of the workout with a mark on each day the person trained.
fn week_view(data: &Loaded, person: &RecordId) -> WeekView {
    let day = local_day(data.workout.started_at);
    let week = Period::of(PeriodKind::Week, day);
    let facts = workout_facts(
        person,
        &data.workouts,
        &data.sets,
        &data.exercises,
        &local_day,
    );
    let current = week.contains(local_day(data.now));
    let cells = (0..7)
        .map(|i| {
            let d = Day(week.first.0 + i);
            let (_, month, date) = d.ymd();
            let trained = facts.iter().any(|f| f.day == d);
            let this = d == day;
            let name = WEEKDAYS[(d.weekday() as usize + 1) % 7];
            let mut label = format!("{name} {date} {}", MONTHS[(month as usize + 11) % 12]);
            if this {
                label.push_str(", this workout");
            } else if trained {
                label.push_str(", workout");
            }
            CalendarCell {
                text: date.to_string(),
                marked: trained,
                ring: this,
                muted: !trained && !this,
                label,
                on_press: None,
            }
        })
        .collect();
    let text = position_in_period(&facts, &data.workout.meta.id, week).map(|(position, count)| {
        week_text(position, count, current, totals(&facts, week).duration_ms)
    });
    WeekView {
        caption: if current { "This week" } else { "That week" },
        cells,
        text,
    }
}

/// The summaries of all participants, in join order, as the owner reads them.
fn person_views(data: &Loaded) -> Vec<(RecordId, PersonView)> {
    let wid = &data.workout.meta.id;
    let this_sets: Vec<LoggedSet> = data
        .sets
        .iter()
        .filter(|s| &s.workout == wid)
        .cloned()
        .collect();
    let summaries = summarize(&data.workout, &data.sets, &data.skips, &data.exercises);
    summaries
        .into_iter()
        .map(|summary| {
            let id = summary.person.clone();
            let earlier: Vec<LoggedSet> = data
                .sets
                .iter()
                .filter(|s| &s.workout != wid && s.started_at < data.workout.started_at)
                .cloned()
                .collect();
            let name_of = |exercise: &RecordId| {
                data.exercises
                    .iter()
                    .find(|e| &e.meta.id == exercise)
                    .map_or_else(|| "Exercise".to_string(), |e| e.name.clone())
            };
            let previous = previous_workout(&data.workout, &id, &data.workouts, &data.sets);
            let since = previous.map(|w| date_text(w.started_at, false));
            let comparison: Option<Comparison> = previous.and_then(|w| {
                let before = summarize(w, &data.sets, &data.skips, &data.exercises)
                    .into_iter()
                    .find(|s| s.person == id)?;
                Some(compare(&summary, &before, &data.sets))
            });
            let split = muscle_split(
                &this_sets
                    .iter()
                    .filter(|s| s.person == id)
                    .cloned()
                    .collect::<Vec<_>>(),
                &data.exercises,
            );
            let mut muscle_rows: Vec<(String, u32)> = split
                .groups
                .iter()
                .map(|(key, n)| {
                    (
                        muscle_name(key, &data.own_muscles)
                            .unwrap_or(key)
                            .to_string(),
                        *n,
                    )
                })
                .collect();
            if split.not_set > 0 {
                muscle_rows.push(("Not set".to_string(), split.not_set));
                muscle_rows.sort_by_key(|r| std::cmp::Reverse(r.1));
            }
            let muscles = muscle_items(muscle_rows);
            let cardio =
                (split.cardio_ms > 0).then(|| format!("Cardio {}", hours_text(split.cardio_ms)));
            let week = week_view(data, &id);
            let mut new_bests = 0;
            let mut best_rows: Vec<BestRow> = Vec::new();
            let mut first_times = 0;
            let exercises = summary
                .lines
                .iter()
                .map(|line| {
                    let found = bests(&id, &line.exercise, line.measure, &this_sets, &earlier);
                    let has_earlier = earlier
                        .iter()
                        .any(|s| s.person == id && s.exercise == line.exercise);
                    if let Some(best) = found.first() {
                        if let Some(set) = this_sets.iter().find(|s| s.meta.id == best.set) {
                            let before = previous_best(&id, &line.exercise, best.kind, &earlier);
                            best_rows.push(BestRow {
                                exercise: line.exercise.clone(),
                                name: name_of(&line.exercise),
                                value: best_row_text(best, set, line.measure, before),
                            });
                        }
                        new_bests += 1;
                    } else if !has_earlier {
                        first_times += 1;
                    }
                    let shown = line
                        .best_set
                        .as_ref()
                        .or_else(|| found.first().map(|b| &b.set))
                        .and_then(|set| this_sets.iter().find(|s| &s.meta.id == set));
                    let text = shown.map_or_else(String::new, |s| set_text(s, line.measure));
                    let today = sets_of(data, &id, &line.exercise);
                    let table = set_table(
                        data,
                        &id,
                        line,
                        &today,
                        shown.map(|s| &s.meta.id),
                        previous,
                        &earlier,
                    );
                    let change =
                        comparison
                            .as_ref()
                            .zip(since.as_deref())
                            .and_then(|(c, since)| {
                                c.lines
                                    .iter()
                                    .find(|(exercise, _)| exercise == &line.exercise)
                                    .map(|(_, change)| change_text(*change, line.measure, since))
                            });
                    ExerciseView {
                        name: name_of(&line.exercise),
                        exercise: line.exercise.clone(),
                        best: if found.is_empty() {
                            text
                        } else {
                            format!("\u{2605} Best {text}")
                        },
                        total: total_text(line.total),
                        change,
                        table,
                    }
                })
                .collect();
            let volume = summary.volume.map(|grams| {
                let base = format!("{} volume", volume_text(grams));
                match (
                    comparison.as_ref().and_then(|c| c.volume_percent),
                    since.as_deref(),
                ) {
                    (Some(percent), Some(since)) => {
                        format!("{base} \u{b7} {}", percent_text(percent, since))
                    }
                    _ => base,
                }
            });
            let name = data
                .people
                .iter()
                .find(|p| p.meta.id == id)
                .map_or_else(|| "Someone".to_string(), |p| p.name.clone());
            let view = PersonView {
                person: id.clone(),
                name,
                headline: headline_text(new_bests, first_times),
                volume,
                facts: facts_text(&summary),
                best_rows,
                muscles,
                cardio,
                week,
                exercises,
            };
            (id, view)
        })
        .collect()
}

/// The signals of the summary that the dialogs share.
#[derive(Clone, Copy)]
struct Ui {
    selected: RwSignal<usize>,
    open: RwSignal<bool>,
    /// The exercise of a person whose sets are listed in a dialog.
    listing: RwSignal<Option<(RecordId, RecordId)>>,
    fixing: RwSignal<Option<FixTarget>>,
    removing: RwSignal<bool>,
    /// Whether the sets can be fixed and the workout removed (the workout detail).
    editable: bool,
}

/// The summary of a finished workout. With `person`, that person is shown first. With
/// `editable`, an exercise opens the list of its sets to fix or remove one, and the workout
/// can be removed (the history detail).
#[component]
pub fn WorkoutSummary(
    workout: RecordId,
    #[prop(default = None)] person: Option<RecordId>,
    #[prop(optional)] editable: bool,
) -> impl IntoView {
    let state = expect_context::<AppState>();
    let data: RwSignal<Option<Result<Loaded, String>>> = RwSignal::new(None);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            data.try_set(Some(load(&state, &workout).await));
        });
    }
    let preferred = person.or_else(|| {
        state
            .active_person
            .get_untracked()
            .map(|p| p.meta.id.clone())
    });
    let ui = Ui {
        selected: RwSignal::new(0),
        open: RwSignal::new(false),
        listing: RwSignal::new(None),
        fixing: RwSignal::new(None),
        removing: RwSignal::new(false),
        editable,
    };
    let body = move || match data.get() {
        None => view! { <Text>"Loading"</Text> }.into_any(),
        Some(Err(message)) => view! { <Banner message=message /> }.into_any(),
        Some(Ok(loaded)) => {
            let mut views = person_views(&loaded);
            // The person who is looking comes first.
            if let Some(i) = preferred
                .as_ref()
                .and_then(|id| views.iter().position(|(p, _)| p == id))
            {
                let first = views.remove(i);
                views.insert(0, first);
            }
            summary_view(&loaded, views, ui)
        }
    };
    view! {
        {body}
        {move || ui.listing.get().map(|(person, exercise)| list_dialog(data, ui, person, exercise))}
        {move || {
            ui.fixing
                .get()
                .map(|target| {
                    view! {
                        <FixSetDialog
                            target=target
                            on_saved=Callback::new(move |set: LoggedSet| {
                                data.update(|d| {
                                    if let Some(Ok(d)) = d {
                                        match d.sets.iter_mut().find(|s| s.meta.id == set.meta.id) {
                                            Some(slot) => *slot = set,
                                            None => d.sets.push(set),
                                        }
                                    }
                                });
                            })
                            on_close=Callback::new(move |()| ui.fixing.set(None))
                            on_open_exercise=Callback::new(move |exercise: RecordId| {
                                ui.fixing.set(None);
                                ui.listing.set(None);
                                navigate(Screen::Exercise(exercise));
                            })
                        />
                    }
                })
        }}
        {move || ui.removing.get().then(|| remove_dialog(data, ui))}
    }
}

/// The sets of one person on one exercise of the workout, in the order they were stopped.
fn sets_of<'a>(data: &'a Loaded, person: &RecordId, exercise: &RecordId) -> Vec<&'a LoggedSet> {
    let mut sets: Vec<&LoggedSet> = data
        .sets
        .iter()
        .filter(|s| {
            s.workout == data.workout.meta.id
                && !s.meta.is_deleted()
                && s.stopped_at.is_some()
                && &s.person == person
                && &s.exercise == exercise
        })
        .collect();
    sets.sort_by_key(|s| s.stopped_at);
    sets
}

/// The dialog that lists the sets of an exercise; tapping one opens the fix dialog.
fn list_dialog(
    data: RwSignal<Option<Result<Loaded, String>>>,
    ui: Ui,
    person: RecordId,
    exercise: RecordId,
) -> AnyView {
    let rows = data.with(|d| {
        let Some(Ok(d)) = d else {
            return ().into_any();
        };
        let measure = d
            .exercises
            .iter()
            .find(|e| e.meta.id == exercise)
            .map_or(Measure::Weight, |e| e.measure);
        sets_of(d, &person, &exercise)
            .into_iter()
            .enumerate()
            .map(|(i, set)| {
                let target = fix_target(set, i + 1, &d.exercises, &d.machines);
                view! {
                    <MenuRow
                        title=(i + 1).to_string()
                        value=Signal::stored(set_text(set, measure))
                        chevron=false
                        on_press=Callback::new(move |()| ui.fixing.set(Some(target.clone())))
                    />
                }
            })
            .collect_view()
            .into_any()
    });
    let title = data.with(|d| match d {
        Some(Ok(d)) => d
            .exercises
            .iter()
            .find(|e| e.meta.id == exercise)
            .map_or_else(|| "Exercise".to_string(), |e| e.name.clone()),
        _ => "Exercise".to_string(),
    });
    let close = DialogAction::new(
        "Close",
        ButtonVariant::Plain,
        Callback::new(move |()| ui.listing.set(None)),
    );
    view! {
        <Dialog title=title actions=vec![close]>
            <MenuGroup>{rows}</MenuGroup>
        </Dialog>
    }
    .into_any()
}

/// Asks before the workout, its sets and its skips are removed.
fn remove_dialog(data: RwSignal<Option<Result<Loaded, String>>>, ui: Ui) -> AnyView {
    let state = expect_context::<AppState>();
    let Some(Ok(loaded)) = data.get_untracked() else {
        return ().into_any();
    };
    let wid = loaded.workout.meta.id.clone();
    let live: Vec<LoggedSet> = loaded
        .sets
        .iter()
        .filter(|s| s.workout == wid && !s.meta.is_deleted())
        .cloned()
        .collect();
    let text = format!(
        "Remove the workout of {}? Its {} removed too.",
        date_text(loaded.workout.started_at, true),
        count_text(live.len(), "set is", "sets are"),
    );
    let error: RwSignal<Option<String>> = RwSignal::new(None);
    let remove = Callback::new(move |()| {
        let state = state.clone();
        let loaded = loaded.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let now = state.clock.now();
            let wid = loaded.workout.meta.id.clone();
            let result: Result<(), String> = async {
                for set in loaded
                    .sets
                    .iter()
                    .filter(|s| s.workout == wid && !s.meta.is_deleted())
                {
                    let mut set = set.clone();
                    set.meta.soft_delete(now);
                    state
                        .repository::<LoggedSet>()
                        .put(&set)
                        .await
                        .map_err(|e| e.to_string())?;
                }
                for skip in loaded
                    .skips
                    .iter()
                    .filter(|s| s.workout == wid && !s.meta.is_deleted())
                {
                    let mut skip = skip.clone();
                    skip.meta.soft_delete(now);
                    state
                        .repository::<Skip>()
                        .put(&skip)
                        .await
                        .map_err(|e| e.to_string())?;
                }
                let mut workout = loaded.workout.clone();
                workout.meta.soft_delete(now);
                state
                    .repository::<Workout>()
                    .put(&workout)
                    .await
                    .map_err(|e| e.to_string())
            }
            .await;
            match result {
                Ok(()) => {
                    ui.removing.set(false);
                    show_toast("Workout removed");
                    back();
                }
                Err(e) => error.set(Some(format!("The workout could not be removed: {e}"))),
            }
        });
    });
    let actions = vec![
        DialogAction::new("Remove", ButtonVariant::Danger, remove),
        DialogAction::new(
            "Cancel",
            ButtonVariant::Plain,
            Callback::new(move |()| ui.removing.set(false)),
        ),
    ];
    view! {
        <Dialog title="Remove workout?" actions=actions>
            <Stack>
                {move || error.get().map(|m| view! { <Banner message=m /> })}
                <Text>{text}</Text>
            </Stack>
        </Dialog>
    }
    .into_any()
}

fn summary_view(data: &Loaded, views: Vec<(RecordId, PersonView)>, ui: Ui) -> AnyView {
    let Ui {
        selected,
        open,
        editable,
        ..
    } = ui;
    let title = data
        .plan
        .as_ref()
        .map_or_else(|| "Workout".to_string(), |p| p.name.clone());
    let when = date_text(data.workout.started_at, true);
    let overline = if data.gym_name.is_empty() {
        when
    } else {
        format!("{when} \u{b7} {}", data.gym_name)
    };
    let end = data
        .workout
        .ended_at
        .unwrap_or_else(|| data.workout.last_activity(&data.sets));
    let duration = minutes_text(end.0 - data.workout.started_at.0);
    let live_sets = data
        .sets
        .iter()
        .filter(|s| {
            s.workout == data.workout.meta.id && !s.meta.is_deleted() && s.stopped_at.is_some()
        })
        .count();
    let people = views.len();
    let names = Signal::stored(
        views
            .iter()
            .map(|(_, v)| v.name.clone())
            .collect::<Vec<_>>(),
    );
    let views = StoredValue::new(views);
    let chooser = (people > 1).then(|| {
        view! {
            <Choice
                options=names
                selected=Signal::derive(move || Some(selected.get()))
                on_select=Callback::new(move |i| selected.set(i))
            />
        }
    });
    let body = move || {
        let view = views.with_value(|v| v.get(selected.get()).map(|(_, v)| v.clone()))?;
        let exercises = view.exercises.clone();
        let person = view.person.clone();
        let headline = view
            .headline
            .map(|text| view! { <Heading level=2>{text}</Heading> });
        let volume = view
            .volume
            .map(|text| view! { <Text variant=TextVariant::Large>{text}</Text> });
        let best_rows = view.best_rows.clone();
        let hidden = best_rows.len().saturating_sub(BEST_ROWS);
        let more = (hidden > 0).then(|| {
            view! {
                <MenuRow
                    title=format!("and {hidden} more")
                    chevron=false
                    on_press=Callback::new(move |()| open.set(true))
                />
            }
        });
        let best_block = (!best_rows.is_empty()).then(|| {
            let rows = best_rows
                .into_iter()
                .take(BEST_ROWS)
                .map(|b| {
                    let exercise = b.exercise;
                    view! {
                        <MenuRow
                            title=format!("\u{2605} {} \u{b7} {}", b.name, b.value)
                            on_press=Callback::new(move |()| {
                                navigate(Screen::Exercise(exercise.clone()));
                            })
                        />
                    }
                })
                .collect_view();
            view! { <MenuGroup>{rows} {more}</MenuGroup> }
        });
        let muscles = (!view.muscles.is_empty()).then(|| {
            let summary = view
                .muscles
                .iter()
                .map(|m| format!("{} {}", m.label, m.value_label))
                .collect::<Vec<_>>()
                .join(", ");
            view! {
                <Stack>
                    <Text variant=TextVariant::Caption>"Trained today"</Text>
                    <BarList items=Signal::stored(view.muscles.clone()) summary=summary />
                </Stack>
            }
        });
        let cardio = view.cardio.map(|text| view! { <Text>{text}</Text> });
        let week = view.week;
        let week_line = week.text.map(|text| view! { <Text>{text}</Text> });
        let week_header: Vec<String> = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
            .iter()
            .map(|d| d.to_string())
            .collect();
        Some(view! {
            <Stack>
                {headline} {best_block} {volume} <Text>{view.facts}</Text> {muscles} {cardio}
                <Stack>
                    <Text variant=TextVariant::Caption>{week.caption}</Text>
                    <CalendarGrid header=week_header cells=Signal::stored(week.cells) />
                    {week_line}
                </Stack>
                <Disclosure label="Exercises" open=open>
                    {exercises
                        .iter()
                        .cloned()
                        .map(|e| {
                            let change = e.change.map(|text| {
                                view! {
                                    <MenuRow
                                        title=text
                                        chevron=false
                                        on_press=Callback::new(|()| {})
                                    />
                                }
                            });
                            let (person, exercise) = (person.clone(), e.exercise.clone());
                            view! {
                                <MenuGroup header=e.name>
                                    <MenuRow
                                        title=e.best
                                        value=Signal::stored(e.total)
                                        chevron=editable
                                        on_press=Callback::new(move |()| {
                                            if editable {
                                                ui.listing.set(Some((person.clone(), exercise.clone())));
                                            }
                                        })
                                    />
                                    {change}
                                    {match e.table.caption {
                                        Some(caption) => view! {
                                            <Table
                                                columns=e.table.columns
                                                rows=Signal::stored(e.table.rows)
                                                caption=caption
                                            />
                                        }
                                        .into_any(),
                                        None => view! {
                                            <Table
                                                columns=e.table.columns
                                                rows=Signal::stored(e.table.rows)
                                            />
                                        }
                                        .into_any(),
                                    }}
                                </MenuGroup>
                            }
                        })
                        .collect_view()}
                </Disclosure>
            </Stack>
        })
    };
    let remove = editable.then(|| {
        view! {
            <MenuGroup>
                <MenuRow
                    title="Remove workout"
                    tone=RowTone::Danger
                    on_press=Callback::new(move |()| ui.removing.set(true))
                />
            </MenuGroup>
        }
    });
    view! {
        <Stack gap=Gap::Large>
            <PageTitle title=title overline=overline />
            <Row gap=Gap::Large>
                <Stat value=duration label="duration" />
                <Stat
                    value=live_sets.to_string()
                    label=if live_sets == 1 { "set" } else { "sets" }
                    change=count_text(people, "person", "people")
                />
            </Row>
            {chooser} {body} {remove}
        </Stack>
    }
    .into_any()
}

/// The Summary screen: opens after a workout was finished; Done goes Home.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let id = match expect_context::<Nav>().screen().get_untracked() {
        Screen::Summary(id) => id,
        _ => RecordId::new(""),
    };
    use_bar(
        Signal::derive(|| None),
        Signal::derive(|| {
            Some(BarAction::new(
                "Done",
                Callback::new(|()| replace(Screen::Home)),
            ))
        }),
    );
    view! {
        <Page scroll=true>
            <WorkoutSummary workout=id />
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::units::{Grams, Level};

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
    fn thousands_are_grouped_by_a_no_break_space() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(950), "950");
        assert_eq!(thousands(4250), "4\u{a0}250");
        assert_eq!(thousands(1_234_567), "1\u{a0}234\u{a0}567");
    }

    #[test]
    fn a_volume_is_whole_kilograms() {
        assert_eq!(volume_text(1_920_000), "1\u{a0}920\u{a0}kg");
        assert_eq!(volume_text(499), "0\u{a0}kg");
        assert_eq!(volume_text(1_500), "2\u{a0}kg");
    }

    #[test]
    fn changes_say_the_direction_in_words_and_an_arrow() {
        assert_eq!(percent_text(6, "8 Dec"), "\u{2191} 6 % vs 8 Dec");
        assert_eq!(percent_text(-4, "8 Dec"), "\u{2193} 4 % vs 8 Dec");
        assert_eq!(percent_text(0, "8 Dec"), "\u{2192} same as 8 Dec");
        assert_eq!(
            change_text(Change::Down(5000), Measure::Weight, "8 Dec"),
            "\u{2193} 5\u{a0}kg vs 8 Dec"
        );
        assert_eq!(
            change_text(Change::Up(1), Measure::Level, "8 Dec"),
            "\u{2191} 1\u{a0}level vs 8 Dec"
        );
        assert_eq!(
            change_text(Change::Up(15_000), Measure::Duration, "8 Dec"),
            "\u{2191} 0:15 vs 8 Dec"
        );
        assert_eq!(
            change_text(Change::Same, Measure::Weight, "8 Dec"),
            "\u{2192} same as 8 Dec"
        );
    }

    #[test]
    fn the_headline_prefers_bests_over_a_first_time() {
        assert_eq!(headline_text(2, 3).as_deref(), Some("\u{2605} 2 new bests"));
        assert_eq!(headline_text(1, 0).as_deref(), Some("\u{2605} 1 new best"));
        assert_eq!(
            headline_text(0, 3).as_deref(),
            Some("First time with 3 exercises")
        );
        assert_eq!(headline_text(0, 0), None);
    }

    #[test]
    fn totals_match_the_measure() {
        assert_eq!(total_text(Total::Volume(1_920_000)), "1\u{a0}920\u{a0}kg");
        assert_eq!(
            total_text(Total::Level {
                max: Level::new(8),
                time_ms: 330_000
            }),
            "5:30"
        );
        assert_eq!(
            total_text(Total::Time {
                longest_ms: 90_000,
                total_ms: 245_000
            }),
            "4:05 total"
        );
        assert_eq!(
            volume_text(u64::from(Grams::new(82_500).get())),
            "83\u{a0}kg"
        );
    }

    #[test]
    fn the_facts_line_counts_skips_only_when_there_are_some() {
        let mut summary = PersonSummary {
            person: RecordId::new("a"),
            duration_ms: 48 * 60_000,
            exercises_seen: 6,
            exercises_done: 6,
            skipped: 0,
            sets: 18,
            volume: None,
            lines: Vec::new(),
        };
        assert_eq!(
            facts_text(&summary),
            "6 of 6 exercises \u{b7} 18 sets \u{b7} 48 min"
        );
        summary.exercises_done = 5;
        summary.skipped = 1;
        assert_eq!(
            facts_text(&summary),
            "5 of 6 exercises \u{b7} 18 sets \u{b7} 48 min, 1 skipped"
        );
    }

    #[test]
    fn long_times_say_hours_above_59_minutes() {
        assert_eq!(hours_text(40 * 60_000), "40 min");
        assert_eq!(hours_text(59 * 60_000), "59 min");
        assert_eq!(hours_text(60 * 60_000), "1 h 0 min");
        assert_eq!(hours_text(100 * 60_000), "1 h 40 min");
        assert_eq!(hours_text(-5), "0 min");
    }

    #[test]
    fn the_muscle_list_shows_five_rows_and_sums_the_rest() {
        let row = |name: &str, n: u32| (name.to_string(), n);
        assert!(muscle_items(vec![row("Chest", 8)]).is_empty());
        let items = muscle_items(vec![row("Chest", 8), row("Triceps", 1)]);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].value_label, "8 sets");
        assert_eq!(items[1].value_label, "1 set");
        let many = muscle_items(
            (0..7)
                .map(|i| row(&format!("M{i}"), 10 - i))
                .collect::<Vec<_>>(),
        );
        assert_eq!(many.len(), 5);
        assert_eq!(many[4].label, "Other");
        // 7 rows: 10,9,8,7,6,5,4 -> first four kept, the last three summed.
        assert_eq!(many[4].value_label, "15 sets");
        let five = muscle_items((0..5).map(|i| row("M", 5 - i)).collect());
        assert_eq!(five.len(), 5);
        assert_ne!(five[4].label, "Other");
    }

    #[test]
    fn the_week_line_names_the_position() {
        assert_eq!(
            week_text(2, 3, true, 100 * 60_000),
            "Workout 2 this week \u{b7} 1 h 40 min"
        );
        assert_eq!(
            week_text(2, 4, false, 185 * 60_000),
            "Workout 2 of 4 that week \u{b7} 3 h 5 min"
        );
    }

    #[test]
    fn a_step_names_its_unit() {
        assert_eq!(
            step_text(BestKind::HeaviestWeight, 2500),
            "\u{2191} 2.5\u{a0}kg"
        );
        assert_eq!(step_text(BestKind::BestE1rm, 1000), "\u{2191} 1\u{a0}kg");
        assert_eq!(
            step_text(BestKind::HighestLevel, 1),
            "\u{2191} 1\u{a0}level"
        );
        assert_eq!(step_text(BestKind::LongestSet, 20_000), "\u{2191} 0:20");
    }

    #[test]
    fn the_best_set_number_has_a_star() {
        assert_eq!(set_number(1, false), "2");
        assert_eq!(set_number(1, true), "\u{2605} 2");
    }
}
