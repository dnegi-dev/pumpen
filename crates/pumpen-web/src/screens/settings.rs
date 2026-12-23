//! Screen `settings`. Owned by task #93, a hub with sub-pages since task #144.
//!
//! The hub lists the groups People, App, Data and About, each row with a summary. A
//! change on a sub-page is saved at once (ADR 0003) and also set on the shared state, so the
//! workout button and the shell follow.

use leptos::prelude::*;
use pumpen_core::backup::BackupReminder;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::{Gym, order_for_picking};
use pumpen_core::logging::{
    AppSettings, ColorMode, DEFAULT_WEEKLY_GOAL, NavStyle, RestReminder, RestSound,
    ScreenTransition, SetLogging, Suggestions, UiScale, WorkoutScreen,
};
use pumpen_core::muscle::{self, MuscleGroup};
use pumpen_core::person::validate_name;
use pumpen_core::plan::Plan;
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::RecordId;
use pumpen_core::workout_type::{self, WorkoutType};
use pumpen_ui::card::Section;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::input::{Choice, TextField};
use pumpen_ui::layout::{ColorScheme, Gap, Page, Stack, set_color_scheme, set_ui_scale};
use pumpen_ui::menu::{MenuGroup, MenuRow, RowTone, SplitMenuRow};
use pumpen_ui::text::{Button, ButtonVariant, PageTitle, Text, TextVariant};

use crate::nav::{Nav, Screen, SettingsPart, navigate, show_toast};
use crate::screens::muscle_groups::{self, AddMuscleDialog};
use crate::screens::workout_types::{self, AddTypeDialog};
use crate::state::AppState;

/// The word the user types to confirm the reset.
const CONFIRM_WORD: &str = "DELETE";

/// `true` only for exactly `DELETE`: no other case, no spaces around it.
fn confirms_delete(typed: &str) -> bool {
    typed == CONFIRM_WORD
}

/// Deletes the database, clears the page's local and session storage (the app stores nothing
/// there, so everything of this origin goes) and reloads into the first start. The service
/// worker and its cache stay. On error nothing was deleted.
async fn delete_all_data(state: &AppState) -> Result<(), String> {
    state.db().delete_all().await.map_err(|e| e.to_string())?;
    let window = web_sys::window().ok_or("no browser window")?;
    if let Ok(Some(storage)) = window.local_storage() {
        let _ = storage.clear();
    }
    if let Ok(Some(storage)) = window.session_storage() {
        let _ = storage.clear();
    }
    window
        .location()
        .reload()
        .map_err(|_| "the page could not be reloaded".to_string())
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

/// Saves the navigation style in the phone-wide record.
async fn save_nav_style(state: AppState, value: NavStyle) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.nav_style = value;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// Saves the rest reminder in the phone-wide record.
async fn save_rest_reminder(state: AppState, value: RestReminder) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.rest_reminder = value;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// Saves the rest sound in the phone-wide record.
async fn save_rest_sound(state: AppState, value: RestSound) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.rest_sound = value;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// Saves how a set is logged in the phone-wide record.
async fn save_set_logging(state: AppState, value: SetLogging) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.set_logging = value;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// Saves whether the screen stays on during a workout in the phone-wide record.
async fn save_workout_screen(state: AppState, value: WorkoutScreen) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.screen = value;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// Saves whether the workout shows suggestions in the phone-wide record.
async fn save_suggestions(state: AppState, value: Suggestions) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.suggestions = value;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// The choices for suggestions, in the order of the chips.
const SUGGESTION_CHOICES: [Suggestions; 2] = [Suggestions::Show, Suggestions::Hide];

fn suggestions_label(value: Suggestions) -> &'static str {
    match value {
        Suggestions::Show => "Show",
        Suggestions::Hide => "Hide",
    }
}

/// The rest sounds the owner can choose, in the order of the chips.
const REST_SOUNDS: [RestSound; 2] = [RestSound::Off, RestSound::Beep];

fn rest_sound_label(sound: RestSound) -> &'static str {
    match sound {
        RestSound::Off => "Off",
        RestSound::Beep => "Beep",
    }
}

/// The choices for the screen during a workout, in the order of the chips.
const SET_LOGGINGS: [SetLogging; 2] = [SetLogging::OneTap, SetLogging::StartStop];

fn set_logging_label(logging: SetLogging) -> &'static str {
    match logging {
        SetLogging::OneTap => "One tap",
        SetLogging::StartStop => "Start and stop",
    }
}

const WORKOUT_SCREENS: [WorkoutScreen; 2] = [WorkoutScreen::KeepOn, WorkoutScreen::Normal];

fn workout_screen_label(screen: WorkoutScreen) -> &'static str {
    match screen {
        WorkoutScreen::KeepOn => "Keep on",
        WorkoutScreen::Normal => "Normal",
    }
}

/// The reminders the owner can choose, in the order of the chips.
/// "Off", "1 workout" or "3 workouts" a week.
fn goal_label(goal: u8) -> String {
    match goal {
        0 => "Off".to_string(),
        1 => "1 workout".to_string(),
        n => format!("{n} workouts"),
    }
}

async fn save_weekly_goal(state: AppState, value: u8) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.weekly_goal = value;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

const REST_REMINDERS: [RestReminder; 5] = [
    RestReminder::Off,
    RestReminder::S60,
    RestReminder::S90,
    RestReminder::S120,
    RestReminder::S180,
];

/// The label of a rest reminder, for example `90 s`.
fn rest_reminder_label(reminder: RestReminder) -> &'static str {
    match reminder {
        RestReminder::Off => "Off",
        RestReminder::S60 => "60 s",
        RestReminder::S90 => "90 s",
        RestReminder::S120 => "2 min",
        RestReminder::S180 => "3 min",
    }
}

