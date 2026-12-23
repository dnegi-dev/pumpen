//! Screen `start`. Owned by task #42. Opened from Today as "Choose gym and people" (#306).
//!
//! Gym (by position or picked) -> today's group, by a tap on a face (in the magic button styles
//! also by a swipe in the carousel) -> plan -> the tap bar's Next starts the workout (ADR 0012).
//! [`begin`] is the one way a workout is started, here and on Today.

use leptos::prelude::*;
use pumpen_core::adapt;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::{GeoPoint, Gym, choose_gym, confirm_position, order_for_picking};
use pumpen_core::logging::{AppSettings, DEFAULT_WEEKLY_GOAL, NavStyle};
use pumpen_core::machine::Machine;
use pumpen_core::person::{Person, initials};
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{RecordId, RecordMeta, Timestamp};
use pumpen_core::workout::Workout;
use pumpen_ui::avatar::{AvatarChip, AvatarToggles};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::carousel::{Carousel, CarouselItem};
use pumpen_ui::feedback::Banner;
use pumpen_ui::icon::IconName;
use pumpen_ui::input::TextField;
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{Button, ButtonVariant, Heading, List, ListItem, Text, TextVariant};

use crate::nav::{Screen, navigate, use_next};
use crate::platform::geo;
use crate::state::AppState;

/// How long to wait for the one position fix, in ms.
const FIX_TIMEOUT_MS: u32 = 8000;

