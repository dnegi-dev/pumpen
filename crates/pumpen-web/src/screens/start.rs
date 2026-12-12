//! Screen `start`. Owned by task #42.
//!
//! Gym (by position or picked) -> today's group in the avatar carousel -> plan -> the magic
//! button's right move, held, starts the workout.

use leptos::prelude::*;
use pumpen_core::gym::{GeoPoint, Gym, choose_gym, confirm_position, order_for_picking};
use pumpen_core::person::{Person, initials};
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{Record, RecordId, RecordMeta, Timestamp, stores};
use pumpen_core::workout::Workout;
use pumpen_ui::carousel::{Carousel, CarouselItem};
use pumpen_ui::feedback::Banner;
use pumpen_ui::gesture::Direction;
use pumpen_ui::input::TextField;
use pumpen_ui::layout::{Page, Stack, Tint};
use pumpen_ui::magic_button::MoveSpec;
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};
use serde::{Deserialize, Serialize};

use crate::nav::{Screen, navigate, use_moves};
use crate::platform::geo;
use crate::state::AppState;

/// How long to wait for the one position fix, in ms.
const FIX_TIMEOUT_MS: u32 = 8000;
/// The tint while nobody is selected.
const NEUTRAL_TINT: &str = "#f2f2f2";

/// The single `app_settings` record. Task #38 adds the full type to the core; until then this
/// screen reads and writes `last_gym` only and keeps every other field as it found it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct AppSettings {
    #[serde(flatten)]
    meta: RecordMeta,
    #[serde(default)]
    last_gym: Option<RecordId>,
    #[serde(flatten)]
    rest: serde_json::Map<String, serde_json::Value>,
}

impl Record for AppSettings {
    const STORE: &'static str = stores::APP_SETTINGS;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

/// `settings` with `last_gym` set; a new record when there is none yet.
fn with_last_gym(
    settings: Option<AppSettings>,
    gym: RecordId,
    new_id: impl FnOnce() -> RecordId,
    now: Timestamp,
) -> AppSettings {
    match settings {
        Some(mut s) => {
            s.last_gym = Some(gym);
            s.meta.touch(now);
            s
        }
        None => AppSettings {
            meta: RecordMeta::new(new_id(), now),
            last_gym: Some(gym),
            rest: serde_json::Map::new(),
        },
    }
}

/// Puts `person` into the group or takes them out. Returns whether the group changed.
fn set_in_group(group: &mut Vec<RecordId>, person: &RecordId, in_group: bool) -> bool {
    let present = group.contains(person);
    match (in_group, present) {
        (true, false) => group.push(person.clone()),
        (false, true) => group.retain(|p| p != person),
        _ => return false,
    }
    true
}

/// The people in `group`, in the order of `people`.
fn group_in_order(people: &[Person], group: &[RecordId]) -> Vec<RecordId> {
    people
        .iter()
        .filter(|p| group.contains(&p.meta.id))
        .map(|p| p.meta.id.clone())
        .collect()
}

/// Everything the screen reads from the database, loaded once.
#[derive(Clone, Default)]
struct Loaded {
    people: Vec<Person>,
    gyms: Vec<Gym>,
    plans: Vec<Plan>,
    last_gym: Option<RecordId>,
}

async fn load(state: &AppState) -> Loaded {
    let people = state.people().list().await.unwrap_or_default();
    let gyms = state.gyms().list().await.unwrap_or_default();
    let plans = state.repository::<Plan>().list().await.unwrap_or_default();
    let settings = state
        .repository::<AppSettings>()
        .list()
        .await
        .unwrap_or_default();
    Loaded {
        people,
        gyms,
        plans,
        last_gym: settings.into_iter().next().and_then(|s| s.last_gym),
    }
}

/// The Start workout screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();