/// Saves the backup reminder in the phone-wide record.
async fn save_backup_reminder(state: AppState, value: BackupReminder) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.backup_reminder = value;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// The backup reminders the owner can choose, in the order of the chips.
const BACKUP_REMINDERS: [BackupReminder; 5] = [
    BackupReminder::Off,
    BackupReminder::Days3,
    BackupReminder::Days7,
    BackupReminder::Days14,
    BackupReminder::Days30,
];

/// The label of a backup reminder, for example `7 days`.
fn backup_reminder_label(reminder: BackupReminder) -> &'static str {
    match reminder {
        BackupReminder::Off => "Off",
        BackupReminder::Days3 => "3 days",
        BackupReminder::Days7 => "7 days",
        BackupReminder::Days14 => "14 days",
        BackupReminder::Days30 => "30 days",
    }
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

/// The label of a color mode.
fn color_mode_label(mode: ColorMode) -> &'static str {
    match mode {
        ColorMode::Auto => "Auto",
        ColorMode::Dark => "Dark",
        ColorMode::Light => "Light",
    }
}

/// The label of a navigation style.
fn nav_style_label(style: NavStyle) -> &'static str {
    match style {
        NavStyle::Bar => "Bar",
        NavStyle::FloatingHeld => "Round button, held",
        NavStyle::FloatingInstant => "Round button, instant",
    }
}

/// The summary of the Display row, for example `Auto · 100 %`.
fn display_summary(mode: ColorMode, scale: UiScale) -> String {
    format!("{} \u{b7} {} %", color_mode_label(mode), scale.percent())
}

/// The caption that explains one navigation style.
fn nav_caption(style: NavStyle) -> &'static str {
    match style {
        NavStyle::Bar => {
            "Back and Next at the bottom, one tap. In the workout the bar also has Start set and Stop set."
        }
        NavStyle::FloatingHeld => {
            "Drag to Back (left) or Next (right) and hold for the hold time. The workout moves are held too."
        }
        NavStyle::FloatingInstant => {
            "Drag to Back or Next and let go, no hold. The same in the workout."
        }
    }
}

/// The phone-wide appearance values, loaded in the background.
fn load_look(state: &AppState) -> (RwSignal<ColorMode>, RwSignal<UiScale>) {
    let color_mode = RwSignal::new(ColorMode::Auto);
    let ui_scale = RwSignal::new(UiScale::default());
    let state = state.clone();
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(settings) = load_app_settings(&state).await {
            color_mode.set(settings.color_mode);
            ui_scale.set(settings.ui_scale);
        }
    });
    (color_mode, ui_scale)
}

/// The summary of the Workout types and Muscle groups rows, for example `2 own`.
fn types_summary(own: usize) -> String {
    match own {
        0 => "Built-in".to_string(),
        n => format!("{n} own"),
    }
}

