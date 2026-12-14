//! Screen `settings`. Owned by task #93.
//!
//! The settings of the active person: for now the hold time of the magic button. A change is
//! saved at once (ADR 0003) and also set on `state.hold_time`, so the workout button follows.

use leptos::prelude::*;
use pumpen_core::logging::{AppSettings, NavStyle, ScreenTransition};
use pumpen_core::person::{HoldTime, Person};
use pumpen_core::ports::{Clock, Repository};
use pumpen_ui::card::Section;
use pumpen_ui::feedback::Banner;
use pumpen_ui::input::{Choice, ValueField};
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::text::{Button, ButtonVariant, Heading, Text, TextVariant};

use crate::nav::{Screen, navigate, use_next};
use crate::state::AppState;

/// Saves `hold` on the active person and on the shared state. Returns an error text on failure.
async fn save(state: AppState, hold: HoldTime) -> Result<(), String> {
    let Some(mut person) = state.active_person.get_untracked() else {
        return Ok(());
    };
    person.hold_time = hold;
    person.meta.touch(state.clock.now());
    state
        .people()
        .put(&person)
        .await
        .map_err(|e| e.to_string())?;
    state.set_active_person(Some(person));
    Ok(())
}

/// Changes the phone-wide settings with `change` and stores them; the record is created when
/// missing.
async fn save_app_settings(
    state: AppState,
    change: impl FnOnce(&mut AppSettings),
) -> Result<(), String> {
    let repo = state.repository::<AppSettings>();
    let existing = repo.list().await.map_err(|e| e.to_string())?;
    let mut settings = existing
        .into_iter()
        .next()
        .unwrap_or_else(|| AppSettings::new(&state.ids, &state.clock));
    change(&mut settings);
    settings.meta.touch(state.clock.now());
    repo.put(&settings).await.map_err(|e| e.to_string())
}

/// Settings: the active person's hold time and the build.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    use_next(Signal::stored(None));
    let state = expect_context::<AppState>();
    let error = RwSignal::new(String::new());
    let person = state.active_person;
    let hold = state.hold_time;
    let transition = state.screen_transition;
    let motion_state = state.clone();
    let nav_state = state.clone();
    let nav_style = state.nav_style;

    let apply = Callback::new(move |value: HoldTime| {
        error.set(String::new());
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save(state, value).await {
                error.set(format!("The hold time could not be saved: {e}"));
            }
        });
    });

    let labels: Vec<String> = HoldTime::steps()
        .into_iter()
        .map(|h| format!("{} ms", h.millis()))
        .collect();
    let labels = Signal::stored(labels);
    let selected = Signal::derive(move || HoldTime::clamped(hold.get()).step_index());
    let custom = Signal::derive(move || format!("{} ms", hold.get()));
    let motion_options = Signal::stored(vec!["Slide".to_string(), "Off".to_string()]);
    let motion_selected = Signal::derive(move || {
        Some(match transition.get() {
            ScreenTransition::Slide => 0,
            ScreenTransition::Off => 1,
        })
    });
    let apply_motion = Callback::new({
        move |i: usize| {
            let value = if i == 0 {
                ScreenTransition::Slide
            } else {
                ScreenTransition::Off
            };
            // Applied at once; the save follows.
            transition.set(value);
            error.set(String::new());
            let state = motion_state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Err(e) = save_app_settings(state, move |s| s.screen_transition = value).await
                {
                    error.set(format!("The motion setting could not be saved: {e}"));
                }
            });
        }
    });
    let nav_options = Signal::stored(vec![
        "Bar".to_string(),
        "Round button, held".to_string(),
        "Round button, instant".to_string(),
    ]);
    let nav_selected = Signal::derive(move || {
        Some(match nav_style.get() {
            NavStyle::Bar => 0,
            NavStyle::FloatingHeld => 1,
            NavStyle::FloatingInstant => 2,
        })
    });
    let apply_nav = Callback::new(move |i: usize| {
        let value = match i {
            0 => NavStyle::Bar,
            1 => NavStyle::FloatingHeld,
            _ => NavStyle::FloatingInstant,
        };
        // Applied at once; the save follows.
        nav_style.set(value);
        error.set(String::new());
        let state = nav_state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_app_settings(state, move |s| s.nav_style = value).await {
                error.set(format!("The navigation style could not be saved: {e}"));
            }
        });
    });
    let name = move |p: Option<Person>| p.map(|p| p.name).unwrap_or_default();

    view! {
        <Page scroll=true>
            <Stack>
                <Heading level=1>"Settings"</Heading>
                <Show
                    when=move || person.with(Option::is_some)
                    fallback=|| view! {
                        <Text>"Add a person first. The settings belong to a person."</Text>
                    }
                >
                    <Text variant=TextVariant::Caption>
                        {move || format!("For {}", name(person.get()))}
                    </Text>
                    <Section title="Hold time">
                        <Stack>
                            <Text variant=TextVariant::Caption>
                                "How long the round button in the workout is held to confirm a move."
                            </Text>
                            <ValueField
                                labels=labels
                                selected=selected
                                custom_label=custom
                                inputmode="numeric"
                                decrease_label="Shorter"
                                increase_label="Longer"
                                on_change=Callback::new(move |i| apply.run(HoldTime::from_step(i)))
                                on_edit=Callback::new(move |text: String| {
                                    if let Some(value) = HoldTime::parse_clamped(&text) {
                                        apply.run(value);
                                    }
                                })
                            />
                            <Button
                                label="Reset"
                                variant=ButtonVariant::Tonal
                                disabled=Signal::derive(move || hold.get() == HoldTime::DEFAULT_MS)
                                on_press=Callback::new(move |()| apply.run(HoldTime::default()))
                            />
                        </Stack>
                    </Section>
                </Show>
                <Section title="Navigation">
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "Outside the workout. The workout always uses the round button."
                        </Text>
                        <Choice
                            options=nav_options
                            selected=nav_selected
                            on_select=apply_nav
                        />
                        <Text variant=TextVariant::Caption>
                            "Bar: Back and Next at the bottom, one tap."
                        </Text>
                        <Text variant=TextVariant::Caption>
                            "Round button, held: drag to Back (left) or Next (right) and hold for the hold time."
                        </Text>
                        <Text variant=TextVariant::Caption>
                            "Round button, instant: drag to Back or Next and let go, no hold."
                        </Text>
                    </Stack>
                </Section>
                <Section title="Motion">
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "How screens change. With the system setting for less motion, they always change at once."
                        </Text>
                        <Choice
                            options=motion_options
                            selected=motion_selected
                            on_select=apply_motion
                        />
                    </Stack>
                </Section>
                <Show when=move || !error.with(String::is_empty)>
                    <Banner message=error.get() />
                </Show>
                <Section title="About">
                    <Stack>
                        <Button
                            label="Privacy notice"
                            variant=ButtonVariant::Tonal
                            on_press=Callback::new(|()| navigate(Screen::Privacy))
                        />
                        <Button
                            label="Imprint"
                            variant=ButtonVariant::Tonal
                            on_press=Callback::new(|()| navigate(Screen::Imprint))
                        />
                    </Stack>
                </Section>
                <Text variant=TextVariant::Caption>
                    {format!("Build {}", option_env!("PUMPEN_BUILD").unwrap_or("dev"))}
                </Text>
            </Stack>
        </Page>
    }
}
