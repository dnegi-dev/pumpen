//! Screen `machine`. Owned by task #41.
//!
//! Stub from task #37: shows the screen name and registers Left = Back. The owning task replaces it.

use leptos::prelude::*;
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::text::Heading;

use crate::nav::use_back_move;

/// The Machine screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    use_back_move();
    view! {
        <Page>
            <Stack>
                <Heading>"Machine"</Heading>
            </Stack>
        </Page>
    }
}