/// The settings hub: groups of rows with a summary each. A row opens a sub-page, or an action.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let nav_style = state.nav_style;
    let (color_mode, ui_scale) = load_look(&state);
    let own_count = RwSignal::new(0_usize);
    let own_muscles = RwSignal::new(0_usize);
    let people_count = RwSignal::new(0_usize);
    let single_gym = state.single_gym;
    let gym_list: RwSignal<Vec<Gym>> = RwSignal::new(Vec::new());
    let weekly_goal = RwSignal::new(DEFAULT_WEEKLY_GOAL);
    let goal_open = RwSignal::new(false);
    let goal_error = RwSignal::new(String::new());
    let rest_reminder = RwSignal::new(RestReminder::default());
    let reminder_open = RwSignal::new(false);
    let reminder_error = RwSignal::new(String::new());
    let rest_sound = RwSignal::new(RestSound::default());
    let sound_open = RwSignal::new(false);
    let workout_screen = RwSignal::new(WorkoutScreen::default());
    let screen_open = RwSignal::new(false);
    let suggestions = RwSignal::new(Suggestions::default());
    let suggestions_open = RwSignal::new(false);
    let workout_error = RwSignal::new(String::new());
    let set_logging = RwSignal::new(SetLogging::default());
    let logging_open = RwSignal::new(false);
    let backup_reminder = RwSignal::new(BackupReminder::default());
    let backup_open = RwSignal::new(false);
    let backup_error = RwSignal::new(String::new());
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(settings) = load_app_settings(&state).await {
                weekly_goal.set(settings.weekly_goal);
                rest_reminder.set(settings.rest_reminder);
                rest_sound.set(settings.rest_sound);
                workout_screen.set(settings.screen);
                suggestions.set(settings.suggestions);
                set_logging.set(settings.set_logging);
                backup_reminder.set(settings.backup_reminder);
            }
            people_count.set(state.people().list().await.map_or(0, |l| l.len()));
            gym_list.set(state.gyms().list().await.unwrap_or_default());
            own_count.set(workout_types::load(&state).await.len());
            own_muscles.set(muscle_groups::load(&state).await.len());
        });
    }
    let goal_state = state.clone();
    let pick_goal = Callback::new(move |i: usize| {
        // The choices are in the order of the goal, 0 being off.
        let value = u8::try_from(i).unwrap_or(DEFAULT_WEEKLY_GOAL);
        weekly_goal.set(value);
        goal_error.set(String::new());
        let state = goal_state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_weekly_goal(state, value).await {
                goal_error.set(format!("The weekly goal could not be saved: {e}"));
            }
        });
    });
    let sound_state = state.clone();
    let sound_labels = Signal::stored(
        REST_SOUNDS
            .iter()
            .map(|r| rest_sound_label(*r).to_string())
            .collect::<Vec<_>>(),
    );
    let sound_selected = Signal::derive(move || {
        REST_SOUNDS
            .iter()
            .position(|r| *r == rest_sound.get())
            .unwrap_or(0)
    });
    let pick_sound = Callback::new(move |i: usize| {
        let value = REST_SOUNDS[i];
        rest_sound.set(value);
        workout_error.set(String::new());
        let state = sound_state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_rest_sound(state, value).await {
                workout_error.set(format!("The rest sound could not be saved: {e}"));
            }
        });
    });
    let suggestions_state = state.clone();
    let suggestions_labels = Signal::stored(
        SUGGESTION_CHOICES
            .iter()
            .map(|r| suggestions_label(*r).to_string())
            .collect::<Vec<_>>(),
    );
    let suggestions_selected = Signal::derive(move || {
        SUGGESTION_CHOICES
            .iter()
            .position(|r| *r == suggestions.get())
            .unwrap_or(0)
    });
    let pick_suggestions = Callback::new(move |i: usize| {
        let value = SUGGESTION_CHOICES[i];
        suggestions.set(value);
        workout_error.set(String::new());
        let state = suggestions_state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_suggestions(state, value).await {
                workout_error.set(format!("The suggestions setting could not be saved: {e}"));
            }
        });
    });
    let logging_state = state.clone();
    let logging_labels = Signal::stored(
        SET_LOGGINGS
            .iter()
            .map(|r| set_logging_label(*r).to_string())
            .collect::<Vec<_>>(),
    );
    let logging_selected = Signal::derive(move || {
        SET_LOGGINGS
            .iter()
            .position(|r| *r == set_logging.get())
            .unwrap_or(0)
    });
    let pick_logging = Callback::new(move |i: usize| {
        let value = SET_LOGGINGS[i];
        set_logging.set(value);
        workout_error.set(String::new());
        let state = logging_state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_set_logging(state, value).await {
                workout_error.set(format!("How sets are logged could not be saved: {e}"));
            }
        });
    });
    let screen_state = state.clone();
    let screen_labels = Signal::stored(
        WORKOUT_SCREENS
            .iter()
            .map(|r| workout_screen_label(*r).to_string())
            .collect::<Vec<_>>(),
    );
    let screen_selected = Signal::derive(move || {
        WORKOUT_SCREENS
            .iter()
            .position(|r| *r == workout_screen.get())
            .unwrap_or(0)
    });
    let pick_screen = Callback::new(move |i: usize| {
        let value = WORKOUT_SCREENS[i];
        workout_screen.set(value);
        workout_error.set(String::new());
        let state = screen_state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_workout_screen(state, value).await {
                workout_error.set(format!("The screen setting could not be saved: {e}"));
            }
        });
    });
    let reminder_state = state.clone();
    let reminder_labels = Signal::stored(
        REST_REMINDERS
            .iter()
            .map(|r| rest_reminder_label(*r).to_string())
            .collect::<Vec<_>>(),
    );
    let reminder_selected = Signal::derive(move || {
        REST_REMINDERS
            .iter()
            .position(|r| *r == rest_reminder.get())
    });
    // The choice applies and is saved at once.
    let pick_reminder = Callback::new(move |i: usize| {
        let value = REST_REMINDERS[i];
        rest_reminder.set(value);
        reminder_error.set(String::new());
        let state = reminder_state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_rest_reminder(state, value).await {
                reminder_error.set(format!("The rest reminder could not be saved: {e}"));
            }
        });
    });
    let backup_state = state.clone();
    let backup_labels = Signal::stored(
        BACKUP_REMINDERS
            .iter()
            .map(|r| backup_reminder_label(*r).to_string())
            .collect::<Vec<_>>(),
    );
    let backup_selected = Signal::derive(move || {
        BACKUP_REMINDERS
            .iter()
            .position(|r| *r == backup_reminder.get())
    });
    let pick_backup = Callback::new(move |i: usize| {
        let value = BACKUP_REMINDERS[i];
        backup_reminder.set(value);
        backup_error.set(String::new());
        let state = backup_state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_backup_reminder(state, value).await {
                backup_error.set(format!("The backup reminder could not be saved: {e}"));
            }
        });
    });
    let delete_state = StoredValue::new_local(state);
    let asking = RwSignal::new(false);
    let typed = RwSignal::new(String::new());
    let reset_error = RwSignal::new(String::new());
    let not_confirmed = Signal::derive(move || !confirms_delete(&typed.get()));
    let close = Callback::new(move |()| {
        asking.set(false);
        typed.set(String::new());
        reset_error.set(String::new());
    });
    let run_delete = Callback::new(move |()| {
        reset_error.set(String::new());
        let state = delete_state.get_value();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = delete_all_data(&state).await {
                reset_error.set(format!("Nothing was deleted: {e}"));
            }
        });
    });
    let open = |part: SettingsPart| Callback::new(move |()| navigate(Screen::SettingsPart(part)));
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="Settings" />
                <MenuGroup header="People">
                    <MenuRow
                        title="People"
                        icon=IconName::Pencil
                        value=Signal::derive(move || people_count.get().to_string())
                        on_press=Callback::new(|()| navigate(Screen::People))
                    />
                </MenuGroup>
                <MenuGroup header="App">
                    <MenuRow
                        title="Weekly goal"
                        icon=IconName::Star
                        value=Signal::derive(move || goal_label(weekly_goal.get()))
                        on_press=Callback::new(move |()| goal_open.set(true))
                    />
                    <MenuRow
                        title="Display"
                        icon=IconName::Palette
                        value=Signal::derive(move || {
                            display_summary(color_mode.get(), ui_scale.get())
                        })
                        on_press=open(SettingsPart::Display)
                    />
                    <MenuRow
                        title="Navigation"
                        icon=IconName::List
                        value=Signal::derive(move || nav_style_label(nav_style.get()).to_string())
                        on_press=open(SettingsPart::Navigation)
                    />
                    <MenuRow
                        title="Gym"
                        icon=IconName::Pin
                        value=Signal::derive(move || {
                            gym_summary(single_gym.get().as_ref(), &gym_list.get())
                        })
                        on_press=open(SettingsPart::Gym)
                    />
                    <MenuRow
                        title="Rest reminder"
                        icon=IconName::Timer
                        value=Signal::derive(move || {
                            rest_reminder_label(rest_reminder.get()).to_string()
                        })
                        on_press=Callback::new(move |()| reminder_open.set(true))
                    />
                    <MenuRow
                        title="Suggestions"
                        icon=IconName::Dumbbell
                        value=Signal::derive(move || {
                            suggestions_label(suggestions.get()).to_string()
                        })
                        on_press=Callback::new(move |()| suggestions_open.set(true))
                    />
                    <MenuRow
                        title="Logging a set"
                        icon=IconName::Dumbbell
                        value=Signal::derive(move || {
                            set_logging_label(set_logging.get()).to_string()
                        })
                        on_press=Callback::new(move |()| logging_open.set(true))
                    />
                    <MenuRow
                        title="Rest sound"
                        icon=IconName::Timer
                        value=Signal::derive(move || {
                            rest_sound_label(rest_sound.get()).to_string()
                        })
                        on_press=Callback::new(move |()| sound_open.set(true))
                    />
                    <MenuRow
                        title="Screen during a workout"
                        icon=IconName::Timer
                        value=Signal::derive(move || {
                            workout_screen_label(workout_screen.get()).to_string()
                        })
                        on_press=Callback::new(move |()| screen_open.set(true))
                    />
                    <MenuRow
                        title="Workout types"
                        icon=IconName::Tag
                        value=Signal::derive(move || types_summary(own_count.get()))
                        on_press=open(SettingsPart::WorkoutTypes)
                    />
                    <MenuRow
                        title="Muscle groups"
                        icon=IconName::Dumbbell
                        value=Signal::derive(move || types_summary(own_muscles.get()))
                        on_press=open(SettingsPart::MuscleGroups)
                    />
                </MenuGroup>
                <MenuGroup header="Data">
                    <MenuRow
                        title="Backup and restore"
                        icon=IconName::Archive
                        on_press=Callback::new(|()| navigate(Screen::Backup))
                    />
                    <MenuRow
                        title="Backup reminder"
                        icon=IconName::Timer
                        value=Signal::derive(move || {
                            backup_reminder_label(backup_reminder.get()).to_string()
                        })
                        on_press=Callback::new(move |()| backup_open.set(true))
                    />
                    <MenuRow
                        title="Delete all data"
                        icon=IconName::Trash
                        tone=RowTone::Danger
                        on_press=Callback::new(move |()| asking.set(true))
                    />
                </MenuGroup>
                <MenuGroup
                    header="About"
                    footer=format!("Build {}", option_env!("PUMPEN_BUILD").unwrap_or("dev"))
                >
                    <MenuRow
                        title="Privacy notice"
                        icon=IconName::Info
                        on_press=Callback::new(|()| navigate(Screen::Privacy))
                    />
                    <MenuRow
                        title="Imprint"
                        icon=IconName::Info
                        on_press=Callback::new(|()| navigate(Screen::Imprint))
                    />
                </MenuGroup>
            </Stack>
            <Show when=move || goal_open.get()>
                <Dialog
                    title="Weekly goal"
                    actions=vec![
                        DialogAction::new(
                            "Close",
                            ButtonVariant::Plain,
                            Callback::new(move |()| goal_open.set(false)),
                        ),
                    ]
                >
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "How many workouts a week you aim for. Today shows how far you are."
                        </Text>
                        <Choice
                            options=Signal::stored((0..=7).map(goal_label).collect::<Vec<_>>())
                            selected=Signal::derive(move || Some(usize::from(weekly_goal.get())))
                            on_select=pick_goal
                        />
                        {move || {
                            let e = goal_error.get();
                            (!e.is_empty()).then(|| view! { <Banner message=e /> })
                        }}
                    </Stack>
                </Dialog>
            </Show>
            <Show when=move || reminder_open.get()>
                <Dialog
                    title="Rest reminder"
                    actions=vec![
                        DialogAction::new(
                            "Close",
                            ButtonVariant::Plain,
                            Callback::new(move |()| reminder_open.set(false)),
                        ),
                    ]
                >
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "During the workout the ring under the people counts this much rest down and says Ready at zero. Android also vibrates."
                        </Text>
                        <Choice
                            options=reminder_labels
                            selected=reminder_selected
                            on_select=pick_reminder
                        />
                        {move || {
                            let e = reminder_error.get();
                            (!e.is_empty()).then(|| view! { <Banner message=e /> })
                        }}
                    </Stack>
                </Dialog>
            </Show>
            <Show when=move || suggestions_open.get()>
                <Dialog
                    title="Suggestions"
                    actions=vec![
                        DialogAction::new(
                            "Close",
                            ButtonVariant::Plain,
                            Callback::new(move |()| suggestions_open.set(false)),
                        ),
                    ]
                >
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "Suggests the first set from your last two workouts"
                        </Text>
                        <Choice
                            options=suggestions_labels
                            selected=suggestions_selected
                            on_select=pick_suggestions
                        />
                        {move || {
                            let e = workout_error.get();
                            (!e.is_empty()).then(|| view! { <Banner message=e /> })
                        }}
                    </Stack>
                </Dialog>
            </Show>
            <Show when=move || logging_open.get()>
                <Dialog
                    title="Logging a set"
                    actions=vec![
                        DialogAction::new(
                            "Close",
                            ButtonVariant::Plain,
                            Callback::new(move |()| logging_open.set(false)),
                        ),
                    ]
                >
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "One tap saves a finished set. Start and stop also times it."
                        </Text>
                        <Choice
                            options=logging_labels
                            selected=logging_selected
                            on_select=pick_logging
                        />
                        {move || {
                            let e = workout_error.get();
                            (!e.is_empty()).then(|| view! { <Banner message=e /> })
                        }}
                    </Stack>
                </Dialog>
            </Show>
            <Show when=move || sound_open.get()>
                <Dialog
                    title="Rest sound"
                    actions=vec![
                        DialogAction::new(
                            "Close",
                            ButtonVariant::Plain,
                            Callback::new(move |()| sound_open.set(false)),
                        ),
                    ]
                >
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "Plays only while the screen is on; the phone's silent mode may mute it"
                        </Text>
                        <Choice
                            options=sound_labels
                            selected=sound_selected
                            on_select=pick_sound
                        />
                        {move || {
                            let e = workout_error.get();
                            (!e.is_empty()).then(|| view! { <Banner message=e /> })
                        }}
                    </Stack>
                </Dialog>
            </Show>
            <Show when=move || screen_open.get()>
                <Dialog
                    title="Screen during a workout"
                    actions=vec![
                        DialogAction::new(
                            "Close",
                            ButtonVariant::Plain,
                            Callback::new(move |()| screen_open.set(false)),
                        ),
                    ]
                >
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "Keeps the screen on if the phone allows it"
                        </Text>
                        <Choice
                            options=screen_labels
                            selected=screen_selected
                            on_select=pick_screen
                        />
                        {move || {
                            let e = workout_error.get();
                            (!e.is_empty()).then(|| view! { <Banner message=e /> })
                        }}
                    </Stack>
                </Dialog>
            </Show>
            <Show when=move || backup_open.get()>
                <Dialog
                    title="Backup reminder"
                    actions=vec![
                        DialogAction::new(
                            "Close",
                            ButtonVariant::Plain,
                            Callback::new(move |()| backup_open.set(false)),
                        ),
                    ]
                >
                    <Stack>
                        <Text variant=TextVariant::Caption>
                            "Home reminds you to export your data when the last export is older than this. Off never shows it."
                        </Text>
                        <Choice
                            options=backup_labels
                            selected=backup_selected
                            on_select=pick_backup
                        />
                        {move || {
                            let e = backup_error.get();
                            (!e.is_empty()).then(|| view! { <Banner message=e /> })
                        }}
                    </Stack>
                </Dialog>
            </Show>
            <Show when=move || asking.get()>
                <Dialog
                    title="Delete all data?"
                    actions=vec![
                        DialogAction::new("Cancel", ButtonVariant::Plain, close),
                        DialogAction::new("Delete everything", ButtonVariant::Danger, run_delete)
                            .disabled(not_confirmed),
                    ]
                >
                    <Text>
                        "All people, gyms, machines, plans, workouts and settings on this phone are deleted. This cannot be undone."
                    </Text>
                    <Button
                        label="Export a backup first"
                        variant=ButtonVariant::Tonal
                        on_press=Callback::new(move |()| {
                            close.run(());
                            navigate(Screen::Backup);
                        })
                    />
                    <TextField
                        label="Type DELETE to confirm"
                        value=typed
                        on_input=Callback::new(move |v| typed.set(v))
                    />
                    <Show when=move || !reset_error.with(String::is_empty)>
                        <Banner message=reset_error.get() />
                    </Show>
                </Dialog>
            </Show>
        </Page>
    }
}

