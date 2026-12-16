//! Sub-page Exercises: the linked exercises, how each is measured, adding an existing one and
//! creating a new one. Rows act at once, so the bar has no Next.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::kinds::{ExerciseKind, Measure};
use pumpen_core::person::validate_name;
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_ui::card::EmptyState;
use pumpen_ui::feedback::{Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::input::{Choice, TextField};
use pumpen_ui::layout::{Gap, Stack};
use pumpen_ui::menu::{Disclosure, MenuGroup, MenuRow};
use pumpen_ui::text::{Button, ButtonVariant, Text};

use super::{Ctx, MEASURES, measure_at, measure_index, measure_options};
use crate::nav::show_toast;

/// The measure of an exercise in words.
fn measure_text(measure: Measure) -> &'static str {
    MEASURES[measure_index(measure)].1
}

/// The exercise whose measure is being changed: id, name and the measure it has now.
type Changing = (RecordId, String, Measure);

/// The rows, the add row and the disclosure with the create form.
#[component]
pub(super) fn Exercises(ctx: Ctx) -> impl IntoView {
    let new_name = RwSignal::new(String::new());
    let new_measure = RwSignal::new(0usize);
    let creating = RwSignal::new(false);
    let adding = RwSignal::new(false);
    let changing: RwSignal<Option<Changing>> = RwSignal::new(None);
    let chosen = RwSignal::new(0usize);

    let linked = move || {
        let ids = ctx.machine.get().map(|m| m.exercises).unwrap_or_default();
        let all = ctx.exercises.get();
        ids.into_iter()
            .map(|id| {
                all.iter().find(|e| e.meta.id == id).map_or_else(
                    || (id.clone(), "Missing exercise".to_string(), None),
                    |e| (id.clone(), e.name.clone(), Some(e.measure)),
                )
            })
            .collect::<Vec<_>>()
    };
    let confirm_change = Callback::new(move |()| {
        let Some((id, _, current)) = changing.get_untracked() else {
            return;
        };
        changing.set(None);
        let next = measure_at(chosen.get_untracked());
        if next == current {
            return;
        }
        let Some(mut exercise) = ctx
            .exercises
            .get_untracked()
            .into_iter()
            .find(|e| e.meta.id == id)
        else {
            return;
        };
        let state = ctx.state.get_value();
        exercise.measure = next;
        exercise.meta.touch(state.clock.now());
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = state.exercises().put(&exercise).await {
                return ctx.fail(e.to_string());
            }
            ctx.error.set(None);
            show_toast("Measure changed");
            ctx.exercises.update(|all| {
                if let Some(slot) = all.iter_mut().find(|e| e.meta.id == exercise.meta.id) {
                    *slot = exercise;
                }
            });
        });
    });
    // Live exercises that are not linked yet, as (id, name).
    let free = Memo::new(move |_| {
        let ids = ctx.machine.get().map(|m| m.exercises).unwrap_or_default();
        ctx.exercises
            .get()
            .into_iter()
            .filter(|e| !e.meta.is_deleted() && !ids.contains(&e.meta.id))
            .map(|e| (e.meta.id, e.name))
            .collect::<Vec<_>>()
    });
    let names = Signal::derive(move || free.get().into_iter().map(|(_, n)| n).collect());
    let pick = Callback::new(move |index: usize| {
        adding.set(false);
        if let Some((id, _)) = free.get_untracked().get(index).cloned() {
            ctx.apply(
                "Exercise added",
                move |m, _| {
                    m.exercises.push(id);
                    Ok(())
                },
                || {},
            );
        }
    });
    let create = Callback::new(move |()| {
        let state = ctx.state.get_value();
        let existing = ctx.exercises.get_untracked();
        let name = match validate_name(&new_name.get_untracked(), &existing, None) {
            Ok(name) => name,
            Err(e) => return ctx.fail(e.to_string()),
        };
        let exercise = Exercise {
            meta: RecordMeta::new(state.ids.new_id(), state.clock.now()),
            name,
            kind: ExerciseKind::Machine,
            measure: measure_at(new_measure.get_untracked()),
            aliases: Vec::new(),
            muscles: Vec::new(),
            workout_types: Vec::new(),
        };
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = state.exercises().put(&exercise).await {
                return ctx.fail(e.to_string());
            }
            let id = exercise.meta.id.clone();
            ctx.exercises.update(|all| all.push(exercise));
            ctx.apply(
                "Exercise created and added",
                move |m, _| {
                    m.exercises.push(id);
                    Ok(())
                },
                move || {
                    new_name.set(String::new());
                    creating.set(false);
                },
            );
        });
    });
    view! {
        <Stack gap=Gap::Large>
            {move || {
                let items = linked();
                if items.is_empty() {
                    view! {
                        <EmptyState
                            title="No exercise yet"
                            text="No exercise is linked to this machine yet."
                        />
                    }
                    .into_any()
                } else {
                    let rows = items
                        .into_iter()
                        .map(|(id, name, measure)| {
                            let value = measure.map(measure_text).unwrap_or_default().to_string();
                            let label = name.clone();
                            view! {
                                <MenuRow
                                    title=name
                                    value=Signal::stored(value)
                                    on_press=Callback::new(move |()| {
                                        if let Some(measure) = measure {
                                            chosen.set(measure_index(measure));
                                            changing.set(Some((id.clone(), label.clone(), measure)));
                                        }
                                    })
                                />
                            }
                        })
                        .collect_view();
                    view! { <MenuGroup>{rows}</MenuGroup> }.into_any()
                }
            }}
            <Show when=move || !free.get().is_empty()>
                <MenuGroup>
                    <MenuRow
                        title="Add an existing exercise"
                        icon=IconName::Plus
                        chevron=false
                        on_press=Callback::new(move |()| adding.set(true))
                    />
                </MenuGroup>
            </Show>
            <Disclosure label="New exercise" open=creating>
                <Stack gap=Gap::Small>
                    <TextField
                        label="Name"
                        value=new_name
                        on_input=Callback::new(move |text| new_name.set(text))
                    />
                    <Text>"Measured by"</Text>
                    <Choice
                        options=Signal::derive(measure_options)
                        selected=Signal::derive(move || Some(new_measure.get()))
                        on_select=Callback::new(move |i: usize| new_measure.set(i))
                    />
                    <Button label="Create and add" on_press=create />
                </Stack>
            </Disclosure>
        </Stack>
        {move || {
            changing
                .get()
                .map(|(_, name, _)| {
                    view! {
                        <Dialog
                            title=format!("How is {name} measured?")
                            actions=vec![
                                DialogAction::new(
                                    "Cancel",
                                    ButtonVariant::Plain,
                                    Callback::new(move |()| changing.set(None)),
                                ),
                                DialogAction::new("Change", ButtonVariant::Primary, confirm_change),
                            ]
                        >
                            <Choice
                                options=Signal::derive(measure_options)
                                selected=Signal::derive(move || Some(chosen.get()))
                                on_select=Callback::new(move |i: usize| chosen.set(i))
                            />
                            <Text>
                                "Old sets keep the values they were logged with. New sets use the new measure."
                            </Text>
                        </Dialog>
                    }
                })
        }}
        <Show when=move || adding.get()>
            <Dialog
                title="Add an existing exercise"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| adding.set(false)),
                    ),
                ]
            >
                <Choice options=names selected=Signal::derive(|| None::<usize>) on_select=pick />
            </Dialog>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_read_in_words() {
        assert_eq!(measure_text(Measure::Weight), "Weight");
        assert_eq!(measure_text(Measure::Duration), "Time only");
    }
}
