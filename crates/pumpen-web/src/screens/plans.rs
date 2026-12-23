//! Screen `plans`, the Plans tab. Task #145, rebuilt by task #309.
//!
//! Each plan is a card with its name, its first exercises, whether it is next or when it was
//! last done, and "Start". A tap on the card opens the plan's page; a swipe deletes it. Below
//! the plans are "New plan" and the week plan templates.

use std::collections::HashMap;

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::Gym;
use pumpen_core::logging::AppSettings;
use pumpen_core::machine::Machine;
use pumpen_core::muscle::MuscleGroup;
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::RecordId;
use pumpen_core::today::next_plan;
use pumpen_core::trends::Day;
use pumpen_core::workout::Workout;
use pumpen_ui::card::{ButtonRow, Card, EmptyState, PressCard};
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::swipe_row::SwipeRow;
use pumpen_ui::text::{Button, ButtonVariant, PageTitle, Text};

use super::home::{gym_for, lead_of, selection};
use super::muscle_groups;
use super::plan::{self, exercise_names};
use super::start::{begin, group_in_order, machines_for, preselect_plan};
use super::trends::local_day;
use crate::nav::{Screen, navigate, show_toast};
use crate::state::AppState;

/// How many exercises a card names.
const NAMES_SHOWN: usize = 4;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// "Today", "Yesterday", a weekday within the last week, else "12 Dec".
pub(super) fn day_text(day: Day, today: Day) -> String {
    match today.0 - day.0 {
        0 => "Today".to_string(),
        1 => "Yesterday".to_string(),
        2..=6 => WEEKDAYS[day.weekday() as usize % 7].to_string(),
        _ => {
            let (_, month, date) = day.ymd();
            format!("{date} {}", MONTHS[month as usize - 1])
        }
    }
}

/// The first exercises of a plan, and how many more there are.
fn card_text(plan: &Plan, names: &HashMap<RecordId, String>) -> String {
    let shown = plan.steps.len().min(NAMES_SHOWN);
    let mut text = exercise_names(&plan.steps[..shown], names);
    let more = plan.steps.len() - shown;
    if more > 0 {
        text = format!("{text} and {more} more");
    }
    text
}

/// The plans by name, ignoring case.
fn sorted(mut plans: Vec<Plan>) -> Vec<Plan> {
    plans.sort_by_key(|p| p.name.to_lowercase());
    plans
}

/// Starts the plan `id` at once, like Today: the chosen people, the single or last gym.
/// Without a gym the Start screen opens, which offers to add one.
pub(super) async fn start_plan(state: &AppState, id: &RecordId) -> Result<(), String> {
    let error = |e| format!("Could not read the data: {e}");
    let plan = state
        .repository::<Plan>()
        .get(id)
        .await
        .map_err(error)?
        .ok_or_else(|| "This plan does not exist any more.".to_string())?;
    let people = state.people().list().await.map_err(error)?;
    let gyms: Vec<Gym> = state.gyms().list().await.map_err(error)?;
    let settings = state
        .repository::<AppSettings>()
        .list()
        .await
        .map_err(error)?
        .into_iter()
        .next();
    let last = settings.and_then(|s| s.last_gym);
    let Some(gym) = gym_for(
        &gyms,
        state.single_gym.get_untracked().as_ref(),
        last.as_ref(),
    ) else {
        preselect_plan(Some(plan.meta.id));
        navigate(Screen::StartWorkout);
        return Ok(());
    };
    let active = state.active_person.get_untracked().map(|p| p.meta.id);
    let chosen = selection(&people, &state.today_group.get_untracked(), active.as_ref());
    let group = group_in_order(&people, &chosen);
    if group.is_empty() {
        return Err("Add a person first.".to_string());
    }
    let exercises: Vec<Exercise> = state.exercises().list().await.map_err(error)?;
    let machines = state.repository::<Machine>().list().await.map_err(error)?;
    let fitted = machines_for(&plan, &gym, &exercises, &machines);
    let workout = Workout::start(gym, Some(&plan), &fitted, &group, &state.ids, &state.clock);
    let lead = lead_of(&chosen, active.as_ref());
    let lead = people
        .into_iter()
        .find(|p| Some(&p.meta.id) == lead.as_ref());
    begin(state, workout, lead).await
}

#[derive(Clone, Default)]
struct Loaded {
    plans: Vec<Plan>,
    workouts: Vec<Workout>,
    names: HashMap<RecordId, String>,
    exercises: Vec<Exercise>,
    muscles: Vec<MuscleGroup>,
}

