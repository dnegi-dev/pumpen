//! Screen `first_start`. Owned by task #39.
//!
//! The wizard after installing: a welcome, then one step per screen for each person (name,
//! color, optional photo), "Another person?", and the first gym. Every record is saved when its
//! step is left; going back and returning edits the same record. The tap bar's Next and Back
//! move between the steps (ADR 0012).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use leptos::prelude::*;
use pumpen_core::geocode::{GeocodeError, may_request};
use pumpen_core::gym::{GeoPoint, Gym};
use pumpen_core::logging::AppSettings;
use pumpen_core::person::PERSON_PALETTE;
use pumpen_core::person::{HoldTime, Person, next_free_color, validate_name};
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::feedback::Banner;
use pumpen_ui::input::{Choice, TextField, Toggle};
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::text::{Button, ButtonVariant, Text, TextVariant};
use pumpen_ui::wizard::StepView;

use crate::nav::{Screen, navigate, replace, use_bar};
use crate::platform::{geo, geocode};
use crate::screens::person_form::PersonForm;
use crate::screens::start::with_last_gym;
use crate::state::AppState;

/// How long to wait for a position fix at the gym step.
const POSITION_TIMEOUT_MS: u32 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Welcome,
    Person,
    More,
    Same,
    Gym,
}

impl Step {
    fn index(self) -> usize {
        match self {
            Step::Welcome => 0,
            Step::Person => 1,
            Step::More => 2,
            Step::Same => 3,
            Step::Gym => 4,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Step::Welcome => "Welcome",
            Step::Person => "Who trains?",
            Step::More => "Another person?",
            Step::Same => "Always the same gym?",
            Step::Gym => "Your gym",
        }
    }

    fn next_label(self) -> &'static str {
        match self {
            Step::Gym => "Finish",
            _ => "Next",
        }
    }
}

/// Everything the wizard remembers between steps.
#[derive(Clone)]
struct Wizard {
    state: AppState,
    step: RwSignal<Step>,
    /// Saved people in the order they were added.
    people: RwSignal<Vec<RecordId>>,
    /// Which person the person step edits; equals `people.len()` for a new one.
    current: RwSignal<usize>,
    name: RwSignal<String>,
    color: RwSignal<String>,
    photo: RwSignal<Option<String>>,
    /// 0 = yes, 1 = no.
    another: RwSignal<Option<usize>>,
    /// 0 = always the same gym, 1 = several gyms.
    same: RwSignal<Option<usize>>,
    gym: RwSignal<Option<RecordId>>,
    gym_name: RwSignal<String>,
    use_location: RwSignal<bool>,
    /// Text typed into the address field. Sent only when "Find position" is tapped.
    address: RwSignal<String>,
    /// The position found from the address; it wins over the phone's fix.
    found: RwSignal<Option<GeoPoint>>,
    /// The outcome of the last address search, as text.
    found_text: RwSignal<Option<String>>,
    /// Start of the last address request in ms, for the one-per-second limit.
    last_lookup: RwSignal<Option<u64>>,
    message: RwSignal<Option<String>>,
    busy: RwSignal<bool>,
    /// Set once `finish` opened Home. The screen is then unmounted or about to be, so `run` must
    /// not write `busy`: that write queues the bar's effects, which then run against signals the
    /// unmount has disposed.
    left: Arc<AtomicBool>,
}

impl Wizard {
    fn new(state: AppState) -> Self {
        Self {
            state,
            step: RwSignal::new(Step::Welcome),
            people: RwSignal::new(Vec::new()),
            current: RwSignal::new(0),
            name: RwSignal::new(String::new()),
            color: RwSignal::new(PERSON_PALETTE[0].to_string()),
            photo: RwSignal::new(None),
            another: RwSignal::new(None),
            same: RwSignal::new(None),
            gym: RwSignal::new(None),
            gym_name: RwSignal::new(String::new()),
            use_location: RwSignal::new(false),
            address: RwSignal::new(String::new()),
            found: RwSignal::new(None),
            found_text: RwSignal::new(None),
            last_lookup: RwSignal::new(None),
            message: RwSignal::new(None),
            busy: RwSignal::new(false),
            left: Arc::new(AtomicBool::new(false)),
        }
    }

    fn fail(&self, text: impl Into<String>) {
        self.message.set(Some(text.into()));
    }

