//! Sub-page Details: name, maker and model. Next "Save" saves, Back asks while edits are open.

use leptos::prelude::*;
use pumpen_core::gym::Gym;
use pumpen_core::machine::Machine;
use pumpen_core::person::validate_name;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::RecordId;
use pumpen_ui::feedback::{Dialog, DialogAction};
use pumpen_ui::input::TextField;
use pumpen_ui::layout::{Gap, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{ButtonVariant, Text, TextVariant};

use super::{Ctx, DiscardDialog, use_save_bar};
use crate::nav::{back, show_toast};

/// Renames `machine` to `typed`, checked against the other machines of its gym.
pub(super) fn rename_machine(
    machine: &mut Machine,
    typed: &str,
    all: &[Machine],
) -> Result<(), String> {
    let same_gym: Vec<Machine> = all
        .iter()
        .filter(|m| m.gym == machine.gym)
        .cloned()
        .collect();
    machine.name = validate_name(typed, &same_gym, Some(&machine.meta.id))
        .map_err(|e| format!("The name is not valid: {e}."))?;
    Ok(())
}

/// The reason `machine` cannot move to `target`: a live machine of that gym has its name already
/// (ignoring case). `None` when it can move.
fn move_conflict(machine: &Machine, target: &RecordId, all: &[Machine]) -> Option<String> {
    let name = machine.name.trim().to_lowercase();
    all.iter()
        .any(|m| {
            !m.meta.is_deleted()
                && &m.gym == target
                && m.meta.id != machine.meta.id
                && m.name.trim().to_lowercase() == name
        })
        .then(|| {
            format!(
                "A machine called {} is in that gym already. Rename it first.",
                machine.name
            )
        })
}

/// A typed maker or model: trimmed, `None` when empty.
fn optional_text(typed: &str) -> Option<String> {
    let text = typed.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// The three fields and their saving.
#[component]
pub(super) fn Details(ctx: Ctx) -> impl IntoView {
    let stored = ctx.machine.get_untracked();
    let name = RwSignal::new(stored.as_ref().map(|m| m.name.clone()).unwrap_or_default());
    let maker = RwSignal::new(
        stored
            .as_ref()
            .and_then(|m| m.maker.clone())
            .unwrap_or_default(),
    );
    let model = RwSignal::new(stored.and_then(|m| m.model).unwrap_or_default());
    let dirty = Signal::derive(move || {
        ctx.machine.get().is_some_and(|m| {
            name.get() != m.name
                || optional_text(&maker.get()) != m.maker
                || optional_text(&model.get()) != m.model
        })
    });
    let save = Callback::new(move |()| {
        let Some(mut machine) = ctx.machine.get_untracked() else {
            return;
        };
        let (typed, maker, model) = (
            name.get_untracked(),
            maker.get_untracked(),
            model.get_untracked(),
        );
        let state = ctx.state.get_value();
        ctx.error.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let all = state
                .repository::<Machine>()
                .list()
                .await
                .unwrap_or_default();
            if let Err(message) = rename_machine(&mut machine, &typed, &all) {
                ctx.fail(message);
                return;
            }
            machine.maker = optional_text(&maker);
            machine.model = optional_text(&model);
            machine.meta.touch(state.clock.now());
            match state.repository::<Machine>().put(&machine).await {
                Ok(()) => {
                    ctx.machine.set(Some(machine));
                    show_toast("Saved");
                    back();
                }
                Err(e) => ctx.fail(e.to_string()),
            }
        });
    });
    let asking = use_save_bar(dirty, save);
    let gyms: RwSignal<Vec<Gym>> = RwSignal::new(Vec::new());
    let machines: RwSignal<Vec<Machine>> = RwSignal::new(Vec::new());
    let moving = RwSignal::new(false);
    {
        let state = ctx.state.get_value();
        wasm_bindgen_futures::spawn_local(async move {
            gyms.try_set(state.gyms().list().await.unwrap_or_default());
            machines.try_set(
                state
                    .repository::<Machine>()
                    .list()
                    .await
                    .unwrap_or_default(),
            );
        });
    }
    let gym_name = Signal::derive(move || {
        let Some(machine) = ctx.machine.get() else {
            return String::new();
        };
        gyms.with(|list| {
            list.iter()
                .find(|g| g.meta.id == machine.gym)
                .map(|g| g.name.clone())
                .unwrap_or_default()
        })
    });
    let move_to = Callback::new(move |target: RecordId| {
        moving.set(false);
        let Some(machine) = ctx.machine.get_untracked() else {
            return;
        };
        if machine.gym == target {
            return;
        }
        if let Some(message) = machines.with_untracked(|all| move_conflict(&machine, &target, all))
        {
            return ctx.fail(message);
        }
        let notice = format!(
            "Moved to {}",
            gyms.with_untracked(|list| {
                list.iter()
                    .find(|g| g.meta.id == target)
                    .map(|g| g.name.clone())
                    .unwrap_or_default()
            })
        );
        ctx.apply(
            &notice,
            move |m, _| {
                m.gym = target;
                Ok(())
            },
            || {},
        );
    });
    view! {
        <Stack gap=Gap::Medium>
            <TextField label="Name" value=name on_input=Callback::new(move |v| name.set(v)) />
            <TextField label="Maker" value=maker on_input=Callback::new(move |v| maker.set(v)) />
            <TextField label="Model" value=model on_input=Callback::new(move |v| model.set(v)) />
            <MenuGroup>
                <MenuRow
                    title="Gym"
                    value=gym_name
                    on_press=Callback::new(move |()| moving.set(true))
                />
            </MenuGroup>
        </Stack>
        <DiscardDialog asking=asking />
        <Show when=move || moving.get()>
            <Dialog
                title="Move to another gym"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| moving.set(false)),
                    ),
                ]
            >
                <Text variant=TextVariant::Caption>
                    "Use this when the machine was filed under the wrong gym. Its weights and exercises go with it."
                </Text>
                <MenuGroup>
                    {move || {
                        let current = ctx.machine.get().map(|m| m.gym);
                        let mut list = gyms.get();
                        list.sort_by_key(|g| g.name.to_lowercase());
                        list.into_iter()
                            .map(|g| {
                                let id = g.meta.id.clone();
                                let here = Some(&g.meta.id) == current.as_ref();
                                view! {
                                    <MenuRow
                                        title=g.name
                                        chevron=false
                                        value=Signal::stored(
                                            if here { "Here".to_string() } else { String::new() },
                                        )
                                        on_press=Callback::new(move |()| move_to.run(id.clone()))
                                    />
                                }
                            })
                            .collect_view()
                    }}
                </MenuGroup>
            </Dialog>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::kinds::MachineType;
    use pumpen_core::record::{RecordId, RecordMeta, Timestamp};
    use pumpen_core::units::Grams;
    use pumpen_core::weights::generate_kg;

    fn machine(id: &str, gym: &str, name: &str) -> Machine {
        Machine {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            gym: RecordId::new(gym),
            name: name.to_string(),
            maker: None,
            model: None,
            machine_type: MachineType::Other,
            exercises: Vec::new(),
            identifiers: Vec::new(),
            weights: generate_kg(Grams::new(5000), Grams::new(5000), 2).unwrap(),
            setting_fields: Vec::new(),
            per_exercise_only: false,
            aliases: Vec::new(),
        }
    }

    #[test]
    fn a_name_used_in_the_same_gym_is_refused_but_not_in_another() {
        let mut m = machine("a", "g1", "Row");
        let all = vec![machine("b", "g1", "Curl"), machine("c", "g2", "Press")];
        assert!(rename_machine(&mut m, "curl", &all).is_err());
        assert!(rename_machine(&mut m, "Press", &all).is_ok());
        assert_eq!(m.name, "Press");
        assert!(rename_machine(&mut m, "Press", &all).is_ok());
    }

    #[test]
    fn a_machine_cannot_move_to_a_gym_that_has_its_name() {
        let m = machine("a", "g1", "Row");
        let all = vec![
            m.clone(),
            machine("b", "g2", "row"),
            machine("c", "g3", "Press"),
        ];
        assert!(move_conflict(&m, &RecordId::new("g2"), &all).is_some());
        assert!(move_conflict(&m, &RecordId::new("g3"), &all).is_none());
        assert!(move_conflict(&m, &RecordId::new("g1"), &all).is_none());
    }

    #[test]
    fn maker_and_model_are_trimmed_and_empty_means_none() {
        assert_eq!(optional_text("  Technogym "), Some("Technogym".to_string()));
        assert_eq!(optional_text("   "), None);
    }
}