/// One sub-page of the settings, chosen by the current screen.
#[allow(non_snake_case)]
pub fn Part() -> impl IntoView {
    let part = use_context::<Nav>()
        .and_then(|nav| match nav.screen().get_untracked() {
            Screen::SettingsPart(part) => Some(part),
            _ => None,
        })
        .unwrap_or(SettingsPart::Display);
    let title = match part {
        SettingsPart::Display => "Display",
        SettingsPart::Navigation => "Navigation",
        SettingsPart::Gym => "Gym",
        SettingsPart::WorkoutTypes => "Workout types",
        SettingsPart::MuscleGroups => "Muscle groups",
    };
    let error = RwSignal::new(String::new());
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title=title overline="Settings" />
                {match part {
                    SettingsPart::Display => view! { <DisplayPart error=error /> }.into_any(),
                    SettingsPart::Navigation => view! { <NavigationPart error=error /> }.into_any(),
                    SettingsPart::Gym => view! { <GymPart error=error /> }.into_any(),
                    SettingsPart::WorkoutTypes => {
                        view! { <WorkoutTypesPart error=error /> }.into_any()
                    }
                    SettingsPart::MuscleGroups => {
                        view! { <MuscleGroupsPart error=error /> }.into_any()
                    }
                }}
                <Show when=move || !error.with(String::is_empty)>
                    <Banner message=error.get() />
                </Show>
            </Stack>
        </Page>
    }
}

