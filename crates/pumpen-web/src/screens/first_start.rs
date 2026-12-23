//! Screen `first_start`. Owned by task #39, rebuilt by task #307.
//!
//! One screen after installing: a name and one button. A person and a gym "My gym" are saved
//! without asking; more people, the photo, gyms and their address are found under More.

use leptos::prelude::*;
use pumpen_core::gym::Gym;
use pumpen_core::logging::AppSettings;
use pumpen_core::person::{HoldTime, Person, next_free_color, validate_name};
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{RecordId, RecordMeta, Timestamp};
use pumpen_core::workout::Workout;
use pumpen_ui::feedback::Banner;
use pumpen_ui::input::TextField;
use pumpen_ui::layout::{Page, Spacer, Stack};
use pumpen_ui::text::{Button, ButtonVariant, PageTitle, Text};

use super::start::{begin, with_last_gym};
use crate::nav::{Screen, navigate, replace, show_toast};
use crate::state::AppState;

/// What a person without a typed name is called.
const NO_NAME: &str = "Me";
/// The gym that is made without asking.
const GYM_NAME: &str = "My gym";

/// The person for a typed name: "Me" when nothing is typed.
fn person_for(
    typed: &str,
    existing: &[Person],
    ids: &dyn IdSource,
    now: Timestamp,
) -> Result<Person, String> {
    let typed = typed.trim();
    let name = validate_name(
        if typed.is_empty() { NO_NAME } else { typed },
        existing,
        None,
    )
    .map_err(|e| format!("Please check the name: {e}."))?;
    Ok(Person {
        meta: RecordMeta::new(ids.new_id(), now),
        name,
        aliases: Vec::new(),
        color: next_free_color(existing),
        photo: None,
        hold_time: HoldTime::default(),
    })
}

/// Saves the person and, on a phone without a gym, "My gym" as the only one. Returns the person
/// and the gym to start in.
async fn set_up(state: &AppState, typed: &str) -> Result<(Person, RecordId), String> {
    let people = state.people().list().await.map_err(|e| e.to_string())?;
    let gyms = state.gyms().list().await.map_err(|e| e.to_string())?;
    let now = state.clock.now();
    let person = person_for(typed, &people, &state.ids, now)?;
    let gym = match gyms.first() {
        Some(gym) => gym.meta.id.clone(),
        None => {
            let gym = Gym {
                meta: RecordMeta::new(state.ids.new_id(), now),
                name: GYM_NAME.to_string(),
                position: None,
                aliases: Vec::new(),
            };
            state.gyms().put(&gym).await.map_err(|e| e.to_string())?;
            gym.meta.id
        }
    };
    let settings_repo = state.repository::<AppSettings>();
    let existing = settings_repo
        .list()
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .next();
    let mut settings = with_last_gym(existing, gym.clone(), &state.ids, now);
    if gyms.len() <= 1 {
        settings.single_gym = Some(gym.clone());
    }
    settings_repo
        .put(&settings)
        .await
        .map_err(|e| e.to_string())?;
    // The person comes last: with a person the app no longer opens this screen.
    state
        .people()
        .put(&person)
        .await
        .map_err(|e| e.to_string())?;
    state.single_gym.set(settings.single_gym);
    state.set_active_person(Some(person.clone()));
    Ok((person, gym))
}

/// Opens Today and, with `train`, a workout without a plan over it.
async fn finish(state: AppState, person: Person, gym: RecordId, train: bool) {
    // From here on the screen is gone: none of its signals may be written (#241).
    replace(Screen::Home);
    if train {
        let workout = Workout::start(
            gym,
            None,
            &[],
            std::slice::from_ref(&person.meta.id),
            &state.ids,
            &state.clock,
        );
        if let Err(e) = begin(&state, workout, Some(person)).await {
            show_toast(e);
        }
    }
}

/// The First start screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = StoredValue::new_local(expect_context::<AppState>());
    let name = RwSignal::new(String::new());
    let message = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let go = Callback::new(move |train: bool| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        message.set(None);
        let state = state.get_value();
        let typed = name.get_untracked();
        wasm_bindgen_futures::spawn_local(async move {
            match set_up(&state, &typed).await {
                Ok((person, gym)) => finish(state, person, gym, train).await,
                Err(e) => {
                    message.set(Some(e));
                    busy.set(false);
                }
            }
        });
    });
    view! {
        <Page scroll=true>
            <Stack>
                <PageTitle title="Welcome to pumpen" />
                <Text>"Log your sets with one tap. Everything stays on this phone."</Text>
                <TextField
                    label="Your name"
                    value=name
                    on_input=Callback::new(move |v| name.set(v))
                />
                {move || message.get().map(|m| view! { <Banner message=m /> })}
                <Spacer />
                <Button
                    label="Start training"
                    large=true
                    disabled=busy
                    on_press=Callback::new(move |()| go.run(true))
                />
                <Button
                    label="Look around first"
                    variant=ButtonVariant::Plain
                    disabled=busy
                    on_press=Callback::new(move |()| go.run(false))
                />
                <Button
                    label="Privacy notice"
                    variant=ButtonVariant::Plain
                    on_press=Callback::new(|()| navigate(Screen::Privacy))
                />
            </Stack>
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::testing::SeqIdSource;

    #[test]
    fn an_empty_name_is_me() {
        let ids = SeqIdSource::new();
        let person = person_for("  ", &[], &ids, Timestamp(1)).unwrap();
        assert_eq!(person.name, "Me");
        let other = person_for(" Dani ", &[person], &ids, Timestamp(1)).unwrap();
        assert_eq!(other.name, "Dani");
    }
}
