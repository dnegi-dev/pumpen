//! App state. Owned by task #37.
//!
//! `AppState` is provided through context by the shell. It owns the open database, the browser
//! adapters and the signals every screen reads: the active person and the
//! running workout.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::Gym;
use pumpen_core::logging::{AppSettings, ScreenTransition};
use pumpen_core::person::Person;
use pumpen_core::plan::Plan;
use pumpen_core::ports::Repository;
use pumpen_core::record::{Record, RecordId, stores};
use pumpen_core::settings::MachineSetting;

use crate::nav::Screen;
use crate::platform::clock::BrowserClock;
use crate::platform::ids::BrowserIdSource;
use crate::storage::{Database, IdbRepository, StorageError};

/// What every screen shares.
#[derive(Clone)]
pub struct AppState {
    // The handle is `Send + Sync` (context needs it) while `Database` itself is not.
    db: StoredValue<Database, LocalStorage>,
    pub clock: BrowserClock,
    pub ids: BrowserIdSource,
    /// The person whose turn it is. `None` until a person exists.
    pub active_person: RwSignal<Option<Person>>,
    /// How screens change; phone-wide, kept in `AppSettings`.
    pub screen_transition: RwSignal<ScreenTransition>,
    /// `Some(gym)`: the owner always trains in this gym (Settings > Gym); the app never asks.
    pub single_gym: RwSignal<Option<RecordId>>,
    /// The workout without `ended_at`, if any.
    pub active_workout: RwSignal<Option<RecordId>>,
    /// Today's group on the Start screen, kept while the owner looks at the people list and
    /// comes back. Cleared when a workout starts.
    pub today_group: RwSignal<Vec<RecordId>>,
    /// The plan in the editor, kept until it is saved or discarded.
    pub plan_draft: RwSignal<Option<PlanDraft>>,
}

/// A plan being edited.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanDraft {
    pub plan: Plan,
    /// The plan as saved; `None` for a new one.
    pub original: Option<Plan>,
}

/// Where an unsaved plan is kept, so a reload does not lose it.
const DRAFT_KEY: &str = "pumpen.plan_draft";

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// Keeps `draft` while it has something to lose and drops the kept one otherwise.
pub fn keep_draft(draft: Option<&PlanDraft>) {
    let Some(storage) = local_storage() else {
        return;
    };
    // A full or locked storage only means the draft does not survive a reload.
    let _ = match draft.filter(|d| d.is_changed()) {
        Some(draft) => storage.set_item(DRAFT_KEY, &draft.to_text()),
        None => storage.remove_item(DRAFT_KEY),
    };
}

/// Where a toast waits while the app loads again.
const NOTICE_KEY: &str = "pumpen.notice";

fn session_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}

/// Keeps `text` for the toast that the next start of the app shows.
pub fn keep_notice(text: &str) {
    if let Some(storage) = session_storage() {
        let _ = storage.set_item(NOTICE_KEY, text);
    }
}

/// The text kept by [`keep_notice`], once.
pub fn take_notice() -> Option<String> {
    let storage = session_storage()?;
    let text = storage.get_item(NOTICE_KEY).ok().flatten()?;
    let _ = storage.remove_item(NOTICE_KEY);
    Some(text)
}

/// The draft kept before the reload; a damaged one is dropped.
fn kept_draft() -> Option<PlanDraft> {
    let storage = local_storage()?;
    let text = storage.get_item(DRAFT_KEY).ok().flatten()?;
    let draft = PlanDraft::from_text(&text);
    if draft.is_none() {
        let _ = storage.remove_item(DRAFT_KEY);
    }
    draft
}

impl PlanDraft {
    fn to_text(&self) -> String {
        serde_json::json!({ "plan": self.plan, "original": self.original }).to_string()
    }

    /// `None` when `text` is not a draft.
    fn from_text(text: &str) -> Option<Self> {
        let mut value: serde_json::Value = serde_json::from_str(text).ok()?;
        let plan = serde_json::from_value(value.get_mut("plan")?.take()).ok()?;
        let original = serde_json::from_value(value.get_mut("original")?.take()).ok()?;
        Some(Self { plan, original })
    }

    /// Whether leaving would lose something.
    pub fn is_changed(&self) -> bool {
        match &self.original {
            Some(original) => &self.plan != original,
            None => {
                !self.plan.name.trim().is_empty()
                    || !self.plan.steps.is_empty()
                    || self.plan.workout_type.is_some()
            }
        }
    }
}

