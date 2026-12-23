//! Screens `history` and `workout detail` (task #202).
//!
//! History lists the finished workouts by month, newest first, optionally of one person; a
//! running workout is the first row. A row opens the detail, which is the summary view of the
//! workout with the sets that can be fixed and a way to remove the workout.

use std::cell::RefCell;
use std::collections::HashMap;

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::logging::Set as LoggedSet;
use pumpen_core::person::{Person, initials};
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::{RecordId, Timestamp};
use pumpen_core::stats::{HistoryRow, best_events, history_rows};
use pumpen_core::trends::{Period, PeriodKind};
use pumpen_core::workout::Workout;
use pumpen_ui::card::EmptyState;
use pumpen_ui::input::Choice;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{PageTitle, Text};

use super::summary::{WorkoutSummary, date_text, minutes_text};
use super::trends::{duration_text, local_day};
use crate::nav::{Nav, Screen, navigate};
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

/// A running number of the month, so months compare and count.
fn month_number((year, month): (u32, u32)) -> i64 {
    i64::from(year) * 12 + i64::from(month)
}

/// `December 2026`.
fn month_label((year, month): (u32, u32)) -> String {
    format!("{} {year}", MONTHS[month as usize % 12])
}

/// How many months, the current one included, are shown before "Show older".
const MONTHS_SHOWN: i64 = 3;

/// Whether a workout of `month` is shown at first, `now_month` being the current month.
fn is_recent(month: i64, now_month: i64) -> bool {
    month > now_month - MONTHS_SHOWN
}

