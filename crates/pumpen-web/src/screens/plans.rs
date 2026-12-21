//! Screen `plans`. Task #145.
//!
//! The saved plans, by name, each with its number of exercises. A row opens the plan in the
//! wizard; Next "New plan" opens an empty wizard.

use leptos::prelude::*;
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::week_template::TEMPLATES;
use pumpen_core::workout_type::{WorkoutType, type_name};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::card::EmptyState;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::swipe_row::SwipeRow;
use pumpen_ui::text::{ButtonVariant, PageTitle, Text};

use super::{plan, workout_types};
use crate::nav::{Screen, history_back, navigate, show_toast, use_bar};
use crate::state::AppState;

/// "1 exercise" or "5 exercises".
fn exercise_count(count: usize) -> String {
    if count == 1 {
        "1 exercise".to_string()
    } else {
        format!("{count} exercises")
    }
}

/// The summary of a plan row: the type, when it has one, and the number of exercises.
fn row_summary(count: usize, type_name: Option<&str>) -> String {
    match type_name {
        Some(name) => format!("{name} \u{b7} {}", exercise_count(count)),
        None => exercise_count(count),
    }
}

/// The plans by name, ignoring case.
fn sorted(mut plans: Vec<Plan>) -> Vec<Plan> {
    plans.sort_by_key(|p| p.name.to_lowercase());
    plans
}

/// The Plans screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let plans: RwSignal<Option<Vec<Plan>>> = RwSignal::new(None);
    let error = RwSignal::new(None::<String>);
    let own_types: RwSignal<Vec<WorkoutType>> = RwSignal::new(Vec::new());
    // The plan a swipe asked to delete; nothing is deleted before the dialog is confirmed.
    let deleting = RwSignal::new(None::<Plan>);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            own_types.set(workout_types::load(&state).await);
        });
    }
    let delete_state = state.clone();
    wasm_bindgen_futures::spawn_local(async move {
        match state.repository::<Plan>().list().await {
            Ok(list) => plans.set(Some(sorted(list))),
            Err(e) => {
                error.set(Some(format!("Could not read plans: {e}")));
                plans.set(Some(Vec::new()));
            }
        }
    });
    let new_plan = Callback::new(|()| {
        plan::start_new();
        navigate(Screen::PlanWizard);
    });
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(move || Some(BarAction::new("New plan", new_plan))),
    );
    let delete_dialog = move || {
        let target = deleting.get()?;
        let confirm = {
            let state = delete_state.clone();
            let target = target.clone();
            Callback::new(move |()| {
                deleting.set(None);
                let (state, id) = (state.clone(), target.meta.id.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    let now = state.clock.now();
                    match state.repository::<Plan>().soft_delete(&id, now).await {
                        Ok(()) => {
                            plans.update(|list| {
                                if let Some(list) = list {
                                    list.retain(|p| p.meta.id != id);
                                }
                            });
                            show_toast("Plan deleted");
                        }
                        Err(e) => error.set(Some(format!("Could not delete: {e}"))),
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
    };
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="Plans" />
                {move || error.get().map(|message| view! { <Banner message=message /> })}
                <MenuGroup>
                    <MenuRow
                        title="Week plan templates"
                        icon=IconName::List
                        value=Signal::stored(format!("{} templates", TEMPLATES.len()))
                        on_press=Callback::new(|()| navigate(Screen::WeekTemplates))
                    />
                </MenuGroup>
                {move || match plans.get() {
                    None => view! { <Text>"Loading"</Text> }.into_any(),
                    Some(list) if list.is_empty() => view! {
                        <EmptyState
                            title="No plans yet"
                            text="A plan lists the exercises of one workout. Tap New plan to build your first."
                        />
                    }
                    .into_any(),
                    Some(list) => {
                        let rows = list
                            .into_iter()
                            .map(|saved| {
                                let value = own_types.with(|own| {
                                    let name = saved
                                        .workout_type
                                        .as_deref()
                                        .and_then(|key| type_name(key, own));
                                    row_summary(saved.steps.len(), name)
                                });
                                let title = saved.name.clone();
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
                                        <MenuRow
                                            title=title
                                            value=Signal::stored(value)
                                            on_press=Callback::new(move |()| {
                                                plan::start_with(saved.clone());
                                                navigate(Screen::PlanWizard);
                                            })
                                        />
                                    </SwipeRow>
                                }
                            })
                            .collect_view();
                        view! { <MenuGroup>{rows}</MenuGroup> }.into_any()
                    }
                }}
                {delete_dialog}
            </Stack>
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::plan::PlanStep;
    use pumpen_core::record::{RecordId, RecordMeta, Timestamp};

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
                })
                .collect(),
        }
    }

    #[test]
    fn the_count_reads_in_the_singular_and_plural() {
        assert_eq!(exercise_count(0), "0 exercises");
        assert_eq!(exercise_count(1), "1 exercise");
        assert_eq!(exercise_count(5), "5 exercises");
    }

    #[test]
    fn the_row_summary_leads_with_the_type() {
        assert_eq!(row_summary(5, None), "5 exercises");
        assert_eq!(row_summary(1, Some("Push")), "Push \u{b7} 1 exercise");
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