/// Appearance, size and motion. Each choice applies at once.
#[component]
fn DisplayPart(error: RwSignal<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let transition = state.screen_transition;
    let (color_mode, ui_scale) = load_look(&state);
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
    let motion_options = Signal::stored(vec!["Slide".to_string(), "Off".to_string()]);
    let motion_selected = Signal::derive(move || {
        Some(match transition.get() {
            ScreenTransition::Slide => 0,
            ScreenTransition::Off => 1,
        })
    });
    let apply_motion = Callback::new(move |i: usize| {
        let value = if i == 0 {
            ScreenTransition::Slide
        } else {
            ScreenTransition::Off
        };
        // Applied at once; the save follows.
        transition.set(value);
        error.set(String::new());
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_transition(state, value).await {
                error.set(format!("The motion setting could not be saved: {e}"));
            }
        });
    });
    view! {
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
                <Show when=move || ui_scale.get().percent() < 70>
                    <Text variant=TextVariant::Caption>
                        "The smallest sizes make buttons small to tap."
                    </Text>
                </Show>
            </Stack>
        </Section>
        <Section title="Motion">
            <Stack>
                <Text variant=TextVariant::Caption>
                    "How screens change. With the system setting for less motion, they always change at once."
                </Text>
                <Choice options=motion_options selected=motion_selected on_select=apply_motion />
            </Stack>
        </Section>
    }
}

