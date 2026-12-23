//! Screen `trends` (task #236): one person's week or month at a time, as a calendar with the days
//! trained, the totals against the period before and the last 12 periods as bars.
//!
//! The numbers come from `pumpen_core::trends`; this file only chooses the words.

use std::rc::Rc;

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::kinds::Measure;
use pumpen_core::logging::Set as LoggedSet;
use pumpen_core::muscle::{MuscleGroup, muscle_name};
use pumpen_core::person::Person;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::{RecordId, Timestamp};
use pumpen_core::stats::{BestEvent, best_events};
use pumpen_core::trends::{
    Day, Period, PeriodKind, PeriodTotal, WorkoutFacts, muscle_split, not_trained, periods_back,
    totals, workout_facts,
};
use pumpen_core::weights::format_kg_exact;
use pumpen_core::workout::Workout;
use pumpen_ui::card::EmptyState;
use pumpen_ui::chart::{Bar, BarChart, BarItem, BarList, Stat, StatRow, Trend};
use pumpen_ui::display::{CalendarCell, CalendarGrid, StepNav, Table, TableColumn};
use pumpen_ui::feedback::{Dialog, DialogAction};
use pumpen_ui::input::Choice;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::Disclosure;
use pumpen_ui::text::{Button, ButtonVariant, PageTitle, Text, TextVariant};

use super::history::{chosen_person, open_detail};
use super::summary::SHORT_TEXT;
use crate::state::AppState;

const NBSP: char = '\u{a0}';
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTHS_LONG: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
/// How many periods the bars show.
const BARS: usize = 12;

/// The calendar day of a moment in the phone's time zone.
pub(super) fn local_day(at: Timestamp) -> Day {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    Day::from_ymd(
        date.get_full_year() as i32,
        date.get_month() + 1,
        date.get_date(),
    )
}

/// `14:05` of a moment in the phone's time zone.
fn clock_time(at: Timestamp) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    format!("{:02}:{:02}", date.get_hours(), date.get_minutes())
}

fn plus(day: Day, days: i32) -> Day {
    Day(day.0 + days)
}

/// `15 Sep`, or `Tue 15 Sep` with the weekday.
fn day_text(day: Day, with_weekday: bool) -> String {
    let (_, month, date) = day.ymd();
    let text = format!("{date} {}", MONTHS[month as usize - 1]);
    if with_weekday {
        format!("{} {text}", WEEKDAYS[day.weekday() as usize % 7])
    } else {
        text
    }
}

/// `14 – 20 Dec 2026`, `28 Nov – 4 Dec 2026`, `28 Dec 2026 – 3 Jan 2027` or `December 2026`.
fn period_label(period: Period) -> String {
    let (y1, m1, d1) = period.first.ymd();
    if period.kind == PeriodKind::Month {
        return format!("{} {y1}", MONTHS_LONG[m1 as usize - 1]);
    }
    let (y2, m2, d2) = period.last().ymd();
    let (n1, n2) = (MONTHS[m1 as usize - 1], MONTHS[m2 as usize - 1]);
    if y1 == y2 && m1 == m2 {
        format!("{d1} \u{2013} {d2} {n2} {y2}")
    } else if y1 == y2 {
        format!("{d1} {n1} \u{2013} {d2} {n2} {y2}")
    } else {
        format!("{d1} {n1} {y1} \u{2013} {d2} {n2} {y2}")
    }
}

/// The first bar's and the last bar's label: `15 Sep` and `14 Dec` for weeks, `Jan 2026` for months.
fn bar_label(period: Period) -> String {
    match period.kind {
        PeriodKind::Week => day_text(period.first, false),
        PeriodKind::Month => {
            let (y, m, _) = period.first.ymd();
            format!("{} {y}", MONTHS[m as usize - 1])
        }
    }
}

fn unit_word(kind: PeriodKind) -> &'static str {
    match kind {
        PeriodKind::Week => "week",
        PeriodKind::Month => "month",
    }
}

