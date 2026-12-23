//! Settings > Delete training data (issue #330). What goes and what stays is decided by
//! `pumpen_core::cleanup`; this page shows its counts, asks for the word and reloads.

use leptos::prelude::*;
use pumpen_core::cleanup::{Keep, Removed, cleanup, without_machines};
use pumpen_core::migration::StoreData;
use pumpen_core::ports::Clock;
use pumpen_ui::card::Section;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::input::{TextField, Toggle};
use pumpen_ui::layout::Stack;
use pumpen_ui::text::{Button, ButtonVariant, Text, TextVariant};

use crate::nav::{Screen, navigate};
use crate::screens::settings::confirms_delete;
use crate::screens::workout::forget_place;
use crate::state::{AppState, PlanDraft, keep_draft, keep_notice};

/// The line shown when exercises stay only because a plan uses them.
const USED_STAY: &str = "Exercises used in your plans stay.";

/// "1 set" or "3 sets".
fn count(n: usize, one: &str) -> String {
    let s = if n == 1 { "" } else { "s" };
    format!("{n} {one}{s}")
}

/// What will be deleted, in words.
fn summary(removed: Removed) -> String {
    let mut parts = Vec::new();
    if removed.workouts > 0 || removed.sets > 0 {
        parts.push(format!(
            "{} with {}",
            count(removed.workouts, "workout"),
            count(removed.sets, "set")
        ));
    }
    let training_only = parts.len() == 1;
    for (n, one) in [
        (removed.machines, "machine"),
        (removed.exercises, "exercise"),
        (removed.plans, "plan"),
    ] {
        if n > 0 {
            parts.push(count(n, one));
        }
    }
    match parts.len() {
        0 => "No training data".to_string(),
        1 if training_only => format!("{}, of all people", parts[0]),
        _ => parts.join(", "),
    }
}

/// Deletes in one transaction, tidies what is kept outside the database and loads the app again.
/// On error nothing was deleted.
async fn delete_training_data(state: &AppState, keep: Keep) -> Result<(), String> {
    let data = state.db().export_all().await.map_err(|e| e.to_string())?;
    let draft = state.plan_draft.get_untracked();
    let work = cleanup(
        &data,
        draft.as_ref().map(|d| &d.plan),
        keep,
        state.clock.now(),
    );
    state
        .db()
        .apply_cleanup(&work)
        .await
        .map_err(|e| e.to_string())?;
    forget_place();
    let draft = match draft {
        Some(d) if keep.plans && !keep.machines => Some(PlanDraft {
            plan: without_machines(&d.plan),
            original: d.original.as_ref().map(without_machines),
        }),
        d => d.filter(|_| keep.plans),
    };
    keep_draft(draft.as_ref());
    state.plan_draft.set(draft);
    keep_notice("Training data deleted");
    let window = web_sys::window().ok_or("no browser window")?;
    // Today is the screen the app opens on without a running workout.
    window
        .location()
        .reload()
        .map_err(|_| "the page could not be reloaded".to_string())
}

/// The summary, the two switches, the backup button and the delete button with its question.
#[component]
pub fn TrainingDataPart(error: RwSignal<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let data: RwSignal<Option<StoreData>> = RwSignal::new(None);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            match state.db().export_all().await {
                Ok(all) => data.set(Some(all)),
                Err(e) => error.set(format!("The data could not be read: {e}")),
            }
        });
    }
    let keep_machines = RwSignal::new(true);
    let keep_plans = RwSignal::new(true);
    let keep = move || Keep {
        machines: keep_machines.get(),
        plans: keep_plans.get(),
    };
    let draft = state.plan_draft;
    let now = state.clock.now();
    let removed = Memo::new(move |_| {
        let keep = keep();
        data.with(|data| {
            let data = data.as_ref()?;
            let plan = draft.with(|d| d.as_ref().map(|d| d.plan.clone()));
            Some(cleanup(data, plan.as_ref(), keep, now).removed)
        })
    });
    let text = Signal::derive(move || removed.get().map_or_else(String::new, summary));
    let used_stay = move || keep_plans.get() && !keep_machines.get();
    let running = state.active_workout;
    let nothing = Signal::derive(move || {
        running.with(Option::is_some) || removed.get().is_none_or(|r| r == Removed::default())
    });

    let state = StoredValue::new_local(state);
    let asking = RwSignal::new(false);
    let typed = RwSignal::new(String::new());
    let failed = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let not_confirmed = Signal::derive(move || busy.get() || !confirms_delete(&typed.get()));
    let close = Callback::new(move |()| {
        asking.set(false);
        typed.set(String::new());
        failed.set(String::new());
    });
    let run = Callback::new(move |()| {
        failed.set(String::new());
        busy.set(true);
        let state = state.get_value();
        let keep = Keep {
            machines: keep_machines.get_untracked(),
            plans: keep_plans.get_untracked(),
        };
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = delete_training_data(&state, keep).await {
                failed.set(format!("Nothing was deleted: {e}"));
                busy.set(false);
            }
        });
    });

    view! {
        <Section title="Will be deleted">
            <Text>{move || text.get()}</Text>
        </Section>
        <Stack>
            <Toggle
                label="Keep machines and exercises"
                checked=keep_machines
                on_change=Callback::new(move |v| keep_machines.set(v))
            />
            <Toggle
                label="Keep plans"
                checked=keep_plans
                on_change=Callback::new(move |v| keep_plans.set(v))
            />
            <Show when=used_stay>
                <Text variant=TextVariant::Caption>{USED_STAY}</Text>
            </Show>
        </Stack>
        <Text variant=TextVariant::Caption>"People, gyms and settings always stay."</Text>
        <Stack>
            <Button
                label="Export a backup first"
                variant=ButtonVariant::Tonal
                on_press=Callback::new(|()| navigate(Screen::Backup))
            />
            <Button
                label="Delete training data"
                variant=ButtonVariant::Danger
                disabled=nothing
                on_press=Callback::new(move |()| asking.set(true))
            />
            <Show when=move || running.with(Option::is_some)>
                <Text variant=TextVariant::Caption>"Finish or discard your workout first."</Text>
            </Show>
        </Stack>
        <Show when=move || asking.get()>
            <Dialog
                title="Delete training data?"
                actions=vec![
                    DialogAction::new("Cancel", ButtonVariant::Plain, close),
                    DialogAction::new("Delete", ButtonVariant::Danger, run)
                        .disabled(not_confirmed),
                ]
            >
                <Text>{move || text.get()}</Text>
                <Show when=used_stay>
                    <Text variant=TextVariant::Caption>{USED_STAY}</Text>
                </Show>
                <Text>"This cannot be undone."</Text>
                <TextField
                    label="Type DELETE to confirm"
                    value=typed
                    on_input=Callback::new(move |v| typed.set(v))
                />
                <Show when=move || !failed.with(String::is_empty)>
                    <Banner message=failed.get() />
                </Show>
            </Dialog>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summary_names_what_goes() {
        assert_eq!(summary(Removed::default()), "No training data");
        let mut removed = Removed {
            workouts: 24,
            sets: 312,
            ..Removed::default()
        };
        assert_eq!(summary(removed), "24 workouts with 312 sets, of all people");
        removed.machines = 9;
        removed.exercises = 31;
        removed.plans = 1;
        assert_eq!(
            summary(removed),
            "24 workouts with 312 sets, 9 machines, 31 exercises, 1 plan"
        );
        let only_plans = Removed {
            plans: 2,
            ..Removed::default()
        };
        assert_eq!(summary(only_plans), "2 plans");
    }
}