/// How Back, Next and the workout moves work, with one caption for the selected option.
#[component]
fn NavigationPart(error: RwSignal<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let nav_style = state.nav_style;
    let nav_options = Signal::stored(vec![
        nav_style_label(NavStyle::Bar).to_string(),
        nav_style_label(NavStyle::FloatingHeld).to_string(),
        nav_style_label(NavStyle::FloatingInstant).to_string(),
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
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_nav_style(state, value).await {
                error.set(format!("The navigation style could not be saved: {e}"));
            }
        });
    });
    view! {
        <Stack>
            <Text variant=TextVariant::Caption>
                "How you move between screens and in the workout. The bar and the instant button start and stop a set with one tap or lift, so a stray touch can do it; a logged set can still be fixed, and a skipped step undone."
            </Text>
            <Choice options=nav_options selected=nav_selected on_select=apply_nav />
            <Text variant=TextVariant::Caption>{move || nav_caption(nav_style.get())}</Text>
        </Stack>
    }
}

/// The summary of the Gym row: `Always, Alpha` or `Choose each time`.
fn gym_summary(single: Option<&RecordId>, gyms: &[Gym]) -> String {
    match single.and_then(|id| gyms.iter().find(|g| &g.meta.id == id)) {
        Some(gym) => format!("Always, {}", gym.name),
        None => "Choose each time".to_string(),
    }
}

/// Saves the "always the same gym" choice in the phone-wide record.
async fn save_single_gym(state: AppState, value: Option<RecordId>) -> Result<(), String> {
    let mut settings = load_app_settings(&state).await?;
    settings.single_gym = value;
    settings.meta.touch(state.clock.now());
    state
        .repository::<AppSettings>()
        .put(&settings)
        .await
        .map_err(|e| e.to_string())
}

/// Always the same gym, or choose each time. Turning it on with several gyms asks which one is
/// meant; the others stay stored, hidden and unused until it is turned off.
#[component]
fn GymPart(error: RwSignal<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let single_gym = state.single_gym;
    let gyms: RwSignal<Vec<Gym>> = RwSignal::new(Vec::new());
    let choosing = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(String::new());
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let list = state.gyms().list().await.unwrap_or_default();
            if let Some(gym) = single_gym
                .get_untracked()
                .and_then(|id| list.iter().find(|g| g.meta.id == id))
            {
                name.set(gym.name.clone());
            }
            gyms.set(list);
        });
    }
    let state = StoredValue::new_local(state);
    // Applied at once; the save follows.
    let apply = Callback::new(move |value: Option<RecordId>| {
        single_gym.set(value.clone());
        choosing.set(false);
        error.set(String::new());
        if let Some(gym) = value.and_then(|id| {
            gyms.with_untracked(|l| l.iter().find(|g| g.meta.id == id).map(|g| g.name.clone()))
        }) {
            name.set(gym);
        }
        let state = state.get_value();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = save_single_gym(state, single_gym.get_untracked()).await {
                error.set(format!("The gym setting could not be saved: {e}"));
            }
        });
    });
    let live = move || {
        gyms.with(|l| {
            order_for_picking(l, None)
                .into_iter()
                .map(|g| (g.meta.id.clone(), g.name.clone()))
                .collect::<Vec<_>>()
        })
    };
    let options = Signal::stored(vec![
        "Choose each time".to_string(),
        "Always the same gym".to_string(),
    ]);
    let selected = Signal::derive(move || Some(usize::from(single_gym.get().is_some())));
    let on_select = Callback::new(move |i: usize| {
        if i == 0 {
            apply.run(None);
            return;
        }
        match live().as_slice() {
            [] => error.set("Add a gym first.".to_string()),
            [(id, _)] => apply.run(Some(id.clone())),
            _ => choosing.set(true),
        }
    });
    let rename = Callback::new(move |()| {
        let Some(id) = single_gym.get_untracked() else {
            return;
        };
        let Some(mut gym) = gyms.with_untracked(|l| l.iter().find(|g| g.meta.id == id).cloned())
        else {
            return;
        };
        match validate_name(&name.get_untracked(), &gyms.get_untracked(), Some(&id)) {
            Ok(valid) => gym.name = valid,
            Err(e) => {
                name_error.set(e.to_string());
                return;
            }
        }
        name_error.set(String::new());
        gym.meta.touch(state.with_value(|s| s.clock.now()));
        gyms.update(|l| {
            if let Some(slot) = l.iter_mut().find(|g| g.meta.id == id) {
                *slot = gym.clone();
            }
        });
        let state = state.get_value();
        wasm_bindgen_futures::spawn_local(async move {
            match state.gyms().put(&gym).await {
                Ok(()) => show_toast("Saved"),
                Err(e) => error.set(format!("The gym could not be saved: {e}")),
            }
        });
    });
    let rows = move || {
        live()
            .into_iter()
            .map(|(id, title)| {
                let shown = id.clone();
                view! {
                    <MenuRow
                        title=title
                        chevron=false
                        value=Signal::derive(move || {
                            if single_gym.get().as_ref() == Some(&shown) {
                                "Selected".to_string()
                            } else {
                                String::new()
                            }
                        })
                        on_press=Callback::new(move |()| apply.run(Some(id.clone())))
                    />
                }
            })
            .collect_view()
    };
    view! {
        <Stack>
            <Text variant=TextVariant::Caption>
                "If you always train in one gym, pumpen never asks which gym and hides the gym lists. Other gyms stay stored and come back when you turn this off."
            </Text>
            <Choice options=options selected=selected on_select=on_select />
            {move || {
                single_gym
                    .get()
                    .is_some()
                    .then(|| {
                        view! {
                            <Stack>
                                <MenuGroup header="Which gym">{rows}</MenuGroup>
                                <TextField
                                    label="Gym name"
                                    value=name
                                    on_input=Callback::new(move |v: String| {
                                        name_error.set(String::new());
                                        name.set(v);
                                    })
                                    error=name_error
                                />
                                <Button
                                    label="Rename gym"
                                    variant=ButtonVariant::Tonal
                                    on_press=rename
                                />
                            </Stack>
                        }
                    })
            }}
        </Stack>
        <Show when=move || choosing.get()>
            <Dialog
                title="Which gym?"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| choosing.set(false)),
                    ),
                ]
            >
                <Text variant=TextVariant::Caption>
                    "The other gyms stay stored but are hidden until you turn this off."
                </Text>
                <MenuGroup>{rows}</MenuGroup>
            </Dialog>
        </Show>
    }
}