/// `2 h 36 min`, `45 min`.
pub(super) fn duration_text(ms: i64) -> String {
    let minutes = ms.max(0) / 60_000;
    if minutes >= 60 {
        format!("{}{NBSP}h {}{NBSP}min", minutes / 60, minutes % 60)
    } else if minutes == 0 && ms > 0 {
        SHORT_TEXT.to_string()
    } else {
        format!("{minutes}{NBSP}min")
    }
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

fn workouts_text(n: u32) -> String {
    format!("{n} {}", if n == 1 { "workout" } else { "workouts" })
}

/// Milliseconds as `m:ss`.
fn clock_text(ms: i64) -> String {
    let total = ms.max(0) / 1000;
    format!("{}:{:02}", total / 60, total % 60)
}

/// One set as the owner reads it: `82.5 kg \u{d7} 3`, `Level 8 \u{d7} 12` or `1:30`.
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

/// `Cardio 1 h 20 min`, with the change against the period before for a past period:
/// `Cardio 1 h 20 min \u{b7} \u{2191} 15 min vs week before`.
fn cardio_line(current_ms: i64, previous_ms: i64, kind: PeriodKind, past: bool) -> String {
    let mut line = format!("Cardio {}", duration_text(current_ms));
    if past {
        let (trend, size) = compare(current_ms / 60_000, previous_ms / 60_000);
        let arrow = match trend {
            Trend::Up => "\u{2191} ",
            Trend::Down => "\u{2193} ",
            Trend::Flat => "\u{2192} ",
        };
        line.push_str(&format!(
            " \u{b7} {arrow}{}",
            change_line(trend, duration_text(size * 60_000), kind)
        ));
    }
    line
}

/// `Not trained: Calves, Hamstrings`.
fn not_trained_line(names: &[String]) -> String {
    format!("Not trained: {}", names.join(", "))
}

/// The name of a muscle key: built-in or own group, else the key.
fn muscle_label(key: &str, own: &[MuscleGroup]) -> String {
    muscle_name(key, own).map_or_else(|| key.to_string(), str::to_string)
}

/// What the bars show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Metric {
    Workouts,
    Time,
    Volume,
}

impl Metric {
    fn name(self) -> &'static str {
        match self {
            Metric::Workouts => "Workouts",
            Metric::Time => "Time",
            Metric::Volume => "Volume",
        }
    }

    /// The value of a bar: workouts, minutes or kg.
    fn value(self, total: &PeriodTotal) -> f64 {
        match self {
            Metric::Workouts => f64::from(total.workouts),
            Metric::Time => (total.duration_ms.max(0) / 60_000) as f64,
            Metric::Volume => total.volume.map_or(0.0, |g| ((g + 500) / 1000) as f64),
        }
    }

    /// A bar value as text, in the unit of the metric.
    fn value_text(self, value: f64) -> String {
        match self {
            Metric::Workouts => format!("{value:.0}"),
            Metric::Time => format!("{value:.0}{NBSP}min"),
            Metric::Volume => format!("{}{NBSP}kg", thousands(value as u64)),
        }
    }

    /// A bar value in at most four characters, for the top of its column.
    fn short_text(self, value: f64) -> String {
        match self {
            Metric::Volume if value >= 9_950.0 => format!("{:.0}k", value / 1000.0),
            Metric::Volume if value >= 1_000.0 => format!("{:.1}k", value / 1000.0),
            _ => format!("{value:.0}"),
        }
    }

    /// The total of a period as text.
    fn total_text(self, total: &PeriodTotal) -> String {
        match self {
            Metric::Workouts => workouts_text(total.workouts),
            Metric::Time => duration_text(total.duration_ms),
            Metric::Volume => total
                .volume
                .map_or_else(|| "no weights".to_string(), volume_text),
        }
    }
}

/// How `current` differs from `previous` as an arrow direction and the size of the difference.
fn compare(current: i64, previous: i64) -> (Trend, i64) {
    match current.cmp(&previous) {
        std::cmp::Ordering::Greater => (Trend::Up, current - previous),
        std::cmp::Ordering::Less => (Trend::Down, previous - current),
        std::cmp::Ordering::Equal => (Trend::Flat, 0),
    }
}

/// `1 vs week before`, `same as week before`.
fn change_line(trend: Trend, size: String, kind: PeriodKind) -> String {
    match trend {
        Trend::Flat => format!("same as {} before", unit_word(kind)),
        _ => format!("{size} vs {} before", unit_word(kind)),
    }
}

