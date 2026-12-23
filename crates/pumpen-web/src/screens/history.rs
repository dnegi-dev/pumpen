//! Screens `history` and `workout detail` (task #202).
//!
//! History lists the finished workouts by month, newest first, optionally of one person; a
//! running workout is the first row. A row opens the detail, which is the summary view of the
//! workout with the sets that can be fixed and a way to remove the workout.

use std::cell::RefCell;
use std::collections::HashMap;

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::kinds::Measure;
use pumpen_core::logging::{AppSettings, DEFAULT_WEEKLY_GOAL, Set as LoggedSet};
use pumpen_core::person::{Person, initials};
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::{RecordId, Timestamp};
use pumpen_core::stats::{HistoryRow, Metric, Range, best_events, history_rows, session_points};
use pumpen_core::today::{month_so_far, week_streak};
use pumpen_core::trends::{Day, Period, PeriodKind, WorkoutFacts, trained_days};
use pumpen_core::units::Grams;
use pumpen_core::weights::format_kg_exact;
use pumpen_core::workout::Workout;
use pumpen_ui::card::{Card, EmptyState, SplitText};
use pumpen_ui::display::{CalendarGrid, WeekStrip};
use pumpen_ui::input::Choice;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{PageTitle, Text, TextVariant};

use super::home::{streak_text, week_days, week_text};
use super::summary::{WorkoutSummary, date_text, minutes_text};
use super::trends::{calendar_cells, day_dialog, duration_text, local_day};
use crate::nav::{Nav, Screen, navigate, open_tab};
use crate::state::AppState;

const MONTHS: [&str; 12] = [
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

thread_local! {
    /// The person History is filtered to, for the detail to open with them.
    static CHOSEN: RefCell<Option<RecordId>> = const { RefCell::new(None) };
}

/// The person History is filtered to, for Trends to open with them.
pub(super) fn chosen_person() -> Option<RecordId> {
    CHOSEN.with(|c| c.borrow().clone())
}

/// Opens the detail of a finished workout for `person`.
pub(super) fn open_detail(person: Option<RecordId>, workout: RecordId) {
    CHOSEN.with(|c| *c.borrow_mut() = person);
    navigate(Screen::WorkoutDetail(workout));
}

/// The month of a moment in the phone's time zone as `(year, month index from 0)`.
fn month_of(at: Timestamp) -> (u32, u32) {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(at.0 as f64));
    (date.get_full_year(), date.get_month())
}

/// `December 2026`.
fn month_label((year, month): (u32, u32)) -> String {
    format!("{} {year}", MONTHS[month as usize % 12])
}

/// How many workouts the list shows at first, and how many more each "Show more" adds.
const FIRST_ROWS: usize = 10;
const MORE_ROWS: usize = 20;
/// "Getting stronger" names at most this many exercises, each with at least this many sessions.
const STRONGER_ROWS: usize = 3;
const STRONGER_SESSIONS: usize = 3;

/// "9 workouts in December, 2 more than by this day in November."; `month` counts from 0.
fn month_sentence(now: u32, before: u32, month: u32) -> String {
    let name = MONTHS[month as usize % 12];
    let last = MONTHS[(month as usize + 11) % 12];
    let count = match now {
        0 => format!("No workouts in {name} yet"),
        1 => format!("1 workout in {name}"),
        n => format!("{n} workouts in {name}"),
    };
    match now.cmp(&before) {
        std::cmp::Ordering::Greater if before == 0 => format!("{count}."),
        std::cmp::Ordering::Greater => {
            format!("{count}, {} more than by this day in {last}.", now - before)
        }
        std::cmp::Ordering::Less => format!("{count}. By this day in {last} it was {before}."),
        std::cmp::Ordering::Equal if now == 0 => format!("{count}."),
        std::cmp::Ordering::Equal => format!("{count}, as many as by this day in {last}."),
    }
}

/// An exercise whose best weight rose.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Rise {
    exercise: RecordId,
    name: String,
    first: Grams,
    best: Grams,
}