    /// Shows the person step for the person at `index`: the saved record, or a blank form.
    async fn open_person(&self, index: usize) {
        self.current.set(index);
        let saved = self.people.get_untracked().get(index).cloned();
        let person = match saved {
            Some(id) => self.state.people().get(&id).await.ok().flatten(),
            None => None,
        };
        match person {
            Some(p) => {
                self.name.set(p.name);
                self.color.set(p.color);
                self.photo.set(p.photo);
            }
            None => {
                let existing = self.state.people().list().await.unwrap_or_default();
                self.name.set(String::new());
                self.color.set(next_free_color(&existing));
                self.photo.set(None);
            }
        }
        self.step.set(Step::Person);
    }

    /// A held Back.
    async fn back(&self) {
        match self.step.get_untracked() {
            Step::Welcome => {}
            Step::Person => match self.current.get_untracked() {
                0 => self.step.set(Step::Welcome),
                k => self.open_person(k - 1).await,
            },
            Step::More => {
                let last = self.people.get_untracked().len().saturating_sub(1);
                self.open_person(last).await;
            }
            Step::Same => self.step.set(Step::More),
            Step::Gym => self.step.set(Step::Same),
        }
    }

    /// A held Next.
    async fn next(&self) {
        match self.step.get_untracked() {
            Step::Welcome => self.open_person(0).await,
            Step::Person => self.leave_person().await,
            Step::More => match self.another.get_untracked() {
                None => self.fail("Choose yes or no."),
                Some(0) => {
                    let end = self.people.get_untracked().len();
                    self.open_person(end).await;
                }
                Some(_) => self.step.set(Step::Same),
            },
            Step::Same => match self.same.get_untracked() {
                None => self.fail("Choose yes or no."),
                Some(_) => {
                    self.message.set(None);
                    self.step.set(Step::Gym);
                }
            },
            Step::Gym => self.finish().await,
        }
    }

    /// Validates and saves the person on screen, then moves on.
    async fn leave_person(&self) {
        let repo = self.state.people();
        let existing = repo.list().await.unwrap_or_default();
        let index = self.current.get_untracked();
        let saved_id = self.people.get_untracked().get(index).cloned();
        let name = match validate_name(&self.name.get_untracked(), &existing, saved_id.as_ref()) {
            Ok(name) => name,
            Err(e) => return self.fail(format!("Please check the name: {e}.")),
        };
        let now = self.state.clock.now();
        let person = match saved_id {
            Some(id) => match repo.get(&id).await {
                Ok(Some(mut p)) => {
                    p.name = name;
                    p.color = self.color.get_untracked();
                    p.photo = self.photo.get_untracked();
                    p.meta.touch(now);
                    p
                }
                _ => return self.fail("The saved person could not be read."),
            },
            None => {
                let id = match self.state.ids.try_new_id() {
                    Ok(id) => id,
                    Err(e) => return self.fail(e),
                };
                Person {
                    meta: RecordMeta::new(id, now),
                    name,
                    aliases: Vec::new(),
                    color: self.color.get_untracked(),
                    photo: self.photo.get_untracked(),
                    hold_time: HoldTime::default(),
                }
            }
        };
        if let Err(e) = repo.put(&person).await {
            return self.fail(e.to_string());
        }
        let id = person.meta.id.clone();
        self.people.update(|ids| {
            if index < ids.len() {
                ids[index] = id;
            } else {
                ids.push(id);
            }
        });
        let count = self.people.get_untracked().len();
        if index + 1 < count {
            self.open_person(index + 1).await;
        } else {
            self.step.set(Step::More);
        }
    }

