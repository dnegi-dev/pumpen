//! Screen `reminder`. Owned by task #45.
//!
//! The banner on Home that asks for a backup once the last JSON export is older than the chosen interval.

use leptos::prelude::*;
use pumpen_core::backup::{BackupReminder, needs_reminder};
use pumpen_core::logging::{AppSettings, Set as LoggedSet};
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::workout::Workout;
use pumpen_ui::feedback::Banner;

use super::backup::export_json;
use crate::platform::share::ShareOutcome;
use crate::state::AppState;

/// Whether the banner is due now.
async fn due(state: &AppState) -> bool {
    let has_data = !state
        .repository::<Workout>()
        .list()
        .await
        .unwrap_or_default()
        .is_empty()
        || !state
            .repository::<LoggedSet>()
            .list()
            .await
            .unwrap_or_default()
            .is_empty();
    let last = state
        .repository::<AppSettings>()
        .list()
        .await
        .unwrap_or_default()
        .into_iter()
        .next()
        .map(|s| (s.last_json_export_at, s.backup_reminder))
        .unwrap_or((None, BackupReminder::default()));
    needs_reminder(has_data, last.0, state.clock.now(), last.1)
}

/// The backup reminder banner shown on top of Home.
#[component]
pub fn ReminderBanner() -> impl IntoView {
    let state = expect_context::<AppState>();
    let shown = RwSignal::new(false);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let is_due = due(&state).await;
            shown.try_set(is_due);
        });
    }
    let export = move |()| {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(outcome) = export_json(&state).await
                && outcome != ShareOutcome::Cancelled
            {
                shown.try_set(false);
            }
        });
    };
    let on_action = Callback::new(export);
    view! {
        <Show when=move || shown.get()>
            <Banner
                message="Your data is not backed up. Export it now."
                action_label="Export"
                on_action=on_action
            />
        </Show>
    }
}
