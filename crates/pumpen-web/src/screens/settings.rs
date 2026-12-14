//! Screen `settings`. Owned by task #93.
//!
//! The settings of the active person: for now the hold time of the magic button. A change is
//! saved at once (ADR 0003) and also set on `state.hold_time`, so the workout button follows.

use leptos::prelude::*;
use pumpen_core::logging::{AppSettings, ColorMode, ScreenTransition, UiScale};
use pumpen_core::person::{HoldTime, Person};
use pumpen_core::ports::{Clock, Repository};
use pumpen_ui::card::Section;
use pumpen_ui::feedback::Banner;
use pumpen_ui::input::{Choice, ValueField};
use pumpen_ui::layout::{ColorScheme, Page, Stack, set_color_scheme, set_ui_scale};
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

const COLOR_MODES: [ColorMode; 3] = [ColorMode::Auto, ColorMode::Dark, ColorMode::Light];

/// Shows `mode` now.
pub(crate) fn apply_color_mode(mode: ColorMode) {
    set_color_scheme(match mode {
        ColorMode::Auto => ColorScheme::Auto,
        ColorMode::Dark => ColorScheme::Dark,
        ColorMode::Light => ColorScheme::Light,
    });
}

/// The phone-wide settings record; a new one when there is none yet.
async fn load_app_settings(state: &AppState) -> Result<AppSettings, String> {
    let list = state
        .repository::<AppSettings>()
        .list()
        .await
        .map_err(|e| e.to_string())?;
    Ok(list
        .into_iter()
        .next()
        .unwrap_or_else(|| AppSettings::new(&state.ids, &state.clock)))
}

/// Shows the saved color mode and size. Called once at start, so a restored backup is honored too.
pub(crate) async fn apply_saved_color_mode(state: &AppState) {
    if let Ok(settings) = load_app_settings(state).await {
        apply_color_mode(settings.color_mode);
        set_ui_scale(settings.ui_scale.percent());
    }
}

/// Saves the UI scale in the phone-wide record.
async fn save_ui_scale(state: AppState, scale: UiScale) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.ui_scale = scale;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// Saves the color mode in the phone-wide record.
async fn save_color_mode(state: AppState, mode: ColorMode) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.color_mode = mode;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// Stores the screen transition in the phone-wide settings, which are created when missing.
async fn save_transition(state: AppState, value: ScreenTransition) -> Result<(), String> {
    let repo = state.repository::<AppSettings>();
    let existing = repo.list().await.map_err(|e| e.to_string())?;
    let mut settings = existing
        .into_iter()
        .next()
        .unwrap_or_else(|| AppSettings::new(&state.ids, &state.clock));
    settings.screen_transition = value;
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

    let hold_state = state.clone();
    let apply = Callback::new(move |value: HoldTime| {
        error.set(String::new());
        let state = hold_state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save(state, value).await {
                error.set(format!("The hold time could not be saved: {e}"));
            }
        });
    });

    let color_mode = RwSignal::new(ColorMode::Auto);
    let ui_scale = RwSignal::new(UiScale::default());
    let pick_scale = {
        let state = state.clone();
        Callback::new(move |i: usize| {
            let scale = UiScale::steps()[i];
            ui_scale.set(scale);
            set_ui_scale(scale.percent());
            error.set(String::new());
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Err(e) = save_ui_scale(state, scale).await {
                    error.set(format!("The size could not be saved: {e}"));
                }
            });
        })
    };
    let scale_labels = Signal::stored(
        UiScale::steps()
            .iter()
            .map(|s| format!("{} %", s.percent()))
            .collect::<Vec<_>>(),
    );
    let scale_selected = Signal::derive(move || Some(ui_scale.get().step_index()));
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(settings) = load_app_settings(&state).await {
                color_mode.set(settings.color_mode);
                ui_scale.set(settings.ui_scale);
            }
        });
    }
    let pick_mode = {
        let state = state.clone();
        Callback::new(move |i: usize| {
            let mode = COLOR_MODES[i];
            color_mode.set(mode);
            apply_color_mode(mode);
            error.set(String::new());
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Err(e) = save_color_mode(state, mode).await {
                    error.set(format!("The look could not be saved: {e}"));
                }
            });
        })
    };
    let mode_labels = Signal::stored(vec![
        "Auto".to_string(),
        "Dark".to_string(),
        "Light".to_string(),
    ]);
    let mode_selected =
        Signal::derive(move || COLOR_MODES.iter().position(|m| *m == color_mode.get()));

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
                if let Err(e) = save_transition(state, value).await {
                    error.set(format!("The motion setting could not be saved: {e}"));
                }
            });
        }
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
                <Section title="Appearance">
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "Auto follows the phone. Dark and Light stay as chosen."
                        </Text>
                        <Choice options=mode_labels selected=mode_selected on_select=pick_mode />
                    </Stack>
                </Section>
                <Section title="Size">
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "Makes text, buttons and spacing larger or smaller. The change shows at once."
                        </Text>
                        <Choice options=scale_labels selected=scale_selected on_select=pick_scale />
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