/// The sentence a screen reader gets for the bars.
fn bar_summary(metric: Metric, kind: PeriodKind, periods: &[Period], values: &[f64]) -> String {
    let (Some(first), Some(last)) = (periods.first(), periods.last()) else {
        return String::new();
    };
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(0.0, f64::max);
    format!(
        "{} per {}, {} {}s from {} to {}, {} to {}",
        metric.name(),
        unit_word(kind),
        periods.len(),
        unit_word(kind),
        day_text(first.first, false),
        day_text(last.last(), false),
        metric.value_text(if low.is_finite() { low } else { 0.0 }),
        metric.value_text(high),
    )
}

/// The days of the calendar: the period's days, a month padded to whole Monday-first weeks.
fn grid_days(period: Period) -> Vec<Day> {
    let start = Period::of(PeriodKind::Week, period.first).first;
    let end = plus(Period::of(PeriodKind::Week, period.last()).first, 6);
    (start.0..=end.0).map(Day).collect()
}

/// The bars end with `end` while `selected` is among them, else with `selected`.
fn window_end(end: Period, selected: Period) -> Period {
    if periods_back(end, BARS).contains(&selected) {
        end
    } else {
        selected
    }
}

/// One person and their finished workouts.
struct PersonFacts {
    person: Person,
    facts: Vec<WorkoutFacts>,
    /// Every new best of the person, oldest first.
    events: Vec<BestEvent>,
}

/// What Trends reads once.
struct Loaded {
    people: Vec<PersonFacts>,
    sets: Vec<LoggedSet>,
    exercises: Vec<Exercise>,
    own_muscles: Vec<MuscleGroup>,
}

async fn load(state: &AppState) -> Loaded {
    let workouts: Vec<Workout> = state
        .repository::<Workout>()
        .list()
        .await
        .unwrap_or_default();
    let sets: Vec<LoggedSet> = state
        .repository::<LoggedSet>()
        .list()
        .await
        .unwrap_or_default();
    let exercises: Vec<Exercise> = state
        .repository::<Exercise>()
        .list()
        .await
        .unwrap_or_default();
    let own_muscles: Vec<MuscleGroup> = state
        .repository::<MuscleGroup>()
        .list()
        .await
        .unwrap_or_default();
    let people = state.people().list().await.unwrap_or_default();
    let people = people
        .into_iter()
        .filter_map(|person| {
            let facts = workout_facts(&person.meta.id, &workouts, &sets, &exercises, &local_day);
            let events = best_events(&person.meta.id, &workouts, &sets, &exercises);
            (!facts.is_empty()).then_some(PersonFacts {
                person,
                facts,
                events,
            })
        })
        .collect();
    Loaded {
        people,
        sets,
        exercises,
        own_muscles,
    }
}

/// The calendar cells of `period`.
pub(super) fn calendar_cells(
    period: Period,
    today: Day,
    facts: &[WorkoutFacts],
    on_day: Callback<Day>,
) -> Vec<CalendarCell> {
    grid_days(period)
        .into_iter()
        .map(|day| {
            let inside = period.contains(day);
            let count = if inside {
                facts.iter().filter(|f| f.day == day).count()
            } else {
                0
            };
            let mut label = day_text(day, true);
            if count > 0 {
                label = format!("{label}, {}", workouts_text(count as u32));
            }
            if day == today {
                label.push_str(", today");
            }
            CalendarCell {
                text: day.ymd().2.to_string(),
                marked: count > 0,
                ring: day == today,
                muted: !inside || day > today,
                label,
                on_press: (count > 0).then(|| Callback::new(move |()| on_day.run(day))),
            }
        })
        .collect()
}

/// Lists the workouts of a day, so that one of them can be opened for `person`.
pub(super) fn day_dialog(
    day: Day,
    facts: &[WorkoutFacts],
    person: Option<RecordId>,
    open_day: RwSignal<Option<Day>>,
) -> impl IntoView + use<> {
    let rows = facts
        .iter()
        .filter(|f| f.day == day)
        .map(|f| {
            let title = format!(
                "{} \u{b7} {}",
                clock_time(f.started_at),
                duration_text(f.duration_ms)
            );
            let id: RecordId = f.workout.clone();
            let who = person.clone();
            view! {
                <Button
                    label=title
                    variant=ButtonVariant::Tonal
                    on_press=Callback::new(move |()| {
                        open_day.set(None);
                        open_detail(who.clone(), id.clone());
                    })
                />
            }
        })
        .collect_view();
    view! {
        <Dialog
            title=day_text(day, true)
            actions=vec![
                DialogAction::new(
                    "Close",
                    ButtonVariant::Plain,
                    Callback::new(move |()| open_day.set(None)),
                ),
            ]
        >
            <Stack gap=Gap::Small>{rows}</Stack>
        </Dialog>
    }
}

