//! Screen `home`. Owned by task #37.

use leptos::prelude::*;
use pumpen_ui::feedback::Banner;
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::text::{Heading, List, ListItem, Text, TextVariant};

use super::reminder::ReminderBanner;
use crate::nav::{IdentifyIntent, Screen, navigate};
use crate::pwa;

/// Home: the way to every other screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let update = pwa::update_available();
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
                <List>
                    <ListItem
                        title="Start workout"
                        on_press=Callback::new(|()| navigate(Screen::StartWorkout))
                    />
                    <ListItem
                        title="Machines"
                        on_press=Callback::new(|()| {
                            navigate(Screen::Identify(IdentifyIntent::Open))
                        })
                    />
                    <ListItem
                        title="Plans"
                        on_press=Callback::new(|()| navigate(Screen::PlanWizard))
                    />
                    <ListItem
                        title="Backup"
                        on_press=Callback::new(|()| navigate(Screen::Backup))
                    />
                </List>
                <Text variant=TextVariant::Caption>
                    {format!("Build {}", option_env!("PUMPEN_BUILD").unwrap_or("dev"))}
                </Text>
            </Stack>
        </Page>
    }
}
