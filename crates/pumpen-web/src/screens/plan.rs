//! Screen `plan`. Owned by task #44.
//!
//! The plan wizard: name, then add exercises (each step identifies a machine with the identify
//! screen and picks one of its exercises), then order and remove, then review and save. The
//! first step also lists the saved plans, to open or delete one. The tap bar moves between
//! steps: Back and Next and, on the last step, Save (ADR 0012).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::machine::Machine;
use pumpen_core::plan::{Plan, PlanStep, add_step, move_step, remove_step, validate};
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::input::{Choice, TextField, ValueField};
use pumpen_ui::layout::{Gap, Page, Row, Stack};
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};
use pumpen_ui::wizard::StepView;

use crate::nav::{IdentifyIntent, Screen, back, navigate, use_bar};
use crate::screens::identify::take_picked_machine;
use crate::state::AppState;

const STEP_TITLES: [&str; 4] = [
    "Name",
    "Add exercises",
    "Order and remove",
    "Review and save",
];
const LAST_STEP: usize = STEP_TITLES.len() - 1;
const DEFAULT_SETS: u32 = 3;
const DEFAULT_REPS: u32 = 10;
const MAX_TARGET: u32 = 99;

/// A machine that was just identified and the targets of the step it will become.
#[derive(Clone)]
struct Pending {
    machine: RecordId,
    machine_name: String,
    options: Vec<(RecordId, String)>,
    chosen: Option<usize>,
    sets: u32,
    reps: u32,
}

/// The plan being built. It outlives the screen while the identify screen is open.
#[derive(Clone)]
struct Draft {
    plan: Plan,
    step: usize,
    exercise_names: HashMap<String, String>,
    machine_names: HashMap<String, String>,
    pending: Option<Pending>,
}

thread_local! {
    static SAVED: RefCell<Option<Draft>> = const { RefCell::new(None) };
    static AWAITING_PICK: Cell<bool> = const { Cell::new(false) };
}

fn new_draft(state: &AppState) -> Draft {
    Draft {
        plan: Plan {
            meta: RecordMeta::new(state.ids.new_id(), state.clock.now()),
            name: String::new(),
            steps: Vec::new(),
        },
        step: 0,
        exercise_names: HashMap::new(),
        machine_names: HashMap::new(),
        pending: None,
    }
}

/// The numbers 1 to `MAX_TARGET` as labels for a `ValueField`.
fn number_labels() -> Vec<String> {
    (1..=MAX_TARGET).map(|n| n.to_string()).collect()
}

/// A typed target, if it is a number from 1 to `MAX_TARGET`.
fn parse_target(text: &str) -> Option<u32> {
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|n| (1..=MAX_TARGET).contains(n))
}

fn exercise_name(draft: &Draft, step: &PlanStep) -> String {
    draft
        .exercise_names
        .get(step.exercise.as_str())
        .cloned()
        .unwrap_or_else(|| "Unknown exercise".to_string())
}

fn step_subtitle(draft: &Draft, step: &PlanStep) -> String {
    let targets = format!("{} x {}", step.target_sets, step.target_reps);
    match step
        .machine
        .as_ref()
        .and_then(|m| draft.machine_names.get(m.as_str()))
    {
        Some(machine) => format!("{targets}, {machine}"),
        None => targets,
    }
}

/// What may not happen when the user moves on from `step`, if anything.
fn refusal(draft: &Draft, step: usize) -> Option<&'static str> {
    if draft.plan.name.trim().is_empty() {
        return Some("Give the plan a name first.");
    }
    if step >= 1 && draft.pending.is_some() {
        return Some("Add this exercise to the plan or cancel it first.");
    }
    if step >= 1 && draft.plan.steps.is_empty() {
        return Some("Add at least one exercise first.");
    }
    None
}

/// Loads the names of the exercises and machines the steps of `plan` refer to.
async fn load_names(state: &AppState, draft: &mut Draft) {
    let exercises = state.exercises().list().await.unwrap_or_default();
    let machines = state
        .repository::<Machine>()
        .list()
        .await
        .unwrap_or_default();
    for e in exercises {
        draft
            .exercise_names
            .insert(e.meta.id.as_str().to_string(), e.name);
    }
    for m in machines {
        draft
            .machine_names
            .insert(m.meta.id.as_str().to_string(), m.name);
    }
}

