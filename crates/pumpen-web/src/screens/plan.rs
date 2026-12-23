//! Screen `plan`, the plan editor. Owned by task #44, rebuilt as one screen by task #309.
//!
//! Name, exercises and type on one page. "Add exercise" opens the sheet of #305, which stays
//! open to add several; a tap on an exercise opens a sheet with its targets. The draft lives in
//! `AppState` until it is saved or discarded, and leaving with changes asks first. The tap bar
//! has Back and Save (ADR 0012).

use std::collections::HashMap;

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::{Gym, order_for_picking};
use pumpen_core::kinds::Measure;
use pumpen_core::logging::{AppSettings, Load};
use pumpen_core::machine::Machine;
use pumpen_core::muscle::{MuscleGroup, muscle_name};
use pumpen_core::plan::{Plan, PlanStep, move_step, remove_step, validate};
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_core::units::Grams;
use pumpen_core::weights::format_kg_exact;
use pumpen_core::workout_type::{WorkoutType, type_name};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::card::ButtonRow;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::input::{Choice, Stepper, TextField};
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow, RowTone};
use pumpen_ui::reorder::{ReorderItem, ReorderList, ReorderRow};
use pumpen_ui::sheet::Sheet;
use pumpen_ui::swipe_row::SwipeRow;
use pumpen_ui::text::{Button, ButtonVariant, PageTitle, Text};

use crate::nav::{
    IdentifyIntent, Screen, back, history_back, navigate, open_tab, show_toast, use_bar,
    use_leave_guard,
};
use crate::screens::add_exercise::{AddExerciseSheet, Picked};
use crate::screens::identify::take_picked_machine;
use crate::screens::muscle_groups;
use crate::screens::summary::{Values, load_stepper, plan_name_for, reps_stepper, weight_list};
use crate::screens::workout::commit_typing;
use crate::screens::workout_types::{self, AddTypeDialog};
use crate::state::{AppState, PlanDraft};

const DEFAULT_SETS: u32 = 3;
const DEFAULT_REPS: u32 = 10;
const DEFAULT_SECONDS: u32 = 600;
const MAX_SETS: u32 = 20;
const MAX_MINUTES: u32 = 180;

fn empty_plan(state: &AppState) -> Plan {
    Plan {
        meta: RecordMeta::new(state.ids.new_id(), state.clock.now()),
        name: String::new(),
        steps: Vec::new(),
        workout_type: None,
    }
}

/// Makes the editor start with a new plan, keeping an unsaved new one. Call before navigating
/// to [`Screen::PlanWizard`].
pub(super) fn start_new(state: &AppState) {
    let kept = state.plan_draft.with_untracked(|d| {
        d.as_ref()
            .is_some_and(|d| d.original.is_none() && d.is_changed())
    });
    if !kept {
        state.plan_draft.set(Some(PlanDraft {
            plan: empty_plan(state),
            original: None,
        }));
    }
}

/// Makes the editor open `plan`. Call before navigating to [`Screen::PlanWizard`].
pub(super) fn start_with(state: &AppState, plan: Plan) {
    // Unsaved changes of this very plan are continued.
    let kept = state.plan_draft.with_untracked(|d| {
        d.as_ref()
            .is_some_and(|d| d.plan.meta.id == plan.meta.id && d.is_changed())
    });
    if !kept {
        state.plan_draft.set(Some(PlanDraft {
            plan: plan.clone(),
            original: Some(plan),
        }));
    }
}

/// Opens the editor with a new plan (`None`) or with `target`. When that would drop unsaved
/// changes of another plan, `asking` gets the target and [`ReplaceDraft`] asks first.
pub(super) fn edit(state: &AppState, target: Option<Plan>, asking: RwSignal<Option<Option<Plan>>>) {
    let lost = state.plan_draft.with_untracked(|d| {
        d.as_ref().is_some_and(|d| {
            d.is_changed()
                && match &target {
                    Some(plan) => plan.meta.id != d.plan.meta.id,
                    None => d.original.is_some(),
                }
        })
    });
    if lost {
        asking.set(Some(target));
        return;
    }
    match target {
        Some(plan) => start_with(state, plan),
        None => start_new(state),
    }
    navigate(Screen::PlanWizard);
}