    /// Saves the gym, makes the first person active and opens Home.
    async fn finish(&self) {
        let repo = self.state.gyms();
        let existing = repo.list().await.unwrap_or_default();
        let saved_id = self.gym.get_untracked();
        let name = match validate_name(&self.gym_name.get_untracked(), &existing, saved_id.as_ref())
        {
            Ok(name) => name,
            Err(e) => return self.fail(format!("Please check the name: {e}.")),
        };
        // A position found from the address wins. A refused or failed phone fix still saves the
        // gym, just without a position.
        let single = self.same.get_untracked() == Some(0);
        let position = if single {
            // Always the same gym: no position, no request.
            None
        } else if let Some(found) = self.found.get_untracked() {
            Some(found)
        } else if self.use_location.get_untracked() {
            geo::current_position(POSITION_TIMEOUT_MS)
                .await
                .ok()
                .map(|p| GeoPoint {
                    lat: p.lat,
                    lon: p.lon,
                })
        } else {
            None
        };
        let now = self.state.clock.now();
        let gym = match saved_id {
            Some(id) => match repo.get(&id).await {
                Ok(Some(mut g)) => {
                    g.name = name;
                    g.position = position;
                    g.meta.touch(now);
                    g
                }
                _ => return self.fail("The saved gym could not be read."),
            },
            None => {
                let id = match self.state.ids.try_new_id() {
                    Ok(id) => id,
                    Err(e) => return self.fail(e),
                };
                Gym {
                    meta: RecordMeta::new(id, now),
                    name,
                    position,
                    aliases: Vec::new(),
                }
            }
        };
        if let Err(e) = repo.put(&gym).await {
            return self.fail(e.to_string());
        }
        self.gym.set(Some(gym.meta.id.clone()));
        // Home and Start offer this gym first.
        let settings_repo = self.state.repository::<AppSettings>();
        let existing = settings_repo
            .list()
            .await
            .unwrap_or_default()
            .into_iter()
            .next();
        let mut settings = with_last_gym(existing, gym.meta.id.clone(), &self.state.ids, now);
        settings.single_gym = single.then(|| gym.meta.id.clone());
        if let Err(e) = settings_repo.put(&settings).await {
            return self.fail(e.to_string());
        }
        self.state.single_gym.set(settings.single_gym.clone());
        let first = match self.people.get_untracked().first() {
            Some(id) => self.state.people().get(id).await.ok().flatten(),
            None => None,
        };
        self.state.set_active_person(first);
        self.left.store(true, Ordering::Relaxed);
        replace(Screen::Home);
    }

    /// One address search per tap, at most one per second. Nothing is sent while typing.
    async fn find_position(&self) {
        let address = self.address.get_untracked();
        let address = address.trim();
        if address.is_empty() {
            return self.fail("Type an address first.");
        }
        let now = js_sys::Date::now() as u64;
        if !may_request(self.last_lookup.get_untracked(), now) {
            return;
        }
        self.last_lookup.set(Some(now));
        self.found_text.set(None);
        match geocode::find_position(address).await {
            Ok(Some(point)) => {
                self.found.set(Some(point));
                self.found_text.set(Some("Position found".to_string()));
            }
            Ok(None) => {
                self.found.set(None);
                self.found_text
                    .set(Some("Nothing found, try a more exact address".to_string()));
            }
            Err(e) => self.fail(match e {
                GeocodeError::Offline => {
                    "No connection. Try again later; you can also save the gym without a position."
                        .to_string()
                }
                GeocodeError::Timeout => {
                    "The search took too long. Try again later; you can also save the gym without a position."
                        .to_string()
                }
                other => format!(
                    "The address search failed: {other}. You can also save the gym without a position."
                ),
            }),
        }
    }

    /// Runs `action` once at a time and clears the last message first.
    fn run<F, Fut>(&self, action: F)
    where
        F: FnOnce(Wizard) -> Fut + 'static,
        Fut: std::future::Future<Output = ()> + 'static,
    {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.message.set(None);
        let wizard = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            action(wizard.clone()).await;
            if !wizard.left.load(Ordering::Relaxed) {
                wizard.busy.set(false);
            }
        });
    }
}

