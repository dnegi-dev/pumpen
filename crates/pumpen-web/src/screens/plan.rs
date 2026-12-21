//! Screen `plan`. Owned by task #44.
//!
//! The plan wizard: name, then add exercises (each step picks an exercise from the library, or
//! identifies a machine with the identify screen and picks one of its exercises), then order and
//! remove, then review and save. The
//! Plans screen opens it for a new plan or for a saved one (at step 1); the first step of a saved
//! plan has a red row that deletes it. The tap bar moves between steps: Back and Next and, on
//! the last step, Save, which goes back to the Plans screen (ADR 0012).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::machine::Machine;
use pumpen_core::plan::{Plan, PlanStep, add_step, move_step, remove_step, validate};
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_core::workout_type::{WorkoutType, type_name};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::input::{Choice, TextField, ValueField};
use pumpen_ui::layout::{Gap, Page, Row, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow, RowTone};
use pumpen_ui::swipe_row::SwipeRow;
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};
use pumpen_ui::wizard::StepView;

use crate::nav::{IdentifyIntent, Screen, back, navigate, show_toast, use_bar};
use crate::screens::exercises::group_by_muscle;
use crate::screens::identify::take_picked_machine;
use crate::screens::muscle_groups;
use crate::screens::workout_types::{self, AddTypeDialog};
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

/// An exercise that was just chosen, with the machine it was identified on if it came from a
/// scan, and the targets of the step it will become.
#[derive(Clone)]
struct Pending {
    /// The machine of the step; `None` for an exercise chosen from the library.
    machine: Option<RecordId>,
    /// The heading: the machine's name, or the exercise's name without a machine.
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
    /// The primary muscle's name per exercise id, for steps without a machine.
    exercise_muscles: HashMap<String, String>,
    machine_names: HashMap<String, String>,
    pending: Option<Pending>,
    /// True when the plan was opened from the list, so it can be deleted.
    saved: bool,
}

thread_local! {
    static SAVED: RefCell<Option<Draft>> = const { RefCell::new(None) };
    static AWAITING_PICK: Cell<bool> = const { Cell::new(false) };
    static OPEN: RefCell<Option<Plan>> = const { RefCell::new(None) };
}

/// Makes the next wizard start empty, at the name step. Call before navigating to the wizard.
pub(crate) fn start_new() {
    OPEN.with(|o| *o.borrow_mut() = None);
}

/// Makes the next wizard open `plan` at step 1. Call before navigating to the wizard.
pub(crate) fn start_with(plan: Plan) {
    OPEN.with(|o| *o.borrow_mut() = Some(plan));
}