/// `settings` with `last_gym` set; a new record when there is none yet. Every other field of an
/// existing record is kept.
pub(crate) fn with_last_gym(
    settings: Option<AppSettings>,
    gym: RecordId,
    ids: &dyn IdSource,
    now: Timestamp,
) -> AppSettings {
    match settings {
        Some(mut s) => {
            s.last_gym = Some(gym);
            s.meta.touch(now);
            s
        }
        None => AppSettings {
            meta: RecordMeta::new(ids.new_id(), now),
            active_person_mode: Default::default(),
            last_json_export_at: None,
            last_gym: Some(gym),
            single_gym: None,
            color_mode: Default::default(),
            screen_transition: Default::default(),
            ui_scale: Default::default(),
            nav_style: Default::default(),
            rest_reminder: Default::default(),
            backup_reminder: Default::default(),
            rest_sound: Default::default(),
            screen: Default::default(),
            suggestions: Default::default(),
            weekly_goal: DEFAULT_WEEKLY_GOAL,
            set_logging: Default::default(),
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
pub(super) fn group_in_order(people: &[Person], group: &[RecordId]) -> Vec<RecordId> {
    people
        .iter()
        .filter(|p| group.contains(&p.meta.id))
        .map(|p| p.meta.id.clone())
        .collect()
}

/// Whether nobody is in the group yet.
fn kept_is_empty(group: &RwSignal<Vec<RecordId>>) -> bool {
    group.with_untracked(Vec::is_empty)
}

thread_local! {
    /// The plan this screen opens with, set by Today.
    static NEXT_PLAN: std::cell::RefCell<Option<RecordId>> = const { std::cell::RefCell::new(None) };
}

/// Makes the next opening of this screen start with `plan` chosen.
pub(super) fn preselect_plan(plan: Option<RecordId>) {
    NEXT_PLAN.with(|p| *p.borrow_mut() = plan);
}

/// The machine of `gym` for each step of `plan` that has its exercise, never one of another gym.
pub(super) fn machines_for(
    plan: &Plan,
    gym: &RecordId,
    exercises: &[Exercise],
    machines: &[Machine],
) -> Vec<Option<RecordId>> {
    adapt::resolve(plan, &adapt::fit_plan(plan, gym, exercises, machines))
}

/// Saves `workout` and opens it with `lead` as the person whose turn it is. A running workout
/// is never replaced: then that one is opened and `workout` is dropped. After `Ok` the calling
/// screen is gone, so none of its signals may be written.
pub(super) async fn begin(
    state: &AppState,
    workout: Workout,
    lead: Option<Person>,
) -> Result<(), String> {
    if let Some(running) = state.active_workout.get_untracked() {
        navigate(Screen::Workout(running));
        return Ok(());
    }
    let id = workout.meta.id.clone();
    state
        .repository::<Workout>()
        .put(&workout)
        .await
        .map_err(|e| format!("The workout could not be saved: {e}"))?;
    save_last_gym(state, workout.gym.clone()).await;
    if let Some(person) = lead {
        state.set_active_person(Some(person));
    }
    state.active_workout.set(Some(id.clone()));
    state.today_group.set(Vec::new());
    navigate(Screen::Workout(id));
    Ok(())
}

/// Remembers `gym` as the one to start with next time.
async fn save_last_gym(state: &AppState, gym: RecordId) {
    let existing = state
        .repository::<AppSettings>()
        .list()
        .await
        .unwrap_or_default()
        .into_iter()
        .next();
    let settings = with_last_gym(existing, gym, &state.ids, state.clock.now());
    let _ = state.repository::<AppSettings>().put(&settings).await;
}

/// Everything the screen reads from the database, loaded once.
#[derive(Clone, Default)]
struct Loaded {
    people: Vec<Person>,
    gyms: Vec<Gym>,
    plans: Vec<Plan>,
    exercises: Vec<Exercise>,
    machines: Vec<Machine>,
    last_gym: Option<RecordId>,
}

async fn load(state: &AppState) -> Loaded {
    let people = state.people().list().await.unwrap_or_default();
    let gyms = state.gyms().list().await.unwrap_or_default();
    let plans = state.repository::<Plan>().list().await.unwrap_or_default();
    let exercises = state
        .repository::<Exercise>()
        .list()
        .await
        .unwrap_or_default();
    let machines = state
        .repository::<Machine>()
        .list()
        .await
        .unwrap_or_default();
    let settings = state
        .repository::<AppSettings>()
        .list()
        .await
        .unwrap_or_default();
    Loaded {
        people,
        gyms,
        plans,
        exercises,
        machines,
        last_gym: settings.into_iter().next().and_then(|s| s.last_gym),
    }
}

/// The caption under the plan when some exercises of it are not at the gym: "2 of 8 exercises
/// are not here. The workout proposes replacements." `None` when nothing is missing.
pub(crate) fn missing_caption(missing: usize, total: usize) -> Option<String> {
    match (missing, total) {
        (0, _) => None,
        (1, 1) => Some("The exercise is not here. The workout proposes a replacement.".to_string()),
        (1, _) => Some(format!(
            "1 of {total} exercises is not here. The workout proposes a replacement."
        )),
        (n, _) => Some(format!(
            "{n} of {total} exercises are not here. The workout proposes replacements."
        )),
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
    let plan = RwSignal::new(NEXT_PLAN.with(|p| p.borrow_mut().take()));
    let new_gym_name = RwSignal::new(String::new());
    let message = RwSignal::new(None::<String>);
    let starting = RwSignal::new(false);
    let single_gym = state.single_gym;
    // The gym is fixed by the setting: the gym section stays hidden.
    let fixed_gym =
        move || single_gym.get().is_some() && chosen_gym.get().is_some() && !picking.get();

    // Load the data, then take one position fix and choose the gym by it.
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let data = load(&state).await;
            // Today's group is kept from before a visit to the people list, minus people who
            // are gone; otherwise it starts with the person whose turn it is.
            let kept = group_in_order(&data.people, &state.today_group.get_untracked());
            if !kept.is_empty() {
                group.set(kept);
            }
            if let Some(active) = state.active_person.get_untracked() {
                if kept_is_empty(&group) && data.people.iter().any(|p| p.meta.id == active.meta.id)
                {
                    group.set(vec![active.meta.id.clone()]);
                }
                if let Some(i) = data.people.iter().position(|p| p.meta.id == active.meta.id) {
                    selected.set(i);
                }
            }
            // Always the same gym: no question and no position request.
            let single = state
                .single_gym
                .get_untracked()
                .filter(|id| data.gyms.iter().any(|g| &g.meta.id == id));
            if let Some(id) = single {
                chosen_gym.set(Some(id));
                loaded.set(Some(data));
                return;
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
                caption: None,
            })
            .collect::<Vec<_>>()
    });

    let chips = Signal::derive(move || {
        people
            .get()
            .iter()
            .map(|p| AvatarChip {
                name: p.name.clone(),
                caption: String::new(),
                initials: initials(&p.name),
                color: p.color.clone(),
                image: p.photo.clone(),
            })
            .collect::<Vec<_>>()
    });
    let on = Signal::derive(move || {
        let group = group.get();
        people
            .get()
            .iter()
            .map(|p| group.contains(&p.meta.id))
            .collect::<Vec<_>>()
    });

    let today_group = state.today_group;
    let change_group = move |index: usize, in_group: bool| {
        let Some(id) = people.with(|list| list.get(index).map(|p| p.meta.id.clone())) else {
            return;
        };
        group.update(|g| {
            set_in_group(g, &id, in_group);
        });
        today_group.set(group.get_untracked());
        message.set(None);
    };

    // A tap on a face adds or takes out.
    let tap_person = Callback::new(move |index: usize| {
        let id = people.with_untracked(|list| list.get(index).map(|p| p.meta.id.clone()));
        if let Some(id) = id {
            let in_group = group.with_untracked(|g| g.contains(&id));
            selected.set(index);
            change_group(index, !in_group);
        }
    });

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
            chosen_gym.set(Some(id.clone()));
            picking.set(false);
            message.set(None);
            // Today proposes this gym from now on, also when nothing is started here.
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                save_last_gym(&state, id).await;
            });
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

    // The bar's Next: checks, then starts and saves the workout.
    let start = {
        let state = state.clone();
        move || {
            if starting.get_untracked() {
                return;
            }
            if let Some(running) = state.active_workout.get_untracked() {
                navigate(Screen::Workout(running));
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
                    "Tap a person to add them to today's group.".to_string(),
                ));
                return;
            }
            starting.set(true);
            let chosen_plan = plan
                .get_untracked()
                .and_then(|id| data.plans.iter().find(|p| p.meta.id == id));
            let resolved = chosen_plan.map_or_else(Vec::new, |plan| {
                machines_for(plan, &gym, &data.exercises, &data.machines)
            });
            let workout = Workout::start(
                gym.clone(),
                chosen_plan,
                &resolved,
                &ids,
                &state.ids,
                &state.clock,
            );
            // The person in the middle leads the workout if they are in the group.
            let lead = data
                .people
                .get(selected.get_untracked())
                .filter(|p| ids.contains(&p.meta.id))
                .or_else(|| data.people.iter().find(|p| ids.contains(&p.meta.id)))
                .cloned();
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Err(e) = begin(&state, workout, lead).await {
                    message.set(Some(e));
                    starting.set(false);
                }
            });
        }
    };

    let start = StoredValue::new_local(start);
    use_next(Signal::stored(Some(BarAction::new(
        "Start workout",
        Callback::new(move |()| start.with_value(|start| start())),
    ))));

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
                <Stack>
                    <Heading level=1>"Start workout"</Heading>
                    {move || message.get().map(|m| view! { <Banner message=m /> })}
                    {move || {
                        (!fixed_gym()).then(|| view! { <Heading>"Gym"</Heading> })
                    }}
                    {move || (!fixed_gym()).then(&gym_section)}
                    <Heading>"Today's group"</Heading>
                    {
                        let nav_style = state.nav_style;
                        let hold_time = state.hold_time;
                        move || {
                            if nav_style.get() == NavStyle::Bar {
                                view! {
                                    <AvatarToggles
                                        chips=chips
                                        on=on
                                        on_toggle=tap_person
                                        named=true
                                    />
                                }
                                    .into_any()
                            } else {
                                view! {
                                    <Text variant=TextVariant::Caption>
                                        "Tap a person to add or take them out, or swipe down or up and hold."
                                    </Text>
                                    <Carousel
                                        items=items
                                        selected=selected
                                        hold_ms=hold_time
                                        on_swipe_down=Callback::new(move |i| change_group(i, true))
                                        on_swipe_up=Callback::new(move |i| change_group(i, false))
                                        on_tap=tap_person
                                    />
                                }
                                    .into_any()
                            }
                        }
                    }
                    <MenuGroup>
                        <MenuRow
                            title="People"
                            icon=IconName::Pencil
                            on_press=Callback::new(|()| navigate(Screen::People))
                        />
                    </MenuGroup>
                    <Heading>"Plan"</Heading>
                    {plan_section}
                    {move || {
                        let data = loaded.get()?;
                        let gym = chosen_gym.get()?;
                        let chosen = plan.get()?;
                        let chosen = data.plans.iter().find(|p| p.meta.id == chosen)?;
                        let fits = adapt::fit_plan(chosen, &gym, &data.exercises, &data.machines);
                        let caption = missing_caption(
                            super::gym::missing_count(&fits),
                            chosen.steps.len(),
                        )?;
                        Some(view! { <Text variant=TextVariant::Caption>{caption}</Text> })
                    }}
                </Stack>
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
    fn the_caption_counts_the_exercises_that_are_not_here() {
        assert_eq!(missing_caption(0, 8), None);
        assert_eq!(
            missing_caption(1, 1).as_deref(),
            Some("The exercise is not here. The workout proposes a replacement.")
        );
        assert_eq!(
            missing_caption(2, 8).as_deref(),
            Some("2 of 8 exercises are not here. The workout proposes replacements.")
        );
        assert_eq!(
            missing_caption(1, 3).as_deref(),
            Some("1 of 3 exercises is not here. The workout proposes a replacement.")
        );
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

    struct Ids;
    impl IdSource for Ids {
        fn new_id(&self) -> RecordId {
            id("new-settings")
        }
    }

    #[test]
    fn last_gym_is_set_and_other_fields_survive() {
        let json = serde_json::json!({
            "id": "s", "updated_at": 1, "active_person_mode": "longest_rest",
            "last_json_export_at": 5, "last_gym": "old"
        });
        let settings: AppSettings = serde_json::from_value(json).unwrap();
        assert_eq!(settings.last_gym, Some(id("old")));
        let updated = with_last_gym(Some(settings), id("new"), &Ids, Timestamp(9));
        let out = serde_json::to_value(&updated).unwrap();
        assert_eq!(out["last_gym"], "new");
        assert_eq!(out["active_person_mode"], "longest_rest");
        assert_eq!(out["last_json_export_at"], 5);
        assert_eq!(out["id"], "s");
        assert_eq!(out["updated_at"], 9);
    }

    #[test]
    fn missing_settings_are_created() {
        let created = with_last_gym(None, id("g"), &Ids, Timestamp(3));
        assert_eq!(created.meta.id, id("new-settings"));
        assert_eq!(created.last_gym, Some(id("g")));
    }
}