/// The First start screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = use_context::<AppState>().expect("the shell provides AppState");
    let wizard = Wizard::new(state);

    // The bar follows the step: no Back on the first one, "Finish" on the last.
    {
        let (back_wizard, next_wizard) = (wizard.clone(), wizard.clone());
        let busy = wizard.busy;
        let back = Signal::derive(move || {
            let wizard = back_wizard.clone();
            (wizard.step.get() != Step::Welcome).then(|| {
                BarAction::new(
                    "Back",
                    Callback::new(move |()| {
                        wizard.run(|w| async move { w.back().await });
                    }),
                )
                .enabled(Signal::derive(move || !busy.get()))
            })
        });
        let next = Signal::derive(move || {
            let wizard = next_wizard.clone();
            Some(
                BarAction::new(
                    wizard.step.get().next_label(),
                    Callback::new(move |()| {
                        wizard.run(|w| async move { w.next().await });
                    }),
                )
                .enabled(Signal::derive(move || !busy.get())),
            )
        });
        use_bar(back, next);
    }

    let step = Signal::derive({
        let wizard = wizard.clone();
        move || wizard.step.get().index()
    });
    let title = Signal::derive({
        let wizard = wizard.clone();
        move || wizard.step.get().title().to_string()
    });
    let body = {
        let wizard = wizard.clone();
        move || match wizard.step.get() {
            Step::Welcome => welcome().into_any(),
            Step::Person => person_step(wizard.clone()).into_any(),
            Step::More => more_step(wizard.clone()).into_any(),
            Step::Same => same_step(wizard.clone()).into_any(),
            Step::Gym => gym_step(wizard.clone()).into_any(),
        }
    };
    let message = wizard.message;
    view! {
        <Page scroll=true>
            <Stack>
                <StepView count=5 index=step title=title>
                    <Stack>
                        {body}
                        {move || {
                            message.get().map(|text| view! { <Banner message=text /> })
                        }}
                    </Stack>
                </StepView>
            </Stack>
        </Page>
    }
}

fn welcome() -> impl IntoView {
    view! {
        <Text>
            "Set up everyone who trains on this phone and your gym, then tap Next to go on."
        </Text>
        <Button
            label="Privacy notice"
            variant=ButtonVariant::Plain
            on_press=Callback::new(|()| navigate(Screen::Privacy))
        />
    }
}

fn person_step(wizard: Wizard) -> impl IntoView {
    let on_error = {
        let wizard = wizard.clone();
        Callback::new(move |text: String| wizard.fail(text))
    };
    view! {
        <PersonForm
            name=wizard.name
            color=wizard.color
            photo=wizard.photo
            on_error=on_error
        />
    }
}

fn more_step(wizard: Wizard) -> impl IntoView {
    let another = wizard.another;
    view! {
        <Text>"Does someone else train on this phone?"</Text>
        <Choice
            options=vec!["Yes".to_string(), "No".to_string()]
            selected=another
            on_select=Callback::new(move |i| another.set(Some(i)))
        />
    }
}

fn same_step(wizard: Wizard) -> impl IntoView {
    let same = wizard.same;
    view! {
        <Text>"Do you always train in the same gym?"</Text>
        <Choice
            options=vec![
                "Yes, always the same gym".to_string(),
                "No, I use several".to_string(),
            ]
            selected=same
            on_select=Callback::new(move |i| same.set(Some(i)))
        />
        <Text variant=TextVariant::Caption>
            "If yes, pumpen never asks which gym. You can change this in Settings."
        </Text>
    }
}

fn gym_step(wizard: Wizard) -> impl IntoView {
    let same = wizard.same;
    let name = wizard.gym_name;
    let use_location = wizard.use_location;
    let address = wizard.address;
    let found = wizard.found;
    let found_text = wizard.found_text;
    let busy = wizard.busy;
    let on_find = {
        let wizard = wizard.clone();
        Callback::new(move |()| wizard.run(|w| async move { w.find_position().await }))
    };
    view! {
        <TextField
            label="Gym name"
            value=name
            on_input=Callback::new(move |text| name.set(text))
        />
        {move || {
            (same.get() != Some(0))
                .then(|| {
                    view! {
        <TextField
            label="Address or place (optional)"
            value=address
            on_input=Callback::new(move |text| {
                address.set(text);
                // The old result belongs to the old text.
                found.set(None);
                found_text.set(None);
            })
            inputmode="search"
            enterkeyhint="search"
        />
        <Button
            label="Find position"
            variant=ButtonVariant::Tonal
            on_press=on_find
            disabled=busy
        />
        <Text variant=TextVariant::Caption>"Sends this address to OpenStreetMap."</Text>
        <Button
            label="Privacy notice"
            variant=ButtonVariant::Plain
            on_press=Callback::new(|()| navigate(Screen::Privacy))
        />
        {move || found_text.get().map(|text| view! { <Text>{text}</Text> })}
        <Toggle
            label="Use my location"
            checked=use_location
            on_change=Callback::new(move |on| use_location.set(on))
        />
        <Text variant=TextVariant::Caption>
            "pumpen then picks this gym when you are there. The position stays on this phone."
        </Text>
                    }
                })
        }}
    }
}
