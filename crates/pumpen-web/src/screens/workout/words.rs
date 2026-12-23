//! The words and numbers the workout shows. Pure functions.

use super::*;

/// How the owner is told why an exercise is proposed.
pub(super) fn reason_text(
    reason: &Reason,
    muscles: &[MuscleGroup],
    types: &[WorkoutType],
) -> String {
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

/// Milliseconds as `m:ss`, for example `1:24`.
pub(super) fn clock_text(ms: i64) -> String {
    let total = ms.max(0) / 1000;
    format!("{}:{:02}", total / 60, total % 60)
}

pub(super) const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The weekday, day of month and month of a moment in the phone's time zone.
pub(super) fn local_date(at: Timestamp) -> (u32, u32, u32) {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    (date.get_day(), date.get_date(), date.get_month())
}

/// `19:15`.
pub(super) fn hm_text(at: Timestamp) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    format!("{:02}:{:02}", date.get_hours(), date.get_minutes())
}

/// The calendar days between `at` and `now` in the phone's time zone.
pub(super) fn days_ago(at: Timestamp, now: Timestamp) -> i64 {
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
pub(super) fn when_label(hm: &str, days_ago: i64, day: u32, month: u32) -> String {
    match days_ago {
        ..=0 => format!("{hm} today"),
        1 => format!("{hm} yesterday"),
        _ => format!("{hm} on {day} {}", MONTHS[month as usize % 12]),
    }
}

pub(super) fn when_text(at: Timestamp, now: Timestamp) -> String {
    let (_, day, month) = local_date(at);
    when_label(&hm_text(at), days_ago(at, now), day, month)
}

/// One logged set as the owner reads it: `60 kg × 10`, `Level 8 × 12` or `1:30` for a
/// duration. Missing values are left out.
pub(super) fn set_text(set: &LoggedSet, measure: Measure) -> String {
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

/// Whole seconds in a countdown, rounded up so the number shown never reaches 0:00 early.
pub(super) fn ceil_clock(ms: i64) -> String {
    clock_text((ms.max(0) + 999) / 1000 * 1000)
}

/// A time in words for assistive technology, for example `1 minute 6 seconds`.
pub(super) fn spoken_text(ms: i64) -> String {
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
pub(super) fn rest_caption(ms: i64, reminder: RestReminder, adjust_ms: i64) -> String {
    match rest_left(ms, reminder, adjust_ms) {
        Some(RestLeft::Left(left)) => format!("{} left", ceil_clock(left)),
        Some(RestLeft::Over(_)) => "Ready".to_string(),
        None => format!("Rest {}", clock_text(ms)),
    }
}

/// The suggested load as the load the fields take.
pub(super) fn suggested_load(load: progression::Load) -> Load {
    match load {
        progression::Load::Weight(grams) => Load::Weight(grams),
        progression::Load::Level(level) => Load::Level(level),
    }
}

/// A load in words: `60 kg` or `Level 9`.
pub(super) fn load_words(load: progression::Load) -> String {
    match load {
        progression::Load::Weight(grams) => format!("{} kg", format_kg_exact(grams)),
        progression::Load::Level(level) => format!("Level {}", level.get()),
    }
}

/// `62.5 kg \u{d7} 10`, the title of the suggestion.
pub(super) fn suggestion_text(load: progression::Load, reps: u32) -> String {
    format!("{} \u{d7} {reps}", load_words(load))
}

/// The one sentence that says why a load was suggested.
pub(super) fn reason_text_for_load(reason: &SuggestReason) -> String {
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
pub(super) fn gain_text(number: usize, gain: Gain) -> String {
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
pub(super) fn value_text(kind: &SettingKind, value: &SettingValue) -> String {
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

pub(super) fn keep_label(choice: KeepChoice) -> &'static str {
    match choice {
        KeepChoice::Machine => "For the machine",
        KeepChoice::MachineAndExercise => "For the machine and this exercise",
        KeepChoice::Neither => "Neither",
    }
}

pub(super) fn number_labels(min: i32, max: i32) -> Vec<String> {
    (min..=max).map(|n| n.to_string()).collect()
}

pub(super) fn letter_labels(min: char, max: char) -> Vec<String> {
    (u32::from(min)..=u32::from(max))
        .filter_map(char::from_u32)
        .map(|c| c.to_string())
        .collect()
}

/// What the time bar in the dock needs to know.
pub(super) struct TimerInput {
    /// Whether the person has a set in this workout; before the first there is no bar.
    pub(super) has_sets: bool,
    /// How long the running set has run, with its number.
    pub(super) running: Option<(i64, usize)>,
    /// How long last time's set with the same number took, for a Duration exercise.
    pub(super) last_ms: Option<i64>,
    pub(super) rest_ms: Option<i64>,
    pub(super) reminder: RestReminder,
    pub(super) adjust_ms: i64,
}

/// What the time bar shows.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TimerSpec {
    pub(super) fraction: Option<f64>,
    pub(super) value: String,
    pub(super) done: bool,
    pub(super) label: String,
    /// Whether the rest can be stretched or shortened: a rest with a reminder.
    pub(super) adjustable: bool,
}

/// The time bar of the selected person: the rest left, or the time of the running set.
pub(super) fn timer_spec(i: &TimerInput) -> Option<TimerSpec> {
    if !i.has_sets {
        return None;
    }
    if let Some((elapsed, number)) = i.running {
        let value = clock_text(elapsed);
        return Some(match i.last_ms.filter(|ms| *ms > 0) {
            Some(last) => TimerSpec {
                fraction: Some((elapsed as f64 / last as f64).clamp(0.0, 1.0)),
                label: format!(
                    "Set {number}, {} of {} last time",
                    spoken_text(elapsed),
                    spoken_text(last)
                ),
                value,
                done: false,
                adjustable: false,
            },
            None => TimerSpec {
                fraction: None,
                label: format!("Set {number}, {}", spoken_text(elapsed)),
                value,
                done: false,
                adjustable: false,
            },
        });
    }
    let rest = i.rest_ms?;
    let Some(base) = i.reminder.millis() else {
        return Some(TimerSpec {
            fraction: None,
            value: clock_text(rest),
            done: false,
            label: format!("Rest, {}", spoken_text(rest)),
            adjustable: false,
        });
    };
    let target = (base + i.adjust_ms).clamp(REST_MIN_MS, REST_MAX_MS);
    Some(match rest_left(rest, i.reminder, i.adjust_ms)? {
        RestLeft::Left(left) => TimerSpec {
            fraction: Some((left as f64 / target as f64).clamp(0.0, 1.0)),
            value: ceil_clock(left),
            done: false,
            label: format!(
                "Rest, {} left of {}",
                spoken_text(left),
                spoken_text(target)
            ),
            adjustable: true,
        },
        RestLeft::Over(over) => TimerSpec {
            fraction: Some(1.0),
            value: "Ready".to_string(),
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

/// What the main button does next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Main {
    AddExercise,
    /// The selected person is not in the workout.
    Join,
    /// Log, start or stop set number `0`.
    Log(usize),
    Start(usize),
    Stop(usize),
    StartTimer,
    /// Stop the timer, which shows `0` ms.
    StopTimer(i64),
    /// Go on to the exercise with this name.
    Next(String),
    /// Somebody else still has an exercise: their place in the list, and their name.
    SwitchTo(usize, String),
    Finish,
}

/// What `main_action` looks at.
#[derive(Clone, Debug, Default)]
pub(super) struct MainInput {
    pub(super) active: bool,
    pub(super) has_steps: bool,
    /// Whether the person is on an exercise.
    pub(super) on_step: bool,
    /// The running set: how long it has run and its number.
    pub(super) running: Option<(i64, usize)>,
    pub(super) timed: bool,
    pub(super) one_tap: bool,
    pub(super) done: usize,
    pub(super) target: u32,
    /// The person's next open exercise.
    pub(super) next: Option<String>,
    /// Somebody else with an open exercise.
    pub(super) waiting: Option<(usize, String)>,
}

/// The one thing the main button does in this state.
pub(super) fn main_action(i: &MainInput) -> Main {
    let onwards = || match (&i.next, &i.waiting) {
        (Some(next), _) => Main::Next(next.clone()),
        (None, Some((index, name))) => Main::SwitchTo(*index, name.clone()),
        (None, None) => Main::Finish,
    };
    if !i.active {
        return Main::Join;
    }
    if let Some((elapsed, number)) = i.running {
        return if i.timed {
            Main::StopTimer(elapsed)
        } else {
            Main::Stop(number)
        };
    }
    if !i.on_step {
        return if i.has_steps {
            onwards()
        } else {
            Main::AddExercise
        };
    }
    if i.done > 0 && i.done >= i.target as usize {
        return onwards();
    }
    match (i.timed, i.one_tap) {
        (true, _) => Main::StartTimer,
        (false, true) => Main::Log(i.done + 1),
        (false, false) => Main::Start(i.done + 1),
    }
}

/// The words on the main button. `name` is set when the phone has more than one person, so
/// it says whose set it is.
pub(super) fn main_label(main: &Main, name: Option<&str>) -> String {
    let whose = |words: String| match name {
        Some(name) => {
            let mut chars = words.chars();
            let lower = chars
                .next()
                .map(|c| c.to_lowercase().chain(chars).collect::<String>());
            format!("{name}: {}", lower.unwrap_or_default())
        }
        None => words,
    };
    match main {
        Main::AddExercise => "Pick an exercise".to_string(),
        Main::Join => "Join the workout".to_string(),
        Main::Log(n) => whose(format!("Log set {n}")),
        Main::Start(n) => whose(format!("Start set {n}")),
        Main::Stop(n) => whose(format!("Stop set {n}")),
        Main::StartTimer => whose("Start".to_string()),
        Main::StopTimer(ms) => whose(format!("Stop \u{b7} {}", clock_text(*ms))),
        Main::Next(exercise) => format!("Next: {exercise}"),
        Main::SwitchTo(_, name) => format!("Switch to {name}"),
        Main::Finish => "Finish workout".to_string(),
    }
}

/// The one line of a suggestion, against the load of last time.
pub(super) fn suggestion_line(
    load: progression::Load,
    last: Option<progression::Load>,
    reps: u32,
    all_hit: bool,
) -> String {
    use progression::Load as L;
    let change = match (load, last) {
        (L::Weight(new), Some(L::Weight(old))) => Some((
            new.get().cmp(&old.get()),
            format!(
                "{} kg",
                format_kg_exact(Grams::new(new.get().abs_diff(old.get())))
            ),
        )),
        (L::Level(new), Some(L::Level(old))) => Some((
            new.get().cmp(&old.get()),
            format!("{} level", new.get().abs_diff(old.get())),
        )),
        _ => None,
    };
    match change {
        Some((std::cmp::Ordering::Greater, by)) if all_hit => {
            format!("\u{2191} {by} more: last time you hit every set.")
        }
        Some((std::cmp::Ordering::Greater, by)) => format!("\u{2191} {by} more than last time."),
        Some((std::cmp::Ordering::Less, by)) => format!("\u{2193} {by} less than last time."),
        _ => format!("Same as last time: aim for {reps} reps."),
    }
}

/// What the finish question says about the planned sets that are left.
pub(super) fn open_text(open: usize) -> String {
    match open {
        0 => "Everything planned is done.".to_string(),
        1 => "1 set is still open.".to_string(),
        n => format!("{n} sets are still open."),
    }
}
