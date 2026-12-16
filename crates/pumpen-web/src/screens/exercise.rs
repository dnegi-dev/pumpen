//! Screens `exercise` (the hub of one exercise) and `exercise::New` (the form). Task #174.
//!
//! The hub shows Details, Trains and Types as rows that open a `Dialog`, the machines the
//! exercise is on, and a red row that removes it. The form creates an exercise without a
//! machine and suggests starter exercises while the name is typed.

use std::cell::RefCell;

use leptos::prelude::*;
use pumpen_core::exercise::{Exercise, MUSCLES_MAX};
use pumpen_core::exercise_catalog::{StarterExercise, suggest};
use pumpen_core::gym::Gym;
use pumpen_core::kinds::{ExerciseKind, Measure};
use pumpen_core::machine::Machine;
use pumpen_core::muscle::{self, MuscleGroup};
use pumpen_core::person::validate_name;
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_core::workout_type::{self, WorkoutType};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::input::{Choice, TextField};
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow, RowTone};
use pumpen_ui::text::{ButtonVariant, Heading, PageTitle, Text, TextVariant};

use super::exercises::{kind_at, kind_index, kind_options, kind_text};
use super::identify::take_picked_machine;
use super::machine::{measure_at, measure_index, measure_options};
use super::multi_pick::MultiPickDialog;
use super::muscle_groups::{self, AddMuscleDialog};
use crate::nav::{
    IdentifyIntent, Nav, Screen, back, history_back, navigate, replace, show_toast, use_bar,
};
use crate::state::AppState;

thread_local! {
    /// The exercise that waits for the machine the identify screen hands back.
    static ADDING_TO: RefCell<Option<RecordId>> = const { RefCell::new(None) };
}

/// The measure in words.
fn measure_text(measure: Measure) -> String {
    measure_options().swap_remove(measure_index(measure))
}

/// "Barbell · Weight".
fn details_text(exercise: &Exercise) -> String {
    format!(
        "{} \u{b7} {}",
        kind_text(exercise.kind),
        measure_text(exercise.measure)
    )
}

/// The types an exercise counts for in words, "(auto)" when they come from the primary muscle.
fn types_text(exercise: &Exercise, own: &[WorkoutType]) -> String {
    let names: Vec<String> = muscle::effective_types(exercise)
        .iter()
        .filter_map(|key| workout_type::type_name(key, own).map(str::to_string))
        .collect();
    if names.is_empty() {
        return "None".to_string();
    }
    let joined = names.join(", ");
    if exercise.workout_types.is_empty() {
        format!("{joined} (auto)")
    } else {
        joined
    }
}

/// What removing an exercise touches: "Used in 2 plans and on 3 machines."
fn usage_text(plans: usize, machines: usize) -> String {
    let plans_text = match plans {
        0 => None,
        1 => Some("1 plan".to_string()),
        n => Some(format!("{n} plans")),
    };
    let machines_text = match machines {
        0 => None,
        1 => Some("1 machine".to_string()),
        n => Some(format!("{n} machines")),
    };
    match (plans_text, machines_text) {
        (None, None) => "It is not used in a plan or on a machine.".to_string(),
        (Some(p), None) => format!("Used in {p}."),
        (None, Some(m)) => format!("Used on {m}."),
        (Some(p), Some(m)) => format!("Used in {p} and on {m}."),
    }
}

/// The exercise id of the screen being shown.
fn exercise_id() -> Option<RecordId> {
    use_context::<Nav>().and_then(|nav| match nav.screen().get_untracked() {
        Screen::Exercise(id) => Some(id),
        _ => None,
    })
}