/// The exercises whose best weight rose the most, in percent of the first session since
/// `since`: at most three, each with three sessions or more.
fn stronger(
    person: &RecordId,
    exercises: &[Exercise],
    sets: &[LoggedSet],
    since: Option<Timestamp>,
) -> Vec<Rise> {
    let mut rises: Vec<(i64, Rise)> = exercises
        .iter()
        .filter(|e| !e.meta.is_deleted() && e.measure == Measure::Weight)
        .filter_map(|e| {
            let points = session_points(person, &e.meta.id, Metric::BestWeight, sets, since);
            if points.len() < STRONGER_SESSIONS {
                return None;
            }
            let first = points[0].value;
            let best = points.iter().map(|p| p.value).max()?;
            let grams = |v: i64| Grams::new(u32::try_from(v).unwrap_or(u32::MAX));
            (first > 0 && best > first).then(|| {
                let percent = (best - first).saturating_mul(10_000) / first;
                let rise = Rise {
                    exercise: e.meta.id.clone(),
                    name: e.name.clone(),
                    first: grams(first),
                    best: grams(best),
                };
                (percent, rise)
            })
        })
        .collect();
    rises.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    rises.into_iter().take(STRONGER_ROWS).map(|r| r.1).collect()
}

/// `Leg press 72.5 \u{2192} 80 kg`.
fn rise_text(rise: &Rise) -> String {
    format!(
        "{} {} \u{2192} {}\u{a0}kg",
        rise.name,
        format_kg_exact(rise.first),
        format_kg_exact(rise.best)
    )
}

/// `2 new bests`, empty without one.
fn bests_text(count: usize) -> String {
    match count {
        0 => String::new(),
        1 => "1 new best".to_string(),
        n => format!("{n} new bests"),
    }
}

/// How many bests each workout holds, per person: `workout -> one person per best`.
fn best_map(
    people: &[Person],
    workouts: &[Workout],
    sets: &[LoggedSet],
    exercises: &[Exercise],
) -> HashMap<RecordId, Vec<RecordId>> {
    let mut map: HashMap<RecordId, Vec<RecordId>> = HashMap::new();
    for person in people {
        for event in best_events(&person.meta.id, workouts, sets, exercises) {
            map.entry(event.workout)
                .or_default()
                .push(person.meta.id.clone());
        }
    }
    map
}

/// The bests of a workout that count for the filter: the chosen person's, else everyone's.
fn star_count(
    bests: &HashMap<RecordId, Vec<RecordId>>,
    workout: &RecordId,
    chosen: Option<&RecordId>,
) -> usize {
    bests.get(workout).map_or(0, |people| {
        people
            .iter()
            .filter(|p| chosen.is_none_or(|c| *p == c))
            .count()
    })
}

/// `December 2026 \u{b7} 9 workouts \u{b7} 7 h 50 min`.
fn month_header(label: &str, workouts: usize, duration_ms: i64) -> String {
    format!(
        "{label} \u{b7} {workouts} {} \u{b7} {}",
        if workouts == 1 { "workout" } else { "workouts" },
        duration_text(duration_ms)
    )
}

/// What the sentence, the week and the calendar need of the listed workouts. The rows have it
/// already, so nothing is summed up again.
fn facts_of(rows: &[HistoryRow]) -> Vec<WorkoutFacts> {
    let mut facts: Vec<WorkoutFacts> = rows
        .iter()
        .filter(|r| r.sets > 0)
        .map(|r| WorkoutFacts {
            workout: r.workout.clone(),
            day: local_day(r.started_at),
            started_at: r.started_at,
            duration_ms: r.duration_ms,
            sets: r.sets as u32,
            volume: None,
            cardio_ms: 0,
        })
        .collect();
    facts.reverse();
    facts
}

/// What Progress reads once.
#[derive(Clone)]
struct Loaded {
    workouts: Vec<Workout>,
    sets: Vec<LoggedSet>,
    plans: Vec<Plan>,
    people: Vec<Person>,
    exercises: Vec<Exercise>,
    /// The people who set a best in a workout, one entry per best.
    bests: HashMap<RecordId, Vec<RecordId>>,
    goal: u8,
}

async fn load(state: &AppState) -> Loaded {
    #[cfg(debug_assertions)]
    web_sys::console::time_with_label("history load");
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
    let people: Vec<Person> = state.people().list().await.unwrap_or_default();
    #[cfg(debug_assertions)]
    web_sys::console::time_with_label("history bests");
    let bests = best_map(&people, &workouts, &sets, &exercises);
    #[cfg(debug_assertions)]
    web_sys::console::time_end_with_label("history bests");
    let goal = state
        .repository::<AppSettings>()
        .list()
        .await
        .unwrap_or_default()
        .first()
        .map_or(DEFAULT_WEEKLY_GOAL, |s| s.weekly_goal);
    let loaded = Loaded {
        workouts,
        sets,
        plans: state.repository::<Plan>().list().await.unwrap_or_default(),
        people,
        exercises,
        bests,
        goal,
    };
    #[cfg(debug_assertions)]
    web_sys::console::time_end_with_label("history load");
    loaded
}