/// The question of [`edit`] before unsaved changes are thrown away.
#[component]
pub(super) fn ReplaceDraft(asking: RwSignal<Option<Option<Plan>>>) -> impl IntoView {
    let state = expect_context::<AppState>();
    move || {
        let target = asking.get()?;
        let state = state.clone();
        let discard = Callback::new(move |()| {
            asking.set(None);
            state.plan_draft.set(None);
            edit(&state, target.clone(), asking);
        });
        Some(view! {
            <Dialog
                title="Discard the unsaved plan?"
                actions=vec![
                    DialogAction::new(
                        "Keep",
                        ButtonVariant::Plain,
                        Callback::new(move |()| asking.set(None)),
                    ),
                    DialogAction::new("Discard", ButtonVariant::Danger, discard),
                ]
            >
                <Text>"Another plan has changes that are not saved yet."</Text>
            </Dialog>
        })
    }
}

/// "3 × 12 · 30 kg", "10 min" or "2 × 10 min".
pub(super) fn target_text(step: &PlanStep, measure: Measure) -> String {
    let sets = step.target_sets;
    if measure == Measure::Duration {
        return match step.target_seconds {
            Some(seconds) => {
                let minutes = format!("{}\u{a0}min", (seconds + 30) / 60);
                if sets > 1 {
                    format!("{sets} \u{d7} {minutes}")
                } else {
                    minutes
                }
            }
            None if sets == 1 => "1 set".to_string(),
            None => format!("{sets} sets"),
        };
    }
    let text = format!("{sets} \u{d7} {}", step.target_reps);
    match step.target_weight {
        Some(weight) if measure == Measure::Weight => {
            format!("{text} \u{b7} {}\u{a0}kg", format_kg_exact(weight))
        }
        _ => text,
    }
}

/// The name an unnamed plan gets: the two muscles most of its exercises train.
pub(super) fn proposed_name(
    steps: &[PlanStep],
    exercises: &[Exercise],
    own: &[MuscleGroup],
) -> String {
    let mut count: Vec<(&str, usize)> = Vec::new();
    for step in steps {
        let muscle = exercises
            .iter()
            .find(|e| e.meta.id == step.exercise)
            .and_then(|e| e.muscles.first())
            .and_then(|key| muscle_name(key, own));
        if let Some(muscle) = muscle {
            match count.iter_mut().find(|(name, _)| *name == muscle) {
                Some((_, n)) => *n += 1,
                None => count.push((muscle, 1)),
            }
        }
    }
    // Stable: among equals the muscle that came first leads.
    count.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let muscles: Vec<String> = count.iter().map(|(name, _)| name.to_string()).collect();
    plan_name_for(&muscles)
}

/// The step a pick adds: three sets of ten, or one of ten minutes for a timed exercise.
fn new_step(exercise: &Exercise, machine: Option<RecordId>) -> PlanStep {
    let timed = exercise.measure == Measure::Duration;
    PlanStep {
        exercise: exercise.meta.id.clone(),
        machine,
        target_sets: if timed { 1 } else { DEFAULT_SETS },
        target_reps: if timed { 1 } else { DEFAULT_REPS },
        target_weight: None,
        target_seconds: timed.then_some(DEFAULT_SECONDS),
    }
}

#[derive(Clone)]
struct Library {
    exercises: Vec<Exercise>,
    machines: Vec<Machine>,
    muscles: Vec<MuscleGroup>,
    /// The gym whose machines say which weights there are.
    gym: RecordId,
}

async fn load(state: &AppState) -> Library {
    let gyms: Vec<Gym> = state.gyms().list().await.unwrap_or_default();
    let last = state
        .repository::<AppSettings>()
        .list()
        .await
        .unwrap_or_default()
        .into_iter()
        .next()
        .and_then(|s| s.last_gym);
    let gym = state
        .single_gym
        .get_untracked()
        .or(last)
        .filter(|id| gyms.iter().any(|g| &g.meta.id == id))
        .or_else(|| {
            order_for_picking(&gyms, None)
                .first()
                .map(|g| g.meta.id.clone())
        })
        .unwrap_or_else(|| RecordId::new(""));
    Library {
        exercises: state.exercises().list().await.unwrap_or_default(),
        machines: state
            .repository::<Machine>()
            .list()
            .await
            .unwrap_or_default(),
        muscles: muscle_groups::load(state).await,
        gym,
    }
}