/// The Plans screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let loaded: RwSignal<Option<Loaded>> = RwSignal::new(None);
    let error = RwSignal::new(None::<String>);
    let starting = RwSignal::new(false);
    // The plan a swipe asked to delete; nothing is deleted before the dialog is confirmed.
    let deleting = RwSignal::new(None::<Plan>);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let plans = match state.repository::<Plan>().list().await {
                Ok(list) => sorted(list),
                Err(e) => {
                    error.try_set(Some(format!("Could not read plans: {e}")));
                    Vec::new()
                }
            };
            let workouts = state
                .repository::<Workout>()
                .list()
                .await
                .unwrap_or_default();
            let exercises = state.exercises().list().await.unwrap_or_default();
            let names = exercises
                .iter()
                .map(|e| (e.meta.id.clone(), e.name.clone()))
                .collect();
            let muscles = muscle_groups::load(&state).await;
            loaded.try_set(Some(Loaded {
                plans,
                workouts,
                names,
                exercises,
                muscles,
            }));
        });
    }
    let replacing = RwSignal::new(None::<Option<Plan>>);
    let new_plan = {
        let state = state.clone();
        Callback::new(move |()| plan::edit(&state, None, replacing))
    };
    let delete_dialog = {
        let state = state.clone();
        move || {
            let target = deleting.get()?;
            let confirm = {
                let state = state.clone();
                let target = target.clone();
                Callback::new(move |()| {
                    deleting.set(None);
                    let (state, id) = (state.clone(), target.meta.id.clone());
                    wasm_bindgen_futures::spawn_local(async move {
                        let now = state.clock.now();
                        match state.repository::<Plan>().soft_delete(&id, now).await {
                            Ok(()) => {
                                // Unsaved changes of a deleted plan go with it.
                                state.plan_draft.update(|d| {
                                    if d.as_ref().is_some_and(|d| d.plan.meta.id == id) {
                                        *d = None;
                                    }
                                });
                                loaded.try_update(|l| {
                                    if let Some(l) = l {
                                        l.plans.retain(|p| p.meta.id != id);
                                    }
                                });
                                show_toast("Plan deleted");
                            }
                            Err(e) => {
                                error.try_set(Some(format!("Could not delete: {e}")));
                            }
                        }
                    });
                })
            };
            Some(view! {
                <Dialog
                    title="Delete plan?"
                    actions=vec![
                        DialogAction::new(
                            "Keep",
                            ButtonVariant::Plain,
                            Callback::new(move |()| deleting.set(None)),
                        ),
                        DialogAction::new("Delete", ButtonVariant::Danger, confirm),
                    ]
                >
                    <Text>{format!("{} will be removed from the plan list.", target.name)}</Text>
                </Dialog>
            })
        }
    };
    let cards = {
        let state = state.clone();
        move || {
            let Some(data) = loaded.get() else {
                return view! { <Text>"Loading"</Text> }.into_any();
            };
            if data.plans.is_empty() {
                return view! {
                    <EmptyState
                        title="No plans yet"
                        text="A plan lists the exercises of one workout. Tap New plan to build your first."
                    />
                }
                .into_any();
            }
            let now = state.clock.now();
            let today = local_day(now);
            let next = state
                .active_person
                .get()
                .and_then(|p| next_plan(&p.meta.id, &data.plans, &data.workouts, now));
            let Loaded {
                plans,
                workouts,
                names,
                ..
            } = data;
            plans
                .into_iter()
                .map(|saved| {
                    let id = saved.meta.id.clone();
                    let end = if next.as_ref() == Some(&id) {
                        "Next up".to_string()
                    } else {
                        workouts
                            .iter()
                            .filter(|w| {
                                !w.meta.is_deleted()
                                    && w.ended_at.is_some()
                                    && w.plan.as_ref() == Some(&id)
                            })
                            .map(|w| w.started_at)
                            .max()
                            .map(|at| day_text(local_day(at), today))
                            .unwrap_or_default()
                    };
                    let open = {
                        let id = id.clone();
                        Callback::new(move |()| navigate(Screen::Plan(id.clone())))
                    };
                    let button = if saved.steps.is_empty() {
                        let (state, plan) = (state.clone(), saved.clone());
                        let edit = Callback::new(move |()| {
                            plan::edit(&state, Some(plan.clone()), replacing)
                        });
                        view! {
                            <Button label="Add exercises" variant=ButtonVariant::Tonal on_press=edit />
                        }
                        .into_any()
                    } else {
                        let state = state.clone();
                        let start = Callback::new(move |()| {
                            if starting.get_untracked() {
                                return;
                            }
                            starting.set(true);
                            let (state, id) = (state.clone(), id.clone());
                            wasm_bindgen_futures::spawn_local(async move {
                                if let Err(e) = start_plan(&state, &id).await {
                                    error.try_set(Some(e));
                                    starting.try_set(false);
                                }
                            });
                        });
                        view! {
                            <Button label="Start" variant=ButtonVariant::Tonal on_press=start />
                        }
                        .into_any()
                    };
                    let text = card_text(&saved, &names);
                    let assist = format!("Delete plan {}", saved.name);
                    let to_delete = saved.clone();
                    view! {
                        <SwipeRow
                            label="Delete"
                            assist_label=assist
                            on_swipe=Callback::new(move |()| {
                                deleting.set(Some(to_delete.clone()))
                            })
                        >
                            <PressCard
                                title=saved.name.clone()
                                end=end
                                text=text
                                on_press=open
                            >
                                {button}
                            </PressCard>
                        </SwipeRow>
                    }
                })
                .collect_view()
                .into_any()
        }
    };
    let draft = state.plan_draft;
    let discarding = RwSignal::new(false);
    let unsaved = move || {
        let data = loaded.get()?;
        let plan = draft.with(|d| {
            d.as_ref()
                .filter(|d| d.is_changed())
                .map(|d| d.plan.clone())
        })?;
        let mut name = plan.name.trim().to_string();
        if name.is_empty() {
            name = plan::proposed_name(&plan.steps, &data.exercises, &data.muscles);
        }
        let go_on = Callback::new(|()| navigate(Screen::PlanWizard));
        Some(view! {
            <Card>
                <Text>{format!("Unsaved plan: {name}")}</Text>
                <ButtonRow>
                    <Button label="Continue" on_press=go_on />
                    <Button
                        label="Discard"
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(move |()| discarding.set(true))
                    />
                </ButtonRow>
            </Card>
        })
    };
    let discard_dialog = move || {
        discarding.get().then(|| {
            view! {
                <Dialog
                    title="Discard the unsaved plan?"
                    actions=vec![
                        DialogAction::new(
                            "Keep",
                            ButtonVariant::Plain,
                            Callback::new(move |()| discarding.set(false)),
                        ),
                        DialogAction::new(
                            "Discard",
                            ButtonVariant::Danger,
                            Callback::new(move |()| {
                                discarding.set(false);
                                draft.set(None);
                            }),
                        ),
                    ]
                >
                    <Text>"Its changes are not saved anywhere else."</Text>
                </Dialog>
            }
        })
    };
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="Plans" />
                {move || error.get().map(|message| view! { <Banner message=message /> })}
                {unsaved}
                <Stack>{cards}</Stack>
                <Button label="New plan" large=true on_press=new_plan />
                <MenuGroup>
                    <MenuRow
                        title="Start from a template"
                        icon=IconName::List
                        on_press=Callback::new(|()| navigate(Screen::WeekTemplates))
                    />
                </MenuGroup>
                {delete_dialog}
                {discard_dialog}
                <plan::ReplaceDraft asking=replacing />
            </Stack>
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::plan::PlanStep;
    use pumpen_core::record::{RecordMeta, Timestamp};

    fn plan(name: &str, steps: usize) -> Plan {
        Plan {
            meta: RecordMeta::new(RecordId::new(name), Timestamp(1)),
            name: name.to_string(),
            workout_type: None,
            steps: (0..steps)
                .map(|i| PlanStep {
                    exercise: RecordId::new(format!("e{i}")),
                    machine: None,
                    target_sets: 3,
                    target_reps: 10,
                    target_weight: None,
                    target_seconds: None,
                })
                .collect(),
        }
    }

    #[test]
    fn a_card_names_the_first_exercises_and_counts_the_rest() {
        let names = (0..6)
            .map(|i| (RecordId::new(format!("e{i}")), format!("E{i}")))
            .collect();
        assert_eq!(card_text(&plan("a", 2), &names), "E0, E1");
        assert_eq!(
            card_text(&plan("a", 6), &names),
            "E0, E1, E2, E3 and 2 more"
        );
        assert_eq!(card_text(&plan("a", 0), &names), "");
    }

    #[test]
    fn a_day_is_named_by_how_long_ago_it_was() {
        let today = Day::from_ymd(2026, 12, 23);
        let ago = |n| day_text(Day(today.0 - n), today);
        assert_eq!(ago(0), "Today");
        assert_eq!(ago(1), "Yesterday");
        assert_eq!(ago(3), "Sunday");
        assert_eq!(ago(11), "12 Dec");
    }

    #[test]
    fn plans_are_sorted_by_name_ignoring_case() {
        let names: Vec<_> = sorted(vec![plan("push", 1), plan("Legs", 2), plan("Abs", 1)])
            .into_iter()
            .map(|p| p.name)
            .collect();
        assert_eq!(names, ["Abs", "Legs", "push"]);
    }
}
