//! Screen `backup`. Owned by task #45.
//!
//! JSON backup and sets CSV through the share sheet, restore from a backup file and clean up.
//! Restore and clean up change data, so each one first shows what it will do and then waits for
//! a Dialog that asks first (ADR 0012).

use leptos::prelude::*;
use pumpen_core::backup::{
    BackupSummary, ParsedBackup, backup_file_name, backup_to_json, build_backup, parse_backup,
};
use pumpen_core::csv::{SetCsvRow, sets_csv_file_name, write_sets_csv};
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::Gym;
use pumpen_core::logging::{AppSettings, Set as LoggedSet};
use pumpen_core::machine::Machine;
use pumpen_core::muscle::MuscleGroup;
use pumpen_core::person::Person;
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::{Record, RecordId, Timestamp, stores};
use pumpen_core::settings::MachineSetting;
use pumpen_core::weights::format_kg_exact;
use pumpen_core::workout::{Skip, Workout};
use pumpen_core::workout_type::WorkoutType;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::input::FileInput;
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::text::{Button, ButtonVariant, Heading, Text};

use crate::nav::{Screen, replace};
use crate::platform::files::read_file_text;
use crate::platform::share::{ShareOutcome, share_file};
use crate::state::AppState;

/// What waits for the confirmation dialog.
#[derive(Clone)]
enum Pending {
    Restore(ParsedBackup),
    Cleanup,
}

/// Writes the JSON backup of everything, soft-deleted records included, through the share sheet
/// and remembers the time in `AppSettings` unless the user closed the sheet.
/// Call it straight from a tap: sharing needs the gesture.
pub async fn export_json(state: &AppState) -> Result<ShareOutcome, String> {
    let now = state.clock.now();
    let data = state.db().export_all().await.map_err(|e| e.to_string())?;
    let file = build_backup(env!("CARGO_PKG_VERSION"), now, data);
    let outcome = share_file(
        &backup_file_name(now),
        "application/json",
        &backup_to_json(&file),
    )
    .await;
    if outcome != ShareOutcome::Cancelled {
        remember_export(state, now).await?;
    }
    Ok(outcome)
}

/// Stores `last_json_export_at`; creates the settings record if there is none.
async fn remember_export(state: &AppState, now: Timestamp) -> Result<(), String> {
    let repo = state.repository::<AppSettings>();
    let existing = repo.list().await.map_err(|e| e.to_string())?;
    let settings = match existing.into_iter().next() {
        Some(mut s) => {
            s.last_json_export_at = Some(now);
            s.meta.touch(now);
            s
        }
        None => {
            let mut s = AppSettings::new(&state.ids, &state.clock);
            s.last_json_export_at = Some(now);
            s
        }
    };
    repo.put(&settings).await.map_err(|e| e.to_string())
}

/// The id-to-name lookups the CSV needs.
fn name_of<T>(records: &[T], id: &RecordId, name: impl Fn(&T) -> &str) -> String
where
    T: Record,
{
    records
        .iter()
        .find(|r| r.meta().id == *id)
        .map(|r| name(r).to_string())
        .unwrap_or_default()
}

/// One CSV row per live set, oldest first. The set number counts within the workout and the
/// exercise.
fn csv_rows(
    sets: &[LoggedSet],
    workouts: &[Workout],
    people: &[Person],
    exercises: &[Exercise],
    machines: &[Machine],
    gyms: &[Gym],
) -> Vec<SetCsvRow> {
    let mut sets: Vec<&LoggedSet> = sets.iter().filter(|s| !s.meta.is_deleted()).collect();
    sets.sort_by(|a, b| {
        (a.started_at, a.meta.id.as_str()).cmp(&(b.started_at, b.meta.id.as_str()))
    });
    let mut counts: std::collections::HashMap<(&RecordId, &RecordId), u32> =
        std::collections::HashMap::new();
    sets.into_iter()
        .map(|set| {
            let count = counts.entry((&set.workout, &set.exercise)).or_insert(0);
            *count += 1;
            let workout = workouts.iter().find(|w| w.meta.id == set.workout);
            let (y, m, d) = workout
                .map_or(set.started_at, |w| w.started_at)
                .to_utc_ymd();
            SetCsvRow {
                date: format!("{y:04}-{m:02}-{d:02}"),
                workout: workout
                    .map(|w| name_of(gyms, &w.gym, |g: &Gym| &g.name))
                    .unwrap_or_default(),
                person: name_of(people, &set.person, |p: &Person| &p.name),
                exercise: name_of(exercises, &set.exercise, |e: &Exercise| &e.name),
                machine: set
                    .machine
                    .as_ref()
                    .map(|id| name_of(machines, id, |m: &Machine| &m.name))
                    .unwrap_or_default(),
                set_number: *count,
                reps: set.reps.unwrap_or(0),
                weight_kg: set.weight.map(format_kg_exact),
                level: set.level.map(|l| l.get()),
            }
        })
        .collect()
}

