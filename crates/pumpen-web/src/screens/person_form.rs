//! The pieces of the person form: name, color and photo. Shared by the first-start wizard and
//! the people screens (task #190), so a person is edited the same way everywhere.

use leptos::prelude::*;
use pumpen_core::person::{PERSON_PALETTE, initials};
use pumpen_ui::avatar::{Avatar, AvatarSize};
use pumpen_ui::input::{ColorChoice, FileInput, TextField};
use pumpen_ui::layout::{Align, Stack};
use pumpen_ui::text::{Button, ButtonVariant, Text, TextVariant};

use crate::platform::image::scale_to_square_jpeg;

/// Edge length of a stored avatar photo.
pub(crate) const PHOTO_SIZE: u32 = 256;

/// The large avatar that follows the form fields.
#[component]
pub(crate) fn PersonPreview(
    name: RwSignal<String>,
    color: RwSignal<String>,
    photo: RwSignal<Option<String>>,
) -> impl IntoView {
    view! {
        <Stack align=Align::Center>
            {move || {
                view! {
                    <Avatar
                        image=photo.get()
                        initials=initials(&name.get())
                        color=color.get()
                        size=AvatarSize::Large
                    />
                }
            }}
        </Stack>
    }
}

/// The name field.
#[component]
pub(crate) fn NameField(name: RwSignal<String>) -> impl IntoView {
    view! {
        <TextField
            label="Name"
            value=name
            on_input=Callback::new(move |text| name.set(text))
            enterkeyhint="done"
        />
    }
}

/// The color swatches.
#[component]
pub(crate) fn ColorField(color: RwSignal<String>) -> impl IntoView {
    let colors = PERSON_PALETTE.map(String::from).to_vec();
    view! {
        <Text variant=TextVariant::Caption>"Color"</Text>
        <ColorChoice
            colors=colors
            selected=color
            on_select=Callback::new(move |c| color.set(c))
        />
    }
}

/// Take or choose a photo, and remove it again. `on_error` gets the text of a failure.
#[component]
pub(crate) fn PhotoField(
    photo: RwSignal<Option<String>>,
    on_error: Callback<String>,
) -> impl IntoView {
    let on_file = Callback::new(move |file: web_sys::File| {
        wasm_bindgen_futures::spawn_local(async move {
            match scale_to_square_jpeg(&file, PHOTO_SIZE).await {
                Ok(url) => photo.set(Some(url)),
                Err(e) => on_error.run(e.to_string()),
            }
        });
    });
    view! {
        <FileInput
            label="Take or choose a photo (optional)"
            accept="image/*"
            capture="user"
            on_file=on_file
        />
        <Show when=move || photo.get().is_some()>
            <Button
                label="Remove photo"
                variant=ButtonVariant::Plain
                on_press=Callback::new(move |()| photo.set(None))
            />
        </Show>
    }
}

/// All of it: preview, name, color and photo.
#[component]
pub(crate) fn PersonForm(
    name: RwSignal<String>,
    color: RwSignal<String>,
    photo: RwSignal<Option<String>>,
    on_error: Callback<String>,
) -> impl IntoView {
    view! {
        <PersonPreview name=name color=color photo=photo />
        <NameField name=name />
        <ColorField color=color />
        <PhotoField photo=photo on_error=on_error />
    }
}