/// The Trends screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let today = local_day(state.clock.now());
    let data: RwSignal<Option<Rc<Loaded>>, LocalStorage> = RwSignal::new_local(None);
    let person = RwSignal::new(0_usize);
    let kind = RwSignal::new(PeriodKind::Week);
    let selected = RwSignal::new(Period::of(PeriodKind::Week, today));
    let end = RwSignal::new(Period::of(PeriodKind::Week, today));
    let metric = RwSignal::new(Metric::Workouts);
    let open_day: RwSignal<Option<Day>> = RwSignal::new(None);
    let bests_open = RwSignal::new(false);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let loaded = load(&state).await;
            let wanted = chosen_person().or_else(|| {
                state
                    .active_person
                    .get_untracked()
                    .map(|p| p.meta.id.clone())
            });
            if let Some(i) =
                wanted.and_then(|id| loaded.people.iter().position(|p| p.person.meta.id == id))
            {
                person.try_set(i);
            }
            data.try_set(Some(Rc::new(loaded)));
        });
    }
    let reset = move |new_kind: PeriodKind| {
        let current = Period::of(new_kind, today);
        kind.set(new_kind);
        selected.set(current);
        end.set(current);
    };
    let content = move || {
        let Some(data) = data.get() else {
            return view! {
                <Stack gap=Gap::Large>
                    <PageTitle title="Trends" />
                    <Text>"Loading"</Text>
                </Stack>
            }
            .into_any();
        };
        let Some(entry) = data
            .people
            .get(person.get().min(data.people.len().saturating_sub(1)))
        else {
            return view! {
                <Stack gap=Gap::Large>
                    <PageTitle title="Trends" />
                    <EmptyState title="No workouts yet" text="Finished workouts show up here." />
                </Stack>
            }
            .into_any();
        };
        let facts = &entry.facts;
        let person_id = entry.person.meta.id.clone();
        let chooser = (data.people.len() > 1).then(|| {
            let names: Vec<String> = data.people.iter().map(|p| p.person.name.clone()).collect();
            view! {
                <Choice
                    options=Signal::stored(names)
                    selected=Signal::derive(move || Some(person.get()))
                    on_select=Callback::new(move |i| {
                        person.set(i);
                        reset(kind.get_untracked());
                    })
                />
            }
        });
        let kind_now = kind.get();
        let kind_chooser = view! {
            <Choice
                options=Signal::stored(vec!["Week".to_string(), "Month".to_string()])
                selected=Signal::derive(move || {
                    Some(usize::from(kind.get() == PeriodKind::Month))
                })
                on_select=Callback::new(move |i| {
                    reset(if i == 1 { PeriodKind::Month } else { PeriodKind::Week });
                })
            />
        };
        let current = Period::of(kind_now, today);
        let sel = selected.get();
        let first_period = Period::of(kind_now, facts[0].day);
        let can_prev = sel.first > first_period.first;
        let can_next = sel.first < current.first;
        let nav = view! {
            <StepNav
                label=Signal::stored(period_label(sel))
                on_prev=Callback::new(move |()| {
                    let p = selected.get_untracked().prev();
                    end.set(window_end(end.get_untracked(), p));
                    selected.set(p);
                })
                on_next=Callback::new(move |()| {
                    let p = selected.get_untracked().next();
                    end.set(window_end(end.get_untracked(), p));
                    selected.set(p);
                })
                can_prev=can_prev
                can_next=can_next
            />
        };
        // Calendar.
        let header: Vec<String> = ["M", "T", "W", "T", "F", "S", "S"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let day_facts: Vec<(Day, RecordId)> =
            facts.iter().map(|f| (f.day, f.workout.clone())).collect();
        let tap_person = person_id.clone();
        let cells = calendar_cells(
            sel,
            today,
            facts,
            Callback::new(move |day| {
                let mut mine = day_facts.iter().filter(|(d, _)| *d == day);
                match (mine.next(), mine.next()) {
                    (Some((_, id)), None) => open_detail(Some(tap_person.clone()), id.clone()),
                    _ => open_day.set(Some(day)),
                }
            }),
        );
        // Headline.
        let total = totals(facts, sel);
        let previous = totals(facts, sel.prev());
        let is_current = sel.first == current.first;
        let (workouts_change, time_change) = if is_current {
            (None, None)
        } else {
            let (wt, wn) = compare(i64::from(total.workouts), i64::from(previous.workouts));
            let (tt, tn) = compare(total.duration_ms / 60_000, previous.duration_ms / 60_000);
            (
                Some((wt, change_line(wt, wn.to_string(), kind_now))),
                Some((tt, change_line(tt, duration_text(tn * 60_000), kind_now))),
            )
        };
        let stat =
            |value: String, label: &'static str, change: Option<(Trend, String)>| match change {
                Some((trend, text)) => view! {
                    <Stat value=value label=label change=text trend=trend />
                }
                .into_any(),
                None => view! { <Stat value=value label=label /> }.into_any(),
            };
        let headline = view! {
            <StatRow>
                {stat(total.workouts.to_string(), if total.workouts == 1 { "workout" } else { "workouts" }, workouts_change)}
                {stat(duration_text(total.duration_ms), "time", time_change)}
            </StatRow>
        };
        let empty = (total.workouts == 0).then(|| {
            view! {
                <Text variant=TextVariant::Caption>
                    {format!("No workouts this {}.", unit_word(kind_now))}
                </Text>
            }
        });
        // Cardio.
        let cardio = (total.cardio_ms > 0).then(|| {
            view! {
                <Text>
                    {cardio_line(total.cardio_ms, previous.cardio_ms, kind_now, !is_current)}
                </Text>
            }
        });
        // Muscles and what was left out.
        let person_sets: Vec<LoggedSet> = data
            .sets
            .iter()
            .filter(|s| s.person == person_id && sel.contains(local_day(s.started_at)))
            .cloned()
            .collect();
        let split = muscle_split(&person_sets, &data.exercises);
        let mut muscle_items: Vec<BarItem> = split
            .groups
            .iter()
            .map(|(key, count)| BarItem {
                label: muscle_label(key, &data.own_muscles),
                value: f64::from(*count),
                value_label: format!("{count} {}", if *count == 1 { "set" } else { "sets" }),
            })
            .collect();
        if split.not_set > 0 {
            muscle_items.push(BarItem {
                label: "Not set".to_string(),
                value: f64::from(split.not_set),
                value_label: format!(
                    "{} {}",
                    split.not_set,
                    if split.not_set == 1 { "set" } else { "sets" }
                ),
            });
        }
        let muscle_summary = format!(
            "Sets per muscle group: {}",
            muscle_items
                .iter()
                .map(|i| format!("{} {}", i.label, i.value_label))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let muscles = (!muscle_items.is_empty()).then(|| {
            view! {
                <Stack gap=Gap::Small>
                    <Text variant=TextVariant::Caption>"Muscles"</Text>
                    <BarList items=Signal::stored(muscle_items) summary=muscle_summary />
                </Stack>
            }
        });
        let left_out = if is_current {
            Vec::new()
        } else {
            let own_sets: Vec<LoggedSet> = data
                .sets
                .iter()
                .filter(|s| s.person == person_id)
                .cloned()
                .collect();
            not_trained(&person_id, &own_sets, &data.exercises, sel, &local_day, 4)
        };
        let not_trained_view = (!left_out.is_empty()).then(|| {
            let names: Vec<String> = left_out
                .iter()
                .map(|k| muscle_label(k, &data.own_muscles))
                .collect();
            view! { <Text>{not_trained_line(&names)}</Text> }
        });
        // Bars.
        let periods = periods_back(window_end(end.get(), sel), BARS);
        let totals_all: Vec<PeriodTotal> = periods.iter().map(|p| totals(facts, *p)).collect();
        let has_volume = totals_all.iter().any(|t| t.volume.is_some());
        let shown = match metric.get() {
            Metric::Volume if !has_volume => Metric::Workouts,
            m => m,
        };
        let values: Vec<f64> = totals_all.iter().map(|t| shown.value(t)).collect();
        let numbers: Vec<String> = values.iter().map(|v| shown.short_text(*v)).collect();
        let bars: Vec<Bar> = periods
            .iter()
            .zip(&values)
            .map(|(p, v)| Bar {
                value: *v,
                selected: p.first == sel.first,
                partial: p.first == current.first,
            })
            .collect();
        let caption_of = if is_current {
            format!("This {}", unit_word(kind_now))
        } else {
            period_label(sel)
        };
        let caption = format!("{caption_of}: {}", shown.total_text(&total));
        let x_labels = (
            bar_label(periods[0]),
            bar_label(*periods.last().unwrap_or(&periods[0])),
        );
        let summary = bar_summary(shown, kind_now, &periods, &values);
        let mut metric_names = vec![Metric::Workouts, Metric::Time];
        if has_volume {
            metric_names.push(Metric::Volume);
        }
        let names: Vec<String> = metric_names.iter().map(|m| m.name().to_string()).collect();
        let metric_chooser = view! {
            <Choice
                options=Signal::stored(names)
                selected=Signal::derive(move || {
                    metric_names.iter().position(|m| *m == shown)
                })
                on_select=Callback::new(move |i| {
                    metric.set(match i {
                        0 => Metric::Workouts,
                        1 => Metric::Time,
                        _ => Metric::Volume,
                    });
                })
            />
        };
        let bar_periods = periods.clone();
        // New bests of the period.
        let bests: Vec<&BestEvent> = entry
            .events
            .iter()
            .filter(|e| sel.contains(local_day(e.at)))
            .collect();
        let bests_view = (!bests.is_empty()).then(|| {
            let rows: Vec<Vec<String>> = bests
                .iter()
                .map(|e| {
                    let exercise = data.exercises.iter().find(|x| x.meta.id == e.exercise);
                    let best = exercise
                        .zip(data.sets.iter().find(|s| s.meta.id == e.set))
                        .map(|(x, set)| format!("\u{2605} {}", set_text(set, x.measure)))
                        .unwrap_or_default();
                    vec![
                        day_text(local_day(e.at), false),
                        exercise.map_or_else(String::new, |x| x.name.clone()),
                        best,
                    ]
                })
                .collect();
            let workouts: Vec<RecordId> = bests.iter().map(|e| e.workout.clone()).collect();
            let who = person_id.clone();
            let label = format!("New bests ({})", bests.len());
            view! {
                <Disclosure label=label open=bests_open>
                    {
                        let rows = rows.clone();
                        let workouts = workouts.clone();
                        let who = who.clone();
                        view! {
                            <Table
                                columns=vec![
                                    TableColumn { title: "Date".to_string(), numeric: false },
                                    TableColumn { title: "Exercise".to_string(), numeric: false },
                                    TableColumn { title: "Best".to_string(), numeric: false },
                                ]
                                rows=Signal::stored(rows)
                                on_row=Callback::new(move |i: usize| {
                                    if let Some(id) = workouts.get(i) {
                                        open_detail(Some(who.clone()), id.clone());
                                    }
                                })
                            />
                        }
                    }
                </Disclosure>
            }
        });
        let chart = view! {
            <Stack gap=Gap::Small>
                <Text variant=TextVariant::Caption>
                    {format!("Last {BARS} {}s", unit_word(kind_now))}
                </Text>
                <BarChart
                    bars=Signal::stored(bars)
                    values=Signal::stored(numbers)
                    caption=Signal::stored(caption)
                    x_labels=Signal::stored(x_labels)
                    summary=Signal::stored(summary)
                    on_select=Callback::new(move |i: usize| {
                        if let Some(p) = bar_periods.get(i) {
                            selected.set(*p);
                        }
                    })
                />
                {metric_chooser}
            </Stack>
        };
        // A marked day: one workout opens, several are listed.
        let dialog = open_day
            .get()
            .map(|day| day_dialog(day, facts, Some(person_id.clone()), open_day));
        let overline = entry.person.name.clone();
        view! {
            <Stack gap=Gap::Large>
                <PageTitle title="Trends" overline=overline />
                {chooser} {kind_chooser} {nav}
                <CalendarGrid header=header cells=Signal::stored(cells) />
                {headline} {empty} {cardio} {muscles} {not_trained_view} {chart} {bests_view}
                {dialog}
            </Stack>
        }
        .into_any()
    };
    view! {
        <Page scroll=true>{content}</Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn week(y: i32, m: u32, d: u32) -> Period {
        Period::of(PeriodKind::Week, Day::from_ymd(y, m, d))
    }

    #[test]
    fn period_labels_name_the_days() {
        assert_eq!(period_label(week(2026, 12, 16)), "14 \u{2013} 20 Dec 2026");
        assert_eq!(
            period_label(week(2026, 12, 2)),
            "30 Nov \u{2013} 6 Dec 2026"
        );
        assert_eq!(
            period_label(week(2026, 12, 30)),
            "28 Dec 2026 \u{2013} 3 Jan 2027"
        );
        let month = Period::of(PeriodKind::Month, Day::from_ymd(2026, 12, 9));
        assert_eq!(period_label(month), "December 2026");
    }

    #[test]
    fn a_month_is_padded_to_whole_monday_first_weeks() {
        // December 2026 starts on a Tuesday and ends on a Thursday.
        let days = grid_days(Period::of(PeriodKind::Month, Day::from_ymd(2026, 12, 9)));
        assert_eq!(days.len() % 7, 0);
        assert_eq!(days[0], Day::from_ymd(2026, 11, 30));
        assert_eq!(days[0].weekday(), 0);
        assert_eq!(days[days.len() - 1], Day::from_ymd(2027, 1, 3));
        assert_eq!(grid_days(week(2026, 12, 16)).len(), 7);
    }

    #[test]
    fn durations_read_in_hours_and_minutes() {
        assert_eq!(duration_text(45 * 60_000), "45\u{a0}min");
        assert_eq!(duration_text(156 * 60_000), "2\u{a0}h 36\u{a0}min");
        assert_eq!(duration_text(-5), "0\u{a0}min");
    }

    #[test]
    fn changes_name_the_direction_and_the_size() {
        assert_eq!(compare(3, 2), (Trend::Up, 1));
        assert_eq!(compare(1, 4), (Trend::Down, 3));
        assert_eq!(compare(2, 2), (Trend::Flat, 0));
        assert_eq!(
            change_line(Trend::Up, "1".into(), PeriodKind::Week),
            "1 vs week before"
        );
        assert_eq!(
            change_line(Trend::Flat, "0".into(), PeriodKind::Month),
            "same as month before"
        );
    }

    #[test]
    fn the_bars_keep_their_window_while_the_selection_is_inside() {
        let end = week(2026, 12, 16);
        let inside = periods_back(end, BARS)[2];
        assert_eq!(window_end(end, inside), end);
        let outside = periods_back(end, BARS + 1)[0];
        assert_eq!(window_end(end, outside), outside);
    }

    #[test]
    fn the_cardio_line_compares_only_past_periods() {
        let min = 60_000;
        assert_eq!(
            cardio_line(80 * min, 65 * min, PeriodKind::Week, false),
            "Cardio 1\u{a0}h 20\u{a0}min"
        );
        assert_eq!(
            cardio_line(80 * min, 65 * min, PeriodKind::Week, true),
            "Cardio 1\u{a0}h 20\u{a0}min \u{b7} \u{2191} 15\u{a0}min vs week before"
        );
        assert_eq!(
            cardio_line(20 * min, 20 * min, PeriodKind::Month, true),
            "Cardio 20\u{a0}min \u{b7} \u{2192} same as month before"
        );
    }

    #[test]
    fn left_out_muscles_are_listed() {
        let names = vec!["Calves".to_string(), "Hamstrings".to_string()];
        assert_eq!(not_trained_line(&names), "Not trained: Calves, Hamstrings");
        assert_eq!(muscle_label("chest", &[]), "Chest");
        assert_eq!(muscle_label("gone", &[]), "gone");
    }

    #[test]
    fn the_summary_sentence_gives_the_range() {
        let end = week(2026, 12, 16);
        let periods = periods_back(end, BARS);
        let mut values = vec![0.0; BARS];
        values[BARS - 1] = 3.0;
        values[3] = 4.0;
        let text = bar_summary(Metric::Workouts, PeriodKind::Week, &periods, &values);
        assert_eq!(
            text,
            "Workouts per week, 12 weeks from 28 Sep to 20 Dec, 0 to 4"
        );
    }
}
