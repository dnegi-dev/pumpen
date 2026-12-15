//! Screen `scan_setup`. Owned by task #130.
//!
//! The submenu before a scan: the owner may type the name a new machine gets. "Start" opens the
//! scan; the identify screen reads the name once.

use leptos::prelude::*;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::input::TextField;
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::text::{Button, Heading, Text, TextVariant};

use super::identify::set_next_machine_name;
use crate::nav::{IdentifyIntent, Screen, history_back, navigate, use_bar};

/// The Scan setup screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let name = RwSignal::new(String::new());
    let start = Callback::new(move |()| {
        set_next_machine_name(Some(name.get_untracked()));
        navigate(Screen::Identify(IdentifyIntent::Open));
    });
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(move || Some(BarAction::new("Start", start))),
    );
    view! {
        <Page scroll=true>
            <Stack>
                <Heading level=1>"Scan a machine"</Heading>
                <TextField
                    label="Name (optional)"
                    value=name
                    on_input=Callback::new(move |v| name.set(v))
                />
                <Text variant=TextVariant::Caption>"Used when the code is new."</Text>
                <Button label="Start" on_press=start />
            </Stack>
        </Page>
    }
}