    let loaded = RwSignal::new(None::<Loaded>);
    let fix = RwSignal::new(None::<GeoPoint>);
    let chosen_gym = RwSignal::new(None::<RecordId>);
    let picking = RwSignal::new(false);
    let group = RwSignal::new(Vec::<RecordId>::new());
    let selected = RwSignal::new(0usize);
    let plan = RwSignal::new(None::<RecordId>);
    let new_gym_name = RwSignal::new(String::new());
    let message = RwSignal::new(None::<String>);
    let starting = RwSignal::new(false);

    // Load the data, then take one position fix and choose the gym by it.
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let data = load(&state).await;
            // Today's group starts with the person whose turn it is.
            if let Some(active) = state.active_person.get_untracked() {
                if data.people.iter().any(|p| p.meta.id == active.meta.id) {
                    group.set(vec![active.meta.id.clone()]);
                }
                if let Some(i) = data.people.iter().position(|p| p.meta.id == active.meta.id) {
                    selected.set(i);
                }
            }
            if data.gyms.is_empty() {
                picking.set(true);
            }
            loaded.set(Some(data.clone()));
            match geo::current_position(FIX_TIMEOUT_MS).await {
                Ok(p) => {
                    let point = GeoPoint {
                        lat: p.lat,
                        lon: p.lon,
                    };
                    fix.set(Some(point));
                    match choose_gym(point, &data.gyms) {
                        Some(choice) => chosen_gym.set(Some(choice.gym.meta.id.clone())),
                        None => picking.set(true),
                    }
                }
                Err(_) => picking.set(true),
            }
        });
    }

    let people = Signal::derive(move || loaded.get().map(|l| l.people).unwrap_or_default());
    let items = Signal::derive(move || {
        let group = group.get();
        people
            .get()
            .iter()
            .map(|p| CarouselItem {
                key: p.meta.id.as_str().to_string(),
                image: p.photo.clone(),
                initials: initials(&p.name),
                color: p.color.clone(),
                dimmed: !group.contains(&p.meta.id),
            })
            .collect::<Vec<_>>()
    });
    let tint = Signal::derive(move || {
        people
            .get()
            .get(selected.get())
            .map_or_else(|| NEUTRAL_TINT.to_string(), |p| p.color.clone())
    });

    let change_group = move |index: usize, in_group: bool| {
        let Some(id) = people.with(|list| list.get(index).map(|p| p.meta.id.clone())) else {
            return;
        };
        group.update(|g| {
            set_in_group(g, &id, in_group);
        });
        message.set(None);
    };

    // Picks an existing gym; saves the position fix on it when it has none.
    let pick_gym = {
        let state = state.clone();
        move |id: RecordId| {
            let current = loaded.with_untracked(|l| {
                l.as_ref()
                    .and_then(|l| l.gyms.iter().find(|g| g.meta.id == id).cloned())
            });
            if let (Some(mut gym), Some(point)) = (current, fix.get_untracked())
                && gym.position.is_none()
            {
                confirm_position(&mut gym, point, state.clock.now());
                loaded.update(|l| {
                    if let Some(l) = l {
                        l.gyms.retain(|g| g.meta.id != gym.meta.id);
                        l.gyms.push(gym.clone());
                    }
                });
                let state = state.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let _ = state.gyms().put(&gym).await;
                });
            }
            chosen_gym.set(Some(id));
            picking.set(false);
            message.set(None);
        }
    };

    // Creates a gym at the current position, if there is one.
    let add_gym = {
        let state = state.clone();
        move |()| {
            let name = new_gym_name.get_untracked().trim().to_string();
            if name.is_empty() {
                message.set(Some("Give the gym a name.".to_string()));
                return;
            }
            let now = state.clock.now();
            let gym = Gym {
                meta: RecordMeta::new(state.ids.new_id(), now),
                name,
                position: fix.get_untracked(),
                aliases: Vec::new(),
            };
            loaded.update(|l| {
                if let Some(l) = l {
                    l.gyms.push(gym.clone());
                }
            });
            chosen_gym.set(Some(gym.meta.id.clone()));
            picking.set(false);
            new_gym_name.set(String::new());
            message.set(None);
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = state.gyms().put(&gym).await;
            });
        }
    };

    // The held right move: checks, then starts and saves the workout.
    let start = {
        let state = state.clone();
        move || {
            if starting.get_untracked() {
                return;
            }
            let Some(data) = loaded.get_untracked() else {
                return;
            };
            let Some(gym) = chosen_gym.get_untracked() else {
                message.set(Some("Choose a gym first.".to_string()));
                return;
            };
            let ids = group_in_order(&data.people, &group.get_untracked());
            if ids.is_empty() {
                message.set(Some(
                    "Swipe a person down to add them to today's group.".to_string(),
                ));
                return;
            }
            starting.set(true);
            let chosen_plan = plan
                .get_untracked()
                .and_then(|id| data.plans.iter().find(|p| p.meta.id == id));
            let workout = Workout::start(gym.clone(), chosen_plan, &ids, &state.ids, &state.clock);
            // The person in the middle leads the workout if they are in the group.
            let lead = data
                .people
                .get(selected.get_untracked())
                .filter(|p| ids.contains(&p.meta.id))
                .or_else(|| data.people.iter().find(|p| ids.contains(&p.meta.id)))
                .cloned();
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let id = workout.meta.id.clone();
                if let Err(e) = state.repository::<Workout>().put(&workout).await {
                    message.set(Some(format!("The workout could not be saved: {e}")));
                    starting.set(false);
                    return;
                }
                let existing = state
                    .repository::<AppSettings>()
                    .list()
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .next();
                let settings =
                    with_last_gym(existing, gym, || state.ids.new_id(), state.clock.now());
                let _ = state.repository::<AppSettings>().put(&settings).await;
                if let Some(person) = lead {
                    state.set_active_person(Some(person));
                }
                state.active_workout.set(Some(id.clone()));
                navigate(Screen::Workout(id));
            });
        }
    };

    use_moves(
        vec![
            MoveSpec {
                direction: Direction::Left,
                label: "Back".to_string(),
            },
            MoveSpec {
                direction: Direction::Right,
                label: "Start workout".to_string(),
            },
        ],
        move |direction| match direction {
            Direction::Right => start(),
            _ => crate::nav::back(),
        },
    );

    let gym_name = move || {
        let id = chosen_gym.get()?;
        loaded.with(|l| {
            l.as_ref()?
                .gyms
                .iter()
                .find(|g| g.meta.id == id)
                .map(|g| g.name.clone())
        })
    };

    let gym_section = {
        let pick_gym = pick_gym.clone();
        move || {
            let add_gym = add_gym.clone();
            let Some(data) = loaded.get() else {
                return view! { <Text>"Loading"</Text> }.into_any();
            };
            if picking.get() {
                let ordered: Vec<(RecordId, String)> =
                    order_for_picking(&data.gyms, data.last_gym.as_ref())
                        .into_iter()
                        .map(|g| (g.meta.id.clone(), g.name.clone()))
                        .collect();
                let rows = ordered
                    .into_iter()
                    .map(|(id, name)| {
                        let pick_gym = pick_gym.clone();
                        view! {
                            <ListItem
                                title=name
                                on_press=Callback::new(move |()| pick_gym(id.clone()))
                            />
                        }
                    })
                    .collect_view();
                view! {
                    <Stack>
                        <Text>"Where are you training?"</Text>
                        <List>{rows}</List>
                        <TextField
                            label="New gym"
                            value=new_gym_name
                            on_input=Callback::new(move |v| new_gym_name.set(v))
                            placeholder="Name"
                        />
                        <Button
                            label="Add gym"
                            variant=ButtonVariant::Plain
                            on_press=Callback::new(add_gym)
                        />
                    </Stack>
                }
                .into_any()
            } else {
                // Component props are built untracked, so read the name here.
                let name = gym_name().unwrap_or_default();
                view! {
                    <List>
                        <ListItem
                            title=name
                            subtitle="Tap to change the gym"
                            on_press=Callback::new(move |()| picking.set(true))
                        />
                    </List>
                }
                .into_any()
            }
        }
    };

    let plan_section = move || {
        let plans = loaded.get().map(|l| l.plans).unwrap_or_default();
        let current = plan.get();
        let none_row = view! {
            <ListItem
                title="No plan"
                subtitle=if current.is_none() { "Selected" } else { "" }
                on_press=Callback::new(move |()| plan.set(None))
            />
        };
        let rows = plans
            .into_iter()
            .map(|p| {
                let id = p.meta.id.clone();
                let selected = current.as_ref() == Some(&id);
                view! {
                    <ListItem
                        title=p.name
                        subtitle=if selected { "Selected" } else { "" }
                        on_press=Callback::new(move |()| plan.set(Some(id.clone())))
                    />
                }
            })
            .collect_view();
        view! { <List>{none_row}{rows}</List> }
    };

    view! {
        <Page scroll=true>
            <Tint color=tint>
                <Stack>
                    <Heading level=1>"Start workout"</Heading>
                    {move || message.get().map(|m| view! { <Banner message=m /> })}
                    <Heading>"Gym"</Heading>
                    {gym_section}
                    <Heading>"Today's group"</Heading>
                    <Text variant=TextVariant::Caption>
                        "Swipe a person down to add them, up to take them out. Hold to confirm."
                    </Text>
                    <Carousel
                        items=items
                        selected=selected
                        hold_ms=state.hold_time
                        on_swipe_down=Callback::new(move |i| change_group(i, true))
                        on_swipe_up=Callback::new(move |i| change_group(i, false))
                    />
                    <Heading>"Plan"</Heading>
                    {plan_section}
                    <Text variant=TextVariant::Caption>
                        "Hold the magic button to the right to start."
                    </Text>
                </Stack>
            </Tint>
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::person::HoldTime;

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn person(name: &str) -> Person {
        Person {
            meta: RecordMeta::new(id(name), Timestamp(1)),
            name: name.to_string(),
            aliases: vec![],
            color: "#336699".to_string(),
            photo: None,
            hold_time: HoldTime::default(),
        }
    }

    #[test]
    fn group_changes_report_whether_anything_changed() {
        let mut group = vec![];
        assert!(set_in_group(&mut group, &id("a"), true));
        assert!(!set_in_group(&mut group, &id("a"), true));
        assert!(!set_in_group(&mut group, &id("b"), false));
        assert!(set_in_group(&mut group, &id("a"), false));
        assert!(group.is_empty());
    }

    #[test]
    fn group_is_listed_in_carousel_order() {
        let people = vec![person("a"), person("b"), person("c")];
        let group = vec![id("c"), id("a")];
        assert_eq!(group_in_order(&people, &group), vec![id("a"), id("c")]);
    }

    #[test]
    fn last_gym_is_set_and_other_fields_survive() {
        let json = serde_json::json!({
            "id": "s", "updated_at": 1, "active_person_mode": "NextInGroup", "last_gym": "old"
        });
        let settings: AppSettings = serde_json::from_value(json).unwrap();
        assert_eq!(settings.last_gym, Some(id("old")));
        let updated = with_last_gym(Some(settings), id("new"), || id("x"), Timestamp(9));
        let out = serde_json::to_value(&updated).unwrap();
        assert_eq!(out["last_gym"], "new");
        assert_eq!(out["active_person_mode"], "NextInGroup");
        assert_eq!(out["id"], "s");
        assert_eq!(out["updated_at"], 9);
    }

    #[test]
    fn missing_settings_are_created() {
        let created = with_last_gym(None, id("g"), || id("s"), Timestamp(3));
        assert_eq!(created.meta.id, id("s"));
        assert_eq!(created.last_gym, Some(id("g")));
    }
}