/// Turns a machine the identify screen handed back into a pending step.
async fn pending_for(state: &AppState, id: &RecordId) -> Result<Pending, String> {
    let machine = state
        .repository::<Machine>()
        .get(id)
        .await
        .map_err(|e| format!("Could not read the machine: {e}"))?
        .ok_or_else(|| "That machine was not found.".to_string())?;
    let exercises: Vec<Exercise> = state.exercises().list().await.unwrap_or_default();
    let options: Vec<(RecordId, String)> = machine
        .exercises
        .iter()
        .filter_map(|ex| exercises.iter().find(|e| &e.meta.id == ex))
        .map(|e| (e.meta.id.clone(), e.name.clone()))
        .collect();
    if options.is_empty() {
        return Err(format!("{} has no exercise yet.", machine.name));
    }
    Ok(Pending {
        machine: machine.meta.id,
        machine_name: machine.name,
        chosen: (options.len() == 1).then_some(0),
        options,
        sets: DEFAULT_SETS,
        reps: DEFAULT_REPS,
    })
}

/// The Plan wizard screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();

    // Coming back from the identify screen: continue the draft and take the picked machine.
    let awaiting = AWAITING_PICK.with(|a| a.replace(false));
    let saved = SAVED.with(|s| s.borrow_mut().take());
    let first = match saved {
        Some(d) if awaiting => d,
        _ => new_draft(&state),
    };
    let draft = RwSignal::new(first);
    let plans = RwSignal::new(Vec::<Plan>::new());
    let message = RwSignal::new(None::<String>);
    let deleting = RwSignal::new(None::<Plan>);
    let saving = RwSignal::new(false);

    let reload_plans = {
        let state = state.clone();
        move || {
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let mut list = state.repository::<Plan>().list().await.unwrap_or_default();
                list.sort_by_key(|p| p.name.to_lowercase());
                plans.set(list);
            });
        }
    };
    reload_plans();

    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let mut names = draft.get_untracked();
            load_names(&state, &mut names).await;
            draft.update(|d| {
                d.exercise_names = names.exercise_names;
                d.machine_names = names.machine_names;
            });
            if awaiting && let Some(id) = take_picked_machine() {
                match pending_for(&state, &id).await {
                    Ok(p) => draft.update(|d| {
                        d.machine_names
                            .insert(p.machine.as_str().to_string(), p.machine_name.clone());
                        for (ex, name) in &p.options {
                            d.exercise_names
                                .insert(ex.as_str().to_string(), name.clone());
                        }
                        d.step = 1;
                        d.pending = Some(p);
                    }),
                    Err(e) => message.set(Some(e)),
                }
            }
        });
    }

    let step = Memo::new(move |_| draft.with(|d| d.step));

    // Moves between steps. The right move saves on the last step.
    let save = {
        let state = state.clone();
        let reload_plans = reload_plans.clone();
        move || {
            if saving.get_untracked() {
                return;
            }
            let mut plan = draft.with_untracked(|d| d.plan.clone());
            plan.name = plan.name.trim().to_string();
            if let Err(e) = validate(&plan) {
                message.set(Some(format!("Cannot save: {e}.")));
                return;
            }
            plan.meta.touch(state.clock.now());
            saving.set(true);
            let (state, reload_plans) = (state.clone(), reload_plans.clone());
            wasm_bindgen_futures::spawn_local(async move {
                match state.repository::<Plan>().put(&plan).await {
                    Ok(()) => {
                        let mut fresh = new_draft(&state);
                        fresh.exercise_names = draft.with_untracked(|d| d.exercise_names.clone());
                        fresh.machine_names = draft.with_untracked(|d| d.machine_names.clone());
                        draft.set(fresh);
                        reload_plans();
                        message.set(Some(format!("Saved plan {}.", plan.name)));
                    }
                    Err(e) => message.set(Some(format!("The plan could not be saved: {e}"))),
                }
                saving.set(false);
            });
        }
    };

    let on_move = move |forward: bool| match forward {
        true => {
            let current = step.get_untracked();
            if let Some(reason) = draft.with_untracked(|d| refusal(d, current)) {
                message.set(Some(reason.to_string()));
            } else if current == LAST_STEP {
                save();
            } else {
                message.set(None);
                draft.update(|d| d.step = current + 1);
            }
        }
        false => {
            message.set(None);
            let current = step.get_untracked();
            if current == 0 {
                back();
            } else {
                draft.update(|d| d.step = current - 1);
            }
        }
    };
    {
        let on_move = StoredValue::new_local(on_move);
        let back_action = BarAction::new(
            "Back",
            Callback::new(move |()| on_move.with_value(|f| f(false))),
        );
        let back = Signal::stored(Some(back_action));
        let next = Signal::derive(move || {
            let label = if step.get() == LAST_STEP {
                "Save"
            } else {
                "Next"
            };
            Some(
                BarAction::new(
                    label,
                    Callback::new(move |()| on_move.with_value(|f| f(true))),
                )
                .enabled(Signal::derive(move || !saving.get())),
            )
        });
        use_bar(back, next);
    }

    let title = Signal::derive(move || STEP_TITLES[step.get().min(LAST_STEP)].to_string());

    let body = {
        let state = state.clone();
        let reload_plans = reload_plans.clone();
        move || match step.get() {
            0 => name_step(
                &state,
                draft,
                plans,
                message,
                deleting,
                reload_plans.clone(),
            ),
            1 => add_step_view(&state, draft, message),
            2 => order_step(&state, draft),
            _ => review_step(draft),
        }
    };

    let delete_dialog = {
        let state = state.clone();
        let reload_plans = reload_plans.clone();
        move || {
            let plan = deleting.get()?;
            let confirm = {
                let state = state.clone();
                let reload_plans = reload_plans.clone();
                let plan = plan.clone();
                Callback::new(move |()| {
                    deleting.set(None);
                    let (state, reload_plans, id) =
                        (state.clone(), reload_plans.clone(), plan.meta.id.clone());
                    wasm_bindgen_futures::spawn_local(async move {
                        let now = state.clock.now();
                        match state.repository::<Plan>().soft_delete(&id, now).await {
                            Ok(()) => reload_plans(),
                            Err(e) => message.set(Some(format!("Could not delete: {e}"))),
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
                    <Text>{format!("{} will be removed from the plan list.", plan.name)}</Text>
                </Dialog>
            })
        }
    };

    view! {
        <Page scroll=true>
            <Stack>
                {move || message.get().map(|m| view! { <Banner message=m /> })}
                <StepView count=STEP_TITLES.len() index=step title=title>
                    {body}
                </StepView>
                {delete_dialog}
            </Stack>
        </Page>
    }
}

fn name_step(
    state: &AppState,
    draft: RwSignal<Draft>,
    plans: RwSignal<Vec<Plan>>,
    message: RwSignal<Option<String>>,
    deleting: RwSignal<Option<Plan>>,
    reload_plans: impl Fn() + Clone + 'static,
) -> AnyView {
    let _ = reload_plans;
    let name = Signal::derive(move || draft.with(|d| d.plan.name.clone()));
    let rows = {
        let state = state.clone();
        move || {
            let list = plans.get();
            if list.is_empty() {
                return view! { <Text variant=TextVariant::Caption>"No saved plans yet."</Text> }
                    .into_any();
            }
            let rows = list
                .into_iter()
                .map(|plan| {
                    let open = {
                        let (state, plan) = (state.clone(), plan.clone());
                        Callback::new(move |()| {
                            let (state, plan) = (state.clone(), plan.clone());
                            wasm_bindgen_futures::spawn_local(async move {
                                let mut opened = draft.get_untracked();
                                opened.plan = plan;
                                opened.pending = None;
                                load_names(&state, &mut opened).await;
                                opened.step = 1;
                                draft.set(opened);
                                message.set(None);
                            });
                        })
                    };
                    let doomed = plan.clone();
                    let count = plan.steps.len();
                    view! {
                        <ListItem
                            title=plan.name.clone()
                            subtitle=format!("{count} exercises, tap to open")
                            on_press=open
                        >
                            <Button
                                label="Delete"
                                variant=ButtonVariant::Plain
                                on_press=Callback::new(move |()| deleting.set(Some(doomed.clone())))
                            />
                        </ListItem>
                    }
                })
                .collect_view();
            view! { <List>{rows}</List> }.into_any()
        }
    };
    view! {
        <Stack>
            <TextField
                label="Plan name"
                value=name
                on_input=Callback::new(move |v: String| {
                    draft.update(|d| d.plan.name = v);
                })
                placeholder="Push day"
            />
            <Text variant=TextVariant::Caption>"Tap Next to add exercises."</Text>
            <Heading level=3>"Saved plans"</Heading>
            {rows}
        </Stack>
    }
    .into_any()
}

fn add_step_view(
    state: &AppState,
    draft: RwSignal<Draft>,
    message: RwSignal<Option<String>>,
) -> AnyView {
    let state = state.clone();
    let has_pending = Memo::new(move |_| draft.with(|d| d.pending.is_some()));
    let content = move || {
        {
            if has_pending.get() {
                pending_view(state.clone(), draft, message).into_any()
            } else {
                let scan = Callback::new(move |()| {
                    SAVED.with(|s| *s.borrow_mut() = Some(draft.get_untracked()));
                    AWAITING_PICK.with(|a| a.set(true));
                    navigate(Screen::Identify(IdentifyIntent::Pick));
                });
                let rows = move || {
                    let d = draft.get();
                    let rows = d
                        .plan
                        .steps
                        .iter()
                        .map(|s| {
                            view! {
                                <ListItem
                                    title=exercise_name(&d, s)
                                    subtitle=step_subtitle(&d, s)
                                    on_press=Callback::new(|()| {})
                                />
                            }
                        })
                        .collect_view();
                    view! { <List>{rows}</List> }
                };
                view! {
                    <Stack>
                        <Button label="Scan or type a machine" on_press=scan />
                        <Text variant=TextVariant::Caption>
                            "Each machine you identify becomes one exercise of the plan."
                        </Text>
                        {rows}
                    </Stack>
                }
                .into_any()
            }
        }
        .into_any()
    };
    view! { {content} }.into_any()
}

fn pending_view(
    state: AppState,
    draft: RwSignal<Draft>,
    message: RwSignal<Option<String>>,
) -> impl IntoView {
    let _ = &state;
    let machine = draft.with_untracked(|d| {
        d.pending
            .as_ref()
            .map(|p| p.machine_name.clone())
            .unwrap_or_default()
    });
    let options = Signal::derive(move || {
        draft.with(|d| {
            d.pending
                .as_ref()
                .map(|p| p.options.iter().map(|(_, n)| n.clone()).collect::<Vec<_>>())
                .unwrap_or_default()
        })
    });
    let chosen = Signal::derive(move || draft.with(|d| d.pending.as_ref().and_then(|p| p.chosen)));
    let many = draft.with_untracked(|d| d.pending.as_ref().is_some_and(|p| p.options.len() > 1));
    let sets =
        Signal::derive(move || draft.with(|d| d.pending.as_ref().map(|p| p.sets as usize - 1)));
    let reps =
        Signal::derive(move || draft.with(|d| d.pending.as_ref().map(|p| p.reps as usize - 1)));
    let labels = Signal::stored(number_labels());
    let set_sets = move |n: u32| {
        draft.update(|d| {
            if let Some(p) = d.pending.as_mut() {
                p.sets = n;
            }
        })
    };
    let set_reps = move |n: u32| {
        draft.update(|d| {
            if let Some(p) = d.pending.as_mut() {
                p.reps = n;
            }
        })
    };
    let commit = {
        let clock = state.clock;
        move |()| {
            let Some(p) = draft.with_untracked(|d| d.pending.clone()) else {
                return;
            };
            let Some((exercise, _)) = p.chosen.and_then(|i| p.options.get(i).cloned()) else {
                message.set(Some("Pick the exercise first.".to_string()));
                return;
            };
            let step = PlanStep {
                exercise,
                machine: Some(p.machine),
                target_sets: p.sets,
                target_reps: p.reps,
            };
            let mut failure = None;
            draft.update(|d| match add_step(&mut d.plan, step, &clock) {
                Ok(()) => d.pending = None,
                Err(e) => failure = Some(e),
            });
            message.set(failure.map(|e| format!("Cannot add: {e}.")));
        }
    };
    let choose_picker = many.then(|| {
        view! {
            <Text>"This machine has several exercises. Which one?"</Text>
            <Choice
                options=options
                selected=chosen
                on_select=Callback::new(move |i| {
                    draft.update(|d| {
                        if let Some(p) = d.pending.as_mut() {
                            p.chosen = Some(i);
                        }
                    })
                })
            />
        }
    });
    view! {
        <Stack>
            <Heading level=3>{machine}</Heading>
            {choose_picker}
            <Text variant=TextVariant::Caption>"Sets"</Text>
            <ValueField
                labels=labels
                selected=sets
                on_change=Callback::new(move |i| set_sets(i as u32 + 1))
                on_edit=Callback::new(move |t: String| {
                    if let Some(n) = parse_target(&t) {
                        set_sets(n);
                    }
                })
                inputmode="numeric"
            />
            <Text variant=TextVariant::Caption>"Reps"</Text>
            <ValueField
                labels=labels
                selected=reps
                on_change=Callback::new(move |i| set_reps(i as u32 + 1))
                on_edit=Callback::new(move |t: String| {
                    if let Some(n) = parse_target(&t) {
                        set_reps(n);
                    }
                })
                inputmode="numeric"
            />
            <Button
                label="Add to plan"
                disabled=Signal::derive(move || chosen.get().is_none())
                on_press=Callback::new(commit)
            />
            <Button
                label="Cancel"
                variant=ButtonVariant::Plain
                on_press=Callback::new(move |()| draft.update(|d| d.pending = None))
            />
        </Stack>
    }
}

fn order_step(state: &AppState, draft: RwSignal<Draft>) -> AnyView {
    let clock = state.clock;
    let rows = move || {
        let d = draft.get();
        let last = d.plan.steps.len().saturating_sub(1);
        let rows = d
            .plan
            .steps
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let shift = move |to: usize| {
                    Callback::new(move |()| {
                        draft.update(|d| {
                            let _ = move_step(&mut d.plan, i, to, &clock);
                        })
                    })
                };
                view! {
                    <ListItem
                        title=format!("{}. {}", i + 1, exercise_name(&d, s))
                        subtitle=step_subtitle(&d, s)
                        on_press=Callback::new(|()| {})
                    >
                        <Row gap=Gap::Small>
                            <Button
                                label="Up"
                                variant=ButtonVariant::Plain
                                disabled=i == 0
                                on_press=shift(i.saturating_sub(1))
                            />
                            <Button
                                label="Down"
                                variant=ButtonVariant::Plain
                                disabled=i == last
                                on_press=shift(i + 1)
                            />
                            <Button
                                label="Remove"
                                variant=ButtonVariant::Plain
                                on_press=Callback::new(move |()| {
                                    draft.update(|d| {
                                        let _ = remove_step(&mut d.plan, i, &clock);
                                    })
                                })
                            />
                        </Row>
                    </ListItem>
                }
            })
            .collect_view();
        view! { <List>{rows}</List> }
    };
    view! {
        <Stack>
            <Text variant=TextVariant::Caption>
                "Move exercises up or down, or remove one. Tap Next to review."
            </Text>
            {rows}
        </Stack>
    }
    .into_any()
}

fn review_step(draft: RwSignal<Draft>) -> AnyView {
    let rows = move || {
        let d = draft.get();
        let rows = d
            .plan
            .steps
            .iter()
            .enumerate()
            .map(|(i, s)| {
                view! {
                    <ListItem
                        title=format!("{}. {}", i + 1, exercise_name(&d, s))
                        subtitle=step_subtitle(&d, s)
                        on_press=Callback::new(|()| {})
                    />
                }
            })
            .collect_view();
        view! { <List>{rows}</List> }
    };
    view! {
        <Stack>
            <Heading level=3>{move || draft.with(|d| d.plan.name.trim().to_string())}</Heading>
            {rows}
            <Text variant=TextVariant::Caption>
                "Tap Save to keep the plan."
            </Text>
        </Stack>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::record::Timestamp;

    fn draft(name: &str, steps: usize) -> Draft {
        let step = |i: usize| PlanStep {
            exercise: RecordId::new(format!("e{i}")),
            machine: None,
            target_sets: 3,
            target_reps: 10,
        };
        Draft {
            plan: Plan {
                meta: RecordMeta::new(RecordId::new("p"), Timestamp(1)),
                name: name.to_string(),
                steps: (0..steps).map(step).collect(),
            },
            step: 0,
            exercise_names: HashMap::new(),
            machine_names: HashMap::new(),
            pending: None,
        }
    }

    #[test]
    fn targets_are_numbers_from_one_to_the_maximum() {
        assert_eq!(parse_target(" 12 "), Some(12));
        assert_eq!(parse_target("0"), None);
        assert_eq!(parse_target("100"), None);
        assert_eq!(parse_target("x"), None);
        assert_eq!(number_labels().len(), MAX_TARGET as usize);
    }

    #[test]
    fn moving_on_needs_a_name_and_for_later_steps_exercises() {
        assert!(refusal(&draft(" ", 2), 0).is_some());
        assert!(refusal(&draft("Push", 0), 0).is_none());
        assert!(refusal(&draft("Push", 0), 1).is_some());
        assert!(refusal(&draft("Push", 1), 3).is_none());
    }

    #[test]
    fn a_pending_exercise_blocks_leaving_the_add_step() {
        let mut d = draft("Push", 1);
        d.pending = Some(Pending {
            machine: RecordId::new("m"),
            machine_name: "Press".into(),
            options: vec![],
            chosen: None,
            sets: 3,
            reps: 10,
        });
        assert!(refusal(&d, 1).is_some());
    }

    #[test]
    fn step_text_names_the_exercise_and_targets() {
        let mut d = draft("Push", 1);
        d.exercise_names.insert("e0".into(), "Chest press".into());
        d.plan.steps[0].machine = Some(RecordId::new("m"));
        d.machine_names.insert("m".into(), "Press 3".into());
        let s = &d.plan.steps[0];
        assert_eq!(exercise_name(&d, s), "Chest press");
        assert_eq!(step_subtitle(&d, s), "3 x 10, Press 3");
    }
}
