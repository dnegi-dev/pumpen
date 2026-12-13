//! Screen `home`. Owned by task #37.

use leptos::prelude::*;
use pumpen_ui::feedback::Banner;
use pumpen_ui::icon::{IconName, Tile, TileGrid};
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::text::{Heading, Text, TextVariant};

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
                <TileGrid>
                    <Tile
                        icon=IconName::Dumbbell
                        label="Start workout"
                        wide=true
                        on_press=Callback::new(|()| navigate(Screen::StartWorkout))
                    />
                    <Tile
                        icon=IconName::Scan
                        label="Machines"
                        on_press=Callback::new(|()| {
                            navigate(Screen::Identify(IdentifyIntent::Open))
                        })
                    />
                    <Tile
                        icon=IconName::List
                        label="Plans"
                        on_press=Callback::new(|()| navigate(Screen::PlanWizard))
                    />
                    <Tile
                        icon=IconName::Archive
                        label="Backup"
                        on_press=Callback::new(|()| navigate(Screen::Backup))
                    />
                    <Tile
                        icon=IconName::Gear
                        label="Settings"
                        on_press=Callback::new(|()| navigate(Screen::Settings))
                    />
                </TileGrid>
                <Text variant=TextVariant::Caption>
                    {format!("Build {}", option_env!("PUMPEN_BUILD").unwrap_or("dev"))}
                </Text>
            </Stack>
        </Page>
    }
}