fn new_draft(state: &AppState) -> Draft {
    Draft {
        plan: Plan {
            meta: RecordMeta::new(state.ids.new_id(), state.clock.now()),
            name: String::new(),
            steps: Vec::new(),
            workout_type: None,
        },
        step: 0,
        exercise_names: HashMap::new(),
        exercise_muscles: HashMap::new(),
        machine_names: HashMap::new(),
        pending: None,
        saved: false,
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
    match &step.machine {
        Some(machine) => match draft.machine_names.get(machine.as_str()) {
            Some(name) => format!("{targets}, {name}"),
            None => targets,
        },
        // No machine: the machine is chosen per gym, so say what the step trains.
        None => match draft.exercise_muscles.get(step.exercise.as_str()) {
            Some(muscle) => format!("{targets}, {muscle}"),
            None => targets,
        },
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
    let own = muscle_groups::load(state).await;
    for e in exercises {
        if let Some(muscle) = e
            .muscles
            .first()
            .and_then(|key| pumpen_core::muscle::muscle_name(key, &own))
        {
            draft
                .exercise_muscles
                .insert(e.meta.id.as_str().to_string(), muscle.to_string());
        }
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
        machine: Some(machine.meta.id),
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
    let opened = OPEN.with(|o| o.borrow_mut().take());
    let first = match (saved, opened) {
        (Some(d), _) if awaiting => d,
        (_, Some(plan)) => {
            let mut d = new_draft(&state);
            d.plan = plan;
            d.saved = true;
            d.step = 1;
            d
        }
        _ => new_draft(&state),
    };
    let draft = RwSignal::new(first);
    let message = RwSignal::new(None::<String>);
    let deleting = RwSignal::new(None::<Plan>);
    let saving = RwSignal::new(false);
    let own_types: RwSignal<Vec<WorkoutType>> = RwSignal::new(Vec::new());
    let adding = RwSignal::new(false);

    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            own_types.set(workout_types::load(&state).await);
        });
    }

    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let mut names = draft.get_untracked();
            load_names(&state, &mut names).await;
            draft.update(|d| {
                d.exercise_names = names.exercise_names;
                d.exercise_muscles = names.exercise_muscles;
                d.machine_names = names.machine_names;
            });
            if awaiting && let Some(id) = take_picked_machine() {
                match pending_for(&state, &id).await {
                    Ok(p) => draft.update(|d| {
                        if let Some(machine) = &p.machine {
                            d.machine_names
                                .insert(machine.as_str().to_string(), p.machine_name.clone());
                        }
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
        move || {
            if saving.get_untracked() {
                return;
            }
            let mut plan = draft.with_untracked(|d| d.plan.clone());
            plan.name = plan.name.trim().to_string();
            // A type that was removed meanwhile is not kept.
            if let Some(key) = plan.workout_type.as_deref()
                && own_types.with_untracked(|own| type_name(key, own).is_none())
            {
                plan.workout_type = None;
            }
            if let Err(e) = validate(&plan) {
                message.set(Some(format!("Cannot save: {e}.")));
                return;
            }
            plan.meta.touch(state.clock.now());
            saving.set(true);
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match state.repository::<Plan>().put(&plan).await {
                    Ok(()) => {
                        show_toast("Saved");
                        back();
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
        move || match step.get() {
            0 => name_step(draft, deleting, own_types, adding),
            1 => add_step_view(&state, draft, message),
            2 => order_step(&state, draft),
            _ => review_step(draft),
        }
    };

    let delete_dialog = {
        let state = state.clone();
        move || {
            let plan = deleting.get()?;
            let confirm = {
                let state = state.clone();
                let plan = plan.clone();
                Callback::new(move |()| {
                    deleting.set(None);
                    let (state, id) = (state.clone(), plan.meta.id.clone());
                    wasm_bindgen_futures::spawn_local(async move {
                        let now = state.clock.now();
                        match state.repository::<Plan>().soft_delete(&id, now).await {
                            Ok(()) => {
                                show_toast("Plan deleted");
                                back();
                            }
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
                <AddTypeDialog
                    open=adding
                    types=own_types
                    on_added=Callback::new(move |added: WorkoutType| {
                        draft.update(|d| d.plan.workout_type = Some(added.key().to_string()));
                    })
                />
            </Stack>
        </Page>
    }
}

fn name_step(
    draft: RwSignal<Draft>,
    deleting: RwSignal<Option<Plan>>,
    own_types: RwSignal<Vec<WorkoutType>>,
    adding: RwSignal<bool>,
) -> AnyView {
    let choices = Memo::new(move |_| own_types.with(|own| workout_types::choices(own)));
    let labels = Signal::derive(move || {
        choices.with(|c| c.iter().map(|(_, label)| label.clone()).collect::<Vec<_>>())
    });
    let selected = Signal::derive(move || {
        let key = draft.with(|d| d.plan.workout_type.clone());
        // A key that no longer names a type counts as no type.
        let key = own_types.with(|own| key.filter(|k| type_name(k, own).is_some()));
        Some(choices.with(|c| workout_types::choice_index(c, key.as_deref())))
    });
    let pick = Callback::new(move |i: usize| {
        let key = choices.with(|c| c.get(i).and_then(|(key, _)| key.clone()));
        draft.update(|d| d.plan.workout_type = key);
    });
    let name = Signal::derive(move || draft.with(|d| d.plan.name.clone()));
    let delete_row = move || {
        draft.with(|d| d.saved).then(|| {
            view! {
                <MenuGroup>
                    <MenuRow
                        title="Delete plan"
                        icon=IconName::Trash
                        tone=RowTone::Danger
                        on_press=Callback::new(move |()| {
                            deleting.set(Some(draft.with_untracked(|d| d.plan.clone())))
                        })
                    />
                </MenuGroup>
            }
        })
    };
    view! {
        <Stack gap=Gap::Large>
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
            </Stack>
            <Stack>
                <Text variant=TextVariant::Caption>"Workout type"</Text>
                <Choice options=labels selected=selected on_select=pick />
                <MenuGroup>
                    <MenuRow
                        title="Add a type"
                        icon=IconName::Plus
                        on_press=Callback::new(move |()| adding.set(true))
                    />
                </MenuGroup>
            </Stack>
            {delete_row}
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
    let choosing = RwSignal::new(false);
    let library: RwSignal<Vec<Exercise>> = RwSignal::new(Vec::new());
    let machines: RwSignal<Vec<Machine>> = RwSignal::new(Vec::new());
    let own: RwSignal<Vec<pumpen_core::muscle::MuscleGroup>> = RwSignal::new(Vec::new());
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            library.try_set(state.exercises().list().await.unwrap_or_default());
            machines.try_set(
                state
                    .repository::<Machine>()
                    .list()
                    .await
                    .unwrap_or_default(),
            );
            own.try_set(muscle_groups::load(&state).await);
        });
    }
    let choose = Callback::new(move |()| choosing.set(true));
    let pick = Callback::new(move |id: RecordId| {
        choosing.set(false);
        let Some(name) = library
            .with_untracked(|all| all.iter().find(|e| e.meta.id == id).map(|e| e.name.clone()))
        else {
            return;
        };
        draft.update(|d| {
            d.exercise_names
                .insert(id.as_str().to_string(), name.clone());
            d.pending = Some(Pending {
                machine: None,
                machine_name: name.clone(),
                options: vec![(id, name)],
                chosen: Some(0),
                sets: DEFAULT_SETS,
                reps: DEFAULT_REPS,
            });
        });
    });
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
                let from_machines = Callback::new(move |()| {
                    SAVED.with(|s| *s.borrow_mut() = Some(draft.get_untracked()));
                    AWAITING_PICK.with(|a| a.set(true));
                    navigate(Screen::Identify(IdentifyIntent::PickRegistered));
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
                        <Button label="Choose an exercise" on_press=choose />
                        <Button
                            label="Choose from my machines"
                            variant=ButtonVariant::Plain
                            on_press=from_machines
                        />
                        <Button
                            label="Scan or type a machine"
                            variant=ButtonVariant::Plain
                            on_press=scan
                        />
                        <Text variant=TextVariant::Caption>
                            "A chosen exercise gets its machine in the gym where you train. A scanned machine is the one preferred there."
                        </Text>
                        {rows}
                    </Stack>
                }
                .into_any()
            }
        }
        .into_any()
    };
    view! {
        {content}
        <Show when=move || choosing.get()>
            <Dialog
                title="Choose an exercise"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| choosing.set(false)),
                    ),
                ]
            >
                {move || {
                    let all = library.get();
                    let live: Vec<&Exercise> = all.iter().filter(|e| !e.meta.is_deleted()).collect();
                    if live.is_empty() {
                        return view! {
                            <Text>
                                "No exercises yet. Add some under Exercises on Home, or on a machine."
                            </Text>
                        }
                        .into_any();
                    }
                    group_by_muscle(&live, &machines.get(), &own.get())
                        .into_iter()
                        .map(|group| {
                            let rows = group
                                .rows
                                .into_iter()
                                .map(|row| {
                                    let id = row.id;
                                    view! {
                                        <MenuRow
                                            title=row.name
                                            chevron=false
                                            on_press=Callback::new(move |()| pick.run(id.clone()))
                                        />
                                    }
                                })
                                .collect_view();
                            view! { <MenuGroup header=group.title>{rows}</MenuGroup> }
                        })
                        .collect_view()
                        .into_any()
                }}
            </Dialog>
        </Show>
    }
    .into_any()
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
                machine: p.machine,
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
    // The step a swipe asked to remove; nothing is removed before the dialog is confirmed.
    let removing = RwSignal::new(None::<usize>);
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
                let title = format!("{}. {}", i + 1, exercise_name(&d, s));
                let subtitle = step_subtitle(&d, s);
                view! {
                    <SwipeRow
                        label="Remove"
                        on_swipe=Callback::new(move |()| removing.set(Some(i)))
                    >
                    <ListItem
                        title=title
                        subtitle=subtitle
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
                    </SwipeRow>
                }
            })
            .collect_view();
        view! { <List>{rows}</List> }
    };
    let remove_dialog = move || {
        let i = removing.get()?;
        let name = draft.with_untracked(|d| d.plan.steps.get(i).map(|s| exercise_name(d, s)))?;
        let confirm = Callback::new(move |()| {
            removing.set(None);
            draft.update(|d| {
                let _ = remove_step(&mut d.plan, i, &clock);
            });
        });
        Some(view! {
            <Dialog
                title="Remove exercise?"
                actions=vec![
                    DialogAction::new(
                        "Keep",
                        ButtonVariant::Plain,
                        Callback::new(move |()| removing.set(None)),
                    ),
                    DialogAction::new("Remove", ButtonVariant::Danger, confirm),
                ]
            >
                <Text>{format!("{name} will be removed from the plan.")}</Text>
            </Dialog>
        })
    };
    view! {
        <Stack>
            <Text variant=TextVariant::Caption>
                "Move exercises up or down, or remove one. Tap Next to review."
            </Text>
            {rows}
            {remove_dialog}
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
                workout_type: None,
            },
            step: 0,
            exercise_names: HashMap::new(),
            exercise_muscles: HashMap::new(),
            machine_names: HashMap::new(),
            pending: None,
            saved: false,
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
            machine: Some(RecordId::new("m")),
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

    #[test]
    fn a_step_without_a_machine_shows_the_primary_muscle() {
        let mut d = draft("Push", 1);
        let s = d.plan.steps[0].clone();
        assert_eq!(step_subtitle(&d, &s), "3 x 10");
        d.exercise_muscles.insert("e0".into(), "Chest".into());
        assert_eq!(step_subtitle(&d, &s), "3 x 10, Chest");
        // A machine, when there is one, wins.
        d.plan.steps[0].machine = Some(RecordId::new("m"));
        d.machine_names.insert("m".into(), "Press 3".into());
        assert_eq!(
            step_subtitle(&d, &d.plan.steps[0].clone()),
            "3 x 10, Press 3"
        );
    }
}