/// The hub of one exercise.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let id = exercise_id().unwrap_or_else(|| RecordId::new(""));
    let exercise: RwSignal<Option<Exercise>> = RwSignal::new(None);
    let all: RwSignal<Vec<Exercise>> = RwSignal::new(Vec::new());
    let machines: RwSignal<Vec<Machine>> = RwSignal::new(Vec::new());
    let gyms: RwSignal<Vec<Gym>> = RwSignal::new(Vec::new());
    let plans: RwSignal<Vec<Plan>> = RwSignal::new(Vec::new());
    let own_muscles: RwSignal<Vec<MuscleGroup>> = RwSignal::new(Vec::new());
    let own_types: RwSignal<Vec<WorkoutType>> = RwSignal::new(Vec::new());
    let loaded = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    // Details dialog.
    let editing = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(String::new());
    let kind = RwSignal::new(0usize);
    let measure = RwSignal::new(0usize);
    // Trains and types dialogs.
    let trains_open = RwSignal::new(false);
    let trains_draft: RwSignal<Vec<String>> = RwSignal::new(Vec::new());
    let add_muscle = RwSignal::new(false);
    let types_open = RwSignal::new(false);
    let types_draft: RwSignal<Vec<String>> = RwSignal::new(Vec::new());
    // Machines.
    let acting: RwSignal<Option<(RecordId, String)>> = RwSignal::new(None);
    let unlinking: RwSignal<Option<(RecordId, String)>> = RwSignal::new(None);
    let removing = RwSignal::new(false);

    {
        let state = state.clone();
        let id = id.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let list = state.exercises().list().await.unwrap_or_default();
            exercise.try_set(list.iter().find(|e| e.meta.id == id).cloned());
            all.try_set(list);
            machines.try_set(
                state
                    .repository::<Machine>()
                    .list()
                    .await
                    .unwrap_or_default(),
            );
            gyms.try_set(state.gyms().list().await.unwrap_or_default());
            plans.try_set(state.repository::<Plan>().list().await.unwrap_or_default());
            own_muscles.try_set(muscle_groups::load(&state).await);
            own_types.try_set(super::workout_types::load(&state).await);
            loaded.try_set(true);
            // Back from the machine picker: link the machine that was picked.
            let waiting = ADDING_TO.with(|a| a.borrow().as_ref() == Some(&id));
            if waiting {
                ADDING_TO.with(|a| a.borrow_mut().take());
                if let Some(machine_id) = take_picked_machine() {
                    link(&state, &id, &machine_id, machines, error).await;
                }
            }
        });
    }

    // Saves a changed copy of the exercise.
    let save = {
        let state = state.clone();
        Callback::new(move |(changed, notice): (Exercise, &'static str)| {
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let mut changed = changed;
                changed.meta.touch(state.clock.now());
                match state.exercises().put(&changed).await {
                    Ok(()) => {
                        all.update(|list| {
                            if let Some(slot) =
                                list.iter_mut().find(|e| e.meta.id == changed.meta.id)
                            {
                                *slot = changed.clone();
                            }
                        });
                        exercise.set(Some(changed));
                        error.set(None);
                        show_toast(notice);
                    }
                    Err(e) => error.set(Some(format!("Could not save: {e}"))),
                }
            });
        })
    };

    let open_details = Callback::new(move |()| {
        if let Some(e) = exercise.get_untracked() {
            name.set(e.name);
            name_error.set(String::new());
            kind.set(kind_index(e.kind));
            measure.set(measure_index(e.measure));
            editing.set(true);
        }
    });
    let save_details = Callback::new(move |()| {
        let Some(mut e) = exercise.get_untracked() else {
            return;
        };
        let others = all.get_untracked();
        match validate_name(&name.get_untracked(), &others, Some(&e.meta.id)) {
            Ok(valid) => e.name = valid,
            Err(err) => {
                name_error.set(err.to_string());
                return;
            }
        }
        e.kind = kind_at(kind.get_untracked());
        e.measure = measure_at(measure.get_untracked());
        editing.set(false);
        save.run((e, "Saved"));
    });
    let open_trains = Callback::new(move |()| {
        if let Some(e) = exercise.get_untracked() {
            trains_draft.set(e.muscles);
            trains_open.set(true);
        }
    });
    let done_trains = Callback::new(move |()| {
        if let Some(mut e) = exercise.get_untracked() {
            e.set_muscles(&trains_draft.get_untracked());
            save.run((e, "Saved"));
        }
    });
    let open_types = Callback::new(move |()| {
        if let Some(e) = exercise.get_untracked() {
            types_draft.set(e.workout_types);
            types_open.set(true);
        }
    });
    let done_types = Callback::new(move |()| {
        if let Some(mut e) = exercise.get_untracked() {
            e.workout_types = types_draft.get_untracked();
            save.run((e, "Saved"));
        }
    });
    let automatic = Callback::new(move |()| {
        types_draft.set(Vec::new());
        types_open.set(false);
        done_types.run(());
    });
    let type_options = Signal::derive(move || {
        let mut list: Vec<(String, String)> = workout_type::BUILTIN
            .iter()
            .map(|b| (b.key.to_string(), b.name.to_string()))
            .collect();
        list.extend(
            own_types
                .get()
                .iter()
                .map(|t| (t.key().to_string(), t.name.clone())),
        );
        list
    });
    let muscle_options = Signal::derive(move || muscle_groups::options(&own_muscles.get()));

    // The live machines that have the exercise, with their gym.
    let linked = Memo::new(move |_| {
        let gyms = gyms.get();
        let mut rows: Vec<(RecordId, String, String)> = machines
            .get()
            .iter()
            .filter(|m| !m.meta.is_deleted() && m.exercises.contains(&id_of(&exercise)))
            .map(|m| {
                let gym = gyms
                    .iter()
                    .find(|g| g.meta.id == m.gym)
                    .map(|g| g.name.clone())
                    .unwrap_or_default();
                (m.meta.id.clone(), m.name.clone(), gym)
            })
            .collect();
        rows.sort_by_key(|(_, n, g)| (g.to_lowercase(), n.to_lowercase()));
        rows
    });
    let unlink = {
        let state = state.clone();
        Callback::new(move |()| {
            let Some((machine_id, _)) = unlinking.get_untracked() else {
                return;
            };
            unlinking.set(None);
            let state = state.clone();
            let exercise_id = id_of(&exercise);
            wasm_bindgen_futures::spawn_local(async move {
                let Some(mut machine) = machines
                    .get_untracked()
                    .into_iter()
                    .find(|m| m.meta.id == machine_id)
                else {
                    return;
                };
                machine.exercises.retain(|e| e != &exercise_id);
                machine.meta.touch(state.clock.now());
                match state.repository::<Machine>().put(&machine).await {
                    Ok(()) => {
                        machines.update(|list| {
                            if let Some(slot) =
                                list.iter_mut().find(|m| m.meta.id == machine.meta.id)
                            {
                                *slot = machine;
                            }
                        });
                        show_toast("Unlinked");
                    }
                    Err(e) => error.set(Some(format!("Could not save: {e}"))),
                }
            });
        })
    };
    let add_to_machine = {
        let id = id.clone();
        Callback::new(move |()| {
            ADDING_TO.with(|a| *a.borrow_mut() = Some(id.clone()));
            navigate(Screen::Identify(IdentifyIntent::Pick));
        })
    };
    let remove = {
        let state = state.clone();
        let id = id.clone();
        Callback::new(move |()| {
            removing.set(false);
            let state = state.clone();
            let id = id.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let now = state.clock.now();
                match state.exercises().soft_delete(&id, now).await {
                    Ok(()) => {
                        show_toast("Exercise removed");
                        back();
                    }
                    Err(e) => error.set(Some(format!("Could not remove: {e}"))),
                }
            });
        })
    };
    let usage = Signal::derive(move || {
        let id = id_of(&exercise);
        let used_in_plans = plans
            .get()
            .iter()
            .filter(|p| p.steps.iter().any(|s| s.exercise == id))
            .count();
        usage_text(used_in_plans, linked.get().len())
    });

    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(|| None::<BarAction>),
    );
    let trains = Signal::derive(move || {
        exercise
            .get()
            .map(|e| muscle_groups::names_text(&e.muscles, &own_muscles.get()))
            .unwrap_or_default()
    });
    let types = Signal::derive(move || {
        exercise
            .get()
            .map(|e| types_text(&e, &own_types.get()))
            .unwrap_or_default()
    });
    let details =
        Signal::derive(move || exercise.get().map(|e| details_text(&e)).unwrap_or_default());
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                {move || error.get().map(|message| view! { <Banner message=message /> })}
                {move || match (exercise.get().is_some(), loaded.get()) {
                    (true, _) => view! {
                        <PageTitle
                            title=exercise.get().map(|e| e.name).unwrap_or_default()
                            overline="Exercise"
                        />
                        <MenuGroup>
                            <MenuRow
                                title="Details"
                                icon=IconName::Pencil
                                value=details
                                on_press=open_details
                            />
                            <MenuRow
                                title="Trains"
                                icon=IconName::Dumbbell
                                value=trains
                                on_press=open_trains
                            />
                            <MenuRow
                                title="Types"
                                icon=IconName::Tag
                                value=types
                                on_press=open_types
                            />
                        </MenuGroup>
                        <MenuGroup header="On machines">
                            {move || {
                                linked
                                    .get()
                                    .into_iter()
                                    .map(|(machine_id, machine_name, gym)| {
                                        let shown = machine_name.clone();
                                        view! {
                                            <MenuRow
                                                title=shown
                                                value=Signal::stored(gym)
                                                on_press=Callback::new(move |()| {
                                                    acting.set(Some((machine_id.clone(), machine_name.clone())))
                                                })
                                            />
                                        }
                                    })
                                    .collect_view()
                            }}
                            <MenuRow
                                title="Add to a machine"
                                icon=IconName::Plus
                                chevron=false
                                on_press=add_to_machine
                            />
                        </MenuGroup>
                        <MenuGroup>
                            <MenuRow
                                title="Remove exercise"
                                icon=IconName::Trash
                                tone=RowTone::Danger
                                on_press=Callback::new(move |()| removing.set(true))
                            />
                        </MenuGroup>
                    }
                    .into_any(),
                    (false, true) => view! {
                        <Heading level=1>"Exercise not found"</Heading>
                        <Text variant=TextVariant::Caption>
                            "This exercise is not on this phone."
                        </Text>
                    }
                    .into_any(),
                    (false, false) => view! { <Text>"Loading"</Text> }.into_any(),
                }}
            </Stack>
        </Page>
        <Show when=move || editing.get()>
            <Dialog
                title="Details"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| editing.set(false)),
                    ),
                    DialogAction::new("Save", ButtonVariant::Primary, save_details),
                ]
            >
                <Stack gap=Gap::Small>
                    <TextField
                        label="Name"
                        value=name
                        on_input=Callback::new(move |v: String| {
                            name_error.set(String::new());
                            name.set(v);
                        })
                        error=name_error
                    />
                    <Text>"Kind"</Text>
                    <Choice
                        options=Signal::derive(kind_options)
                        selected=Signal::derive(move || Some(kind.get()))
                        on_select=Callback::new(move |i: usize| kind.set(i))
                    />
                    <Text>"Measured by"</Text>
                    <Choice
                        options=Signal::derive(measure_options)
                        selected=Signal::derive(move || Some(measure.get()))
                        on_select=Callback::new(move |i: usize| measure.set(i))
                    />
                </Stack>
            </Dialog>
        </Show>
        <MultiPickDialog
            title="Trains"
            open=trains_open
            options=muscle_options
            draft=trains_draft
            max=MUSCLES_MAX
            ordered=true
            hint="Up to three. The first one you tap is the main one."
            extra=("Add a muscle group".to_string(), Callback::new(move |()| add_muscle.set(true)))
            on_done=done_trains
        />
        <AddMuscleDialog
            open=add_muscle
            groups=own_muscles
            on_added=Callback::new(move |group: MuscleGroup| {
                trains_draft
                    .update(|list| {
                        super::multi_pick::toggle(list, group.key(), MUSCLES_MAX);
                    })
            })
        />
        <MultiPickDialog
            title="Types"
            open=types_open
            options=type_options
            draft=types_draft
            max=usize::MAX
            hint="Which workouts this exercise counts for. Automatic follows what it trains."
            extra=("Automatic".to_string(), automatic)
            on_done=done_types
        />
        {move || {
            acting
                .get()
                .map(|(machine_id, machine_name)| {
                    let open_id = machine_id.clone();
                    let ask_id = machine_id.clone();
                    let ask_name = machine_name.clone();
                    view! {
                        <Dialog
                            title=machine_name
                            actions=vec![
                                DialogAction::new(
                                    "Cancel",
                                    ButtonVariant::Plain,
                                    Callback::new(move |()| acting.set(None)),
                                ),
                                DialogAction::new(
                                    "Unlink",
                                    ButtonVariant::Danger,
                                    Callback::new(move |()| {
                                        acting.set(None);
                                        unlinking.set(Some((ask_id.clone(), ask_name.clone())));
                                    }),
                                ),
                                DialogAction::new(
                                    "Open machine",
                                    ButtonVariant::Primary,
                                    Callback::new(move |()| {
                                        acting.set(None);
                                        navigate(Screen::Machine(open_id.clone()));
                                    }),
                                ),
                            ]
                        >
                            <Text>"Open the machine, or take this exercise off it."</Text>
                        </Dialog>
                    }
                })
        }}
        {move || {
            unlinking
                .get()
                .map(|(_, machine_name)| {
                    view! {
                        <Dialog
                            title="Unlink from this machine?"
                            actions=vec![
                                DialogAction::new(
                                    "Cancel",
                                    ButtonVariant::Plain,
                                    Callback::new(move |()| unlinking.set(None)),
                                ),
                                DialogAction::new("Unlink", ButtonVariant::Danger, unlink),
                            ]
                        >
                            <Text>
                                {format!(
                                    "{} is no longer listed on {machine_name}. Logged sets keep their history.",
                                    exercise.get_untracked().map(|e| e.name).unwrap_or_default(),
                                )}
                            </Text>
                        </Dialog>
                    }
                })
        }}
        <Show when=move || removing.get()>
            <Dialog
                title="Remove this exercise?"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| removing.set(false)),
                    ),
                    DialogAction::new("Remove", ButtonVariant::Danger, remove),
                ]
            >
                <Text>{move || usage.get()}</Text>
                <Text>"Logged sets keep their history."</Text>
            </Dialog>
        </Show>
    }
}