/// The name of the plan, or `Workout` without one.
fn plan_name(plans: &[Plan], plan: Option<&RecordId>) -> String {
    plan.and_then(|id| plans.iter().find(|p| &p.meta.id == id))
        .map_or_else(|| "Workout".to_string(), |p| p.name.clone())
}

/// One finished workout as a row of two lines.
fn row_view(data: &Loaded, row: &HistoryRow, chosen: Option<RecordId>) -> AnyView {
    let title = plan_name(&data.plans, row.plan.as_ref());
    let mut detail = date_text(row.started_at, true);
    if row.people.len() > 1 {
        for id in &row.people {
            let person = data.people.iter().find(|p| &p.meta.id == id);
            let name = person.map_or_else(|| "?".to_string(), |p| initials(&p.name));
            detail = format!("{detail} \u{b7} {name}");
        }
    }
    let reward = bests_text(star_count(&data.bests, &row.workout, chosen.as_ref()));
    let value = minutes_text(row.duration_ms);
    let id = row.workout.clone();
    view! {
        <MenuRow
            title=title
            value=Signal::stored(value)
            detail=detail
            reward=reward
            on_press=Callback::new(move |()| open_detail(chosen.clone(), id.clone()))
        />
    }
    .into_any()
}

/// One month of the list: all its workouts counted, the shown ones as rows.
struct Month {
    month: (u32, u32),
    count: usize,
    duration_ms: i64,
    rows: Vec<AnyView>,
}

/// The first `shown` finished workouts by month, newest first, then "Show more". A month's
/// header counts all of its workouts.
fn list_view(
    data: &Loaded,
    rows: &[HistoryRow],
    chosen: Option<&RecordId>,
    shown: RwSignal<usize>,
) -> AnyView {
    let limit = shown.get();
    let mut groups: Vec<Month> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let month = month_of(row.started_at);
        if groups.last().is_none_or(|g| g.month != month) {
            if i >= limit {
                break;
            }
            groups.push(Month {
                month,
                count: 0,
                duration_ms: 0,
                rows: Vec::new(),
            });
        }
        if let Some(group) = groups.last_mut() {
            group.count += 1;
            group.duration_ms += row.duration_ms;
            if i < limit {
                group.rows.push(row_view(data, row, chosen.cloned()));
            }
        }
    }
    let groups = groups
        .into_iter()
        .map(|g| {
            let header = month_header(&month_label(g.month), g.count, g.duration_ms);
            view! { <MenuGroup header=header>{g.rows}</MenuGroup> }
        })
        .collect_view();
    let more = (rows.len() > limit).then(|| {
        view! {
            <MenuGroup>
                <MenuRow
                    title="Show more"
                    on_press=Callback::new(move |()| shown.update(|n| *n += MORE_ROWS))
                />
            </MenuGroup>
        }
    });
    view! { {groups} {more} }.into_any()
}

/// The week as on Today: the goal, the streak and the seven days.
fn week_card(facts: &[WorkoutFacts], today: Day, goal: u8) -> impl IntoView + use<> {
    let days = trained_days(facts, Period::of(PeriodKind::Week, today));
    let summary = (goal > 0).then(|| {
        (
            week_text(days, goal),
            streak_text(week_streak(facts, today, goal)),
        )
    });
    let label = match &summary {
        Some((week, _)) => week.clone(),
        None => format!("{days} training days this week"),
    };
    let strip = week_days(facts, today);
    view! {
        <Card>
            {summary.map(|(start, end)| view! { <SplitText start=start end=end /> })}
            <WeekStrip days=Signal::stored(strip) label=Signal::stored(label) />
        </Card>
    }
}

