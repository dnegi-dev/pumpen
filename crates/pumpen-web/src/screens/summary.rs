//! Screen `summary` (task #201): what each person did in a finished workout.
//!
//! The screen opens right after a workout is finished. `WorkoutSummary` is the view itself, so
//! the history detail can show the same thing for an older workout. Numbers come from
//! `pumpen_core::stats`; this file only chooses the words.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::Gym;
use pumpen_core::kinds::Measure;
use pumpen_core::logging::Set as LoggedSet;
use pumpen_core::person::Person;
use pumpen_core::plan::Plan;
use pumpen_core::ports::Repository;
use pumpen_core::record::{RecordId, Timestamp};
use pumpen_core::stats::{
    Change, Comparison, PersonSummary, Total, bests, compare, previous_workout, summarize,
};
use pumpen_core::weights::format_kg_exact;
use pumpen_core::workout::{Skip, Workout};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::chart::Stat;
use pumpen_ui::feedback::Banner;
use pumpen_ui::input::Choice;
use pumpen_ui::layout::{Gap, Page, Row, Stack};
use pumpen_ui::menu::{Disclosure, MenuGroup, MenuRow};
use pumpen_ui::text::{Heading, PageTitle, Text, TextVariant};

use crate::nav::{Nav, Screen, replace, use_bar};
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
fn date_text(at: Timestamp, with_weekday: bool) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    short_date(
        date.get_day(),
        date.get_date(),
        date.get_month(),
        with_weekday,
    )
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
fn minutes_text(ms: i64) -> String {
    format!("{} min", ms.max(0) / 60_000)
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

/// One exercise of a person: the rows under its name.
#[derive(Clone)]
struct ExerciseView {
    name: String,
    /// The best set (with "★ Best" before it when it is a new best) and the total.
    best: String,
    total: String,
    /// The change against last time, when there is a comparison.
    change: Option<String>,
}

/// Everything one person sees.
#[derive(Clone)]
struct PersonView {
    name: String,
    headline: Option<String>,
    volume: Option<String>,
    facts: String,
    exercises: Vec<ExerciseView>,
}

/// What the screen reads once.
#[derive(Clone)]
struct Loaded {
    workout: Workout,
    people: Vec<Person>,
    exercises: Vec<Exercise>,
    plan: Option<Plan>,
    gym_name: String,
    sets: Vec<LoggedSet>,
    skips: Vec<Skip>,
    workouts: Vec<Workout>,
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
        workout,
        plan,
        gym_name,
    })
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
            let mut new_bests = 0;
            let mut first_times = 0;
            let exercises = summary
                .lines
                .iter()
                .map(|line| {
                    let found = bests(&id, &line.exercise, line.measure, &this_sets, &earlier);
                    let has_earlier = earlier
                        .iter()
                        .any(|s| s.person == id && s.exercise == line.exercise);
                    if !found.is_empty() {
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
                        best: if found.is_empty() {
                            text
                        } else {
                            format!("\u{2605} Best {text}")
                        },
                        total: total_text(line.total),
                        change,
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
                name,
                headline: headline_text(new_bests, first_times),
                volume,
                facts: facts_text(&summary),
                exercises,
            };
            (id, view)
        })
        .collect()
}

/// The summary of a finished workout. With `person`, that person is shown first.
#[component]
pub fn WorkoutSummary(
    workout: RecordId,
    #[prop(optional)] person: Option<RecordId>,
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
    let selected = RwSignal::new(0_usize);
    let open = RwSignal::new(false);
    move || match data.get() {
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
            summary_view(&loaded, views, selected, open)
        }
    }
}

fn summary_view(
    data: &Loaded,
    views: Vec<(RecordId, PersonView)>,
    selected: RwSignal<usize>,
    open: RwSignal<bool>,
) -> AnyView {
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
        let headline = view
            .headline
            .map(|text| view! { <Heading level=2>{text}</Heading> });
        let volume = view
            .volume
            .map(|text| view! { <Text variant=TextVariant::Large>{text}</Text> });
        Some(view! {
            <Stack>
                {headline} {volume} <Text>{view.facts}</Text>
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
                            view! {
                                <MenuGroup header=e.name>
                                    <MenuRow
                                        title=e.best
                                        value=Signal::stored(e.total)
                                        chevron=false
                                        on_press=Callback::new(|()| {})
                                    />
                                    {change}
                                </MenuGroup>
                            }
                        })
                        .collect_view()}
                </Disclosure>
            </Stack>
        })
    };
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
            {chooser} {body}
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
}