impl Default for Library {
    fn default() -> Self {
        Self {
            exercises: Vec::new(),
            machines: Vec::new(),
            muscles: Vec::new(),
            gym: RecordId::new(""),
        }
    }
}

impl Library {
    fn exercise(&self, id: &RecordId) -> Option<&Exercise> {
        self.exercises.iter().find(|e| &e.meta.id == id)
    }

    fn name(&self, id: &RecordId) -> String {
        self.exercise(id)
            .map_or_else(|| "Unknown exercise".to_string(), |e| e.name.clone())
    }

    fn measure(&self, id: &RecordId) -> Measure {
        self.exercise(id).map_or(Measure::Weight, |e| e.measure)
    }

    /// The machine the step names, else the one of the gym that has its exercise.
    fn machine(&self, step: &PlanStep) -> Option<&Machine> {
        let live = || self.machines.iter().filter(|m| !m.meta.is_deleted());
        live()
            .find(|m| Some(&m.meta.id) == step.machine.as_ref())
            .or_else(|| live().find(|m| m.gym == self.gym && m.exercises.contains(&step.exercise)))
    }

    fn take(&mut self, picked: &Picked) {
        if self.exercise(&picked.exercise.meta.id).is_none() {
            self.exercises.push(picked.exercise.clone());
        }
    }
}

/// The signals of the screen. All are owned by it but `draft`, which the app keeps.
#[derive(Clone, Copy)]
struct Editor {
    draft: RwSignal<Option<PlanDraft>>,
    library: RwSignal<Library>,
    message: RwSignal<Option<String>>,
}

impl Editor {
    fn plan<T: Default>(&self, read: impl FnOnce(&Plan) -> T) -> T {
        self.draft
            .with(|d| d.as_ref().map(|d| read(&d.plan)).unwrap_or_default())
    }

    fn change(&self, change: impl FnOnce(&mut Plan)) {
        self.draft.update(|d| {
            if let Some(d) = d {
                change(&mut d.plan);
            }
        });
    }

    fn step(&self, index: usize, change: impl FnOnce(&mut PlanStep)) {
        self.change(|p| {
            if let Some(step) = p.steps.get_mut(index) {
                change(step);
            }
        });
    }

    /// Nothing is left to lose: going back no longer asks.
    fn settle(&self) {
        self.draft.update(|d| {
            if let Some(d) = d {
                d.original = Some(d.plan.clone());
            }
        });
    }

    fn is_changed(&self) -> bool {
        self.draft
            .with_untracked(|d| d.as_ref().is_some_and(PlanDraft::is_changed))
    }

    fn add_machine(&self, machine: &Machine, exercise: &RecordId) {
        let Some(exercise) = self
            .library
            .with_untracked(|l| l.exercise(exercise).cloned())
        else {
            return;
        };
        let step = new_step(&exercise, Some(machine.meta.id.clone()));
        self.change(|p| {
            if !p.steps.iter().any(|s| s.exercise == step.exercise) {
                p.steps.push(step);
            }
        });
    }
}