/// `3 this week`, `1 this week`, `None this week`.
fn week_count_text(count: usize) -> String {
    if count == 0 {
        "None this week".to_string()
    } else {
        format!("{count} this week")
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

/// What History reads once.
#[derive(Clone)]
struct Loaded {
    workouts: Vec<Workout>,
    sets: Vec<LoggedSet>,
    plans: Vec<Plan>,
    people: Vec<Person>,
    /// The people who set a best in a workout, one entry per best.
    bests: HashMap<RecordId, Vec<RecordId>>,
}

async fn load(state: &AppState) -> Loaded {
    #[cfg(debug_assertions)]
    web_sys::console::time_with_label("history load");
    let workouts: Vec<Workout> = state
        .repository::<Workout>()
        .list()
        .await
        .unwrap_or_default();
    let loaded_sets: Vec<LoggedSet> = state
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
    let bests = best_map(&people, &workouts, &loaded_sets, &exercises);
    #[cfg(debug_assertions)]
    web_sys::console::time_end_with_label("history bests");
    let loaded = Loaded {
        workouts,
        sets: loaded_sets,
        plans: state.repository::<Plan>().list().await.unwrap_or_default(),
        people,
        bests,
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

/// One finished workout as a row.
fn row_view(data: &Loaded, row: &HistoryRow, chosen: Option<RecordId>) -> AnyView {
    let mut title = format!(
        "{} \u{b7} {}",
        date_text(row.started_at, true),
        plan_name(&data.plans, row.plan.as_ref())
    );
    // The initials go into the title: a value this wide would be cut off.
    if row.people.len() > 1 {
        let names: Vec<String> = row
            .people
            .iter()
            .map(|id| {
                data.people
                    .iter()
                    .find(|p| &p.meta.id == id)
                    .map_or_else(|| "?".to_string(), |p| initials(&p.name))
            })
            .collect();
        title = format!("{title} \u{b7} {}", names.join(" \u{b7} "));
    }
    let stars = star_count(&data.bests, &row.workout, chosen.as_ref());
    if stars > 0 {
        title = format!("{title} \u{b7} \u{2605} {stars}");
    }
    let value = minutes_text(row.duration_ms);
    let id = row.workout.clone();
    view! {
        <MenuRow
            title=title
            value=Signal::stored(value)
            on_press=Callback::new(move |()| {
                CHOSEN.with(|c| *c.borrow_mut() = chosen.clone());
                navigate(Screen::WorkoutDetail(id.clone()));
            })
        />
    }
    .into_any()
}

/// The month groups of the finished workouts, newest first; with `all` false the older ones
/// wait behind a "Show older" row.
fn groups_view(
    data: &Loaded,
    rows: &[HistoryRow],
    chosen: Option<&RecordId>,
    now_month: i64,
    show_all: RwSignal<bool>,
) -> AnyView {
    let dated: Vec<(i64, &HistoryRow)> = rows
        .iter()
        .map(|r| (month_number(month_of(r.started_at)), r))
        .collect();
    let all = show_all.get();
    let mut groups: Vec<(String, usize, i64, Vec<AnyView>)> = Vec::new();
    let mut last_month = None;
    let mut hidden = false;
    for (month, row) in dated {
        if !all && !is_recent(month, now_month) {
            hidden = true;
            continue;
        }
        if last_month != Some(month) {
            groups.push((month_label(month_of(row.started_at)), 0, 0, Vec::new()));
            last_month = Some(month);
        }
        if let Some((_, count, ms, views)) = groups.last_mut() {
            *count += 1;
            *ms += row.duration_ms;
            views.push(row_view(data, row, chosen.cloned()));
        }
    }
    let groups = groups
        .into_iter()
        .map(|(label, count, ms, views)| {
            view! { <MenuGroup header=month_header(&label, count, ms)>{views}</MenuGroup> }
        })
        .collect_view();
    let older = hidden.then(|| {
        view! {
            <MenuGroup>
                <MenuRow
                    title="Show older"
                    on_press=Callback::new(move |()| show_all.set(true))
                />
            </MenuGroup>
        }
    });
    view! { {groups} {older} }.into_any()
}

/// The History screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let data: RwSignal<Option<Loaded>> = RwSignal::new(None);
    // 0 is everyone, then the people in list order.
    let filter = RwSignal::new(0_usize);
    let show_all = RwSignal::new(false);
    let now = state.clock.now();
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            data.try_set(Some(load(&state).await));
        });
    }
    let content = move || {
        let Some(data) = data.get() else {
            return view! { <Text>"Loading"</Text> }.into_any();
        };
        let people: Vec<&Person> = data.people.iter().collect();
        let chosen = filter
            .get()
            .checked_sub(1)
            .and_then(|i| people.get(i).copied());
        let chosen_id = chosen.map(|p| p.meta.id.clone());
        let rows = history_rows(&data.workouts, &data.sets, chosen_id.as_ref());
        let running: Option<&Workout> = data
            .workouts
            .iter()
            .filter(|w| !w.meta.is_deleted() && w.ended_at.is_none())
            .max_by_key(|w| w.started_at);
        let chooser = (people.len() > 1).then(|| {
            let mut names = vec!["Everyone".to_string()];
            names.extend(people.iter().map(|p| p.name.clone()));
            view! {
                <Choice
                    options=Signal::stored(names)
                    selected=Signal::derive(move || Some(filter.get()))
                    on_select=Callback::new(move |i| {
                        show_all.set(false);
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
        let trends_row = (!rows.is_empty()).then(|| {
            let week = Period::of(PeriodKind::Week, local_day(now));
            let count = rows
                .iter()
                .filter(|r| week.contains(local_day(r.started_at)))
                .count();
            let filter_person = chosen_id.clone();
            view! {
                <MenuGroup>
                    <MenuRow
                        title=format!("Trends \u{b7} {}", week_count_text(count))
                        on_press=Callback::new(move |()| {
                            CHOSEN.with(|c| *c.borrow_mut() = filter_person.clone());
                            navigate(Screen::Trends);
                        })
                    />
                </MenuGroup>
            }
        });
        let body = if rows.is_empty() && running.is_none() {
            match chosen {
                Some(person) => view! {
                    <EmptyState
                        title="No workouts"
                        text=format!("{} has no workouts yet.", person.name)
                    />
                }
                .into_any(),
                None => view! {
                    <EmptyState
                        title="No workouts yet"
                        text="Finished workouts show up here."
                        action_label="Start workout"
                        on_action=Callback::new(|()| navigate(Screen::StartWorkout))
                    />
                }
                .into_any(),
            }
        } else {
            groups_view(
                &data,
                &rows,
                chosen_id.as_ref(),
                month_number(month_of(now)),
                show_all,
            )
        };
        view! {
            <Stack gap=Gap::Large>
                {chooser} {trends_row} {now_row} {body}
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
    fn the_week_count_reads_as_a_sentence() {
        assert_eq!(week_count_text(0), "None this week");
        assert_eq!(week_count_text(1), "1 this week");
        assert_eq!(week_count_text(3), "3 this week");
    }

    #[test]
    fn months_count_up_across_years() {
        assert_eq!(month_number((2026, 11)) + 1, month_number((2027, 0)));
        assert_eq!(month_label((2026, 11)), "December 2026");
        assert_eq!(month_label((2027, 0)), "January 2027");
    }

    #[test]
    fn the_current_and_two_earlier_months_are_shown() {
        let now = month_number((2026, 11));
        assert!(is_recent(month_number((2026, 11)), now));
        assert!(is_recent(month_number((2026, 9)), now));
        assert!(!is_recent(month_number((2026, 8)), now));
        assert!(!is_recent(month_number((2025, 0)), now));
        // Across the turn of the year.
        let january = month_number((2027, 0));
        assert!(is_recent(month_number((2026, 10)), january));
        assert!(!is_recent(month_number((2026, 9)), january));
    }
}