/// The own workout types: add one, or remove one after a question. The built-in types are
/// listed in a caption; they cannot be changed.
#[component]
fn WorkoutTypesPart(error: RwSignal<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let types: RwSignal<Vec<WorkoutType>> = RwSignal::new(Vec::new());
    let adding = RwSignal::new(false);
    let removing = RwSignal::new(None::<WorkoutType>);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            types.set(workout_types::load(&state).await);
        });
    }
    let built_in = workout_type::BUILTIN
        .iter()
        .map(|b| b.name)
        .collect::<Vec<_>>()
        .join(", ");
    let confirm = {
        let state = state.clone();
        Callback::new(move |()| {
            let Some(mut ty) = removing.get_untracked() else {
                return;
            };
            removing.set(None);
            error.set(String::new());
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result: Result<(), String> = async {
                    let mut plans = state
                        .repository::<Plan>()
                        .list()
                        .await
                        .map_err(|e| e.to_string())?;
                    let mut exercises = state
                        .repository::<Exercise>()
                        .list()
                        .await
                        .map_err(|e| e.to_string())?;
                    let (changed, changed_exercises) = workout_type::remove(
                        &mut ty,
                        &mut plans,
                        &mut exercises,
                        state.clock.now(),
                    );
                    state
                        .repository::<WorkoutType>()
                        .put(&ty)
                        .await
                        .map_err(|e| e.to_string())?;
                    for i in changed {
                        state
                            .repository::<Plan>()
                            .put(&plans[i])
                            .await
                            .map_err(|e| e.to_string())?;
                    }
                    for i in changed_exercises {
                        state
                            .repository::<Exercise>()
                            .put(&exercises[i])
                            .await
                            .map_err(|e| e.to_string())?;
                    }
                    Ok(())
                }
                .await;
                match result {
                    Ok(()) => {
                        types.update(|own| own.retain(|t| t.meta.id != ty.meta.id));
                        show_toast("Type removed");
                    }
                    Err(e) => error.set(format!("The type could not be removed: {e}")),
                }
            });
        })
    };
    view! {
        <Stack gap=Gap::Large>
            <Text variant=TextVariant::Caption>
                {format!("Built-in: {built_in}. They cannot be changed. Add your own below.")}
            </Text>
            <Show
                when=move || types.with(|own| !own.is_empty())
                fallback=|| view! { <Text>"You have no own types yet."</Text> }
            >
                <MenuGroup header="Your types">
                    <For
                        each=move || types.get()
                        key=|t| (t.meta.id.clone(), t.name.clone())
                        children=move |t| {
                            let name = t.name.clone();
                            view! {
                                <SplitMenuRow
                                    title=name.clone()
                                    icon=IconName::Tag
                                    value=Signal::stored(String::new())
                                    on_press=Callback::new(|()| {})
                                    side_icon=IconName::Trash
                                    side_label=format!("Remove {name}")
                                    on_side=Callback::new(move |()| removing.set(Some(t.clone())))
                                />
                            }
                        }
                    />
                </MenuGroup>
            </Show>
            <MenuGroup>
                <MenuRow
                    title="Add a type"
                    icon=IconName::Plus
                    on_press=Callback::new(move |()| adding.set(true))
                />
            </MenuGroup>
            <AddTypeDialog open=adding types=types />
            {move || {
                removing
                    .get()
                    .map(|t| {
                        view! {
                            <Dialog
                                title="Remove type?"
                                actions=vec![
                                    DialogAction::new(
                                        "Keep",
                                        ButtonVariant::Plain,
                                        Callback::new(move |()| removing.set(None)),
                                    ),
                                    DialogAction::new("Remove", ButtonVariant::Danger, confirm),
                                ]
                            >
                                <Text>
                                    {format!(
                                        "{} will be removed. Plans that use it keep no type.",
                                        t.name,
                                    )}
                                </Text>
                            </Dialog>
                        }
                    })
            }}
        </Stack>
    }
}