impl AppState {
    /// Opens the database and reads what the first screen depends on. Returns the state and the
    /// screen to start on.
    pub async fn open() -> Result<(AppState, Screen), StorageError> {
        let db = Database::open().await?;
        let people = db.repository::<Person>().list().await.map_err(storage)?;
        let settings = db
            .repository::<AppSettings>()
            .list()
            .await
            .map_err(storage)?
            .into_iter()
            .next();
        let transition = settings
            .as_ref()
            .map_or_else(ScreenTransition::default, |s| s.screen_transition);
        let single_gym = settings.as_ref().and_then(|s| s.single_gym.clone());
        let mut data = db.export_all().await?;
        let workouts = data.remove(stores::WORKOUTS).unwrap_or_default();
        let running = running_workout(&workouts);
        let first = people.into_iter().next();
        let screen = start_screen(first.is_some(), running.clone());
        let state = AppState {
            db: StoredValue::new_local(db),
            clock: BrowserClock,
            ids: BrowserIdSource,
            active_person: RwSignal::new(None),
            screen_transition: RwSignal::new(transition),
            single_gym: RwSignal::new(single_gym),
            active_workout: RwSignal::new(running),
            today_group: RwSignal::new(Vec::new()),
            plan_draft: RwSignal::new(kept_draft()),
        };
        state.set_active_person(first);
        Ok((state, screen))
    }

    /// Makes `person` the active one.
    pub fn set_active_person(&self, person: Option<Person>) {
        self.active_person.set(person);
    }

    /// The open database.
    pub fn db(&self) -> Database {
        self.db.get_value()
    }

    /// The repository of one record type.
    pub fn repository<T: Record>(&self) -> IdbRepository<T> {
        self.db().repository::<T>()
    }

    pub fn people(&self) -> IdbRepository<Person> {
        self.repository()
    }

    pub fn gyms(&self) -> IdbRepository<Gym> {
        self.repository()
    }

    pub fn exercises(&self) -> IdbRepository<Exercise> {
        self.repository()
    }

    pub fn machine_settings(&self) -> IdbRepository<MachineSetting> {
        self.repository()
    }
}

fn storage(e: pumpen_core::ports::StoreError) -> StorageError {
    StorageError::Idb(e.to_string())
}

/// The screen the app opens on: first start without a person, else the running workout, else Home.
fn start_screen(has_person: bool, running: Option<RecordId>) -> Screen {
    match (has_person, running) {
        (false, _) => Screen::FirstStart,
        (true, Some(id)) => Screen::Workout(id),
        (true, None) => Screen::Home,
    }
}

/// The newest live workout that has no `ended_at`.
fn running_workout(workouts: &[serde_json::Value]) -> Option<RecordId> {
    let absent = |v: &serde_json::Value, key: &str| v.get(key).is_none_or(|x| x.is_null());
    workouts
        .iter()
        .filter(|w| absent(w, "deleted_at") && absent(w, "ended_at"))
        .max_by_key(|w| w.get("updated_at").and_then(|t| t.as_i64()).unwrap_or(0))
        .and_then(|w| w.get("id")?.as_str())
        .map(RecordId::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn no_person_means_first_start_even_with_a_workout() {
        assert_eq!(start_screen(false, None), Screen::FirstStart);
        assert_eq!(
            start_screen(false, Some(RecordId::new("w"))),
            Screen::FirstStart
        );
    }

    #[test]
    fn running_workout_opens_its_screen() {
        assert_eq!(
            start_screen(true, Some(RecordId::new("w"))),
            Screen::Workout(RecordId::new("w"))
        );
        assert_eq!(start_screen(true, None), Screen::Home);
    }

    #[test]
    fn finds_the_newest_workout_without_ended_at() {
        let workouts = vec![
            json!({"id": "done", "updated_at": 9, "ended_at": 8}),
            json!({"id": "old", "updated_at": 1}),
            json!({"id": "new", "updated_at": 5, "ended_at": null}),
            json!({"id": "gone", "updated_at": 7, "deleted_at": 7}),
        ];
        assert_eq!(running_workout(&workouts), Some(RecordId::new("new")));
        assert_eq!(running_workout(&workouts[..1]), None);
        assert_eq!(running_workout(&[]), None);
    }
}

#[cfg(test)]
mod draft_tests {
    use super::*;
    use pumpen_core::record::{RecordId, RecordMeta, Timestamp};

    #[test]
    fn a_draft_comes_back_and_a_damaged_one_is_dropped() {
        let plan = Plan {
            meta: RecordMeta::new(RecordId::new("p"), Timestamp(1)),
            name: "Push day".to_string(),
            steps: Vec::new(),
            workout_type: None,
        };
        for original in [None, Some(plan.clone())] {
            let draft = PlanDraft {
                plan: plan.clone(),
                original,
            };
            assert_eq!(PlanDraft::from_text(&draft.to_text()), Some(draft));
        }
        for damaged in ["", "{", "7", "{}", r#"{"plan":1,"original":null}"#] {
            assert_eq!(PlanDraft::from_text(damaged), None, "{damaged}");
        }
    }
}