/// The History screen, the tab "Progress".
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let data: RwSignal<Option<Loaded>> = RwSignal::new(None);
    // 0 is everyone, then the people in list order.
    let filter = RwSignal::new(0_usize);
    let shown = RwSignal::new(FIRST_ROWS);
    let open_day: RwSignal<Option<Day>> = RwSignal::new(None);
    let now = state.clock.now();
    let today = local_day(now);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let loaded = load(&state).await;
            let active = state
                .active_person
                .get_untracked()
                .and_then(|a| loaded.people.iter().position(|p| p.meta.id == a.meta.id));
            filter.try_set(active.map_or(0, |i| i + 1));
            data.try_set(Some(loaded));
        });
    }
    let content = move || {
        let Some(data) = data.get() else {
            return view! { <Text>"Loading"</Text> }.into_any();
        };
        // A single person needs no choice.
        let index = match data.people.len() {
            1 => Some(0),
            _ => filter.get().checked_sub(1),
        };
        let chosen = index.and_then(|i| data.people.get(i));
        let chosen_id = chosen.map(|p| p.meta.id.clone());
        let rows = history_rows(&data.workouts, &data.sets, chosen_id.as_ref());
        let facts = facts_of(&rows);
        let running: Option<&Workout> = data
            .workouts
            .iter()
            .filter(|w| !w.meta.is_deleted() && w.ended_at.is_none())
            .max_by_key(|w| w.started_at);
        let chooser = (data.people.len() > 1).then(|| {
            let mut names = vec!["Everyone".to_string()];
            names.extend(data.people.iter().map(|p| p.name.clone()));
            view! {
                <Choice
                    options=Signal::stored(names)
                    selected=Signal::derive(move || Some(filter.get()))
                    on_select=Callback::new(move |i| {
                        shown.set(FIRST_ROWS);
                        filter.set(i);
                    })
                />
            }
        });
        let now_row = running.map(|w| {
            let id = w.meta.id.clone();
            let title = format!("Now \u{b7} {}", plan_name(&data.plans, w.plan.as_ref()));
            let value = minutes_text(now.0 - w.started_at.0);
            view! {
                <MenuGroup>
                    <MenuRow
                        title=title
                        value=Signal::stored(value)
                        on_press=Callback::new(move |()| navigate(Screen::Workout(id.clone())))
                    />
                </MenuGroup>
            }
        });
        if rows.is_empty() {
            let text = chosen.map_or_else(
                || "Finished workouts show up here.".to_string(),
                |p| format!("{} has no workouts yet.", p.name),
            );
            return view! {
                <Stack gap=Gap::Large>
                    {chooser} {now_row}
                    <EmptyState
                        title="No workouts yet"
                        text=text
                        action_label="Go to Today"
                        on_action=Callback::new(|()| open_tab(Screen::Home))
                    />
                </Stack>
            }
            .into_any();
        }
        let (this_month, before) = month_so_far(&facts, today);
        let (_, month, _) = today.ymd();
        let sentence = month_sentence(this_month, before, month - 1);
        let week = week_card(&facts, today, data.goal);
        let header: Vec<String> = ["M", "T", "W", "T", "F", "S", "S"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let day_facts = facts.clone();
        let tap_person = chosen_id.clone();
        let cells = calendar_cells(
            Period::of(PeriodKind::Month, today),
            today,
            &facts,
            Callback::new(move |day| {
                let mut mine = day_facts.iter().filter(|f| f.day == day);
                match (mine.next(), mine.next()) {
                    (Some(f), None) => open_detail(tap_person.clone(), f.workout.clone()),
                    _ => open_day.set(Some(day)),
                }
            }),
        );
        let day_list = {
            let facts = facts.clone();
            let person = chosen_id.clone();
            move || {
                open_day
                    .get()
                    .map(|day| day_dialog(day, &facts, person.clone(), open_day))
            }
        };
        let rises = chosen_id.as_ref().map_or_else(Vec::new, |person| {
            stronger(
                person,
                &data.exercises,
                &data.sets,
                Range::Months3.since(now),
            )
        });
        let rising = (!rises.is_empty()).then(|| {
            let rows = rises
                .into_iter()
                .map(|rise| {
                    let title = rise_text(&rise);
                    let exercise = rise.exercise;
                    view! {
                        <MenuRow
                            title=title
                            on_press=Callback::new(move |()| {
                                navigate(Screen::Exercise(exercise.clone()));
                            })
                        />
                    }
                })
                .collect_view();
            view! { <MenuGroup header="Getting stronger">{rows}</MenuGroup> }
        });
        let list = list_view(&data, &rows, chosen_id.as_ref(), shown);
        let trends_person = chosen_id.clone();
        view! {
            <Stack gap=Gap::Large>
                {chooser} {now_row} <Text variant=TextVariant::Large>{sentence}</Text> {week}
                <CalendarGrid header=header cells=Signal::stored(cells) />
                {rising} {list}
                <MenuGroup>
                    <MenuRow
                        title="All charts"
                        on_press=Callback::new(move |()| {
                            CHOSEN.with(|c| *c.borrow_mut() = trends_person.clone());
                            navigate(Screen::Trends);
                        })
                    />
                </MenuGroup>
                {day_list}
            </Stack>
        }
        .into_any()
    };
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="Progress" />
                {content}
            </Stack>
        </Page>
    }
}