/// The plan editor.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    // After a reload there is no draft: start over with a new plan.
    if state.plan_draft.with_untracked(Option::is_none) {
        start_new(&state);
    }
    let editor = Editor {
        draft: state.plan_draft,
        library: RwSignal::new(Library::default()),
        message: RwSignal::new(None),
    };
    let loaded = RwSignal::new(false);
    let adding = RwSignal::new(false);
    let editing = RwSignal::new(None::<usize>);
    let removing = RwSignal::new(None::<usize>);
    let leaving = RwSignal::new(false);
    let deleting = RwSignal::new(false);
    let type_open = RwSignal::new(false);
    let type_adding = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let own_types: RwSignal<Vec<WorkoutType>> = RwSignal::new(Vec::new());
    // A scanned machine with more than one exercise: which one is meant?
    let which: RwSignal<Option<Machine>> = RwSignal::new(None);

    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            own_types.try_set(workout_types::load(&state).await);
            let library = load(&state).await;
            let scanned = take_picked_machine();
            if editor.library.try_set(library).is_some() {
                return;
            }
            loaded.try_set(true);
            let Some(id) = scanned else {
                return;
            };
            let machine = state.repository::<Machine>().get(&id).await.ok().flatten();
            let Some(machine) = machine else {
                editor
                    .message
                    .try_set(Some("That machine was not found.".to_string()));
                return;
            };
            match machine.exercises.as_slice() {
                [] => {
                    editor
                        .message
                        .try_set(Some(format!("{} has no exercise yet.", machine.name)));
                }
                [one] => editor.add_machine(&machine, &one.clone()),
                _ => {
                    which.try_set(Some(machine));
                }
            }
        });
    }

    use_leave_guard(move || {
        commit_typing();
        let changed = editor.is_changed();
        if changed {
            editing.set(None);
            adding.set(false);
            leaving.set(true);
        }
        changed
    });

    let save = {
        let state = state.clone();
        Callback::new(move |()| {
            commit_typing();
            leaving.set(false);
            if saving.get_untracked() {
                return;
            }
            let Some(mut plan) = editor
                .draft
                .with_untracked(|d| d.as_ref().map(|d| d.plan.clone()))
            else {
                return;
            };
            plan.name = plan.name.trim().to_string();
            if plan.name.is_empty() {
                plan.name = editor
                    .library
                    .with_untracked(|l| proposed_name(&plan.steps, &l.exercises, &l.muscles));
            }
            // A type that was removed meanwhile is not kept.
            if let Some(key) = plan.workout_type.as_deref()
                && own_types.with_untracked(|own| type_name(key, own).is_none())
            {
                plan.workout_type = None;
            }
            if plan.steps.is_empty() {
                editor
                    .message
                    .set(Some("Add at least one exercise first.".to_string()));
                return;
            }
            if let Err(e) = validate(&plan) {
                editor.message.set(Some(format!("Cannot save: {e}.")));
                return;
            }
            plan.meta.touch(state.clock.now());
            saving.set(true);
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match state.repository::<Plan>().put(&plan).await {
                    Ok(()) => {
                        editor.settle();
                        show_toast("Saved");
                        back();
                    }
                    Err(e) => {
                        editor
                            .message
                            .try_set(Some(format!("The plan could not be saved: {e}")));
                        saving.try_set(false);
                    }
                }
            });
        })
    };
    use_bar(
        Signal::stored(Some(history_back())),
        Signal::stored(Some(
            BarAction::new("Save", save).enabled(Signal::derive(move || !saving.get())),
        )),
    );

    let is_new = editor
        .draft
        .with_untracked(|d| d.as_ref().is_some_and(|d| d.original.is_none()));
    let title = if is_new { "New plan" } else { "Edit plan" };
    let name = Signal::derive(move || editor.plan(|p| p.name.clone()));
    let placeholder = move || {
        editor
            .library
            .with(|l| editor.plan(|p| proposed_name(&p.steps, &l.exercises, &l.muscles)))
    };
    let name_field = move || {
        // Rebuilt only when the proposal changes, which typing a name does not.
        let placeholder = Memo::new(move |_| placeholder());
        move || {
            view! {
                <TextField
                    label="Plan name"
                    value=name
                    on_input=Callback::new(move |v: String| editor.change(|p| p.name = v))
                    placeholder=placeholder.get()
                />
            }
        }
    };
    // How the list looks: without rows, with one, or with rows to reorder.
    let shape = Memo::new(move |_| editor.plan(|p| p.steps.len().min(2)));
    let clock = state.clock;
    let reorder = Callback::new(move |(from, to): (usize, usize)| {
        commit_typing();
        editor.change(|p| {
            let _ = move_step(p, from, to, &clock);
        });
    });
    let step_rows = move || {
        let steps = editor.plan(|p| p.steps.clone());
        let many = steps.len() > 1;
        editor.library.with(|l| {
            steps
                .iter()
                .enumerate()
                .map(|(i, step)| {
                    let title = l.name(&step.exercise);
                    let value = target_text(step, l.measure(&step.exercise));
                    view! {
                        <ReorderItem>
                            <SwipeRow label="Remove" on_swipe=Callback::new(move |()| removing.set(Some(i)))>
                                <ReorderRow label=title.clone() handle=many>
                                    <MenuRow
                                        title=title
                                        value=Signal::stored(value)
                                        chevron={!many}
                                        on_press=Callback::new(move |()| editing.set(Some(i)))
                                    />
                                </ReorderRow>
                            </SwipeRow>
                        </ReorderItem>
                    }
                })
                .collect_view()
        })
    };
    let rows = move || {
        let footer = match shape.get() {
            0 => return view! { <Text>"Add the exercises of this plan."</Text> }.into_any(),
            1 => "Tap an exercise to set its targets.",
            _ => "Drag \u{2261} to change the order. Tap an exercise to set its targets.",
        };
        view! {
            <MenuGroup footer=footer>
                <ReorderList on_move=reorder>{step_rows}</ReorderList>
            </MenuGroup>
        }
        .into_any()
    };
    let type_value = Signal::derive(move || {
        let key = editor.plan(|p| p.workout_type.clone());
        own_types.with(|own| {
            key.and_then(|k| type_name(&k, own).map(str::to_string))
                .unwrap_or_else(|| "None".to_string())
        })
    });

    let add_sheet = {
        let state = state.clone();
        move || {
            if !adding.get() || !loaded.get() {
                return None;
            }
            let person = state
                .active_person
                .get_untracked()
                .map_or_else(|| RecordId::new(""), |p| p.meta.id);
            let gym = editor.library.with_untracked(|l| l.gym.clone());
            let marked = Signal::derive(move || {
                editor.plan(|p| {
                    p.steps
                        .iter()
                        .map(|s| s.exercise.clone())
                        .collect::<Vec<_>>()
                })
            });
            let on_pick = Callback::new(move |picked: Picked| {
                editor.library.update(|l| l.take(&picked));
                let step = new_step(&picked.exercise, None);
                editor.change(|p| {
                    if !p.steps.iter().any(|s| s.exercise == step.exercise) {
                        p.steps.push(step);
                    }
                });
            });
            let on_unpick = Callback::new(move |id: RecordId| {
                editor.change(|p| p.steps.retain(|s| s.exercise != id));
            });
            let on_scan = Callback::new(move |()| {
                adding.set(false);
                navigate(Screen::Identify(IdentifyIntent::PickScan));
            });
            Some(view! {
                <AddExerciseSheet
                    gym=gym
                    person=person
                    marked=marked
                    bare=true
                    on_pick=on_pick
                    on_unpick=on_unpick
                    on_scan=on_scan
                    on_close=Callback::new(move |()| adding.set(false))
                />
            })
        }
    };

    let which_sheet = move || {
        let machine = which.get()?;
        let rows = editor.library.with(|l| {
            machine
                .exercises
                .iter()
                .map(|id| {
                    let (id, machine) = (id.clone(), machine.clone());
                    view! {
                        <MenuRow
                            title=l.name(&id)
                            chevron=false
                            on_press=Callback::new(move |()| {
                                editor.add_machine(&machine, &id);
                                which.set(None);
                            })
                        />
                    }
                })
                .collect_view()
        });
        Some(view! {
            <Sheet title="Which exercise?" on_close=Callback::new(move |()| which.set(None))>
                <MenuGroup header=machine.name.clone()>{rows}</MenuGroup>
            </Sheet>
        })
    };

    let step_sheet = move || {
        let index = editing.get()?;
        Some(step_sheet(editor, index, editing, removing))
    };

    let type_sheet = move || {
        if !type_open.get() {
            return None;
        }
        let choices = Memo::new(move |_| own_types.with(|own| workout_types::choices(own)));
        let labels = Signal::derive(move || {
            choices.with(|c| c.iter().map(|(_, label)| label.clone()).collect::<Vec<_>>())
        });
        let selected = Signal::derive(move || {
            let key = editor.plan(|p| p.workout_type.clone());
            // A key that no longer names a type counts as no type.
            let key = own_types.with(|own| key.filter(|k| type_name(k, own).is_some()));
            Some(choices.with(|c| workout_types::choice_index(c, key.as_deref())))
        });
        let pick = Callback::new(move |i: usize| {
            let key = choices.with(|c| c.get(i).and_then(|(key, _)| key.clone()));
            editor.change(|p| p.workout_type = key);
            type_open.set(false);
        });
        Some(view! {
            <Sheet title="Type" on_close=Callback::new(move |()| type_open.set(false))>
                <Stack>
                    <Choice options=labels selected=selected on_select=pick />
                    <Button
                        label="Add a type"
                        variant=ButtonVariant::Tonal
                        on_press=Callback::new(move |()| type_adding.set(true))
                    />
                </Stack>
            </Sheet>
        })
    };

    let leave_dialog = move || {
        leaving.get().then(|| {
            let discard = Callback::new(move |()| {
                leaving.set(false);
                editor.settle();
                back();
            });
            view! {
                <Dialog
                    title="Save plan?"
                    actions=vec![
                        DialogAction::new(
                            "Keep editing",
                            ButtonVariant::Plain,
                            Callback::new(move |()| leaving.set(false)),
                        ),
                        DialogAction::new("Discard", ButtonVariant::Danger, discard),
                        DialogAction::new("Save", ButtonVariant::Primary, save),
                    ]
                >
                    <Text>"The changes to this plan are not saved yet."</Text>
                </Dialog>
            }
        })
    };

    let remove_dialog = {
        let clock = state.clock;
        move || {
            let i = removing.get()?;
            let id = editor.plan(|p| p.steps.get(i).map(|s| s.exercise.clone()))?;
            let name = editor.library.with_untracked(|l| l.name(&id));
            let confirm = Callback::new(move |()| {
                removing.set(None);
                editor.change(|p| {
                    let _ = remove_step(p, i, &clock);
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
        }
    };

    let delete_row = (!is_new).then(|| {
        view! {
            <MenuGroup>
                <MenuRow
                    title="Delete plan"
                    icon=IconName::Trash
                    tone=RowTone::Danger
                    on_press=Callback::new(move |()| deleting.set(true))
                />
            </MenuGroup>
        }
    });
    let delete_dialog = {
        let state = state.clone();
        move || {
            if !deleting.get() {
                return None;
            }
            let (id, name) = editor.plan(|p| Some((p.meta.id.clone(), p.name.clone())))?;
            let state = state.clone();
            let confirm = Callback::new(move |()| {
                deleting.set(false);
                let (state, id) = (state.clone(), id.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    let now = state.clock.now();
                    match state.repository::<Plan>().soft_delete(&id, now).await {
                        Ok(()) => {
                            editor.settle();
                            show_toast("Plan deleted");
                            // Past the page of the plan that is gone.
                            open_tab(Screen::Plans);
                        }
                        Err(e) => {
                            editor
                                .message
                                .try_set(Some(format!("Could not delete: {e}")));
                        }
                    }
                });
            });
            Some(view! {
                <Dialog
                    title="Delete plan?"
                    actions=vec![
                        DialogAction::new(
                            "Keep",
                            ButtonVariant::Plain,
                            Callback::new(move |()| deleting.set(false)),
                        ),
                        DialogAction::new("Delete", ButtonVariant::Danger, confirm),
                    ]
                >
                    <Text>{format!("{name} will be removed from the plan list.")}</Text>
                </Dialog>
            })
        }
    };

    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title=title />
                {move || editor.message.get().map(|m| view! { <Banner message=m /> })}
                {name_field()}
                <Stack>
                    {rows}
                    <Button
                        label="Add exercise"
                        variant=ButtonVariant::Tonal
                        on_press=Callback::new(move |()| {
                            editor.message.set(None);
                            adding.set(true);
                        })
                    />
                </Stack>
                <MenuGroup>
                    <MenuRow
                        title="Type"
                        value=type_value
                        on_press=Callback::new(move |()| type_open.set(true))
                    />
                </MenuGroup>
                {delete_row}
            </Stack>
            {add_sheet}
            {which_sheet}
            {step_sheet}
            {type_sheet}
            {remove_dialog}
            {leave_dialog}
            {delete_dialog}
            <AddTypeDialog
                open=type_adding
                types=own_types
                on_added=Callback::new(move |added: WorkoutType| {
                    editor.change(|p| p.workout_type = Some(added.key().to_string()));
                })
            />
        </Page>
    }
}

/// A stepper over the whole numbers from 1 to `max`, with its unit below the number.
fn count_stepper(
    value: Signal<u32>,
    max: u32,
    unit: &'static str,
    set: Callback<u32>,
    on_error: Callback<String>,
) -> impl IntoView {
    let labels: Vec<String> = (1..=max).map(|n| n.to_string()).collect();
    view! {
        <Stepper
            labels=Signal::stored(labels)
            selected=Signal::derive(move || Some((value.get().clamp(1, max) - 1) as usize))
            on_change=Callback::new(move |i: usize| set.run(i as u32 + 1))
            on_edit=Callback::new(move |text: String| match text.trim().parse::<u32>() {
                Ok(n) if (1..=max).contains(&n) => set.run(n),
                _ => on_error.run(format!("Enter a whole number from 1 to {max} {unit}.")),
            })
            unit=unit
            inputmode="numeric"
            decrease_label=format!("Fewer {unit}")
            increase_label=format!("More {unit}")
        />
    }
}

/// The targets of one exercise, with "Move up", "Move down" and "Remove".
fn step_sheet(
    editor: Editor,
    index: usize,
    editing: RwSignal<Option<usize>>,
    removing: RwSignal<Option<usize>>,
) -> impl IntoView {
    let error = RwSignal::new(None::<String>);
    let on_error = Callback::new(move |m| error.set(Some(m)));
    let step = editor
        .draft
        .with_untracked(|d| d.as_ref().and_then(|d| d.plan.steps.get(index).cloned()));
    let step = step?;
    let (title, measure, weights) = editor.library.with_untracked(|l| {
        (
            l.name(&step.exercise),
            l.measure(&step.exercise),
            weight_list(l.machine(&step), l.exercise(&step.exercise)),
        )
    });
    let count = editor.plan(|p| p.steps.len());
    let sets = RwSignal::new(step.target_sets);
    let set_sets = Callback::new(move |n| {
        error.set(None);
        sets.set(n);
        editor.step(index, |s| s.target_sets = n);
    });
    let targets = match measure {
        Measure::Duration => {
            let minutes = RwSignal::new((step.target_seconds.unwrap_or(DEFAULT_SECONDS) + 30) / 60);
            let set_minutes = Callback::new(move |n: u32| {
                error.set(None);
                minutes.set(n);
                editor.step(index, |s| s.target_seconds = Some(n * 60));
            });
            count_stepper(minutes.into(), MAX_MINUTES, "min", set_minutes, on_error).into_any()
        }
        _ => {
            let values = Values {
                reps: RwSignal::new(step.target_reps),
                load: RwSignal::new(step.target_weight.map(Load::Weight)),
                on_reps: Callback::new(move |_| {}),
                on_load: Callback::new(move |_| {}),
                on_error,
            };
            let values = Values {
                on_reps: Callback::new(move |n| {
                    error.set(None);
                    values.reps.set(n);
                    editor.step(index, |s| s.target_reps = n);
                }),
                on_load: Callback::new(move |load: Load| {
                    error.set(None);
                    // 0 takes the weight back.
                    let weight = match load {
                        Load::Weight(g) if g != Grams::new(0) => Some(g),
                        _ => None,
                    };
                    values.load.set(weight.map(Load::Weight));
                    editor.step(index, |s| s.target_weight = weight);
                }),
                ..values
            };
            let load =
                (measure == Measure::Weight).then(|| load_stepper(measure, &weights, values));
            view! { {reps_stepper(values)} {load} }.into_any()
        }
    };
    let close = Callback::new(move |()| {
        commit_typing();
        editing.set(None);
    });
    let clock = expect_context::<AppState>().clock;
    let shift = move |to: usize| {
        Callback::new(move |()| {
            commit_typing();
            editor.change(|p| {
                let _ = move_step(p, index, to, &clock);
            });
            editing.set(Some(to));
        })
    };
    Some(view! {
        <Sheet title=title close_label="Done" on_close=close>
            <Stack>
                {move || error.get().map(|m| view! { <Banner message=m /> })}
                {count_stepper(sets.into(), MAX_SETS, "sets", set_sets, on_error)}
                {targets}
                <ButtonRow>
                    <Button
                        label="Move up"
                        variant=ButtonVariant::Tonal
                        disabled={index == 0}
                        on_press=shift(index.saturating_sub(1))
                    />
                    <Button
                        label="Move down"
                        variant=ButtonVariant::Tonal
                        disabled={index + 1 >= count}
                        on_press=shift(index + 1)
                    />
                </ButtonRow>
                <Button
                    label="Remove"
                    variant=ButtonVariant::Plain
                    on_press=Callback::new(move |()| {
                        editing.set(None);
                        removing.set(Some(index));
                    })
                />
            </Stack>
        </Sheet>
    })
}

/// The names of the exercises of `steps`, for a line of a card.
pub(super) fn exercise_names(steps: &[PlanStep], exercises: &HashMap<RecordId, String>) -> String {
    steps
        .iter()
        .filter_map(|s| exercises.get(&s.exercise).map(String::as_str))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::kinds::ExerciseKind;
    use pumpen_core::record::Timestamp;

    fn exercise(id: &str, muscle: &str, measure: Measure) -> Exercise {
        Exercise {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: id.to_string(),
            kind: ExerciseKind::Machine,
            measure,
            aliases: Vec::new(),
            muscles: vec![muscle.to_string()],
            workout_types: Vec::new(),
        }
    }

    #[test]
    fn a_pick_gets_three_sets_of_ten_or_ten_minutes() {
        let press = new_step(&exercise("press", "quads", Measure::Weight), None);
        assert_eq!(target_text(&press, Measure::Weight), "3 \u{d7} 10");
        let bike = new_step(&exercise("bike", "cardio", Measure::Duration), None);
        assert_eq!((bike.target_sets, bike.target_seconds), (1, Some(600)));
        assert_eq!(target_text(&bike, Measure::Duration), "10\u{a0}min");
    }

    #[test]
    fn targets_read_with_weight_and_sets() {
        let mut step = new_step(&exercise("press", "quads", Measure::Weight), None);
        step.target_reps = 12;
        step.target_weight = Some(Grams::new(30_000));
        assert_eq!(
            target_text(&step, Measure::Weight),
            "3 \u{d7} 12 \u{b7} 30\u{a0}kg"
        );
        assert_eq!(target_text(&step, Measure::Level), "3 \u{d7} 12");
        step.target_seconds = Some(1200);
        assert_eq!(
            target_text(&step, Measure::Duration),
            "3 \u{d7} 20\u{a0}min"
        );
    }

    #[test]
    fn an_unnamed_plan_is_named_after_its_two_main_muscles() {
        let all = vec![
            exercise("row", "back", Measure::Weight),
            exercise("press", "chest", Measure::Weight),
            exercise("fly", "chest", Measure::Weight),
        ];
        let steps = |ids: &[&str]| -> Vec<PlanStep> {
            ids.iter()
                .map(|id| new_step(all.iter().find(|e| e.name == *id).unwrap(), None))
                .collect()
        };
        assert_eq!(proposed_name(&[], &all, &[]), "My workout");
        assert_eq!(proposed_name(&steps(&["row"]), &all, &[]), "Back");
        assert_eq!(
            proposed_name(&steps(&["row", "press", "fly"]), &all, &[]),
            "Chest and back"
        );
    }
}
