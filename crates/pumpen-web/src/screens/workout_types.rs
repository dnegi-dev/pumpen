//! Workout types in the app: the choice list, the dialog that adds an own type and the loader.
//! Task #162. The plan wizard, the plans list and the settings page share it.

use leptos::prelude::*;
use pumpen_core::ports::Repository;
use pumpen_core::workout_type::{self, BUILTIN, WorkoutType};
use pumpen_ui::feedback::{Dialog, DialogAction};
use pumpen_ui::input::TextField;
use pumpen_ui::text::ButtonVariant;

use crate::nav::show_toast;
use crate::state::AppState;

/// The label of the choice that means no type.
pub(crate) const NO_TYPE: &str = "No type";

/// The live own types by name, ignoring case.
pub(crate) fn sorted(mut types: Vec<WorkoutType>) -> Vec<WorkoutType> {
    types.retain(|t| !t.meta.is_deleted());
    types.sort_by_key(|t| t.name.to_lowercase());
    types
}

/// Reads the live own types, sorted. A failed read gives an empty list.
pub(crate) async fn load(state: &AppState) -> Vec<WorkoutType> {
    sorted(
        state
            .repository::<WorkoutType>()
            .list()
            .await
            .unwrap_or_default(),
    )
}

/// The choices for a plan: no type, the built-in types, then the own ones. Each entry is the
/// type key (`None` for no type) and its label.
pub(crate) fn choices(own: &[WorkoutType]) -> Vec<(Option<String>, String)> {
    let mut list = vec![(None, NO_TYPE.to_string())];
    list.extend(
        BUILTIN
            .iter()
            .map(|b| (Some(b.key.to_string()), b.name.to_string())),
    );
    list.extend(
        own.iter()
            .map(|t| (Some(t.key().to_string()), t.name.clone())),
    );
    list
}

/// The index in `choices` of `key`. An unknown or removed type counts as no type.
pub(crate) fn choice_index(choices: &[(Option<String>, String)], key: Option<&str>) -> usize {
    choices
        .iter()
        .position(|(k, _)| k.is_some() && k.as_deref() == key)
        .unwrap_or(0)
}

/// A dialog that asks for the name of a new own type and saves it. While `open` is `true` it is
/// shown. On success it adds the type to `types`, closes, shows a toast and calls `on_added`.
#[component]
pub fn AddTypeDialog(
    open: RwSignal<bool>,
    types: RwSignal<Vec<WorkoutType>>,
    #[prop(optional)] on_added: Option<Callback<WorkoutType>>,
) -> impl IntoView {
    let state = expect_context::<AppState>();
    let name = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let saving = RwSignal::new(false);
    let close = Callback::new(move |()| {
        open.set(false);
        name.set(String::new());
        error.set(String::new());
    });
    let add = Callback::new(move |()| {
        if saving.get_untracked() {
            return;
        }
        let created = types.with_untracked(|own| {
            workout_type::create(&name.get_untracked(), own, &state.ids, &state.clock)
        });
        let created = match created {
            Ok(t) => t,
            Err(e) => {
                error.set(e.to_string());
                return;
            }
        };
        saving.set(true);
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            match state.repository::<WorkoutType>().put(&created).await {
                Ok(()) => {
                    types
                        .update(|own| *own = sorted([own.clone(), vec![created.clone()]].concat()));
                    close.run(());
                    show_toast("Type added");
                    if let Some(on_added) = on_added {
                        on_added.run(created);
                    }
                }
                Err(e) => error.set(format!("The type could not be saved: {e}")),
            }
            saving.set(false);
        });
    });
    view! {
        <Show when=move || open.get()>
            <Dialog
                title="Add a type"
                actions=vec![
                    DialogAction::new("Cancel", ButtonVariant::Plain, close),
                    DialogAction::new("Add", ButtonVariant::Primary, add)
                        .disabled(Signal::derive(move || saving.get())),
                ]
            >
                <TextField
                    label="Type name"
                    value=name
                    on_input=Callback::new(move |v: String| {
                        error.set(String::new());
                        name.set(v);
                    })
                    placeholder="Arms"
                    error=error
                />
            </Dialog>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::record::{RecordId, RecordMeta, Timestamp};

    fn own(id: &str, name: &str) -> WorkoutType {
        WorkoutType {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: name.to_string(),
        }
    }

    #[test]
    fn the_choices_are_no_type_then_built_in_then_own() {
        let list = choices(&[own("t1", "Arms")]);
        let labels: Vec<_> = list.iter().map(|(_, l)| l.as_str()).collect();
        assert_eq!(
            labels,
            [
                "No type",
                "Push",
                "Pull",
                "Legs",
                "Upper",
                "Lower",
                "Full body",
                "Arms"
            ]
        );
        assert_eq!(list[0].0, None);
        assert_eq!(list[7].0.as_deref(), Some("t1"));
    }

    #[test]
    fn a_key_finds_its_choice_and_an_unknown_one_means_no_type() {
        let list = choices(&[own("t1", "Arms")]);
        assert_eq!(choice_index(&list, Some("legs")), 3);
        assert_eq!(choice_index(&list, Some("t1")), 7);
        assert_eq!(choice_index(&list, Some("gone")), 0);
        assert_eq!(choice_index(&list, None), 0);
    }

    #[test]
    fn own_types_are_sorted_ignoring_case_and_removed_ones_dropped() {
        let mut gone = own("t3", "Gone");
        gone.meta.soft_delete(Timestamp(2));
        let names: Vec<_> = sorted(vec![own("t1", "core"), own("t2", "Arms"), gone])
            .into_iter()
            .map(|t| t.name)
            .collect();
        assert_eq!(names, ["Arms", "core"]);
    }
}
