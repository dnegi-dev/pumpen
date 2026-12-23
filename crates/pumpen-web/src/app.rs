//! App root. Owned by task #37.
//!
//! Opens the database, then shows the screen for the current navigation state with the single
//! magic button on top. Screens only combine `pumpen-ui` components.

use leptos::prelude::*;
use pumpen_core::logging::{NavStyle, ScreenTransition};
use pumpen_ui::bottom_bar::BottomBar;
use pumpen_ui::feedback::Toast;
use pumpen_ui::icon::IconName;
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::magic_button::MagicButton;
use pumpen_ui::motion::{Mode, Transition};
use pumpen_ui::style::Styles;
use pumpen_ui::tab_bar::{Tab, TabBar};
use pumpen_ui::text::{Heading, Text};

use crate::nav::{Nav, Screen, TABS, open_tab};
use crate::screens;
use crate::state::AppState;

#[derive(Clone)]
enum Boot {
    Loading,
    Failed(String),
    Ready(AppState, Screen),
}

/// The app: styles, then the shell once the database is open.
#[component]
pub fn App() -> impl IntoView {
    let boot = RwSignal::new_local(Boot::Loading);
    wasm_bindgen_futures::spawn_local(async move {
        boot.set(match AppState::open().await {
            Ok((state, screen)) => {
                screens::settings::apply_saved_color_mode(&state).await;
                Boot::Ready(state, screen)
            }
            Err(e) => Boot::Failed(e.to_string()),
        });
    });
    view! {
        <Styles />
        {move || match boot.get() {
            Boot::Loading => view! { <Page><Text>"Loading"</Text></Page> }.into_any(),
            Boot::Failed(message) => view! {
                <Page>
                    <Stack>
                        <Heading>"pumpen cannot open its data"</Heading>
                        <Text>{message}</Text>
                    </Stack>
                </Page>
            }
            .into_any(),
            Boot::Ready(state, screen) => view! { <Shell state=state screen=screen /> }.into_any(),
        }}
    }
}

/// Provides the state and navigation, shows the current screen and, below it, the tab bar on the
/// four root screens, else the magic button or the tap bar as the Navigation setting says
/// (ADR 0012 and 0013), in the workout too.
#[component]
fn Shell(state: AppState, screen: Screen) -> impl IntoView {
    let hold_time = state.hold_time;
    let transition = state.screen_transition;
    let nav_style = state.nav_style;
    provide_context(state);
    let nav = Nav::install(screen);
    let current = nav.screen();
    // The style decides everywhere, the workout included (ADR 0009 and 0012, amendments).
    // Held moves use the hold time; the instant style has none.
    let button_hold = Signal::derive(move || {
        if nav_style.get() == NavStyle::FloatingInstant {
            0
        } else {
            hold_time.get()
        }
    });
    // The workout has its own dock instead of the tap bar.
    let in_workout = Memo::new(move |_| matches!(current.get(), Screen::Workout(_)));
    view! {
        <Transition
            change=nav.change()
            mode=Signal::derive(move || match transition.get() {
                ScreenTransition::Slide => Mode::Slide,
                ScreenTransition::Off => Mode::Off,
            })
        >
        {move || match current.get() {
            Screen::Home => screens::home::View().into_any(),
            Screen::More => screens::more::View().into_any(),
            Screen::FirstStart => screens::first_start::View().into_any(),
            Screen::Identify(_) => screens::identify::View().into_any(),
            Screen::Machines(_) => screens::machines::View().into_any(),
            Screen::Gyms => screens::gyms::View().into_any(),
            Screen::Gym(_) => screens::gym::View().into_any(),
            Screen::ScanSetup => screens::scan_setup::View().into_any(),
            Screen::Machine(_) => screens::machine::View().into_any(),
            Screen::MachinePart(..) => screens::machine::Part().into_any(),
            Screen::StartWorkout => screens::start::View().into_any(),
            Screen::Workout(_) => screens::workout::View().into_any(),
            Screen::Summary(_) => screens::summary::View().into_any(),
            Screen::History => screens::history::View().into_any(),
            Screen::Trends => screens::trends::View().into_any(),
            Screen::WorkoutDetail(_) => screens::history::Detail().into_any(),
            Screen::Plans => screens::plans::View().into_any(),
            Screen::Plan(_) => screens::plan_page::View().into_any(),
            Screen::PlanWizard => screens::plan::View().into_any(),
            Screen::Exercises => screens::exercises::View().into_any(),
            Screen::ExerciseNew => screens::exercise::New().into_any(),
            Screen::Exercise(_) => screens::exercise::View().into_any(),
            Screen::WeekTemplates => screens::week_templates::List().into_any(),
            Screen::WeekTemplate(_) => screens::week_templates::Preview().into_any(),
            Screen::Backup => screens::backup::View().into_any(),
            Screen::People => screens::people::List().into_any(),
            Screen::PersonNew => screens::people::New().into_any(),
            Screen::Person(_) => screens::people::Detail().into_any(),
            Screen::Settings => screens::settings::View().into_any(),
            Screen::SettingsPart(_) => screens::settings::Part().into_any(),
            Screen::Privacy => screens::legal::Privacy().into_any(),
            Screen::Imprint => screens::legal::Imprint().into_any(),
        }}
        </Transition>
        <Toast message=nav.toast_message() />
        {move || {
            // Rebuilt on every screen change, so a bar never outlives the screen it shows.
            if current.with(|s| *s == Screen::FirstStart) {
                // One screen with its own buttons and nothing to go back to.
                ().into_any()
            } else if let Some(tab) = current.with(|s| s.tab()) {
                // The root screens have the tab bar, in every navigation style (ADR 0013).
                view! {
                    <TabBar
                        tabs=vec![
                            Tab::new("Today", IconName::Home),
                            Tab::new("Plans", IconName::List),
                            Tab::new("Progress", IconName::Chart),
                            Tab::new("More", IconName::More),
                        ]
                        current=tab
                        on_select=Callback::new(|i: usize| open_tab(TABS[i].clone()))
                    />
                }
                .into_any()
            } else if nav_style.get() != NavStyle::Bar {
                view! {
                    <MagicButton
                        moves=nav.moves()
                        hold_ms=button_hold
                        on_move=Callback::new(move |direction| nav.on_move(direction))
                    />
                }
                .into_any()
            } else if in_workout.get() {
                ().into_any()
            } else {
                view! { <BottomBar back=nav.bar_back() middle=nav.bar_middle() next=nav.bar_next() /> }.into_any()
            }
        }}
    }
}
