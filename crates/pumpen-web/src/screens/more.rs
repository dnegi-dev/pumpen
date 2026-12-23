//! Screen `more`, the fourth tab. Task #306.
//!
//! The way to what is not used every day: exercises, machines, gyms, people, backup and
//! settings.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::Gym;
use pumpen_core::machine::Machine;
use pumpen_core::ports::Repository;
use pumpen_ui::icon::IconName;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::PageTitle;

use super::identify::set_next_gym;
use crate::nav::{Screen, navigate};
use crate::state::AppState;

/// "No machines yet", "1 machine" or "12 machines".
fn count_text(count: usize, singular: &str, plural: &str) -> String {
    match count {
        0 => format!("No {plural} yet"),
        1 => format!("1 {singular}"),
        n => format!("{n} {plural}"),
    }
}

/// The More screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let exercises = RwSignal::new(String::new());
    let machines = RwSignal::new(String::new());
    let gyms = RwSignal::new(String::new());
    let gym_name = RwSignal::new(String::new());
    let people = RwSignal::new(String::new());
    let single_gym = state.single_gym;
    set_next_gym(None);
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(list) = state.repository::<Exercise>().list().await {
            exercises.try_set(count_text(list.len(), "exercise", "exercises"));
        }
        if let Ok(list) = state.repository::<Machine>().list().await {
            let count = match single_gym.get_untracked() {
                Some(gym) => list.iter().filter(|m| m.gym == gym).count(),
                None => list.len(),
            };
            machines.try_set(count_text(count, "machine", "machines"));
        }
        if let Ok(list) = state.repository::<Gym>().list().await {
            gyms.try_set(count_text(list.len(), "gym", "gyms"));
            let single = single_gym.get_untracked();
            if let Some(gym) = list.iter().find(|g| Some(&g.meta.id) == single.as_ref()) {
                gym_name.try_set(gym.name.clone());
            }
        }
        if let Ok(list) = state.people().list().await {
            people.try_set(count_text(list.len(), "person", "people"));
        }
    });
    let row = |title: &'static str, icon: IconName, value: RwSignal<String>, screen: Screen| {
        let value_signal: Signal<String> = value.into();
        view! {
            <MenuRow
                wrap=true
                title=title
                icon=icon
                value=value_signal
                on_press=Callback::new(move |()| navigate(screen.clone()))
            />
        }
    };
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="More" />
                <MenuGroup>
                    {row("Exercises", IconName::Plates, exercises, Screen::Exercises)}
                    {row("Machines", IconName::Scan, machines, Screen::Machines(None))}
                    {move || {
                        match single_gym.get() {
                            Some(id) => row("Gym", IconName::Pin, gym_name, Screen::Gym(id)),
                            None => row("Gyms", IconName::Pin, gyms, Screen::Gyms),
                        }
                    }}
                    {row("People", IconName::Person, people, Screen::People)}
                </MenuGroup>
                <MenuGroup>
                    <MenuRow
                wrap=true
                        title="Backup and restore"
                        icon=IconName::Archive
                        on_press=Callback::new(|()| navigate(Screen::Backup))
                    />
                    <MenuRow
                wrap=true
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
        assert_eq!(count_text(1, "person", "people"), "1 person");
        assert_eq!(count_text(12, "machine", "machines"), "12 machines");
    }
}
