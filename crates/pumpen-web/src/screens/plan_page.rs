//! Screen `plan page`: what a plan holds, "Start" and "Edit". Task #309.

use leptos::prelude::*;
use pumpen_core::kinds::Measure;
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::RecordId;
use pumpen_core::workout::Workout;
use pumpen_ui::feedback::Banner;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{Button, ButtonVariant, PageTitle, Text};

use super::plan::{self, target_text};
use super::plans::{day_text, start_plan};
use super::trends::local_day;
use crate::nav::{Screen, navigate};
use crate::state::AppState;

/// What the page shows: the plan, its exercises with their targets and the day it was last done.
#[derive(Clone)]
struct Shown {
    plan: Plan,
    rows: Vec<(String, String)>,
    last: Option<String>,
}

async fn load(state: &AppState, id: &RecordId) -> Option<Shown> {
    let plan = state
        .repository::<Plan>()
        .get(id)
        .await
        .ok()
        .flatten()
        .filter(|p| !p.meta.is_deleted())?;
    let exercises = state.exercises().list().await.unwrap_or_default();
    let rows = plan
        .steps
        .iter()
        .map(|step| {
            let exercise = exercises.iter().find(|e| e.meta.id == step.exercise);
            (
                exercise.map_or_else(|| "Unknown exercise".to_string(), |e| e.name.clone()),
                target_text(step, exercise.map_or(Measure::Weight, |e| e.measure)),
            )
        })
        .collect();
    let today = local_day(state.clock.now());
    let last = state
        .repository::<Workout>()
        .list()
        .await
        .unwrap_or_default()
        .iter()
        .filter(|w| {
            !w.meta.is_deleted() && w.ended_at.is_some() && w.plan.as_ref() == Some(&plan.meta.id)
        })
        .map(|w| w.started_at)
        .max()
        .map(|at| day_text(local_day(at), today));
    Some(Shown { plan, rows, last })
}

/// The page of one plan.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let id = match use_context::<crate::nav::Nav>().map(|n| n.screen().get_untracked()) {
        Some(Screen::Plan(id)) => id,
        _ => RecordId::new(""),
    };
    // `None` while loading, `Some(None)` when there is no such plan.
    let shown = RwSignal::new(None::<Option<Shown>>);
    let message = RwSignal::new(None::<String>);
    let starting = RwSignal::new(false);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            shown.try_set(Some(load(&state, &id).await));
        });
    }
    let body = move || match shown.get() {
        None => view! { <Text>"Loading"</Text> }.into_any(),
        Some(None) => view! { <Text>"This plan does not exist any more."</Text> }.into_any(),
        Some(Some(Shown { plan, rows, last })) => {
            let trained = last.map_or_else(
                || "Not trained yet".to_string(),
                |day| format!("Last trained: {day}"),
            );
            let empty = rows.is_empty();
            let edit = {
                let (state, plan) = (state.clone(), plan.clone());
                Callback::new(move |()| {
                    plan::start_with(&state, plan.clone());
                    navigate(Screen::PlanWizard);
                })
            };
            let rows = rows
                .into_iter()
                .map(|(name, target)| {
                    view! {
                        <MenuRow
                            wrap=true
                            title=name
                            value=Signal::stored(target)
                            chevron=false
                            on_press=Callback::new(move |()| edit.run(()))
                        />
                    }
                })
                .collect_view();
            let start = {
                let (state, id) = (state.clone(), plan.meta.id.clone());
                Callback::new(move |()| {
                    if starting.get_untracked() {
                        return;
                    }
                    starting.set(true);
                    let (state, id) = (state.clone(), id.clone());
                    wasm_bindgen_futures::spawn_local(async move {
                        if let Err(e) = start_plan(&state, &id).await {
                            message.try_set(Some(e));
                            starting.try_set(false);
                        }
                    });
                })
            };
            let buttons = if empty {
                view! { <Button label="Add exercises" large=true on_press=edit /> }.into_any()
            } else {
                view! {
                    <Button label="Start" large=true on_press=start />
                    <Button label="Edit" variant=ButtonVariant::Tonal on_press=edit />
                }
                .into_any()
            };
            view! {
                <PageTitle title=plan.name.clone() overline=trained />
                {(!empty).then(|| view! { <MenuGroup>{rows}</MenuGroup> })}
                <Stack>{buttons}</Stack>
            }
            .into_any()
        }
    };
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                {move || message.get().map(|m| view! { <Banner message=m /> })}
                {body}
            </Stack>
        </Page>
    }
}