/// The detail of one finished workout, with the person chosen in History first.
#[allow(non_snake_case)]
pub fn Detail() -> impl IntoView {
    let id = match expect_context::<Nav>().screen().get_untracked() {
        Screen::WorkoutDetail(id) => id,
        _ => RecordId::new(""),
    };
    let person = CHOSEN.with(|c| c.borrow().clone());
    view! {
        <Page scroll=true>
            <WorkoutSummary workout=id person=person editable=true />
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_month_header_counts_workouts_and_time() {
        assert_eq!(
            month_header("December 2026", 9, 470 * 60_000),
            "December 2026 \u{b7} 9 workouts \u{b7} 7\u{a0}h 50\u{a0}min"
        );
        assert_eq!(
            month_header("May 2026", 1, 50 * 60_000),
            "May 2026 \u{b7} 1 workout \u{b7} 50\u{a0}min"
        );
    }

    #[test]
    fn stars_count_the_bests_of_the_filter() {
        let (w, anna, ben) = (RecordId::new("w"), RecordId::new("a"), RecordId::new("b"));
        let mut bests = HashMap::new();
        bests.insert(w.clone(), vec![anna.clone(), anna.clone(), ben.clone()]);
        assert_eq!(star_count(&bests, &w, None), 3);
        assert_eq!(star_count(&bests, &w, Some(&anna)), 2);
        assert_eq!(star_count(&bests, &w, Some(&ben)), 1);
        assert_eq!(star_count(&bests, &RecordId::new("other"), None), 0);
    }

    #[test]
    fn the_sentence_compares_with_the_same_day_of_the_month_before() {
        assert_eq!(
            month_sentence(9, 7, 11),
            "9 workouts in December, 2 more than by this day in November."
        );
        assert_eq!(
            month_sentence(3, 11, 11),
            "3 workouts in December. By this day in November it was 11."
        );
        assert_eq!(
            month_sentence(0, 2, 0),
            "No workouts in January yet. By this day in December it was 2."
        );
        assert_eq!(month_sentence(1, 0, 0), "1 workout in January.");
        assert_eq!(
            month_sentence(4, 4, 1),
            "4 workouts in February, as many as by this day in January."
        );
    }

    fn set(exercise: &str, session: i64, grams: u32) -> LoggedSet {
        let at = Timestamp(session * 86_400_000);
        LoggedSet {
            meta: pumpen_core::record::RecordMeta::new(
                RecordId::new(format!("{exercise}{session}")),
                at,
            ),
            workout: RecordId::new(format!("w{session}")),
            person: RecordId::new("p"),
            step: RecordId::new("s"),
            exercise: RecordId::new(exercise),
            machine: None,
            reps: Some(10),
            weight: Some(Grams::new(grams)),
            level: None,
            settings: Default::default(),
            started_at: at,
            stopped_at: Some(at),
        }
    }

    fn exercise(id: &str) -> Exercise {
        Exercise {
            meta: pumpen_core::record::RecordMeta::new(RecordId::new(id), Timestamp(0)),
            name: id.to_string(),
            kind: pumpen_core::kinds::ExerciseKind::Machine,
            measure: Measure::Weight,
            aliases: Vec::new(),
            muscles: Vec::new(),
            workout_types: Vec::new(),
        }
    }

    #[test]
    fn only_exercises_that_rose_are_listed() {
        let exercises: Vec<Exercise> = ["press", "leg", "fell", "rare"].map(exercise).into();
        let mut sets = Vec::new();
        for (session, (press, leg, fell)) in [
            (40_000, 72_500, 50_000),
            (42_500, 75_000, 45_000),
            (41_000, 80_000, 40_000),
        ]
        .into_iter()
        .enumerate()
        {
            let session = session as i64;
            sets.push(set("press", session, press));
            sets.push(set("leg", session, leg));
            sets.push(set("fell", session, fell));
        }
        sets.push(set("rare", 0, 10_000));
        sets.push(set("rare", 1, 90_000));
        let rises = stronger(&RecordId::new("p"), &exercises, &sets, None);
        let texts: Vec<String> = rises.iter().map(rise_text).collect();
        assert_eq!(
            texts,
            [
                "leg 72.5 \u{2192} 80\u{a0}kg",
                "press 40 \u{2192} 42.5\u{a0}kg"
            ]
        );
    }

    #[test]
    fn months_count_up_across_years() {
        assert_eq!(month_label((2026, 11)), "December 2026");
        assert_eq!(month_label((2027, 0)), "January 2027");
        assert_eq!(bests_text(0), "");
        assert_eq!(bests_text(2), "2 new bests");
    }
}