/// The muscle groups: the built-in ones read-only, the own ones with a remove button that asks
/// first and says how many exercises use the group.
#[component]
fn MuscleGroupsPart(error: RwSignal<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let groups: RwSignal<Vec<MuscleGroup>> = RwSignal::new(Vec::new());
    let exercises: RwSignal<Vec<Exercise>> = RwSignal::new(Vec::new());
    let adding = RwSignal::new(false);
    let removing = RwSignal::new(None::<MuscleGroup>);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            groups.set(muscle_groups::load(&state).await);
            exercises.set(state.exercises().list().await.unwrap_or_default());
        });
    }
    let built_in = muscle::BUILTIN
        .iter()
        .map(|b| b.name)
        .collect::<Vec<_>>()
        .join(", ");
    let confirm = {
        let state = state.clone();
        Callback::new(move |()| {
            let Some(mut group) = removing.get_untracked() else {
                return;
            };
            removing.set(None);
            error.set(String::new());
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result: Result<Vec<Exercise>, String> = async {
                    let mut all = state
                        .repository::<Exercise>()
                        .list()
                        .await
                        .map_err(|e| e.to_string())?;
                    let changed = muscle::remove(&mut group, &mut all, state.clock.now());
                    state
                        .repository::<MuscleGroup>()
                        .put(&group)
                        .await
                        .map_err(|e| e.to_string())?;
                    for i in changed {
                        state
                            .repository::<Exercise>()
                            .put(&all[i])
                            .await
                            .map_err(|e| e.to_string())?;
                    }
                    Ok(all)
                }
                .await;
                match result {
                    Ok(all) => {
                        groups.update(|own| own.retain(|g| g.meta.id != group.meta.id));
                        exercises.set(all);
                        show_toast("Removed");
                    }
                    Err(e) => error.set(format!("The muscle group could not be removed: {e}")),
                }
            });
        })
    };
    view! {
        <Stack gap=Gap::Large>
            <MenuGroup header="Built-in">
                {muscle::BUILTIN
                    .iter()
                    .map(|b| {
                        view! {
                            <MenuRow
                                title=b.name
                                chevron=false
                                on_press=Callback::new(|()| {})
                            />
                        }
                    })
                    .collect_view()}
            </MenuGroup>
            <Show
                when=move || groups.with(|own| !own.is_empty())
                fallback=|| view! { <Text>"You have no own muscle groups yet."</Text> }
            >
                <MenuGroup header="Your muscle groups">
                    <For
                        each=move || groups.get()
                        key=|g| (g.meta.id.clone(), g.name.clone())
                        children=move |g| {
                            let name = g.name.clone();
                            let key = g.key().to_string();
                            view! {
                                <SplitMenuRow
                                    title=name.clone()
                                    icon=IconName::Dumbbell
                                    value=Signal::derive(move || {
                                        used_text(exercises.with(|all| exercises_using(all, &key)))
                                    })
                                    on_press=Callback::new(|()| {})
                                    side_icon=IconName::Trash
                                    side_label=format!("Remove {name}")
                                    on_side=Callback::new(move |()| removing.set(Some(g.clone())))
                                />
                            }
                        }
                    />
                </MenuGroup>
            </Show>
            <MenuGroup>
                <MenuRow
                    title="Add a muscle group"
                    icon=IconName::Plus
                    on_press=Callback::new(move |()| adding.set(true))
                />
            </MenuGroup>
            <Text variant=TextVariant::Caption>
                {format!("Built-in groups cannot be changed: {built_in}.")}
            </Text>
            <AddMuscleDialog open=adding groups=groups />
            {move || {
                removing
                    .get()
                    .map(|g| {
                        let used = exercises.with(|all| exercises_using(all, g.key()));
                        view! {
                            <Dialog
                                title="Remove muscle group?"
                                actions=vec![
                                    DialogAction::new(
                                        "Keep",
                                        ButtonVariant::Plain,
                                        Callback::new(move |()| removing.set(None)),
                                    ),
                                    DialogAction::new("Remove", ButtonVariant::Danger, confirm),
                                ]
                            >
                                <Text>{remove_text(&g.name, used)}</Text>
                            </Dialog>
                        }
                    })
            }}
        </Stack>
    }
}

/// How many live exercises train the group with this key.
fn exercises_using(exercises: &[Exercise], key: &str) -> usize {
    exercises
        .iter()
        .filter(|e| !e.meta.is_deleted() && e.muscles.iter().any(|k| k == key))
        .count()
}

/// "Not used", "1 exercise" or "3 exercises".
fn used_text(count: usize) -> String {
    match count {
        0 => "Not used".to_string(),
        1 => "1 exercise".to_string(),
        n => format!("{n} exercises"),
    }
}

/// The text of the remove dialog: how many exercises lose the group.
fn remove_text(name: &str, used: usize) -> String {
    match used {
        0 => format!("{name} will be removed. No exercise uses it."),
        1 => format!("{name} will be removed from 1 exercise."),
        n => format!("{name} will be removed from {n} exercises."),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_weekly_goal_reads_as_off_or_workouts() {
        assert_eq!(super::goal_label(0), "Off");
        assert_eq!(super::goal_label(1), "1 workout");
        assert_eq!(super::goal_label(7), "7 workouts");
    }

    use super::*;

    #[test]
    fn muscle_group_use_is_counted_over_live_exercises_only() {
        use pumpen_core::kinds::{ExerciseKind, Measure};
        use pumpen_core::record::{RecordId, RecordMeta, Timestamp};
        let make = |id: &str, muscles: &[&str]| Exercise {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: id.to_string(),
            kind: ExerciseKind::Other,
            measure: Measure::Weight,
            aliases: vec![],
            muscles: muscles.iter().map(|m| m.to_string()).collect(),
            workout_types: vec![],
        };
        let mut gone = make("e3", &["g1"]);
        gone.meta.soft_delete(Timestamp(2));
        let all = vec![make("e1", &["chest", "g1"]), make("e2", &["back"]), gone];
        assert_eq!(exercises_using(&all, "g1"), 1);
        assert_eq!(exercises_using(&all, "g9"), 0);
        assert_eq!(used_text(0), "Not used");
        assert_eq!(used_text(3), "3 exercises");
        assert_eq!(
            remove_text("Neck", 2),
            "Neck will be removed from 2 exercises."
        );
        assert_eq!(
            remove_text("Neck", 0),
            "Neck will be removed. No exercise uses it."
        );
    }

    #[test]
    fn the_types_summary_counts_own_types() {
        assert_eq!(types_summary(0), "Built-in");
        assert_eq!(types_summary(3), "3 own");
    }

    #[test]
    fn display_summary_reads_mode_and_size() {
        assert_eq!(
            display_summary(ColorMode::Auto, UiScale::default()),
            format!("Auto \u{b7} {} %", UiScale::default().percent())
        );
    }

    #[test]
    fn every_nav_style_has_its_own_label_and_caption() {
        let styles = [
            NavStyle::Bar,
            NavStyle::FloatingHeld,
            NavStyle::FloatingInstant,
        ];
        for a in styles {
            for b in styles {
                assert_eq!(a == b, nav_style_label(a) == nav_style_label(b));
                assert_eq!(a == b, nav_caption(a) == nav_caption(b));
            }
        }
    }

    #[test]
    fn only_the_exact_word_confirms() {
        assert!(confirms_delete("DELETE"));
        for wrong in [
            "", "delete", "Delete", "DELETE ", " DELETE", "DELET", "DELETEE",
        ] {
            assert!(!confirms_delete(wrong), "{wrong:?}");
        }
    }
}