/// Shares the sets CSV of all live sets.
async fn export_csv(state: &AppState) -> Result<ShareOutcome, String> {
    fn fail(e: pumpen_core::ports::StoreError) -> String {
        e.to_string()
    }
    let sets = state.repository::<LoggedSet>().list().await.map_err(fail)?;
    let workouts = state
        .repository::<Workout>()
        .list_all()
        .await
        .map_err(fail)?;
    let people = state.people().list_all().await.map_err(fail)?;
    let exercises = state.exercises().list_all().await.map_err(fail)?;
    let machines = state
        .repository::<Machine>()
        .list_all()
        .await
        .map_err(fail)?;
    let gyms = state.gyms().list_all().await.map_err(fail)?;
    let rows = csv_rows(&sets, &workouts, &people, &exercises, &machines, &gyms);
    let now = state.clock.now();
    Ok(share_file(&sets_csv_file_name(now), "text/csv", &write_sets_csv(&rows)).await)
}

/// Exports the current data first, then replaces everything by the backup. Nothing changes if
/// the export did not happen or the replacement fails.
async fn restore(state: &AppState, backup: ParsedBackup) -> Result<String, String> {
    if export_json(state).await? == ShareOutcome::Cancelled {
        return Err(
            "Restore stopped: the current data was not exported, so nothing changed.".into(),
        );
    }
    state
        .db()
        .replace_all(backup.file.stores.clone())
        .await
        .map_err(|e| format!("Restore failed, nothing changed: {e}"))?;
    refresh_state(state).await;
    Ok("Backup restored.".into())
}

/// Points the shared state at the restored data.
async fn refresh_state(state: &AppState) {
    let people = state.people().list().await.unwrap_or_default();
    let has_person = !people.is_empty();
    state.set_active_person(people.into_iter().next());
    let running = state
        .repository::<Workout>()
        .list()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|w| w.ended_at.is_none())
        .max_by_key(|w| w.meta.updated_at)
        .map(|w| w.meta.id);
    state.active_workout.set(running);
    if !has_person {
        replace(Screen::FirstStart);
    }
}

/// Purges soft-deleted records from every store. Returns how many were removed.
async fn clean_up(state: &AppState) -> Result<usize, String> {
    fn fail(e: pumpen_core::ports::StoreError) -> String {
        e.to_string()
    }
    let mut removed = 0;
    removed += state.people().purge_deleted().await.map_err(fail)?;
    removed += state.gyms().purge_deleted().await.map_err(fail)?;
    removed += state.exercises().purge_deleted().await.map_err(fail)?;
    removed += state
        .repository::<Machine>()
        .purge_deleted()
        .await
        .map_err(fail)?;
    removed += state
        .repository::<MachineSetting>()
        .purge_deleted()
        .await
        .map_err(fail)?;
    removed += state
        .repository::<Plan>()
        .purge_deleted()
        .await
        .map_err(fail)?;
    removed += state
        .repository::<Workout>()
        .purge_deleted()
        .await
        .map_err(fail)?;
    removed += state
        .repository::<LoggedSet>()
        .purge_deleted()
        .await
        .map_err(fail)?;
    removed += state
        .repository::<Skip>()
        .purge_deleted()
        .await
        .map_err(fail)?;
    removed += state
        .repository::<AppSettings>()
        .purge_deleted()
        .await
        .map_err(fail)?;
    removed += state
        .repository::<WorkoutType>()
        .purge_deleted()
        .await
        .map_err(fail)?;
    removed += state
        .repository::<MuscleGroup>()
        .purge_deleted()
        .await
        .map_err(fail)?;
    debug_assert_eq!(stores::ALL.len(), 12);
    Ok(removed)
}

/// The counts shown before a restore.
fn summary_lines(summary: &BackupSummary) -> [String; 2] {
    [
        format!("Exported {}", summary.exported_at),
        format!(
            "{} workouts, {} sets, {} people",
            summary.workouts, summary.sets, summary.people
        ),
    ]
}

