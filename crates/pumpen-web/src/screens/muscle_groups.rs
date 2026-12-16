//! Muscle groups in the app: the options list, the dialog that adds an own group and the loader.
//! Task #174. The exercise screens and the settings page share it.

use leptos::prelude::*;
use pumpen_core::muscle::{self, BUILTIN, MuscleGroup};
use pumpen_core::ports::Repository;
use pumpen_ui::feedback::{Dialog, DialogAction};
use pumpen_ui::input::TextField;
use pumpen_ui::text::ButtonVariant;

use crate::nav::show_toast;
use crate::state::AppState;

/// The text for an exercise that trains nothing yet.
pub(crate) const NOT_SET: &str = "Not set";

/// The live own groups by name, ignoring case.
pub(crate) fn sorted(mut groups: Vec<MuscleGroup>) -> Vec<MuscleGroup> {
    groups.retain(|g| !g.meta.is_deleted());
    groups.sort_by_key(|g| g.name.to_lowercase());
    groups
}

/// Reads the live own groups, sorted. A failed read gives an empty list.
pub(crate) async fn load(state: &AppState) -> Vec<MuscleGroup> {
    sorted(
        state
            .repository::<MuscleGroup>()
            .list()
            .await
            .unwrap_or_default(),
    )
}

/// Every group to choose from as (key, name): the built-in ones in their order, then the own
/// ones by name.
pub(crate) fn options(own: &[MuscleGroup]) -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> = BUILTIN
        .iter()
        .map(|b| (b.key.to_string(), b.name.to_string()))
        .collect();
    list.extend(own.iter().map(|g| (g.key().to_string(), g.name.clone())));
    list
}

/// The names of `keys` in order, joined by commas, or "Not set". Unknown or removed groups are
/// skipped.
pub(crate) fn names_text(keys: &[String], own: &[MuscleGroup]) -> String {
    let names: Vec<&str> = keys
        .iter()
        .filter_map(|key| muscle::muscle_name(key, own))
        .collect();
    if names.is_empty() {
        NOT_SET.to_string()
    } else {
        names.join(", ")
    }
}

/// A dialog that asks for the name of a new own group and saves it. While `open` is `true` it is
/// shown. On success it adds the group to `groups`, closes, shows a toast and calls `on_added`.
#[component]
pub fn AddMuscleDialog(
    open: RwSignal<bool>,
    groups: RwSignal<Vec<MuscleGroup>>,
    #[prop(optional)] on_added: Option<Callback<MuscleGroup>>,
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
        let created = groups.with_untracked(|own| {
            muscle::create(&name.get_untracked(), own, &state.ids, &state.clock)
        });
        let created = match created {
            Ok(g) => g,
            Err(e) => {
                error.set(e.to_string());
                return;
            }
        };
        saving.set(true);
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            match state.repository::<MuscleGroup>().put(&created).await {
                Ok(()) => {
                    groups
                        .update(|own| *own = sorted([own.clone(), vec![created.clone()]].concat()));
                    close.run(());
                    show_toast("Muscle group added");
                    if let Some(on_added) = on_added {
                        on_added.run(created);
                    }
                }
                Err(e) => error.set(format!("The muscle group could not be saved: {e}")),
            }
            saving.set(false);
        });
    });
    view! {
        <Show when=move || open.get()>
            <Dialog
                title="Add a muscle group"
                actions=vec![
                    DialogAction::new("Cancel", ButtonVariant::Plain, close),
                    DialogAction::new("Add", ButtonVariant::Primary, add)
                        .disabled(Signal::derive(move || saving.get())),
                ]
            >
                <TextField
                    label="Muscle group name"
                    value=name
                    on_input=Callback::new(move |v: String| {
                        error.set(String::new());
                        name.set(v);
                    })
                    placeholder="Neck"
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

    fn own(id: &str, name: &str) -> MuscleGroup {
        MuscleGroup {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: name.to_string(),
        }
    }

    #[test]
    fn options_are_built_in_then_own() {
        let list = options(&[own("g1", "Neck")]);
        assert_eq!(list.len(), 13);
        assert_eq!(list[0], ("chest".to_string(), "Chest".to_string()));
        assert_eq!(list[12], ("g1".to_string(), "Neck".to_string()));
    }

    #[test]
    fn names_follow_the_key_order_and_skip_unknown_keys() {
        let groups = [own("g1", "Neck")];
        let keys: Vec<String> = ["triceps", "gone", "g1"].map(String::from).to_vec();
        assert_eq!(names_text(&keys, &groups), "Triceps, Neck");
        assert_eq!(names_text(&[], &groups), "Not set");
        assert_eq!(names_text(&["gone".to_string()], &groups), "Not set");
    }

    #[test]
    fn own_groups_are_sorted_ignoring_case_and_removed_ones_dropped() {
        let mut gone = own("g3", "Gone");
        gone.meta.soft_delete(Timestamp(2));
        let names: Vec<_> = sorted(vec![own("g1", "neck"), own("g2", "Abs"), gone])
            .into_iter()
            .map(|g| g.name)
            .collect();
        assert_eq!(names, ["Abs", "neck"]);
    }
}
