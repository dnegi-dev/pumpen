//! Screen `home`. Owned by task #37, reworked by task #146.
//!
//! The hero tile Start workout, tiles Plans, Exercises, Machines and Gyms with a count each, and one Settings row.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::Gym;
use pumpen_core::machine::Machine;
use pumpen_core::plan::Plan;
use pumpen_core::ports::Repository;
use pumpen_core::stats::history_rows;
use pumpen_core::workout::Workout;
use pumpen_ui::feedback::Banner;
use pumpen_ui::icon::{IconName, Tile, TileGrid};
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::Heading;

use super::identify::set_next_gym;
use super::reminder::ReminderBanner;
use super::summary::weekday_text;
use crate::nav::{Screen, navigate};
use crate::pwa;
use crate::state::AppState;

/// "No machines yet", "1 machine" or "12 machines".
fn count_text(count: usize, singular: &str, plural: &str) -> String {
    match count {
        0 => format!("No {plural} yet"),
        1 => format!("1 {singular}"),
        n => format!("{n} {plural}"),
    }
}

/// Home: the way to every other screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let update = pwa::update_available();
    let state = expect_context::<AppState>();
    let machines = RwSignal::new(String::new());
    let plans = RwSignal::new(String::new());
    let exercises = RwSignal::new(String::new());
    let gyms = RwSignal::new(String::new());
    let history = RwSignal::new(String::new());
    set_next_gym(None);
    let single_gym = state.single_gym;
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(list) = state.repository::<Machine>().list().await {
            let count = match single_gym.get_untracked() {
                Some(gym) => list.iter().filter(|m| m.gym == gym).count(),
                None => list.len(),
            };
            machines.try_set(count_text(count, "machine", "machines"));
        }
        if let Ok(list) = state.repository::<Gym>().list().await {
            gyms.try_set(count_text(list.len(), "gym", "gyms"));
        }
        if let Ok(list) = state.repository::<Exercise>().list().await {
            exercises.try_set(count_text(list.len(), "exercise", "exercises"));
        }
        let plan_list = state.repository::<Plan>().list().await;
        if let Ok(list) = &plan_list {
            plans.try_set(count_text(list.len(), "plan", "plans"));
        }
        // The last finished workout; no sets are needed for that.
        if let Ok(workouts) = state.repository::<Workout>().list().await {
            let last = history_rows(&workouts, &[], None).into_iter().next();
            history.try_set(match last {
                Some(row) => {
                    let name = row
                        .plan
                        .as_ref()
                        .and_then(|id| {
                            plan_list
                                .as_ref()
                                .ok()?
                                .iter()
                                .find(|p| &p.meta.id == id)
                                .map(|p| p.name.clone())
                        })
                        .unwrap_or_else(|| "Workout".to_string());
                    format!("Last: {} \u{b7} {name}", weekday_text(row.started_at))
                }
                None => "No workouts yet".to_string(),
            });
        }
    });
    view! {
        <Page scroll=true>
            <Stack>
                <Show when=move || update.get()>
                    <Banner
                        message="A new version is ready."
                        action_label="Update"
                        on_action=Callback::new(|()| pwa::apply_update())
                    />
                </Show>
                <ReminderBanner />
                <Heading level=1>"pumpen"</Heading>
                <TileGrid>
                    <Tile
                        icon=IconName::Dumbbell
                        label="Start workout"
                        wide=true
                        on_press=Callback::new(|()| navigate(Screen::StartWorkout))
                    />
                    <Tile
                        icon=IconName::Timer
                        label="History"
                        wide=true
                        detail=history
                        on_press=Callback::new(|()| navigate(Screen::History))
                    />
                    <Tile
                        icon=IconName::List
                        label="Plans"
                        detail=plans
                        on_press=Callback::new(|()| navigate(Screen::Plans))
                    />
                    <Tile
                        icon=IconName::Plates
                        label="Exercises"
                        detail=exercises
                        on_press=Callback::new(|()| navigate(Screen::Exercises))
                    />
                    <Tile
                        icon=IconName::Scan
                        label="Machines"
                        detail=machines
                        on_press=Callback::new(|()| navigate(Screen::Machines(None)))
                    />
                    {move || {
                        single_gym
                            .get()
                            .is_none()
                            .then(|| {
                                view! {
                    <Tile
                        icon=IconName::Pin
                        label="Gyms"
                        detail=gyms
                        on_press=Callback::new(|()| navigate(Screen::Gyms))
                    />
                                }
                            })
                    }}
                </TileGrid>
                <MenuGroup>
                    <MenuRow
                        title="Settings"
                        icon=IconName::Gear
                        on_press=Callback::new(|()| navigate(Screen::Settings))
                    />
                </MenuGroup>
            </Stack>
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::count_text;

    #[test]
    fn counts_read_as_none_one_or_many() {
        assert_eq!(count_text(0, "machine", "machines"), "No machines yet");
        assert_eq!(count_text(1, "machine", "machines"), "1 machine");
        assert_eq!(count_text(12, "machine", "machines"), "12 machines");
        assert_eq!(count_text(0, "plan", "plans"), "No plans yet");
    }
}
