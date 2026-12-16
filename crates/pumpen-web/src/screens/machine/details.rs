//! Sub-page Details: name, maker and model. Next "Save" saves, Back asks while edits are open.

use leptos::prelude::*;
use pumpen_core::machine::Machine;
use pumpen_core::person::validate_name;
use pumpen_core::ports::{Clock, Repository};
use pumpen_ui::input::TextField;
use pumpen_ui::layout::{Gap, Stack};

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
    view! {
        <Stack gap=Gap::Medium>
            <TextField label="Name" value=name on_input=Callback::new(move |v| name.set(v)) />
            <TextField label="Maker" value=maker on_input=Callback::new(move |v| maker.set(v)) />
            <TextField label="Model" value=model on_input=Callback::new(move |v| model.set(v)) />
        </Stack>
        <DiscardDialog asking=asking />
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
    fn maker_and_model_are_trimmed_and_empty_means_none() {
        assert_eq!(optional_text("  Technogym "), Some("Technogym".to_string()));
        assert_eq!(optional_text("   "), None);
    }
}