/// The id of the shown exercise; empty while it is not loaded.
fn id_of(exercise: &RwSignal<Option<Exercise>>) -> RecordId {
    exercise
        .get_untracked()
        .map(|e| e.meta.id)
        .unwrap_or_else(|| RecordId::new(""))
}

/// Adds the exercise to the machine, when it is not listed yet, and saves it.
async fn link(
    state: &AppState,
    exercise_id: &RecordId,
    machine_id: &RecordId,
    machines: RwSignal<Vec<Machine>>,
    error: RwSignal<Option<String>>,
) {
    let Some(mut machine) = machines
        .get_untracked()
        .into_iter()
        .find(|m| &m.meta.id == machine_id)
    else {
        return;
    };
    if machine.exercises.contains(exercise_id) {
        show_toast("Already on this machine");
        return;
    }
    machine.exercises.push(exercise_id.clone());
    machine.meta.touch(state.clock.now());
    match state.repository::<Machine>().put(&machine).await {
        Ok(()) => {
            let name = machine.name.clone();
            machines.update(|list| {
                if let Some(slot) = list.iter_mut().find(|m| m.meta.id == machine.meta.id) {
                    *slot = machine;
                }
            });
            show_toast(format!("Added to {name}"));
        }
        Err(e) => {
            error.try_set(Some(format!("Could not save: {e}")));
        }
    }
}