/// The Backup screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let pending = RwSignal::new(None::<Pending>);
    let message = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);

    // Restore and clean up ask first in a dialog; its second tap runs them (ADR 0012).
    let confirm = {
        let state = state.clone();
        move || {
            let Some(action) = pending.get_untracked() else {
                return;
            };
            if busy.get_untracked() {
                return;
            }
            busy.set(true);
            pending.set(None);
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = match action {
                    Pending::Restore(backup) => restore(&state, backup).await,
                    Pending::Cleanup => clean_up(&state)
                        .await
                        .map(|n| format!("Clean up done: {n} deleted records removed.")),
                };
                message.set(Some(result.unwrap_or_else(|e| e)));
                busy.set(false);
            });
        }
    };
    let export_json_tap = {
        let state = state.clone();
        move |()| {
            let state = state.clone();
            message.set(None);
            wasm_bindgen_futures::spawn_local(async move {
                message.set(Some(match export_json(&state).await {
                    Ok(ShareOutcome::Cancelled) => "Nothing was saved.".to_string(),
                    Ok(_) => "Backup exported.".to_string(),
                    Err(e) => format!("Export failed: {e}"),
                }));
            });
        }
    };
    let export_csv_tap = {
        let state = state.clone();
        move |()| {
            let state = state.clone();
            message.set(None);
            wasm_bindgen_futures::spawn_local(async move {
                message.set(Some(match export_csv(&state).await {
                    Ok(ShareOutcome::Cancelled) => "Nothing was saved.".to_string(),
                    Ok(_) => "Sets exported.".to_string(),
                    Err(e) => format!("Export failed: {e}"),
                }));
            });
        }
    };
    let pick_file = move |file: web_sys::File| {
        message.set(None);
        pending.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            let text = match read_file_text(&file).await {
                Ok(text) => text,
                Err(e) => {
                    message.set(Some(format!("Cannot restore: {e}")));
                    return;
                }
            };
            match parse_backup(&text) {
                Ok(parsed) => pending.set(Some(Pending::Restore(parsed))),
                Err(e) => message.set(Some(format!("Cannot restore: {e}."))),
            }
        });
    };

    view! {
        <Page scroll=true>
            <Stack>
                <Heading level=1>"Backup"</Heading>
                {move || message.get().map(|text| view! { <Banner message=text /> })}
                <Heading>"Export"</Heading>
                <Text>"Save all your data to a file, for example in iCloud Drive or Google Drive."</Text>
                <Button
                    label="Export backup"
                    variant=ButtonVariant::Primary
                    disabled=busy
                    on_press=Callback::new(export_json_tap)
                />
                <Button
                    label="Export sets as CSV"
                    disabled=busy
                    on_press=Callback::new(export_csv_tap)
                />
                <Heading>"Restore"</Heading>
                <Text>"Replaces all data on this phone by a backup file."</Text>
                <FileInput label="Choose backup file" accept="application/json,.json" on_file=Callback::new(pick_file) />
                <Heading>"Clean up"</Heading>
                <Text>"Remove records you deleted. Backups keep them until then."</Text>
                <Button
                    label="Clean up"
                    disabled=busy
                    on_press=Callback::new(move |()| {
                        message.set(None);
                        pending.set(Some(Pending::Cleanup));
                    })
                />
            </Stack>
            {move || {
                pending
                    .get()
                    .map(|action| {
                        let (title, ok, lines) = match &action {
                            Pending::Restore(backup) => {
                                let [date, counts] = summary_lines(&backup.summary);
                                (
                                    "Restore this backup?",
                                    "Restore",
                                    vec![
                                        date,
                                        counts,
                                        "Your current data is exported first, then replaced.".to_string(),
                                    ],
                                )
                            }
                            Pending::Cleanup => (
                                "Clean up now?",
                                "Clean up",
                                vec!["Deleted records are removed for good. Your data stays.".to_string()],
                            ),
                        };
                        let confirm = confirm.clone();
                        let confirm = StoredValue::new_local(confirm);
                        view! {
                            <Dialog
                                title=title
                                actions=vec![
                                    DialogAction::new(
                                        "Cancel",
                                        ButtonVariant::Plain,
                                        Callback::new(move |()| pending.set(None)),
                                    ),
                                    DialogAction::new(
                                        ok,
                                        ButtonVariant::Danger,
                                        Callback::new(move |()| confirm.with_value(|c| c())),
                                    ),
                                ]
                            >
                                {lines
                                    .into_iter()
                                    .map(|line| view! { <Text>{line}</Text> })
                                    .collect_view()}
                            </Dialog>
                        }
                    })
            }}
        </Page>
    }
}