/// The form for a new exercise.
#[allow(non_snake_case)]
pub fn New() -> impl IntoView {
    let state = expect_context::<AppState>();
    let existing: RwSignal<Vec<Exercise>> = RwSignal::new(Vec::new());
    let own_muscles: RwSignal<Vec<MuscleGroup>> = RwSignal::new(Vec::new());
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(String::new());
    let kind = RwSignal::new(kind_index(ExerciseKind::Machine));
    let measure = RwSignal::new(0usize);
    let muscles: RwSignal<Vec<String>> = RwSignal::new(Vec::new());
    let picked = RwSignal::new(false);
    let trains_open = RwSignal::new(false);
    let trains_draft: RwSignal<Vec<String>> = RwSignal::new(Vec::new());
    let add_muscle = RwSignal::new(false);
    let saving = RwSignal::new(false);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            existing.try_set(state.exercises().list().await.unwrap_or_default());
            own_muscles.try_set(muscle_groups::load(&state).await);
        });
    }
    let suggestions = Memo::new(move |_| {
        if picked.get() {
            return Vec::new();
        }
        existing.with(|list| suggest(&name.get(), list))
    });
    let pick = Callback::new(move |starter: &'static StarterExercise| {
        name.set(starter.name.to_string());
        name_error.set(String::new());
        kind.set(kind_index(starter.kind));
        measure.set(measure_index(starter.measure));
        muscles.set(starter.muscles.iter().map(|k| k.to_string()).collect());
        picked.set(true);
    });
    let save = {
        let state = state.clone();
        Callback::new(move |()| {
            if saving.get_untracked() {
                return;
            }
            let valid = match validate_name(&name.get_untracked(), &existing.get_untracked(), None)
            {
                Ok(valid) => valid,
                Err(e) => {
                    name_error.set(e.to_string());
                    return;
                }
            };
            let mut exercise = Exercise {
                meta: RecordMeta::new(state.ids.new_id(), state.clock.now()),
                name: valid,
                kind: kind_at(kind.get_untracked()),
                measure: measure_at(measure.get_untracked()),
                aliases: Vec::new(),
                muscles: Vec::new(),
                workout_types: Vec::new(),
            };
            exercise.set_muscles(&muscles.get_untracked());
            saving.set(true);
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match state.exercises().put(&exercise).await {
                    Ok(()) => {
                        show_toast("Saved");
                        replace(Screen::Exercise(exercise.meta.id.clone()));
                    }
                    Err(e) => {
                        name_error.try_set(format!("Could not save: {e}"));
                        saving.try_set(false);
                    }
                }
            });
        })
    };
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(move || Some(BarAction::new("Save", save))),
    );
    let muscle_options = Signal::derive(move || muscle_groups::options(&own_muscles.get()));
    let trains = Signal::derive(move || {
        muscles.with(|keys| own_muscles.with(|own| muscle_groups::names_text(keys, own)))
    });
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="New exercise" />
                <Stack gap=Gap::Small>
                    <TextField
                        label="Name"
                        value=name
                        on_input=Callback::new(move |v: String| {
                            name_error.set(String::new());
                            picked.set(false);
                            name.set(v);
                        })
                        placeholder="Bench press"
                        error=name_error
                    />
                    {move || {
                        let list = suggestions.get();
                        (!list.is_empty())
                            .then(|| {
                                let rows = list
                                    .into_iter()
                                    .map(|s| {
                                        let detail = format!(
                                            "{}, {}",
                                            muscle_groups::names_text(
                                                &s.muscles[..1].iter().map(|k| k.to_string()).collect::<Vec<_>>(),
                                                &[],
                                            ),
                                            kind_text(s.kind).to_lowercase(),
                                        );
                                        view! {
                                            <MenuRow
                                                title=s.name
                                                value=Signal::stored(detail)
                                                chevron=false
                                                on_press=Callback::new(move |()| pick.run(s))
                                            />
                                        }
                                    })
                                    .collect_view();
                                view! { <MenuGroup header="Suggestions">{rows}</MenuGroup> }
                            })
                    }}
                </Stack>
                <Stack gap=Gap::Small>
                    <Text>"Kind"</Text>
                    <Choice
                        options=Signal::derive(kind_options)
                        selected=Signal::derive(move || Some(kind.get()))
                        on_select=Callback::new(move |i: usize| kind.set(i))
                    />
                    <Text>"Measured by"</Text>
                    <Choice
                        options=Signal::derive(measure_options)
                        selected=Signal::derive(move || Some(measure.get()))
                        on_select=Callback::new(move |i: usize| measure.set(i))
                    />
                </Stack>
                <MenuGroup>
                    <MenuRow
                        title="Trains"
                        icon=IconName::Dumbbell
                        value=trains
                        on_press=Callback::new(move |()| {
                            trains_draft.set(muscles.get_untracked());
                            trains_open.set(true);
                        })
                    />
                </MenuGroup>
            </Stack>
        </Page>
        <MultiPickDialog
            title="Trains"
            open=trains_open
            options=muscle_options
            draft=trains_draft
            max=MUSCLES_MAX
            ordered=true
            hint="Up to three. The first one you tap is the main one."
            extra=("Add a muscle group".to_string(), Callback::new(move |()| add_muscle.set(true)))
            on_done=Callback::new(move |()| muscles.set(trains_draft.get_untracked()))
        />
        <AddMuscleDialog
            open=add_muscle
            groups=own_muscles
            on_added=Callback::new(move |group: MuscleGroup| {
                trains_draft
                    .update(|list| {
                        super::multi_pick::toggle(list, group.key(), MUSCLES_MAX);
                    })
            })
        />
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::record::Timestamp;

    fn exercise(muscles: &[&str], types: &[&str]) -> Exercise {
        Exercise {
            meta: RecordMeta::new(RecordId::new("e"), Timestamp(1)),
            name: "Bench".into(),
            kind: ExerciseKind::Barbell,
            measure: Measure::Weight,
            aliases: vec![],
            muscles: muscles.iter().map(|m| m.to_string()).collect(),
            workout_types: types.iter().map(|t| t.to_string()).collect(),
        }
    }

    #[test]
    fn details_read_kind_and_measure() {
        assert_eq!(details_text(&exercise(&[], &[])), "Barbell \u{b7} Weight");
    }

    #[test]
    fn types_are_marked_auto_when_derived_from_the_primary_muscle() {
        assert_eq!(
            types_text(&exercise(&["triceps"], &[]), &[]),
            "Push, Upper (auto)"
        );
        assert_eq!(types_text(&exercise(&["triceps"], &["legs"]), &[]), "Legs");
        assert_eq!(types_text(&exercise(&[], &[]), &[]), "None");
    }

    #[test]
    fn usage_names_plans_and_machines() {
        assert_eq!(
            usage_text(0, 0),
            "It is not used in a plan or on a machine."
        );
        assert_eq!(usage_text(1, 0), "Used in 1 plan.");
        assert_eq!(usage_text(0, 3), "Used on 3 machines.");
        assert_eq!(usage_text(2, 1), "Used in 2 plans and on 1 machine.");
    }
}
